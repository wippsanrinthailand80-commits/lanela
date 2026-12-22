//! Window abstraction: headless by default, optional winit backend.

use crate::runner::{Runner, RunnerConfig};
use lanela_core::app::Game;
use crate::export;

/// A headless window: renders frames to a framebuffer and exports PNGs.
pub struct HeadlessWindow<G: Game> {
    runner: Runner<G>,
    output_dir: std::path::PathBuf,
    frame_index: u64,
    export_every: u64,
    /// Report an export failure once, not once per frame.
    export_error_reported: bool,
}

impl<G: Game> HeadlessWindow<G> {
    pub fn new(game: G, config: RunnerConfig, output_dir: impl Into<std::path::PathBuf>) -> Self {
        Self {
            runner: Runner::new(game, config),
            output_dir: output_dir.into(),
            frame_index: 0,
            export_every: 1,
            export_error_reported: false,
        }
    }

    fn try_export_frame(&mut self, path: &std::path::Path) {
        match export::export_png(self.runner.fb(), path) {
            Ok(()) => self.export_error_reported = false,
            Err(e) if !self.export_error_reported => {
                self.export_error_reported = true;
                eprintln!("[lanela] ERROR: failed to write {}: {e}", path.display());
            }
            Err(_) => {}
        }
    }

    pub fn set_export_every(&mut self, n: u64) {
        self.export_every = n;
    }

    pub fn runner(&self) -> &Runner<G> {
        &self.runner
    }

    pub fn runner_mut(&mut self) -> &mut Runner<G> {
        &mut self.runner
    }

    /// Runs `frames` frames, exporting a PNG every `export_every` frames.
    pub fn run_frames(&mut self, frames: u64) {
        if let Err(e) = std::fs::create_dir_all(&self.output_dir) {
            eprintln!("[lanela] ERROR: failed to create output dir {}: {e}", self.output_dir.display());
        }
        let dt = 1.0 / 60.0;
        for _ in 0..frames {
            self.runner.run_frame(dt);
            if self.frame_index % self.export_every == 0 {
                let path = self.output_dir.join(format!("frame_{:06}.png", self.frame_index));
                self.try_export_frame(&path);
            }
            self.frame_index += 1;
        }
    }

    /// Runs until the game quits, exporting frames along the way.
    pub fn run_until_quit(&mut self, max_frames: u64) {
        if let Err(e) = std::fs::create_dir_all(&self.output_dir) {
            eprintln!("[lanela] ERROR: failed to create output dir {}: {e}", self.output_dir.display());
        }
        let dt = 1.0 / 60.0;
        for _ in 0..max_frames {
            if !self.runner.is_running() {
                break;
            }
            self.runner.run_frame(dt);
            if self.frame_index % self.export_every == 0 {
                let path = self.output_dir.join(format!("frame_{:06}.png", self.frame_index));
                self.try_export_frame(&path);
            }
            self.frame_index += 1;
        }
    }

    pub fn export_last_frame(&mut self, name: &str) -> std::io::Result<()> {
        let path = self.output_dir.join(name);
        export::export_png(self.runner.fb(), &path)
    }
}

/// Optional winit-backed windowed backend.
///
/// Enabled with the `windowed` feature on `lanela-app`. The software
/// framebuffer is presented through `softbuffer` (no GPU needed), and window
/// events are translated into the engine's input and UI event types.
#[cfg(feature = "windowed")]
pub mod windowed {
    use super::*;
    use lanela_core::input::{
        Key as CoreKey, KeyEvent as CoreKeyEvent, KeyKind as CoreKeyKind,
        PointerEvent as CorePointerEvent, PointerKind as CorePointerKind,
    };
    use lanela_math::Vec2;
    use lanela_ui::events::{
        Key as UiKey, KeyEvent as UiKeyEvent, KeyKind as UiKeyKind,
        PointerEvent as UiPointerEvent, PointerKind as UiPointerKind,
    };
    use std::num::NonZeroU32;
    use std::sync::Arc;
    use std::time::Instant;
    use winit::application::ApplicationHandler;
    use winit::dpi::LogicalSize;
    use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
    use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
    use winit::keyboard::{KeyCode, PhysicalKey};
    use winit::window::{Window, WindowId};

