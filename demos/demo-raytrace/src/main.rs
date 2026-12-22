//! lanela ray tracing demo: a CPU ray-traced scene (chrome/matte/glossy
//! spheres, an imported OBJ gem, checkered ground, shadows and recursive
//! reflections) rendered at low internal resolution and FSR-upscaled to
//! the window size — the same pipeline (render small → upscale) games use
//! with FSR/DLSS on GPU backends, here on the software renderer.
//!
//! Headless it exports PNG frames to `out/raytrace/`; with a display:
//!   LANELA_WINDOWED=1 cargo run -p lanela-raytrace-demo --features windowed

use lanela_3d::mesh::Mesh;
use lanela_app::export::{ascii_preview, export_png};
use lanela_app::runner::{Runner, RunnerConfig};
use lanela_core::app::{AppContext, Game};
use lanela_math::{Color, Mat4, Rect, Vec3};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::raytrace::{render_raytraced, RayCamera, RayMaterial, RayScene, RaySettings};
use lanela_render::upscale::{upscale_into, UpscaleMode};
use lanela_ui::canvas::UiCanvas;

const WIDTH: u32 = 480;
const HEIGHT: u32 = 300;
const INTERNAL_W: u32 = 160;
const INTERNAL_H: u32 = 100;

struct DemoRaytrace {
    internal: Framebuffer,
    star: Mesh,
    angle: f32,
    frames: u32,
}

impl DemoRaytrace {
    fn new() -> Self {
        Self {
            internal: Framebuffer::new(INTERNAL_W, INTERNAL_H),
            star: Mesh::parse_obj(include_str!("../../demo-3d/assets/star.obj"))
                .expect("star.obj must parse"),
            angle: 0.0,
            frames: 0,
        }
    }

    fn scene(&self) -> RayScene {
        let mut scene = RayScene::new();
        scene.ground_y = Some(-1.1);
        scene.ground_colors = (Color::rgb(0.42, 0.42, 0.47), Color::rgb(0.16, 0.16, 0.20));
        scene.ground_scale = 1.4;

        // Chrome orb center-back (mirrors the room), red matte left,
        // blue glossy right, small gold orb floating.
        scene.add_sphere(Vec3::new(0.3, 0.3, -4.6), 1.15, RayMaterial::mirror(Color::rgb(0.85, 0.88, 0.95)));
        scene.add_sphere(Vec3::new(-2.3, -0.35, -3.4), 0.8, RayMaterial::matte(Color::rgb(0.85, 0.25, 0.22)));
        scene.add_sphere(Vec3::new(2.1, -0.5, -3.0), 0.62, RayMaterial::glossy(Color::rgb(0.20, 0.45, 0.95), 0.45));
        scene.add_sphere(Vec3::new(1.3, 1.0, -5.0), 0.45, RayMaterial::glossy(Color::rgb(0.95, 0.80, 0.35), 0.7));

        // Imported OBJ gem, spinning and bobbing in the foreground.
        let bob = (self.angle * 1.7).sin() * 0.18;
        let star_t = Mat4::from_translation(Vec3::new(-1.7, 1.5 + bob, -4.0))
            * Mat4::from_euler_xyz(self.angle * 0.5, self.angle * 1.1, 0.0)
            * Mat4::from_scale(Vec3::splat(0.8));
        let positions: Vec<Vec3> = self.star.vertices.iter().map(|v| v.position).collect();
        scene.add_mesh(&positions, &self.star.indices, &star_t, RayMaterial::glossy(Color::rgb(0.95, 0.85, 0.30), 0.55));
        scene
    }
}

impl Game for DemoRaytrace {
    fn update(&mut self, _ctx: &mut AppContext, dt: f32) {
        self.angle += dt * 0.22;
        self.frames += 1;
    }

    fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
        // 1) Ray-trace at internal resolution.
        let camera = RayCamera {
            position: Vec3::new(self.angle.sin() * 5.2, 1.5 + (self.angle * 0.6).sin() * 0.35, self.angle.cos() * 5.2),
            target: Vec3::new(0.0, 0.0, -2.0),
            fov_degrees: 52.0,
        };
        let settings = RaySettings { max_depth: 3, ..Default::default() };
        let scene = self.scene();
        render_raytraced(&mut self.internal, &scene, &camera, &settings);

        // 2) FSR-upscale the internal frame to the display frame.
        upscale_into(&self.internal, fb, UpscaleMode::Fsr);
    }

    fn ui(&mut self, ui: &mut UiCanvas, _ctx: &mut AppContext) {
        ui.panel(1, Rect::from_x_y_w_h(8.0, 8.0, 300.0, 44.0));
        ui.label(2, Rect::from_x_y_w_h(16.0, 13.0, 280.0, 16.0), "RAYTRACED + FSR UPSCALE");
        ui.label(
            3,
            Rect::from_x_y_w_h(16.0, 31.0, 280.0, 16.0),
            &format!("160x100 -> 480x300 FRAME {}", self.frames),
        );
    }
}

fn config() -> RunnerConfig {
    RunnerConfig {
        width: WIDTH,
        height: HEIGHT,
        title: "lanela raytrace demo".into(),
        fixed_dt: 1.0 / 60.0,
        ..Default::default()
    }
}

#[cfg(feature = "windowed")]
fn run_windowed() -> Result<(), String> {
    use lanela_app::window::windowed::WindowedApp;
    WindowedApp::new(DemoRaytrace::new(), config()).run()
}

fn main() {
    #[cfg(feature = "windowed")]
    if std::env::var_os("LANELA_WINDOWED").is_some() {
        if let Err(e) = run_windowed() {
            eprintln!("[raytrace] windowed run failed: {e}");
            std::process::exit(1);
        }
        return;
    }

    let out_dir = std::path::PathBuf::from("out/raytrace");
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        eprintln!("[raytrace] ERROR: failed to create {}: {e}", out_dir.display());
        std::process::exit(1);
    }
    let mut runner = Runner::new(DemoRaytrace::new(), config());
    for frame in 0..30u32 {
        runner.run_frame(1.0 / 60.0);
        if frame % 10 == 0 {
            let frame_path = out_dir.join(format!("frame_{frame:06}.png"));
            if let Err(e) = export_png(runner.fb(), &frame_path) {
                eprintln!("[raytrace] ERROR: failed to write {}: {e}", frame_path.display());
                std::process::exit(1);
            }
        }
    }
    let final_path = out_dir.join("final.png");
    if let Err(e) = export_png(runner.fb(), &final_path) {
        eprintln!("[raytrace] ERROR: failed to write {}: {e}", final_path.display());
        std::process::exit(1);
    }
    println!("[raytrace] frames={}", runner.game().frames);
    println!("{}", ascii_preview(runner.fb(), 80, 30));
    println!("[raytrace] wrote {} (LANELA_WINDOWED=1 + --features windowed to view live)", out_dir.display());
}
