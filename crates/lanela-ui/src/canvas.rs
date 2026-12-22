//! The UI canvas: widget registration, hit-testing and event dispatch.
//!
//! Used in immediate mode: each frame you call `begin_frame()`, register the
//! widgets you want (buttons, labels, panels…), then `end_frame()` returns the
//! events produced this frame.

use crate::events::{KeyEvent, KeyKind, PointerEvent, PointerKind, UiEvent};
use crate::style::{Theme, WidgetState};
use lanela_math::{Rect, Vec2};

/// A single widget registered for the current frame.
#[derive(Clone, Debug)]
pub struct WidgetNode {
    pub id: u64,
    pub rect: Rect,
    pub kind: WidgetKind,
    pub state: WidgetState,
    pub disabled: bool,
    pub label: String,
}

/// Kinds of widgets the canvas knows how to draw and interact with.
#[derive(Clone, Debug)]
pub enum WidgetKind {
    Button,
    Label,
    Panel,
    Checkbox,
    Slider,
    TextInput,
    /// Virtual analog stick; `value` is its current deflection in
    /// `[-1, 1]` per axis (y down positive), drawn from the last computed
    /// output of [`UiCanvas::analog_stick`].
    AnalogStick { value: Vec2 },
}

/// Stick deflection for `pointer` inside the stick's `rect`: center-origin
/// vector scaled by the stick radius, clamped to the unit circle, with a
/// `deadzone` around the center reporting zero.
pub fn analog_deadzone() -> f32 {
    0.15
}

pub fn stick_vector(rect: Rect, pointer: Vec2) -> Vec2 {
    let radius = (rect.width().min(rect.height())) * 0.5;
    if radius <= 0.0 {
        return Vec2::ZERO;
    }
    let offset = (pointer - rect.center()) / radius;
    let len = offset.length();
    if len < analog_deadzone() {
        return Vec2::ZERO;
    }
    if len > 1.0 {
        offset / len
    } else {
        offset
    }
}

/// The UI canvas.
pub struct UiCanvas {
    theme: Theme,
    widgets: Vec<WidgetNode>,
    pointer: Vec2,
    pointer_down: bool,
    hovered_id: Option<u64>,
    active_id: Option<u64>,
    focused_id: Option<u64>,
    events: Vec<UiEvent>,
}

impl Default for UiCanvas {
    fn default() -> Self {
        Self::new()
    }
}

impl UiCanvas {
    /// Creates a canvas with the default theme.
    pub fn new() -> Self {
        Self {
            theme: Theme::default(),
            widgets: Vec::new(),
            pointer: Vec2::ZERO,
            pointer_down: false,
            hovered_id: None,
            active_id: None,
            focused_id: None,
            events: Vec::new(),
        }
    }

    /// Sets the theme used for drawing.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// Returns a reference to the current theme.
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Begins a new frame. Call this before registering any widgets.
    pub fn begin_frame(&mut self) {
        self.widgets.clear();
        self.events.clear();
        self.hovered_id = None;
    }

    /// Sets the current pointer position (in screen coordinates).
    pub fn set_pointer(&mut self, position: Vec2) {
        self.pointer = position;
    }

    /// Reports whether the primary pointer button is currently held down.
    pub fn set_pointer_down(&mut self, down: bool) {
        if down && !self.pointer_down {
            // Just pressed.
            if let Some(id) = self.hovered_id {
                self.active_id = Some(id);
            }
        } else if !down && self.pointer_down {
            // Just released -> click if still over the same widget.
            if self.active_id == self.hovered_id {
                if let Some(id) = self.active_id {
                    self.emit_click(id);
                }
            }
            self.active_id = None;
        }
        self.pointer_down = down;
    }

