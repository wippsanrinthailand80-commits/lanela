//! CPU ray tracing: per-pixel primary rays with diffuse shading,
//! shadow rays, and recursive reflections against spheres, triangles
//! (imported/built meshes) and a checkered ground plane.
//!
//! This is the ray-tracing path that works in lanela's software renderer
//! on any host — no GPU required. Hardware ray tracing (DXR / Vulkan RT)
//! needs a GPU backend the engine does not have yet; see
//! [`crate::upscale::capabilities`] (`hardware_ray_tracing: false`).
//! Render at a reduced internal resolution and upscale with
//! [`crate::upscale`] for interactive rates.

use crate::framebuffer::Framebuffer;
use lanela_math::{Color, Mat4, Vec3};

/// Surface shading parameters shared by all primitives.
#[derive(Clone, Copy, Debug)]
pub struct RayMaterial {
    pub albedo: Color,
    /// 0 = matte diffuse, 1 = perfect mirror. Blended with reflection.
    pub reflectivity: f32,
}

impl RayMaterial {
    pub fn matte(albedo: Color) -> Self {
        Self { albedo, reflectivity: 0.0 }
    }
    pub fn glossy(albedo: Color, reflectivity: f32) -> Self {
        Self { albedo, reflectivity: reflectivity.clamp(0.0, 1.0) }
    }
    pub fn mirror(albedo: Color) -> Self {
        Self::glossy(albedo, 0.92)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub material: RayMaterial,
}

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
    pub material: RayMaterial,
}

/// A raytraced scene: spheres + triangles over an optional checkerboard
/// ground plane at `ground_y`.
#[derive(Clone, Debug)]
pub struct RayScene {
    pub spheres: Vec<Sphere>,
    pub triangles: Vec<Triangle>,
    /// Ground plane height, or `None` for no ground.
    pub ground_y: Option<f32>,
    pub ground_colors: (Color, Color),
    pub ground_scale: f32,
}

impl Default for RayScene {
    fn default() -> Self {
        Self {
            spheres: Vec::new(),
            triangles: Vec::new(),
            ground_y: Some(0.0),
            ground_colors: (Color::rgb(0.55, 0.55, 0.58), Color::rgb(0.22, 0.22, 0.26)),
            ground_scale: 1.0,
        }
    }
}

impl RayScene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_sphere(&mut self, center: Vec3, radius: f32, material: RayMaterial) {
        self.spheres.push(Sphere { center, radius, material });
    }

    /// Adds an indexed triangle mesh (positions + indices, e.g. an
    /// imported OBJ from lanela-3d) transformed by `transform`.
    pub fn add_mesh(&mut self, positions: &[Vec3], indices: &[u32], transform: &Mat4, material: RayMaterial) {
        for tri in indices.chunks_exact(3) {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
                continue;
            }
            self.triangles.push(Triangle {
                a: transform.transform_point(positions[i0]),
                b: transform.transform_point(positions[i1]),
                c: transform.transform_point(positions[i2]),
                material,
            });
        }
    }
}

/// Pinhole camera for ray tracing.
#[derive(Clone, Copy, Debug)]
pub struct RayCamera {
    pub position: Vec3,
    pub target: Vec3,
    /// Vertical field of view in degrees.
    pub fov_degrees: f32,
}

