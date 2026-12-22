//! lanela 3D demo: built-in primitives (cube, cylinder, cone, ground
//! plane — models a dev makes in code) plus an OBJ file imported at
//! runtime from `assets/star.obj`, all drawn with the software rasterizer.

use lanela_3d::camera::Camera3D;
use lanela_3d::mesh::Mesh;
use lanela_app::export::ascii_preview;
use lanela_app::runner::{Runner, RunnerConfig};
use lanela_app::window::HeadlessWindow;
use lanela_core::app::{AppContext, Game};
use lanela_math::{Color, Mat4, Vec2, Vec3};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::mesh3d::{draw_mesh, Vertex, ZBuffer};

struct Demo3D {
    cube: Mesh,
    globe: Mesh,
    tower: Mesh,
    roof: Mesh,
    ground: Mesh,
    star: Mesh,
    angle: f32,
    zbuf: ZBuffer,
}

impl Demo3D {
    fn new(width: u32, height: u32) -> Self {
        Self {
            cube: Mesh::cube(),
            globe: Mesh::sphere(10, 16),
            tower: Mesh::cylinder(0.55, 2.2, 12),
            roof: Mesh::cone(0.85, 1.1, 12),
            ground: Mesh::plane(16.0, 16.0),
            // Model made in another tool, imported from OBJ text.
            star: Mesh::parse_obj(include_str!("../assets/star.obj")).expect("star.obj must parse"),
            angle: 0.0,
            zbuf: ZBuffer::new(width, height),
        }
    }

    fn verts(mesh: &Mesh) -> Vec<Vertex> {
        mesh.vertices.iter().map(|v| Vertex { position: v.position, normal: v.normal }).collect()
    }
}

impl Game for Demo3D {
    fn init(&mut self, _ctx: &mut AppContext) {
        println!("[3D demo] init");
    }

    fn update(&mut self, _ctx: &mut AppContext, dt: f32) {
        self.angle += dt * 0.8;
    }

    fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
        self.zbuf.clear();
        if self.zbuf.width != fb.width || self.zbuf.height != fb.height {
            self.zbuf = ZBuffer::new(fb.width, fb.height);
        }

        let mut cam = Camera3D::new();
        cam.aspect = fb.width as f32 / fb.height as f32;
        cam.position = Vec3::new(0.0, 1.5, 6.0);
        cam.look_at(cam.position, Vec3::new(0.0, 0.0, 0.0), Vec3::Y);
        let view_proj = cam.view_projection();
        let light = Vec3::new(0.4, 0.8, 0.5).normalize();

        // Ground plane from Mesh::plane.
        let id = Mat4::from_translation(Vec3::new(0.0, -1.6, 0.0));
        let gv = Self::verts(&self.ground);
        draw_mesh(fb, &mut self.zbuf, &gv, &self.ground.indices, &id, &view_proj, Color::rgb(0.15, 0.18, 0.22), light);

        // Tower from built-in primitives: cylinder + cone roof (left back).
        let tower_t = Mat4::from_translation(Vec3::new(-2.4, -0.5, -1.2));
        draw_mesh(fb, &mut self.zbuf, &Self::verts(&self.tower), &self.tower.indices, &tower_t, &view_proj, Color::rgb(0.55, 0.58, 0.66), light);
        let roof_t = tower_t * Mat4::from_translation(Vec3::new(0.0, 1.65, 0.0));
        draw_mesh(fb, &mut self.zbuf, &Self::verts(&self.roof), &self.roof.indices, &roof_t, &view_proj, Color::ORANGE, light);

        // Imported OBJ star, spinning in the middle.
        let star_t = Mat4::from_translation(Vec3::new(0.2, 0.55, 0.4))
            * Mat4::from_euler_xyz(self.angle * 0.4, self.angle * 1.3, 0.0)
            * Mat4::from_scale(Vec3::splat(0.85));
        draw_mesh(fb, &mut self.zbuf, &Self::verts(&self.star), &self.star.indices, &star_t, &view_proj, Color::YELLOW, light);

        // Rotating cube on the right.
        let cube_transform = Mat4::from_translation(Vec3::new(2.3, 0.1, 0.0))
            * Mat4::from_euler_xyz(self.angle * 0.7, self.angle, 0.0)
            * Mat4::from_scale(Vec3::splat(1.2));
        let cv = Self::verts(&self.cube);
        draw_mesh(fb, &mut self.zbuf, &cv, &self.cube.indices, &cube_transform, &view_proj, Color::CORNFLOWER, light);

        // Small globe resting on the ground between them.
        let globe_t = Mat4::from_translation(Vec3::new(-0.9, -1.15, 0.9))
            * Mat4::from_euler_xyz(0.0, -self.angle * 0.5, self.angle * 0.3)
            * Mat4::from_scale(Vec3::splat(0.55));
        let sv = Self::verts(&self.globe);
        draw_mesh(fb, &mut self.zbuf, &sv, &self.globe.indices, &globe_t, &view_proj, Color::CYAN, light);
    }

    fn resize(&mut self, _ctx: &mut AppContext, size: Vec2) {
        self.zbuf = ZBuffer::new(size.x as u32, size.y as u32);
    }
}

fn main() {
    let config = RunnerConfig {
        width: 240,
        height: 160,
        title: "lanela 3d demo".into(),
        fixed_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let out_dir = std::path::PathBuf::from("out/3d");
    let mut window = HeadlessWindow::new(Demo3D::new(config.width, config.height), config, out_dir);
    window.run_frames(20);
    if let Err(e) = window.export_last_frame("final.png") {
        eprintln!("[3D demo] ERROR: failed to write final.png: {e}");
        std::process::exit(1);
    }

    let runner: &Runner<Demo3D> = window.runner();
    println!("{}", ascii_preview(runner.fb(), 80, 40));
    println!("[3D demo] wrote out/3d/final.png");
}