    /// A windowed application using winit + softbuffer.
    ///
    /// ```no_run
    /// use lanela_app::runner::RunnerConfig;
    /// use lanela_app::window::windowed::WindowedApp;
    /// # use lanela_core::app::{AppContext, Game};
    /// # use lanela_render::framebuffer::Framebuffer;
    /// # struct MyGame;
    /// # impl Game for MyGame {}
    /// let app = WindowedApp::new(MyGame, RunnerConfig::default());
    /// app.run().expect("window closed with an error");
    /// ```
    pub struct WindowedApp<G: Game> {
        runner: Runner<G>,
    }

    impl<G: Game> WindowedApp<G> {
        pub fn new(game: G, config: RunnerConfig) -> Self {
            Self { runner: Runner::new(game, config) }
        }

        pub fn runner(&self) -> &Runner<G> {
            &self.runner
        }

        pub fn runner_mut(&mut self) -> &mut Runner<G> {
            &mut self.runner
        }

        /// Opens a window and runs the game loop until the window is closed.
        /// Blocks the calling thread.
        pub fn run(self) -> Result<(), String> {
            let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
            let mut app = WindowedHandler {
                runner: self.runner,
                window: None,
                surface: None,
                last_frame: Instant::now(),
                cursor: Vec2::ZERO,
            };
            event_loop.run_app(&mut app).map_err(|e| e.to_string())
        }
    }

    struct WindowedHandler<G: Game> {
        runner: Runner<G>,
        window: Option<Arc<Window>>,
        surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
        last_frame: Instant,
        cursor: Vec2,
    }

    impl<G: Game> WindowedHandler<G> {
        /// Copies the framebuffer into the window surface as 0x00RRGGBB pixels.
        fn present(&mut self) {
            let Some(surface) = self.surface.as_mut() else { return };
            let fb = self.runner.fb();
            let Ok(mut buffer) = surface.buffer_mut() else { return };
            for (dst, c) in buffer.iter_mut().zip(fb.pixels()) {
                let [r, g, b, _a] = c.to_rgba8();
                *dst = ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
            }
            let _ = buffer.present();
        }

        fn resize_surface(&mut self, width: u32, height: u32) {
            if let Some(surface) = self.surface.as_mut() {
                if let (Some(w), Some(h)) = (NonZeroU32::new(width), NonZeroU32::new(height)) {
                    let _ = surface.resize(w, h);
                }
            }
        }

        fn handle_key(&mut self, event: winit::event::KeyEvent) {
            // Auto-repeat is not a new press: the key is already held, and
            // re-firing it would break edge-triggered input state.
            if event.repeat {
                return;
            }
            let key = match event.physical_key {
                PhysicalKey::Code(code) => map_key_code(code),
                PhysicalKey::Unidentified(_) => CoreKey::Unknown,
            };
            let character = event
                .text
                .as_ref()
                .and_then(|t| t.chars().next())
                .or_else(|| key.character());
            let kind = match event.state {
                ElementState::Pressed => CoreKeyKind::Down,
                ElementState::Released => CoreKeyKind::Up,
            };
            self.runner.input_mut().key_event(CoreKeyEvent { kind, key, character });
            let ui_kind = match kind {
                CoreKeyKind::Down => UiKeyKind::Down,
                CoreKeyKind::Up => UiKeyKind::Up,
                CoreKeyKind::Typed => UiKeyKind::Typed,
            };
            self.runner.ui_mut().key_event(UiKeyEvent {
                kind: ui_kind,
                key: to_ui_key(key),
                character,
            });
        }

