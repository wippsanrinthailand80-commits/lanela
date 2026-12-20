//! UI theme and styling primitives.

use lanela_math::Color;

/// Colors for a single widget state.
#[derive(Clone, Copy, Debug)]
pub struct StateColors {
    pub background: Color,
    pub border: Color,
    pub text: Color,
}

impl StateColors {
    pub fn new(background: Color, border: Color, text: Color) -> Self {
        Self { background, border, text }
    }
}

/// A widget theme provides colors per interaction state.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub normal: StateColors,
    pub hovered: StateColors,
    pub pressed: StateColors,
    pub focused: StateColors,
    pub disabled: StateColors,
    pub border_radius: f32,
    pub border_width: f32,
    pub padding: f32,
}

impl Default for Theme {
    fn default() -> Self {
        let normal = StateColors::new(Color::rgb(0.15, 0.17, 0.22), Color::GREY, Color::WHITE);
        let hovered = StateColors::new(Color::rgb(0.22, 0.25, 0.31), Color::CORNFLOWER, Color::WHITE);
        let pressed = StateColors::new(Color::rgb(0.10, 0.12, 0.16), Color::BLUE, Color::WHITE);
        let focused = StateColors::new(Color::rgb(0.20, 0.23, 0.29), Color::YELLOW, Color::WHITE);
        let disabled = StateColors::new(Color::rgb(0.08, 0.09, 0.12), Color::GREY.scale_rgb(0.6), Color::GREY);
        Self {
            normal,
            hovered,
            pressed,
            focused,
            disabled,
            border_radius: 4.0,
            border_width: 1.0,
            padding: 8.0,
        }
    }
}

/// Which state a widget is currently in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetState {
    Normal,
    Hovered,
    Pressed,
    Focused,
    Disabled,
}

impl Theme {
    /// Returns the colors for the given state.
    pub fn colors_for(&self, state: WidgetState) -> StateColors {
        match state {
            WidgetState::Normal => self.normal,
            WidgetState::Hovered => self.hovered,
            WidgetState::Pressed => self.pressed,
            WidgetState::Focused => self.focused,
            WidgetState::Disabled => self.disabled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_has_states() {
        let t = Theme::default();
        assert!(t.colors_for(WidgetState::Normal).background.a > 0.0);
        assert!(t.colors_for(WidgetState::Disabled).text.r < t.colors_for(WidgetState::Normal).text.r);
    }
}
