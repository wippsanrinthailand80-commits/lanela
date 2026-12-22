//! The game runner: drives the fixed-step game loop.

use lanela_core::app::{AppContext, Game};
use lanela_core::input::Input;
use lanela_core::time::Time;
use lanela_render::framebuffer::Framebuffer;
use lanela_render::upscale::{capabilities, upscale_into, UpscaleMode};
use lanela_ui::canvas::UiCanvas;

/// Configuration for the runner.
#[derive(Clone, Debug)]
pub struct RunnerConfig {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub target_fps: f32,
    pub fixed_dt: f32,
    /// Internal render resolution as a fraction of `width`/`height`
    /// (1.0 = native). Below 1.0 the game renders into a smaller
    /// framebuffer which is upscaled to the display size each frame —
    /// see [`UpscaleMode`]. UI is always drawn at display resolution.
    pub render_scale: f32,
    /// Upscaler applied when `render_scale < 1.0` (DLSS requests fall
    /// back to FSR on this software renderer; see the upscale module).
    pub upscale_mode: UpscaleMode,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            title: "lanela".into(),
            target_fps: 60.0,
            fixed_dt: 1.0 / 60.0,
            render_scale: 1.0,
            upscale_mode: UpscaleMode::Off,
        }
    }
}

fn scaled_dims(width: u32, height: u32, scale: f32) -> (u32, u32) {
    let s = scale.clamp(0.05, 1.0);
    (
        ((width as f32 * s).round() as u32).max(1),
        ((height as f32 * s).round() as u32).max(1),
    )
}

/// The runner owns the framebuffer, input, time, UI canvas and app context.
pub struct Runner<G: Game> {
    config: RunnerConfig,
    game: G,
    fb: Framebuffer,
    /// Smaller internal render target when upscaling is active.
    render_fb: Option<Framebuffer>,
    input: Input,
    time: Time,
    ui: UiCanvas,
    ctx: AppContext,
    running: bool,
    accumulate: f32,
}

impl<G: Game> Runner<G> {
    pub fn new(mut game: G, config: RunnerConfig) -> Self {
        let mut ctx = AppContext::default();
        game.init(&mut ctx);
        let width = config.width;
        let height = config.height;
        let render_fb = if config.render_scale < 1.0 {
            let (w, h) = scaled_dims(width, height, config.render_scale);
            Some(Framebuffer::new(w, h))
        } else {
            None
        };
        Self {
            config,
            game,
            fb: Framebuffer::new(width, height),
            render_fb,
            input: Input::new(),
            time: Time::new(),
            ui: UiCanvas::new(),
            ctx,
            running: true,
            accumulate: 0.0,
        }
    }

    /// The shared app context, including the software audio mixer.
    pub fn ctx(&self) -> &AppContext {
        &self.ctx
    }

