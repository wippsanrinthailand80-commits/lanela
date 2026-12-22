//! lanela 2D demo: a bouncing ball with a UI panel, rendered headless to PNG.

use lanela_app::export::ascii_preview;
use lanela_app::runner::{RunnerConfig, Runner};
use lanela_app::window::HeadlessWindow;
use lanela_core::app::{AppContext, Game};
use lanela_math::{Color, Rect, Vec2};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::raster;
use lanela_ui::canvas::UiCanvas;
use lanela_ui::events::UiEvent;
use lanela_2d::camera::Camera2D;
use lanela_2d::sprite::{Sprite, SpriteInstance};

struct Demo2D {
    ball: Vec2,
    velocity: Vec2,
    time: f32,
    clicks: u32,
    checked: bool,
    slider: f32,
    text: String,
    ball_sprite: Sprite,
}

impl Demo2D {
    fn new() -> Self {
        Self {
            ball: Vec2::new(200.0, 150.0),
            velocity: Vec2::new(85.0, 110.0),
            time: 0.0,
            clicks: 0,
            checked: false,
            slider: 0.35,
            text: "lanela".into(),
            ball_sprite: Sprite {
                id: 1,
                size: Vec2::splat(28.0),
                pivot: Vec2::splat(0.5),
                uv: Rect::ZERO,
            },
        }
    }
}

impl Game for Demo2D {
    fn init(&mut self, _ctx: &mut AppContext) {
        println!("[2D demo] init");
    }

    fn update(&mut self, _ctx: &mut AppContext, dt: f32) {
        self.time += dt;
        self.ball += self.velocity * dt;
        // Bounce inside a 480x360 world.
        if self.ball.x < 16.0 || self.ball.x > 464.0 {
            self.velocity.x = -self.velocity.x;
        }
        if self.ball.y < 16.0 || self.ball.y > 344.0 {
            self.velocity.y = -self.velocity.y;
        }
    }

    fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
        // Background gradient-ish: draw a star grid.
        for gy in 0..fb.height / 24 {
            for gx in 0..fb.width / 24 {
                let x = gx * 24 + 6;
                let y = gy * 24 + 6;
                let shade = ((gx + gy) % 2) as f32;
                let c = Color::rgb(0.10 + shade * 0.03, 0.12 + shade * 0.03, 0.18);
                raster::fill_circle(fb, x as i32, y as i32, 1, c);
            }
        }

        // Draw the bouncing ball as a sprite instance via the 2D camera.
        let mut cam = Camera2D::new();
        cam.viewport_width = fb.width as f32;
        cam.viewport_height = fb.height as f32;
        cam.position = Vec2::new(fb.width as f32 * 0.5, fb.height as f32 * 0.5);
        let instance = SpriteInstance::new(self.ball_sprite);
        let mut inst = instance;
        inst.position = self.ball;
        inst.tint = Color::CORNFLOWER;
        let center = cam.world_to_screen(inst.position);
        let r = (self.ball_sprite.size.x * 0.5) as i32;
        raster::fill_circle(fb, center.x as i32, center.y as i32, r, inst.tint);
        // Highlight
        raster::fill_circle(fb, center.x as i32 - r / 3, center.y as i32 - r / 3, r / 4, Color::WHITE);
    }

    fn ui(&mut self, ui: &mut UiCanvas, _ctx: &mut AppContext) {
        // Decorative panel behind UI.
        ui.panel(1, Rect::from_x_y_w_h(8.0, 8.0, 180.0, 120.0));
        ui.label(2, Rect::from_x_y_w_h(16.0, 14.0, 160.0, 16.0), "LANELA 2D DEMO");
        ui.label(3, Rect::from_x_y_w_h(16.0, 34.0, 160.0, 16.0), "CLICKS");

        let clicked = ui.button(10, Rect::from_x_y_w_h(16.0, 54.0, 80.0, 22.0), "CLICK");
        let toggled = ui.checkbox(11, Rect::from_x_y_w_h(16.0, 82.0, 120.0, 20.0), "GRID", self.checked);
        ui.slider(12, Rect::from_x_y_w_h(16.0, 106.0, 160.0, 16.0), self.slider);
        ui.text_input(13, Rect::from_x_y_w_h(100.0, 54.0, 80.0, 22.0), &self.text);

        if clicked {
            self.clicks += 1;
        }
        if toggled {
            self.checked = !self.checked;
        }

        // Process events emitted by the canvas this frame.
        for ev in ui.take_events() {
            if let UiEvent::TextChanged { text, .. } = ev {
                self.text = text;
            }
        }
    }

    fn resize(&mut self, _ctx: &mut AppContext, _size: Vec2) {}
}

fn main() {
    // Load the demo's `.lnl` scene file to demonstrate the format.
    let scene_src = include_str!("../assets/demo.lnl");
    let scene = lanela_scene::parse(scene_src).expect("failed to parse demo.lnl");
    println!("[2D demo] loaded scene '{}' with {} object(s)", scene.name, scene.objects.len());

    let config = RunnerConfig {
        width: 480,
        height: 360,
        title: "lanela 2d demo".into(),
        fixed_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let out_dir = std::path::PathBuf::from("out/2d");
    let mut window = HeadlessWindow::new(Demo2D::new(), config, out_dir);
    window.run_frames(30);
    if let Err(e) = window.export_last_frame("final.png") {
        eprintln!("[2D demo] ERROR: failed to write final.png: {e}");
        std::process::exit(1);
    }

    let runner: &Runner<Demo2D> = window.runner();
    println!("{}", ascii_preview(runner.fb(), 80, 30));
    println!("[2D demo] wrote out/2d/final.png");
}