impl Default for RayCamera {
    fn default() -> Self {
        Self { position: Vec3::new(0.0, 1.5, 6.0), target: Vec3::ZERO, fov_degrees: 55.0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RaySettings {
    /// Reflection recursion limit (0 = diffuse/specular only).
    pub max_depth: u32,
    /// Direction toward the sun (need not be normalized).
    pub sun_dir: Vec3,
    pub sky_top: Color,
    pub sky_bottom: Color,
    pub ambient: f32,
}

impl Default for RaySettings {
    fn default() -> Self {
        Self {
            max_depth: 3,
            sun_dir: Vec3::new(0.45, 0.85, 0.6),
            sky_top: Color::rgb(0.30, 0.50, 0.85),
            sky_bottom: Color::rgb(0.85, 0.88, 0.92),
            ambient: 0.22,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Ray {
    origin: Vec3,
    dir: Vec3,
}

#[derive(Clone, Copy, Debug)]
struct Hit {
    t: f32,
    point: Vec3,
    normal: Vec3,
    material: RayMaterial,
}

fn intersect_sphere(ray: &Ray, s: &Sphere) -> Option<Hit> {
    let oc = ray.origin - s.center;
    let b = oc.dot(ray.dir);
    let c = oc.dot(oc) - s.radius * s.radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let root = disc.sqrt();
    let mut t = -b - root;
    if t < 1e-4 {
        t = -b + root;
    }
    if t < 1e-4 {
        return None;
    }
    let point = ray.origin + ray.dir * t;
    Some(Hit { t, point, normal: (point - s.center) / s.radius, material: s.material })
}

/// Möller–Trumbore, two-sided.
fn intersect_triangle(ray: &Ray, tri: &Triangle) -> Option<Hit> {
    let e1 = tri.b - tri.a;
    let e2 = tri.c - tri.a;
    let p = ray.dir.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-8 {
        return None;
    }
    let inv = 1.0 / det;
    let s = ray.origin - tri.a;
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = ray.dir.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv;
    if t < 1e-4 {
        return None;
    }
    let mut normal = e1.cross(e2).normalize_or_zero();
    if normal.dot(ray.dir) > 0.0 {
        normal = -normal;
    }
    Some(Hit { t, point: ray.origin + ray.dir * t, normal, material: tri.material })
}

fn intersect_ground(ray: &Ray, scene: &RayScene) -> Option<Hit> {
    let y = scene.ground_y?;
    if ray.dir.y.abs() < 1e-8 {
        return None;
    }
    let t = (y - ray.origin.y) / ray.dir.y;
    if t < 1e-4 {
        return None;
    }
    let point = ray.origin + ray.dir * t;
    let cell = (point.x / scene.ground_scale).floor() as i64 + (point.z / scene.ground_scale).floor() as i64;
    let albedo = if cell.rem_euclid(2) == 0 { scene.ground_colors.0 } else { scene.ground_colors.1 };
    Some(Hit { t, point, normal: Vec3::Y, material: RayMaterial::matte(albedo) })
}

fn nearest_hit(ray: &Ray, scene: &RayScene) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    let mut consider = |hit: Option<Hit>, best: &mut Option<Hit>| {
        if let Some(h) = hit {
            if best.map(|b| h.t < b.t).unwrap_or(true) {
                *best = Some(h);
            }
        }
    };
    for s in &scene.spheres {
        consider(intersect_sphere(ray, s), &mut best);
    }
    for tri in &scene.triangles {
        consider(intersect_triangle(ray, tri), &mut best);
    }
    consider(intersect_ground(ray, scene), &mut best);
    best
}

fn occluded(ray: &Ray, scene: &RayScene) -> bool {
    // Any hit at all along the shadow ray (ground included via offset).
    nearest_hit(ray, scene).is_some()
}

fn trace(ray: Ray, scene: &RayScene, settings: &RaySettings, depth: u32) -> Color {
    let Some(hit) = nearest_hit(&ray, scene) else {
        let t = (ray.dir.y * 0.5 + 0.5).clamp(0.0, 1.0);
        return settings.sky_bottom.lerp(settings.sky_top, t);
    };

    let sun = settings.sun_dir.normalize_or_zero();
    let shadow_ray = Ray { origin: hit.point + hit.normal * 1e-3, dir: sun };
    let shadowed = occluded(&shadow_ray, scene);

    let diffuse = hit.normal.dot(sun).max(0.0);
    let light = if shadowed {
        settings.ambient * 0.5
    } else {
        settings.ambient + (1.0 - settings.ambient) * diffuse
    };
    let mut color = hit.material.albedo.scale_rgb(light);

    // Blinn specular highlight (suppressed in shadow).
    if !shadowed {
        let half = (sun - ray.dir).normalize_or_zero();
        let spec = hit.normal.dot(half).max(0.0).powf(48.0) * 0.5;
        color = color + Color::WHITE.scale_rgb(spec);
    }

    // Reflections (recursive).
    let refl = hit.material.reflectivity;
    if refl > 0.01 && depth > 0 {
        let reflected = ray.dir - hit.normal * (2.0 * ray.dir.dot(hit.normal));
        let bounce = Ray { origin: hit.point + hit.normal * 1e-3, dir: reflected.normalize_or_zero() };
        let reflected_color = trace(bounce, scene, settings, depth - 1);
        color = color.scale_rgb(1.0 - refl) + reflected_color.scale_rgb(refl);
    }
    color
}

/// Renders `scene` with a CPU ray tracer into `fb`.
pub fn render_raytraced(fb: &mut Framebuffer, scene: &RayScene, camera: &RayCamera, settings: &RaySettings) {
    if fb.width == 0 || fb.height == 0 {
        return;
    }
    let forward = (camera.target - camera.position).normalize_or_zero();
    let right = forward.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(forward).normalize_or_zero();
    let aspect = fb.width as f32 / fb.height as f32;
    let tan_half = (camera.fov_degrees.to_radians() * 0.5).tan();

    for y in 0..fb.height {
        let ndc_y = (1.0 - 2.0 * (y as f32 + 0.5) / fb.height as f32) * tan_half;
        for x in 0..fb.width {
            let ndc_x = (2.0 * (x as f32 + 0.5) / fb.width as f32 - 1.0) * aspect * tan_half;
            let dir = (forward + right * ndc_x + up * ndc_y).normalize_or_zero();
            let color = trace(Ray { origin: camera.position, dir }, scene, settings, settings.max_depth);
            fb.set_pixel_raw(x, y, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam() -> RayCamera {
        RayCamera { position: Vec3::new(0.0, 0.0, 6.0), target: Vec3::new(0.0, 0.0, 0.0), fov_degrees: 60.0 }
    }

    #[test]
    fn empty_scene_is_sky_gradient() {
        let mut fb = Framebuffer::new(16, 16);
        let mut scene = RayScene::new();
        scene.ground_y = None;
        let settings = RaySettings::default();
        render_raytraced(&mut fb, &scene, &cam(), &settings);
        let center = fb.get_pixel(8, 8).unwrap();
        // Center ray is horizontal: halfway between horizon colors.
        let expect = settings.sky_bottom.lerp(settings.sky_top, 0.5);
        assert!((center.r - expect.r).abs() < 0.03, "{center:?} vs {expect:?}");
        let top = fb.get_pixel(8, 0).unwrap();
        // Top of frame is closer to sky_top than the center is.
        assert!(
            (top.r - settings.sky_top.r).abs() < (center.r - settings.sky_top.r).abs(),
            "top {top:?} should approach sky_top {settings:?}"
        );
    }

    #[test]
    fn sphere_in_center_dominates_pixel() {
        let mut fb = Framebuffer::new(24, 24);
        let mut scene = RayScene::new();
        scene.ground_y = None;
        scene.add_sphere(Vec3::new(0.0, 0.0, 0.0), 1.5, RayMaterial::matte(Color::RED));
        render_raytraced(&mut fb, &scene, &cam(), &RaySettings::default());
        let center = fb.get_pixel(12, 12).unwrap();
        assert!(center.r > 0.4 && center.r > center.g * 2.0 && center.r > center.b * 2.0, "{center:?}");
    }

    #[test]
    fn triangle_mesh_hit() {
        let mut fb = Framebuffer::new(24, 24);
        let mut scene = RayScene::new();
        scene.ground_y = None;
        let positions = [Vec3::new(-5.0, -5.0, -2.0), Vec3::new(5.0, -5.0, -2.0), Vec3::new(0.0, 5.0, -2.0)];
        scene.add_mesh(&positions, &[0, 1, 2], &Mat4::IDENTITY, RayMaterial::matte(Color::GREEN));
        render_raytraced(&mut fb, &scene, &cam(), &RaySettings::default());
        let center = fb.get_pixel(12, 12).unwrap();
        assert!(center.g > center.r && center.g > 0.3, "{center:?}");
    }

    #[test]
    fn reflections_need_depth() {
        // Chrome sphere in front of a red sphere: with depth the chrome
        // surface mirrors red into the view; without, it is just shaded.
        let build = |depth: u32| -> Color {
            let mut fb = Framebuffer::new(24, 24);
            let mut scene = RayScene::new();
            scene.ground_y = None;
            scene.add_sphere(Vec3::new(-0.4, 0.0, -1.0), 1.2, RayMaterial::mirror(Color::rgb(0.9, 0.9, 0.95)));
            scene.add_sphere(Vec3::new(0.3, 0.2, -4.0), 1.4, RayMaterial::matte(Color::RED));
            let mut settings = RaySettings::default();
            settings.max_depth = depth;
            render_raytraced(&mut fb, &scene, &cam(), &settings);
            fb.get_pixel(12, 12).unwrap()
        };
        let shallow = build(0);
        let deep = build(3);
        assert_ne!(shallow.r, deep.r, "reflections must change the pixel ({shallow:?} vs {deep:?})");
        assert!(deep.r > shallow.r * 0.5, "deep={deep:?} shallow={shallow:?}");
    }
}