    pub fn ctx_mut(&mut self) -> &mut AppContext {
        &mut self.ctx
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

    /// The running game instance.
    pub fn game(&self) -> &G {
        &self.game
    }

    pub fn game_mut(&mut self) -> &mut G {
        &mut self.game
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
        if self.config.render_scale < 1.0 {
            let (w, h) = scaled_dims(width, height, self.config.render_scale);
            self.render_fb = Some(Framebuffer::new(w, h));
        }
        self.ctx.time = self.time.elapsed();
        self.ctx.delta = self.time.delta;
        self.game.resize(&mut self.ctx, lanela_math::Vec2::new(width as f32, height as f32));
    }

    /// Changes the upscaling setup at runtime (e.g. from a settings menu
    /// or the C ABI). `scale` is clamped to `(0, 1]`; 1.0 disables the
    /// internal render target entirely.
    pub fn set_upscale(&mut self, mode: UpscaleMode, scale: f32) {
        self.config.upscale_mode = mode;
        self.config.render_scale = scale.clamp(0.05, 1.0);
        if self.config.render_scale < 1.0 {
            let (w, h) = scaled_dims(self.config.width, self.config.height, self.config.render_scale);
            self.render_fb = Some(Framebuffer::new(w, h));
        } else {
            self.render_fb = None;
        }
    }

    /// Runs one frame: process input, fixed-step update, render, then UI.
    pub fn run_frame(&mut self, dt: f32) {
        // Snapshot the input accumulated since the last frame — including
        // edge-triggered presses the windowed backend queued between
        // frames — into the context games read. Edges are consumed at the
        // END of the frame (below), not cleared here, or presses arriving
        // between frames would be lost before `update` ever sees them.
        self.ctx.input.clone_from(&self.input);
        self.time.tick(dt);
        self.ui.begin_frame();

        self.ctx.time = self.time.elapsed();
        self.ctx.delta = dt;

        // Fixed-step update.
        self.accumulate += dt;
        while self.accumulate >= self.config.fixed_dt {
            self.ctx.delta = self.config.fixed_dt;
            self.game.update(&mut self.ctx, self.config.fixed_dt);
            self.accumulate -= self.config.fixed_dt;
        }
        self.ctx.delta = dt;

        // Render the game world: into the small internal target when
        // upscaling is active (then stretch it over the display buffer),
        // otherwise straight into the display framebuffer.
        self.fb.clear(lanela_math::Color::rgb(0.05, 0.06, 0.08));
        if self.render_fb.is_some() {
            if let Some(rfb) = self.render_fb.as_mut() {
                rfb.clear(lanela_math::Color::rgb(0.05, 0.06, 0.08));
                self.game.render(&mut self.ctx, rfb);
            }
            let mode = self.config.upscale_mode.effective(&capabilities());
            if let Some(rfb) = self.render_fb.as_ref() {
                upscale_into(rfb, &mut self.fb, mode);
            }
        } else {
            self.game.render(&mut self.ctx, &mut self.fb);
        }

        // Let the game register widgets for this frame.
        self.game.ui(&mut self.ui, &mut self.ctx);
        lanela_ui::widgets::draw_all(&mut self.fb, &self.ui);

        // Advance the audio playhead in step with real time.
        self.ctx.audio.tick(dt);

        // Consume this frame's edge-triggered input (presses/releases,
        // pointer delta, scroll) so the next frame starts clean. Held
        // keys/buttons and pointer position carry over.
        self.input.begin_frame();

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

#[cfg(test)]
mod tests {
    use super::*;
    use lanela_audio::Sfx;

    struct AudioGame {
        frames: u32,
    }

    impl Game for AudioGame {
        fn update(&mut self, ctx: &mut AppContext, _dt: f32) {
            self.frames += 1;
            if ctx.audio.active_voices() == 0 {
                ctx.audio.play(Sfx::tone(440.0, 0.2));
            }
        }
    }

    #[test]
    fn runner_advances_audio_and_keeps_ctx_alive() {
        let mut runner = Runner::new(AudioGame { frames: 0 }, RunnerConfig::default());
        runner.run_frame(1.0 / 60.0);
        assert!(runner.ctx().audio.playhead() > 0.0);
        assert!(runner.ctx().audio.active_voices() > 0);
        assert_eq!(runner.game().frames, 1);

        // Run long enough for the voice to finish and be dropped.
        for _ in 0..120 {
            runner.run_frame(1.0 / 60.0);
        }
        // The game re-plays whenever it goes idle, so at most one voice.
        assert!(runner.ctx().audio.active_voices() <= 1);
    }

    struct InputGame {
        down_frames: u32,
        held_frames: u32,
    }

    impl Game for InputGame {
        fn update(&mut self, ctx: &mut AppContext, _dt: f32) {
            if ctx.input.key_down(lanela_core::input::Key::A) {
                self.down_frames += 1;
            }
            if ctx.input.key(lanela_core::input::Key::A) {
                self.held_frames += 1;
            }
        }
    }

    #[test]
    fn upscale_renders_small_and_stretches_to_display() {
        use lanela_render::upscale::UpscaleMode;

        struct Recorder {
            seen_w: u32,
            seen_h: u32,
        }
        impl Game for Recorder {
            fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
                self.seen_w = fb.width;
                self.seen_h = fb.height;
                lanela_render::raster::fill_rect(
                    fb,
                    fb.width / 2 - 2,
                    fb.height / 2 - 2,
                    4,
                    4,
                    lanela_math::Color::RED,
                );
            }
        }

        let config = RunnerConfig {
            width: 100,
            height: 80,
            render_scale: 0.5,
            upscale_mode: UpscaleMode::Fsr,
            ..Default::default()
        };
        let mut runner = Runner::new(Recorder { seen_w: 0, seen_h: 0 }, config);
        runner.run_frame(1.0 / 60.0);
        // Game rendered into the half-size internal target...
        assert_eq!((runner.game().seen_w, runner.game().seen_h), (50, 40));
        // ...and the display buffer (full size) shows the upscaled result.
        assert_eq!((runner.fb().width, runner.fb().height), (100, 80));
        let center = runner.fb().get_pixel(50, 40).unwrap();
        assert!(center.r > 0.5, "upscaled center should be reddish, got {center:?}");

        // Runtime toggle back to native restores direct rendering.
        runner.set_upscale(UpscaleMode::Off, 1.0);
        runner.run_frame(1.0 / 60.0);
        assert_eq!((runner.game().seen_w, runner.game().seen_h), (100, 80));
    }

    #[test]
    fn queued_key_edges_reach_game_update_once() {
        use lanela_core::input::{Key, KeyEvent, KeyKind};
        let mut runner =
            Runner::new(InputGame { down_frames: 0, held_frames: 0 }, RunnerConfig::default());
        // A press queued between frames (as the windowed backend does) must
        // be visible to the next update, exactly once, while the held state
        // persists until release.
        runner.input_mut().key_event(KeyEvent {
            kind: KeyKind::Down,
            key: Key::A,
            character: Some('a'),
        });
        runner.run_frame(1.0 / 60.0);
        runner.run_frame(1.0 / 60.0);
        assert_eq!(runner.game().down_frames, 1);
        assert_eq!(runner.game().held_frames, 2);

        runner.input_mut().key_event(KeyEvent {
            kind: KeyKind::Up,
            key: Key::A,
            character: None,
        });
        runner.run_frame(1.0 / 60.0);
        assert_eq!(runner.game().held_frames, 2);
    }
}
