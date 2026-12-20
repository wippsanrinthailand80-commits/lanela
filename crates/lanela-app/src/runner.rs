//! The game runner: drives the fixed-step game loop.

use lanela_core::app::{AppContext, Game};
use lanela_core::input::Input;
use lanela_core::time::Time;
use lanela_render::framebuffer::Framebuffer;
use lanela_ui::canvas::UiCanvas;

/// Configuration for the runner.
#[derive(Clone, Debug)]
pub struct RunnerConfig {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub target_fps: f32,
    pub fixed_dt: f32,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            title: "lanela".into(),
            target_fps: 60.0,
            fixed_dt: 1.0 / 60.0,
        }
    }
}

/// The runner owns the framebuffer, input, time and UI canvas.
pub struct Runner<G: Game> {
    config: RunnerConfig,
    game: G,
    fb: Framebuffer,
    input: Input,
    time: Time,
    ui: UiCanvas,
    running: bool,
    accumulate: f32,
}

impl<G: Game> Runner<G> {
    pub fn new(mut game: G, config: RunnerConfig) -> Self {
        let mut ctx = AppContext { time: 0.0, delta: 0.0 };
        game.init(&mut ctx);
        let width = config.width;
        let height = config.height;
        Self {
            config,
            game,
            fb: Framebuffer::new(width, height),
            input: Input::new(),
            time: Time::new(),
            ui: UiCanvas::new(),
            running: true,
            accumulate: 0.0,
        }
    }

    pub fn config(&self) -> &RunnerConfig {
        &self.config
    }

    pub fn fb(&self) -> &Framebuffer {
        &self.fb
    }

    pub fn fb_mut(&mut self) -> &mut Framebuffer {
        &mut self.fb
    }

    pub fn input(&self) -> &Input {
        &self.input
    }

    pub fn input_mut(&mut self) -> &mut Input {
        &mut self.input
    }

    pub fn time(&self) -> &Time {
        &self.time
    }

    pub fn ui(&self) -> &UiCanvas {
        &self.ui
    }

    pub fn ui_mut(&mut self) -> &mut UiCanvas {
        &mut self.ui
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn quit(&mut self) {
        self.running = false;
    }

    /// Resizes the framebuffer and notifies the game.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width;
        self.config.height = height;
        self.fb = Framebuffer::new(width, height);
        let mut ctx = AppContext { time: self.time.elapsed(), delta: self.time.delta };
        self.game.resize(&mut ctx, lanela_math::Vec2::new(width as f32, height as f32));
    }

    /// Runs one frame: process input, fixed-step update, render, then UI.
    pub fn run_frame(&mut self, dt: f32) {
        self.input.begin_frame();
        self.time.tick(dt);
        self.ui.begin_frame();

        let mut ctx = AppContext { time: self.time.elapsed(), delta: dt };

        // Fixed-step update.
        self.accumulate += dt;
        while self.accumulate >= self.config.fixed_dt {
            self.game.update(&mut ctx, self.config.fixed_dt);
            self.accumulate -= self.config.fixed_dt;
        }

        // Render into framebuffer.
        self.fb.clear(lanela_math::Color::rgb(0.05, 0.06, 0.08));
        self.game.render(&mut ctx, &mut self.fb);

        // Let the game register widgets for this frame.
        self.game.ui(&mut self.ui, &mut ctx);
        lanela_ui::widgets::draw_all(&mut self.fb, &self.ui);

        // Present (headless: nothing to do; windowed backend flips buffers).
    }

    /// Runs the runner until `is_running()` returns false, calling `step`
    /// for each frame with the elapsed real time.
    pub fn run_until_quit<F>(&mut self, mut step: F)
    where
        F: FnMut(&mut Self),
    {
        while self.running {
            step(self);
        }
    }
}
