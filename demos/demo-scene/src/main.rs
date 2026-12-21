//! lanela scene demo: a level defined entirely in a `.lnl` file, loaded at
//! runtime, animated through its entities and drawn with the 2D renderer.

use lanela_2d::camera::Camera2D;
use lanela_2d::sprite::Sprite;
use lanela_app::export::ascii_preview;
use lanela_app::runner::RunnerConfig;
use lanela_app::window::HeadlessWindow;
use lanela_audio::{Envelope, Sfx};
use lanela_core::app::{AppContext, Game};
use lanela_math::{Color, Rect, Vec2};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::raster;
use lanela_scene::runtime::{LoadedScene, SceneAssets};
use lanela_ui::canvas::UiCanvas;

/// A little C-major arpeggio for the background loop.
const ARPEGGIO: [f32; 4] = [523.25, 659.25, 783.99, 1046.5];

struct DemoScene {
    loaded: LoadedScene,
    assets: SceneAssets,
    time: f32,
    spin_gems: bool,
    next_note: f32,
    note_index: usize,
    /// PCM captured from the mixer each step, exported as audio.wav.
    recorded: Vec<f32>,
}

impl DemoScene {
    fn new(loaded: LoadedScene) -> Self {
        let mut assets = SceneAssets::new();
        // Tiles are placed by their top-left corner.
        assets.add_sprite(
            1,
            Sprite { id: 1, size: Vec2::splat(16.0), pivot: Vec2::ZERO, uv: Rect::ZERO },
        );
        // The player stands on its position (feet pivot).
        assets.add_sprite(
            2,
            Sprite {
                id: 2,
                size: Vec2::new(20.0, 24.0),
                pivot: Vec2::new(0.5, 1.0),
                uv: Rect::ZERO,
            },
        );
        assets.add_sprite(
            3,
            Sprite { id: 3, size: Vec2::splat(12.0), pivot: Vec2::splat(0.5), uv: Rect::ZERO },
        );
        assets.add_sprite(
            4,
            Sprite {
                id: 4,
                size: Vec2::new(8.0, 16.0),
                pivot: Vec2::new(0.5, 1.0),
                uv: Rect::ZERO,
            },
        );

        Self {
            loaded,
            assets,
            time: 0.0,
            spin_gems: true,
            next_note: 0.0,
            note_index: 0,
            recorded: Vec::new(),
        }
    }

    fn player_entity(&self) -> Option<u64> {
        self.loaded.find("Player").map(|o| o.entity)
    }
}

impl Game for DemoScene {
    fn init(&mut self, _ctx: &mut AppContext) {
        let gems = self.loaded.find_by_tag("gem").len();
        println!(
            "[scene demo] loaded '{}' with {} object(s), {} gem(s)",
            self.loaded.name,
            self.loaded.objects.len(),
            gems
        );
    }

    fn update(&mut self, ctx: &mut AppContext, dt: f32) {
        self.time += dt;

        // Capture this step's audio into the recording buffer.
        let frames = (dt * ctx.audio.sample_rate as f32).round() as usize;
        let pcm = ctx.audio.render(frames);
        self.recorded.extend(pcm);

        // A quiet arpeggio keeps the demo audible.
        if self.time >= self.next_note {
            let note = ARPEGGIO[self.note_index % ARPEGGIO.len()];
            self.note_index += 1;
            self.next_note += 0.4;
            ctx.audio.play(
                Sfx::tone(note, 0.09)
                    .with_volume(0.12)
                    .with_envelope(Envelope::percussive()),
            );
        }

        // Bob the player up and down by mutating its entity transform.
        if let Some(entity) = self.player_entity() {
            if let Some(go) = self.loaded.scene.object_mut(entity) {
                go.position.y = 344.0 + (self.time * 2.5).sin() * 3.0;
            }
        }

        // Spin the gems. Collect ids first to keep borrowck happy.
        if self.spin_gems {
            let gem_ids: Vec<u64> = self.loaded.find_by_tag("gem").iter().map(|g| g.entity).collect();
            for id in gem_ids {
                if let Some(go) = self.loaded.scene.object_mut(id) {
                    go.rotation.z += dt * 2.0;
                }
            }
        }
    }

    fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
        // Background: sparse star grid.
        for gy in (0..fb.height / 24).step_by(2) {
            for gx in (0..fb.width / 24).step_by(2) {
                let shade = ((gx + gy) % 4) as f32 / 4.0;
                raster::fill_circle(
                    fb,
                    (gx * 24 + 6) as i32,
                    (gy * 24 + 6) as i32,
                    1,
                    Color::rgb(0.09 + shade * 0.04, 0.11 + shade * 0.04, 0.16 + shade * 0.05),
                );
            }
        }

        let mut cam = Camera2D::new();
        cam.viewport_width = fb.width as f32;
        cam.viewport_height = fb.height as f32;
        cam.position = Vec2::new(fb.width as f32 * 0.5, fb.height as f32 * 0.5);

        // Everything visible comes from the scene file.
        lanela_scene::runtime::draw_2d(fb, &cam, &self.loaded, &self.assets, Color::WHITE);
    }

    fn ui(&mut self, ui: &mut UiCanvas, ctx: &mut AppContext) {
        ui.panel(1, Rect::from_x_y_w_h(8.0, 8.0, 190.0, 64.0));
        ui.label(2, Rect::from_x_y_w_h(16.0, 14.0, 170.0, 16.0), "LANELA SCENE DEMO");
        ui.label(
            3,
            Rect::from_x_y_w_h(16.0, 32.0, 170.0, 16.0),
            &format!("{} OBJECTS FROM .LNL", self.loaded.objects.len()),
        );
        let toggled = ui.checkbox(
            4,
            Rect::from_x_y_w_h(16.0, 50.0, 150.0, 18.0),
            "SPIN GEMS",
            self.spin_gems,
        );
        if toggled {
            self.spin_gems = !self.spin_gems;
            ctx.audio.play(Sfx::noise(0.05).with_volume(0.2));
        }
    }
}

impl DemoScene {
    fn write_audio(&self, path: &std::path::Path) -> std::io::Result<()> {
        lanela_audio::wav::write_wav(&self.recorded, 44_100, path)
    }
}

fn main() {
    let src = include_str!("../assets/level.lnl");
    let loaded = LoadedScene::load_str(src).expect("failed to load level.lnl");

    // Prove the runtime query API works: find the player by name.
    if let Some(player) = loaded.find("Player") {
        println!(
            "[scene demo] player at ({}, {}), tags: {:?}",
            player.def.position.x,
            player.def.position.y,
            player.def.tags
        );
    }

    let config = RunnerConfig {
        width: 480,
        height: 360,
        title: "lanela scene demo".into(),
        fixed_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let out_dir = std::path::PathBuf::from("/root/game-engine/out/scene");
    let mut window = HeadlessWindow::new(DemoScene::new(loaded), config, out_dir);
    window.run_frames(45);
    window.export_last_frame("final.png").expect("export failed");

    let audio_path = std::path::Path::new("/root/game-engine/out/scene/audio.wav");
    window
        .runner()
        .game()
        .write_audio(audio_path)
        .expect("audio export failed");

    println!("{}", ascii_preview(window.runner().fb(), 80, 30));
    println!("[scene demo] wrote /root/game-engine/out/scene/final.png + audio.wav");
}