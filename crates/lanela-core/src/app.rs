//! App-level traits and the game loop contract.

/// The main trait a game implements to run inside lanela.
pub trait Game: Sized {
    /// Called once at startup.
    fn init(&mut self, _ctx: &mut AppContext) {}
    /// Called every frame with the elapsed time in seconds.
    fn update(&mut self, _ctx: &mut AppContext, _dt: f32) {}
    /// Called every frame to render into the framebuffer.
    fn render(&mut self, _ctx: &mut AppContext, _fb: &mut lanela_render::framebuffer::Framebuffer) {}
    /// Called every frame to register UI widgets.
    fn ui(&mut self, _ui: &mut lanela_ui::canvas::UiCanvas, _ctx: &mut AppContext) {}
    /// Called when the window is resized.
    fn resize(&mut self, _ctx: &mut AppContext, _size: lanela_math::Vec2) {}
}

/// Context passed to game callbacks.
pub struct AppContext {
    pub time: f32,
    pub delta: f32,
    /// Snapshot of this frame's input (held keys, this-frame presses,
    /// pointer position/delta, scroll). The runner refreshes it from the
    /// platform event sink at the start of every frame, so games read
    /// `ctx.input.key_down(Key::Space)` in `update` like any other state.
    pub input: crate::input::Input,
    /// Software audio mixer owned by the runner. Play effects from `update`
    /// or `ui`; the runner advances its playhead every frame.
    pub audio: lanela_audio::AudioContext,
}

impl Default for AppContext {
    fn default() -> Self {
        Self {
            time: 0.0,
            delta: 0.0,
            input: crate::input::Input::new(),
            audio: lanela_audio::AudioContext::new(44_100),
        }
    }
}