        fn handle_mouse_button(&mut self, state: ElementState, button: MouseButton) {
            let btn = match button {
                MouseButton::Left => 0,
                MouseButton::Right => 1,
                MouseButton::Middle => 2,
                MouseButton::Back => 3,
                MouseButton::Forward => 4,
                MouseButton::Other(n) => n as u32,
            };
            let (core_kind, ui_kind) = match state {
                ElementState::Pressed => (CorePointerKind::Pressed, UiPointerKind::Pressed),
                ElementState::Released => (CorePointerKind::Released, UiPointerKind::Released),
            };
            let position = self.cursor;
            self.runner.input_mut().pointer_event(CorePointerEvent {
                kind: core_kind,
                position,
                button: btn,
            });
            self.runner.ui_mut().pointer_event(UiPointerEvent {
                kind: ui_kind,
                position,
                button: btn,
            });
        }
    }

    impl<G: Game> ApplicationHandler for WindowedHandler<G> {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            if self.window.is_some() {
                return;
            }
            let cfg = self.runner.config().clone();
            let attributes = Window::default_attributes()
                .with_title(cfg.title.clone())
                .with_inner_size(LogicalSize::new(cfg.width, cfg.height));
            let window = match event_loop.create_window(attributes) {
                Ok(w) => Arc::new(w),
                Err(e) => {
                    eprintln!("[lanela] failed to create window: {e}");
                    event_loop.exit();
                    return;
                }
            };
            let context = match softbuffer::Context::new(window.clone()) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("[lanela] failed to create softbuffer context: {e}");
                    event_loop.exit();
                    return;
                }
            };
            let surface = match softbuffer::Surface::new(&context, window.clone()) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("[lanela] failed to create softbuffer surface: {e}");
                    event_loop.exit();
                    return;
                }
            };
            // The surface is sized from the window's real (physical) buffer,
            // which can differ from the configured logical size on HiDPI
            // displays; align the framebuffer with it.
            let size = window.inner_size();
            if size.width > 0 && size.height > 0 {
                self.resize_surface(size.width, size.height);
                let cfg = self.runner.config();
                if (cfg.width, cfg.height) != (size.width, size.height) {
                    self.runner.resize(size.width, size.height);
                }
            }
            self.surface = Some(surface);
            self.window = Some(window);
            self.last_frame = Instant::now();
            // Redraws are re-requested after every frame, so Wait keeps the
            // loop idle between frames instead of busy-spinning (Poll).
            event_loop.set_control_flow(ControlFlow::Wait);
        }

        fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
            // Android/iOS may destroy the window while suspended; drop it so
            // `resumed` rebuilds the window and surface.
            self.window = None;
            self.surface = None;
        }

        fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
            match event {
                WindowEvent::CloseRequested => {
                    self.runner.quit();
                    event_loop.exit();
                }
                WindowEvent::Resized(size) => {
                    if size.width > 0 && size.height > 0 {
                        self.runner.resize(size.width, size.height);
                        self.resize_surface(size.width, size.height);
                    }
                }
                WindowEvent::KeyboardInput { event, .. } => self.handle_key(event),
                WindowEvent::CursorMoved { position, .. } => {
                    self.cursor = Vec2::new(position.x as f32, position.y as f32);
                    let position = self.cursor;
                    self.runner.input_mut().pointer_event(CorePointerEvent {
                        kind: CorePointerKind::Moved,
                        position,
                        button: 0,
                    });
                    self.runner.ui_mut().pointer_event(UiPointerEvent {
                        kind: UiPointerKind::Moved,
                        position,
                        button: 0,
                    });
                }
                WindowEvent::MouseInput { state, button, .. } => {
                    self.handle_mouse_button(state, button);
                }
                // Touch (mobile): map onto the same pointer events as the
                // mouse so widgets like the analog stick work identically.
                WindowEvent::Touch(touch) => {
                    self.cursor = Vec2::new(touch.location.x as f32, touch.location.y as f32);
                    let position = self.cursor;
                    let (core_kind, ui_kind) = match touch.phase {
                        TouchPhase::Started => {
                            (CorePointerKind::Pressed, UiPointerKind::Pressed)
                        }
                        TouchPhase::Moved => (CorePointerKind::Moved, UiPointerKind::Moved),
                        TouchPhase::Ended | TouchPhase::Cancelled => {
                            (CorePointerKind::Released, UiPointerKind::Released)
                        }
                    };
                    self.runner.input_mut().pointer_event(CorePointerEvent {
                        kind: core_kind,
                        position,
                        button: 0,
                    });
                    self.runner.ui_mut().pointer_event(UiPointerEvent {
                        kind: ui_kind,
                        position,
                        button: 0,
                    });
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    let scroll = match delta {
                        MouseScrollDelta::LineDelta(x, y) => Vec2::new(x, y),
                        MouseScrollDelta::PixelDelta(pos) => {
                            Vec2::new(pos.x as f32 / 40.0, pos.y as f32 / 40.0)
                        }
                    };
                    // Accumulate: several wheel ticks can arrive between frames.
                    self.runner.input_mut().scroll += scroll;
                }
                WindowEvent::RedrawRequested => {
                    let now = Instant::now();
                    let dt = (now - self.last_frame).as_secs_f32().clamp(0.0, 0.1);
                    self.last_frame = now;
                    self.runner.run_frame(dt);
                    self.present();
                    if !self.runner.is_running() {
                        // The runner was quit (e.g. from game logic via the
                        // runner handle); stop the event loop.
                        event_loop.exit();
                        return;
                    }
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
                _ => {}
            }
        }
    }

    fn map_key_code(code: KeyCode) -> CoreKey {
        match code {
            KeyCode::Escape => CoreKey::Escape,
            KeyCode::Tab => CoreKey::Tab,
            KeyCode::Enter | KeyCode::NumpadEnter => CoreKey::Enter,
            KeyCode::Backspace => CoreKey::Backspace,
            KeyCode::Delete => CoreKey::Delete,
            KeyCode::ArrowLeft => CoreKey::Left,
            KeyCode::ArrowRight => CoreKey::Right,
            KeyCode::ArrowUp => CoreKey::Up,
            KeyCode::ArrowDown => CoreKey::Down,
            KeyCode::Home => CoreKey::Home,
            KeyCode::End => CoreKey::End,
            KeyCode::PageUp => CoreKey::PageUp,
            KeyCode::PageDown => CoreKey::PageDown,
            KeyCode::Space => CoreKey::Space,
            KeyCode::KeyA => CoreKey::A,
            KeyCode::KeyB => CoreKey::B,
            KeyCode::KeyC => CoreKey::C,
            KeyCode::KeyD => CoreKey::D,
            KeyCode::KeyE => CoreKey::E,
            KeyCode::KeyF => CoreKey::F,
            KeyCode::KeyG => CoreKey::G,
            KeyCode::KeyH => CoreKey::H,
            KeyCode::KeyI => CoreKey::I,
            KeyCode::KeyJ => CoreKey::J,
            KeyCode::KeyK => CoreKey::K,
            KeyCode::KeyL => CoreKey::L,
            KeyCode::KeyM => CoreKey::M,
            KeyCode::KeyN => CoreKey::N,
            KeyCode::KeyO => CoreKey::O,
            KeyCode::KeyP => CoreKey::P,
            KeyCode::KeyQ => CoreKey::Q,
            KeyCode::KeyR => CoreKey::R,
            KeyCode::KeyS => CoreKey::S,
            KeyCode::KeyT => CoreKey::T,
            KeyCode::KeyU => CoreKey::U,
            KeyCode::KeyV => CoreKey::V,
            KeyCode::KeyW => CoreKey::W,
            KeyCode::KeyX => CoreKey::X,
            KeyCode::KeyY => CoreKey::Y,
            KeyCode::KeyZ => CoreKey::Z,
            KeyCode::Digit0 | KeyCode::Numpad0 => CoreKey::Zero,
            KeyCode::Digit1 | KeyCode::Numpad1 => CoreKey::One,
            KeyCode::Digit2 | KeyCode::Numpad2 => CoreKey::Two,
            KeyCode::Digit3 | KeyCode::Numpad3 => CoreKey::Three,
            KeyCode::Digit4 | KeyCode::Numpad4 => CoreKey::Four,
            KeyCode::Digit5 | KeyCode::Numpad5 => CoreKey::Five,
            KeyCode::Digit6 | KeyCode::Numpad6 => CoreKey::Six,
            KeyCode::Digit7 | KeyCode::Numpad7 => CoreKey::Seven,
            KeyCode::Digit8 | KeyCode::Numpad8 => CoreKey::Eight,
            KeyCode::Digit9 | KeyCode::Numpad9 => CoreKey::Nine,
            KeyCode::F1 => CoreKey::F1,
            KeyCode::F2 => CoreKey::F2,
            KeyCode::F3 => CoreKey::F3,
            KeyCode::F4 => CoreKey::F4,
            KeyCode::F5 => CoreKey::F5,
            KeyCode::F6 => CoreKey::F6,
            KeyCode::F7 => CoreKey::F7,
            KeyCode::F8 => CoreKey::F8,
            KeyCode::F9 => CoreKey::F9,
            KeyCode::F10 => CoreKey::F10,
            KeyCode::F11 => CoreKey::F11,
            KeyCode::F12 => CoreKey::F12,
            _ => CoreKey::Unknown,
        }
    }

    fn to_ui_key(key: CoreKey) -> UiKey {
        match key {
            CoreKey::Unknown => UiKey::Unknown,
            CoreKey::Escape => UiKey::Escape,
            CoreKey::Tab => UiKey::Tab,
            CoreKey::Enter => UiKey::Enter,
            CoreKey::Backspace => UiKey::Backspace,
            CoreKey::Delete => UiKey::Delete,
            CoreKey::Left => UiKey::Left,
            CoreKey::Right => UiKey::Right,
            CoreKey::Up => UiKey::Up,
            CoreKey::Down => UiKey::Down,
            CoreKey::Home => UiKey::Home,
            CoreKey::End => UiKey::End,
            CoreKey::PageUp => UiKey::PageUp,
            CoreKey::PageDown => UiKey::PageDown,
            CoreKey::Space => UiKey::Space,
            CoreKey::A => UiKey::A,
            CoreKey::B => UiKey::B,
            CoreKey::C => UiKey::C,
            CoreKey::D => UiKey::D,
            CoreKey::E => UiKey::E,
            CoreKey::F => UiKey::F,
            CoreKey::G => UiKey::G,
            CoreKey::H => UiKey::H,
            CoreKey::I => UiKey::I,
            CoreKey::J => UiKey::J,
            CoreKey::K => UiKey::K,
            CoreKey::L => UiKey::L,
            CoreKey::M => UiKey::M,
            CoreKey::N => UiKey::N,
            CoreKey::O => UiKey::O,
            CoreKey::P => UiKey::P,
            CoreKey::Q => UiKey::Q,
            CoreKey::R => UiKey::R,
            CoreKey::S => UiKey::S,
            CoreKey::T => UiKey::T,
            CoreKey::U => UiKey::U,
            CoreKey::V => UiKey::V,
            CoreKey::W => UiKey::W,
            CoreKey::X => UiKey::X,
            CoreKey::Y => UiKey::Y,
            CoreKey::Z => UiKey::Z,
            CoreKey::Zero => UiKey::Zero,
            CoreKey::One => UiKey::One,
            CoreKey::Two => UiKey::Two,
            CoreKey::Three => UiKey::Three,
            CoreKey::Four => UiKey::Four,
            CoreKey::Five => UiKey::Five,
            CoreKey::Six => UiKey::Six,
            CoreKey::Seven => UiKey::Seven,
            CoreKey::Eight => UiKey::Eight,
            CoreKey::Nine => UiKey::Nine,
            CoreKey::F1 => UiKey::F1,
            CoreKey::F2 => UiKey::F2,
            CoreKey::F3 => UiKey::F3,
            CoreKey::F4 => UiKey::F4,
            CoreKey::F5 => UiKey::F5,
            CoreKey::F6 => UiKey::F6,
            CoreKey::F7 => UiKey::F7,
            CoreKey::F8 => UiKey::F8,
            CoreKey::F9 => UiKey::F9,
            CoreKey::F10 => UiKey::F10,
            CoreKey::F11 => UiKey::F11,
            CoreKey::F12 => UiKey::F12,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn maps_common_key_codes() {
            assert_eq!(map_key_code(KeyCode::Escape), CoreKey::Escape);
            assert_eq!(map_key_code(KeyCode::Enter), CoreKey::Enter);
            assert_eq!(map_key_code(KeyCode::NumpadEnter), CoreKey::Enter);
            assert_eq!(map_key_code(KeyCode::ArrowLeft), CoreKey::Left);
            assert_eq!(map_key_code(KeyCode::KeyA), CoreKey::A);
            assert_eq!(map_key_code(KeyCode::KeyZ), CoreKey::Z);
            assert_eq!(map_key_code(KeyCode::Digit0), CoreKey::Zero);
            assert_eq!(map_key_code(KeyCode::Numpad9), CoreKey::Nine);
            assert_eq!(map_key_code(KeyCode::Space), CoreKey::Space);
            assert_eq!(map_key_code(KeyCode::F12), CoreKey::F12);
            // Unmapped keys fall back to Unknown.
            assert_eq!(map_key_code(KeyCode::F13), CoreKey::Unknown);
            assert_eq!(map_key_code(KeyCode::Lang1), CoreKey::Unknown);
        }

        #[test]
        fn ui_key_mapping_matches_core_keys() {
            assert_eq!(to_ui_key(CoreKey::Unknown), UiKey::Unknown);
            assert_eq!(to_ui_key(CoreKey::Escape), UiKey::Escape);
            assert_eq!(to_ui_key(CoreKey::Tab), UiKey::Tab);
            assert_eq!(to_ui_key(CoreKey::Enter), UiKey::Enter);
            assert_eq!(to_ui_key(CoreKey::Backspace), UiKey::Backspace);
            assert_eq!(to_ui_key(CoreKey::Delete), UiKey::Delete);
            assert_eq!(to_ui_key(CoreKey::Left), UiKey::Left);
            assert_eq!(to_ui_key(CoreKey::Right), UiKey::Right);
            assert_eq!(to_ui_key(CoreKey::Up), UiKey::Up);
            assert_eq!(to_ui_key(CoreKey::Down), UiKey::Down);
            assert_eq!(to_ui_key(CoreKey::Home), UiKey::Home);
            assert_eq!(to_ui_key(CoreKey::End), UiKey::End);
            assert_eq!(to_ui_key(CoreKey::PageUp), UiKey::PageUp);
            assert_eq!(to_ui_key(CoreKey::PageDown), UiKey::PageDown);
            assert_eq!(to_ui_key(CoreKey::Space), UiKey::Space);
            assert_eq!(to_ui_key(CoreKey::A), UiKey::A);
            assert_eq!(to_ui_key(CoreKey::M), UiKey::M);
            assert_eq!(to_ui_key(CoreKey::Z), UiKey::Z);
            assert_eq!(to_ui_key(CoreKey::Zero), UiKey::Zero);
            assert_eq!(to_ui_key(CoreKey::Five), UiKey::Five);
            assert_eq!(to_ui_key(CoreKey::Nine), UiKey::Nine);
            assert_eq!(to_ui_key(CoreKey::F1), UiKey::F1);
            assert_eq!(to_ui_key(CoreKey::F6), UiKey::F6);
            assert_eq!(to_ui_key(CoreKey::F12), UiKey::F12);
        }

        #[test]
        fn key_character_round_trips_through_ui_key() {
            // Characters survive the core -> winit -> UI path for text keys.
            assert_eq!(CoreKey::A.character(), Some('a'));
            assert_eq!(to_ui_key(CoreKey::A).character(), Some('a'));
            assert_eq!(CoreKey::Space.character(), Some(' '));
            assert_eq!(CoreKey::Escape.character(), None);
        }
    }
}
