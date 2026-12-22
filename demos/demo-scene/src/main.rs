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
use lanela_render::texture::Texture;
use lanela_scene::runtime::{LoadedScene, SceneAssets};
use lanela_ui::canvas::UiCanvas;

/// A little C-major arpeggio for the background loop.
const ARPEGGIO: [f32; 4] = [523.25, 659.25, 783.99, 1046.5];

/// Builds a texture by evaluating `pixel(x, y)` for every texel.
///
/// The demo textures are mostly bright luminance/detail, since the scene
/// file's per-object `color` multiplies them as a tint.
fn texture_from<F: Fn(u32, u32) -> Color>(width: u32, height: u32, pixel: F) -> Texture {
    let mut tex = Texture::new(width, height);
    for y in 0..height {
        for x in 0..width {
            tex.set_pixel(x, y, pixel(x, y));
        }
    }
    tex
}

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

        // Textures sampled by draw_2d for the sprites above (keyed by the
        // same sprite ids). Tiles get a beveled checker; the per-object
        // scene color tints them slate (floor) vs blue (platforms).
        assets.add_texture(
            1,
            texture_from(16, 16, |x, y| {
                let border = x == 0 || y == 0 || x == 15 || y == 15;
                if border {
                    Color::rgb(0.92, 0.92, 0.97)
                } else if ((x / 4) + (y / 4)) % 2 == 0 {
                    Color::rgb(0.62, 0.62, 0.68)
                } else {
                    Color::rgb(0.74, 0.74, 0.80)
                }
            }),
        );
        // Player: hair, face with eyes/mouth, white shirt (tinted cornflower
        // by the scene color), pants and shoes.
        assets.add_texture(
            2,
            texture_from(20, 24, |x, y| match y {
                0..=1 => Color::rgb(0.42, 0.30, 0.22),
                2..=9 => {
                    if (x == 6 || x == 13) && y == 6 {
                        Color::BLACK
                    } else if y == 8 && (x == 9 || x == 10) {
                        Color::rgb(0.25, 0.15, 0.12)
                    } else {
                        Color::rgb(1.0, 0.88, 0.75)
                    }
                }
                10..=17 => Color::WHITE,
                18..=21 => Color::rgb(0.45, 0.40, 0.55),
                _ => Color::rgb(0.18, 0.14, 0.12),
            }),
        );
        // Gem: a diamond with transparent corners and a bright top facet.
        assets.add_texture(
            3,
            texture_from(12, 12, |x, y| {
                let dx = (x as f32 - 5.5).abs();
                let dy = (y as f32 - 5.5).abs();
                if dx + dy > 5.0 {
                    Color::TRANSPARENT
                } else if (x == 4 || x == 5) && y == 3 {
                    Color::WHITE
                } else if y < 4 {
                    Color::rgb(0.85, 1.0, 1.0)
                } else if y < 8 {
                    Color::rgb(0.45, 0.95, 0.95)
                } else {
                    Color::rgb(0.20, 0.80, 0.85)
                }
            }),
        );
        // Torch: a flame over a stick, transparent elsewhere.
        assets.add_texture(
            4,
            texture_from(8, 16, |x, y| match y {
                0..=1 if x == 3 || x == 4 => Color::rgb(1.0, 0.55, 0.15),
                2..=4 if x == 3 || x == 4 => Color::rgb(1.0, 0.90, 0.40),
                2..=6 if (2..=5).contains(&x) => Color::rgb(1.0, 0.55, 0.15),
                7 if (2..=5).contains(&x) => Color::rgb(0.30, 0.20, 0.12),
                8.. if x == 3 || x == 4 => Color::rgb(0.48, 0.34, 0.20),
                _ => Color::TRANSPARENT,
            }),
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
    let out_dir = std::path::PathBuf::from("out/scene");
    let mut window = HeadlessWindow::new(DemoScene::new(loaded), config, out_dir.clone());
    window.run_frames(45);
    if let Err(e) = window.export_last_frame("final.png") {
        eprintln!("[scene demo] ERROR: failed to write final.png: {e}");
        std::process::exit(1);
    }

    let audio_path = out_dir.join("audio.wav");
    if let Err(e) = window.runner().game().write_audio(&audio_path) {
        eprintln!("[scene demo] ERROR: failed to write {}: {e}", audio_path.display());
        std::process::exit(1);
    }

    println!("{}", ascii_preview(window.runner().fb(), 80, 30));
    println!("[scene demo] wrote out/scene/final.png + audio.wav");
}