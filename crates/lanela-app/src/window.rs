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
}

impl<G: Game> HeadlessWindow<G> {
    pub fn new(game: G, config: RunnerConfig, output_dir: impl Into<std::path::PathBuf>) -> Self {
        Self {
            runner: Runner::new(game, config),
            output_dir: output_dir.into(),
            frame_index: 0,
            export_every: 1,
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
        std::fs::create_dir_all(&self.output_dir).ok();
        let dt = 1.0 / 60.0;
        for _ in 0..frames {
            self.runner.run_frame(dt);
            if self.frame_index % self.export_every == 0 {
                let path = self.output_dir.join(format!("frame_{:06}.png", self.frame_index));
                let _ = export::export_png(self.runner.fb(), &path);
            }
            self.frame_index += 1;
        }
    }

    /// Runs until the game quits, exporting frames along the way.
    pub fn run_until_quit(&mut self, max_frames: u64) {
        std::fs::create_dir_all(&self.output_dir).ok();
        let dt = 1.0 / 60.0;
        for _ in 0..max_frames {
            if !self.runner.is_running() {
                break;
            }
            self.runner.run_frame(dt);
            if self.frame_index % self.export_every == 0 {
                let path = self.output_dir.join(format!("frame_{:06}.png", self.frame_index));
                let _ = export::export_png(self.runner.fb(), &path);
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
/// Enabled with the `windowed` feature on `lanela-app`.
#[cfg(feature = "windowed")]
pub mod windowed {
    use super::*;

    /// A windowed application using winit.
    ///
    /// Stubs out until a display server is available; add `winit` to the
    /// `windowed` feature and implement the event loop here.
    pub struct WindowedApp<G: Game> {
        _runner: std::marker::PhantomData<G>,
    }

    impl<G: Game> WindowedApp<G> {
        pub fn new(_game: G, _config: RunnerConfig) -> Self {
            Self { _runner: std::marker::PhantomData }
        }

        pub fn run(self) -> ! {
            unimplemented!("windowed backend requires winit and a display server")
        }
    }
}
