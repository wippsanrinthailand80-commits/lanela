//! lanela 3D demo: a rotating cube and sphere drawn with the software rasterizer.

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
    sphere: Mesh,
    angle: f32,
    zbuf: ZBuffer,
}

impl Demo3D {
    fn new(width: u32, height: u32) -> Self {
        Self {
            cube: Mesh::cube(),
            sphere: Mesh::sphere(12, 18),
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

        // Rotating cube on the left.
        let cube_transform = Mat4::from_translation(Vec3::new(-1.5, 0.0, 0.0))
            * Mat4::from_euler_xyz(self.angle * 0.7, self.angle, 0.0)
            * Mat4::from_scale(Vec3::splat(1.4));
        let cv = Self::verts(&self.cube);
        draw_mesh(fb, &mut self.zbuf, &cv, &self.cube.indices, &cube_transform, &view_proj, Color::CORNFLOWER, light);

        // Rotating sphere on the right.
        let sphere_transform = Mat4::from_translation(Vec3::new(1.5, 0.0, 0.0))
            * Mat4::from_euler_xyz(0.0, -self.angle * 0.5, self.angle * 0.3);
        let sv = Self::verts(&self.sphere);
        draw_mesh(fb, &mut self.zbuf, &sv, &self.sphere.indices, &sphere_transform, &view_proj, Color::ORANGE, light);

        // Ground plane (a large flat quad made of two triangles).
        let ground = [
            Vertex { position: Vec3::new(-6.0, -1.6, -6.0), normal: Vec3::Y },
            Vertex { position: Vec3::new(6.0, -1.6, -6.0), normal: Vec3::Y },
            Vertex { position: Vec3::new(6.0, -1.6, 6.0), normal: Vec3::Y },
            Vertex { position: Vec3::new(-6.0, -1.6, 6.0), normal: Vec3::Y },
        ];
        let ground_indices = [0, 1, 2, 2, 3, 0];
        let id = Mat4::IDENTITY;
        draw_mesh(fb, &mut self.zbuf, &ground, &ground_indices, &id, &view_proj, Color::rgb(0.15, 0.18, 0.22), light);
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
    let out_dir = std::path::PathBuf::from("/root/game-engine/out/3d");
    let mut window = HeadlessWindow::new(Demo3D::new(config.width, config.height), config, out_dir);
    window.run_frames(20);
    window.export_last_frame("final.png").expect("export failed");

    let runner: &Runner<Demo3D> = window.runner();
    println!("{}", ascii_preview(runner.fb(), 80, 40));
    println!("[3D demo] wrote /root/game-engine/out/3d/final.png");
}