    /// Processes a pointer event from the application layer.
    pub fn pointer_event(&mut self, event: PointerEvent) {
        match event.kind {
            PointerKind::Moved => {
                self.set_pointer(event.position);
            }
            PointerKind::Pressed => {
                self.set_pointer(event.position);
                self.set_pointer_down(true);
            }
            PointerKind::Released => {
                self.set_pointer(event.position);
                self.set_pointer_down(false);
            }
            PointerKind::Clicked => {
                self.set_pointer(event.position);
                if let Some(id) = self.hovered_id {
                    self.emit_click(id);
                }
            }
            PointerKind::Entered | PointerKind::Left => {
                // Handled via hover resolution below.
            }
        }
    }

    /// Processes a keyboard event.
    pub fn key_event(&mut self, event: KeyEvent) {
        if event.kind != KeyKind::Down {
            return;
        }
        match event.key {
            crate::events::Key::Tab => {
                // Cycle focus to the next focusable widget.
                let focusable: Vec<u64> = self
                    .widgets
                    .iter()
                    .filter(|w| !w.disabled && matches!(w.kind, WidgetKind::Button | WidgetKind::Checkbox | WidgetKind::TextInput))
                    .map(|w| w.id)
                    .collect();
                if focusable.is_empty() {
                    return;
                }
                let idx = self
                    .focused_id
                    .and_then(|id| focusable.iter().position(|&x| x == id))
                    .unwrap_or(0);
                let next = (idx + 1) % focusable.len();
                self.focused_id = Some(focusable[next]);
            }
            crate::events::Key::Enter => {
                if let Some(id) = self.focused_id {
                    self.emit_click(id);
                }
            }
            crate::events::Key::Backspace => {
                if let Some(id) = self.focused_id {
                    if let Some(w) = self.widgets.iter_mut().find(|w| w.id == id) {
                        if matches!(w.kind, WidgetKind::TextInput) && !w.label.is_empty() {
                            w.label.pop();
                            self.events.push(UiEvent::TextChanged { id, text: w.label.clone() });
                        }
                    }
                }
            }
            crate::events::Key::Escape => {
                self.focused_id = None;
            }
            key if key.character().is_some() => {
                if let Some(id) = self.focused_id {
                    if let Some(w) = self.widgets.iter_mut().find(|w| w.id == id) {
                        if matches!(w.kind, WidgetKind::TextInput) {
                            w.label.push(key.character().unwrap());
                            self.events.push(UiEvent::TextChanged { id, text: w.label.clone() });
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn emit_click(&mut self, id: u64) {
        let kind = self.widgets.iter().find(|w| w.id == id).map(|w| w.kind.clone());
        match kind {
            Some(WidgetKind::Button) | Some(WidgetKind::Checkbox) => {
                self.events.push(UiEvent::ButtonPressed { id });
            }
            Some(WidgetKind::TextInput) => {
                self.focused_id = Some(id);
            }
            _ => {}
        }
    }

    /// Resolves which widget (if any) is under the pointer and updates hover state.
    fn resolve_hover(&mut self) {
        let mut new_hover: Option<u64> = None;
        // Iterate in reverse so top-most (last registered) wins.
        for w in self.widgets.iter().rev() {
            if !w.disabled && w.rect.contains(self.pointer) {
                new_hover = Some(w.id);
                break;
            }
        }
        self.hovered_id = new_hover;
    }

    /// Registers a button. Returns `true` if the button was clicked this frame.
    pub fn button(&mut self, id: u64, rect: Rect, label: &str) -> bool {
        let disabled = false;
        let mut state = WidgetState::Normal;
        if disabled {
            state = WidgetState::Disabled;
        } else if self.active_id == Some(id) {
            state = WidgetState::Pressed;
        } else if self.hovered_id == Some(id) {
            state = WidgetState::Hovered;
        } else if self.focused_id == Some(id) {
            state = WidgetState::Focused;
        }

        self.widgets.push(WidgetNode {
            id,
            rect,
            kind: WidgetKind::Button,
            state,
            disabled,
            label: label.to_string(),
        });

        self.resolve_hover();
        self.events.iter().any(|e| matches!(e, UiEvent::ButtonPressed { id: clicked } if *clicked == id))
    }

    /// Registers a checkbox. Returns `true` if the checkbox was toggled this frame.
    pub fn checkbox(&mut self, id: u64, rect: Rect, label: &str, checked: bool) -> bool {
        let mut state = WidgetState::Normal;
        if self.active_id == Some(id) {
            state = WidgetState::Pressed;
        } else if self.hovered_id == Some(id) {
            state = WidgetState::Hovered;
        } else if self.focused_id == Some(id) {
            state = WidgetState::Focused;
        }

        self.widgets.push(WidgetNode {
            id,
            rect,
            kind: WidgetKind::Checkbox,
            state,
            disabled: false,
            label: format!("[{}] {}", if checked { 'x' } else { ' ' }, label),
        });

        self.resolve_hover();
        self.events.iter().any(|e| matches!(e, UiEvent::ButtonPressed { id: clicked } if *clicked == id))
    }

    /// Registers a label (non-interactive text).
    pub fn label(&mut self, id: u64, rect: Rect, text: &str) {
        self.widgets.push(WidgetNode {
            id,
            rect,
            kind: WidgetKind::Label,
            state: WidgetState::Normal,
            disabled: true,
            label: text.to_string(),
        });
    }

    /// Registers a panel (a decorative background block).
    pub fn panel(&mut self, id: u64, rect: Rect) {
        self.widgets.push(WidgetNode {
            id,
            rect,
            kind: WidgetKind::Panel,
            state: WidgetState::Normal,
            disabled: true,
            label: String::new(),
        });
    }

    /// Registers a slider. Returns `true` if the value changed this frame.
    /// `value` is in `[0.0, 1.0]`.
    pub fn slider(&mut self, id: u64, rect: Rect, value: f32) -> bool {
        let mut state = WidgetState::Normal;
        if self.active_id == Some(id) {
            state = WidgetState::Pressed;
        } else if self.hovered_id == Some(id) {
            state = WidgetState::Hovered;
        }

        self.widgets.push(WidgetNode {
            id,
            rect,
            kind: WidgetKind::Slider,
            state,
            disabled: false,
            label: format!("{:.2}", value),
        });

        self.resolve_hover();

        // Dragging the slider while pointer is down over it.
        let changed = self.pointer_down
            && self.hovered_id == Some(id)
            && self.active_id == Some(id);
        changed
    }

    /// Registers a virtual analog stick (touch/mouse joystick) inside
    /// `rect` and returns its current deflection vector in `[-1, 1]` per
    /// axis (y down). While the pointer is held down on the stick the
    /// value tracks the pointer with a deadzone; on release it springs
    /// back to zero. Pass the returned vector straight into gameplay
    /// (or `ctx.input.set_analog(..)` next frame).
    pub fn analog_stick(&mut self, id: u64, rect: Rect, value: Vec2) -> Vec2 {
        let mut state = WidgetState::Normal;
        if self.active_id == Some(id) {
            state = WidgetState::Pressed;
        } else if self.hovered_id == Some(id) {
            state = WidgetState::Hovered;
        }

        let out = if self.pointer_down && self.active_id == Some(id) {
            stick_vector(rect, self.pointer)
        } else {
            Vec2::ZERO
        };
        let _ = value; // deflection is pointer-derived; param kept for symmetry with slider()

        self.widgets.push(WidgetNode {
            id,
            rect,
            kind: WidgetKind::AnalogStick { value: out },
            state,
            disabled: false,
            label: String::new(),
        });

        self.resolve_hover();
        out
    }

    /// Registers a text input. Returns `true` if the text changed this frame.
    pub fn text_input(&mut self, id: u64, rect: Rect, text: &str) -> bool {
        let mut state = WidgetState::Normal;
        if self.focused_id == Some(id) {
            state = WidgetState::Focused;
        } else if self.hovered_id == Some(id) {
            state = WidgetState::Hovered;
        }

        self.widgets.push(WidgetNode {
            id,
            rect,
            kind: WidgetKind::TextInput,
            state,
            disabled: false,
            label: text.to_string(),
        });

        self.resolve_hover();
        self.events.iter().any(|e| matches!(e, UiEvent::TextChanged { id: changed_id, .. } if *changed_id == id))
    }

    /// Returns the events produced during this frame.
    pub fn take_events(&mut self) -> Vec<UiEvent> {
        let events = std::mem::take(&mut self.events);
        self.events = events.clone();
        events
    }

    /// Returns all widgets registered this frame, for drawing.
    pub fn widgets(&self) -> &[WidgetNode] {
        &self.widgets
    }

    /// Returns the currently focused widget id, if any.
    pub fn focused_id(&self) -> Option<u64> {
        self.focused_id
    }

    /// Returns the currently hovered widget id, if any.
    pub fn hovered_id(&self) -> Option<u64> {
        self.hovered_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanela_math::Vec2;

    #[test]
    fn button_click_flow() {
        let mut canvas = UiCanvas::new();
        canvas.begin_frame();
        canvas.set_pointer(Vec2::new(5.0, 5.0));
        canvas.button(1, Rect::from_x_y_w_h(0.0, 0.0, 20.0, 20.0), "OK");
        assert!(canvas.hovered_id() == Some(1));

        canvas.pointer_event(PointerEvent {
            kind: PointerKind::Pressed,
            position: Vec2::new(5.0, 5.0),
            button: 0,
        });
        canvas.pointer_event(PointerEvent {
            kind: PointerKind::Released,
            position: Vec2::new(5.0, 5.0),
            button: 0,
        });
        let events = canvas.take_events();
        assert!(events.iter().any(|e| matches!(e, UiEvent::ButtonPressed { id } if *id == 1)));
    }

    #[test]
    fn analog_stick_tracks_drag_clamps_and_springs_back() {
        let rect = Rect::from_x_y_w_h(0.0, 0.0, 100.0, 100.0);
        let mut canvas = UiCanvas::new();

        // Frame 1: register so hover resolves, then press at the right rim.
        canvas.begin_frame();
        canvas.set_pointer(Vec2::new(100.0, 50.0));
        let _ = canvas.analog_stick(7, rect, Vec2::ZERO);
        canvas.pointer_event(PointerEvent {
            kind: PointerKind::Pressed,
            position: Vec2::new(100.0, 50.0),
            button: 0,
        });

        // Frame 2: dragging beyond the rim clamps to magnitude 1.
        canvas.begin_frame();
        canvas.pointer_event(PointerEvent {
            kind: PointerKind::Moved,
            position: Vec2::new(200.0, 50.0),
            button: 0,
        });
        let v = canvas.analog_stick(7, rect, Vec2::ZERO);
        assert!((v.x - 1.0).abs() < 1e-6 && v.y.abs() < 1e-6, "clamped right: {v:?}");

        // Deadzone: a nudge near the center reads zero.
        canvas.pointer_event(PointerEvent {
            kind: PointerKind::Moved,
            position: Vec2::new(52.0, 50.0),
            button: 0,
        });
        let v = canvas.analog_stick(7, rect, Vec2::ZERO);
        assert_eq!(v, Vec2::ZERO);

        // Release springs back to zero and stays there next frame.
        canvas.pointer_event(PointerEvent {
            kind: PointerKind::Released,
            position: Vec2::new(52.0, 50.0),
            button: 0,
        });
        canvas.begin_frame();
        let v = canvas.analog_stick(7, rect, Vec2::new(0.5, 0.0));
        assert_eq!(v, Vec2::ZERO);
    }

    #[test]
    fn topmost_widget_wins_hover() {
        let mut canvas = UiCanvas::new();
        canvas.begin_frame();
        canvas.set_pointer(Vec2::new(5.0, 5.0));
        canvas.button(1, Rect::from_x_y_w_h(0.0, 0.0, 20.0, 20.0), "back");
        canvas.button(2, Rect::from_x_y_w_h(0.0, 0.0, 20.0, 20.0), "front");
        assert_eq!(canvas.hovered_id(), Some(2));
    }
}
