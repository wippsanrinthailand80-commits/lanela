//! Example windowed game (winit + softbuffer, no GPU).
//!
//! Requires a display server and the `windowed` feature:
//!   cargo run -p lanela-app --features windowed --example windowed

#[cfg(feature = "windowed")]
fn main() {
    use lanela_app::runner::RunnerConfig;
    use lanela_app::window::windowed::WindowedApp;
    use lanela_core::app::{AppContext, Game};
    use lanela_math::Color;
    use lanela_render::framebuffer::Framebuffer;
    use lanela_render::raster::{fill_circle, fill_rect};

    struct BouncingBall {
        t: f32,
    }

    impl Game for BouncingBall {
        fn update(&mut self, _ctx: &mut AppContext, dt: f32) {
            self.t += dt;
        }

        fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
            fb.clear(Color::rgb(0.05, 0.06, 0.10));
            let w = fb.width as f32;
            let h = fb.height as f32;
            let x = (w * 0.5 + self.t.sin() * w * 0.35) as i32;
            let y = (h * 0.5 + (self.t * 1.7).cos() * h * 0.3) as i32;
            fill_circle(fb, x, y, 24, Color::CORNFLOWER);
            fill_rect(fb, 0, h as u32 - 12, fb.width, 12, Color::rgb(0.24, 0.29, 0.36));
        }
    }

    let config = RunnerConfig {
        width: 640,
        height: 480,
        title: "lanela windowed example".into(),
        ..Default::default()
    };
    let app = WindowedApp::new(BouncingBall { t: 0.0 }, config);
    if let Err(err) = app.run() {
        eprintln!("windowed run failed: {err}");
    }
}

#[cfg(not(feature = "windowed"))]
fn main() {
    eprintln!(
        "This example needs a display server and the `windowed` feature.\n\
         Run: cargo run -p lanela-app --features windowed --example windowed"
    );
}