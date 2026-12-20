//! Software 3D triangle rasterizer with a z-buffer.

use crate::framebuffer::Framebuffer;
use lanela_math::{Color, Mat4, Vec3};

/// A z-buffer matching a framebuffer's dimensions.
#[derive(Clone, Debug)]
pub struct ZBuffer {
    pub width: u32,
    pub height: u32,
    depth: Vec<f32>,
}

impl ZBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, depth: vec![f32::INFINITY; (width * height) as usize] }
    }

    pub fn clear(&mut self) {
        for d in self.depth.iter_mut() {
            *d = f32::INFINITY;
        }
    }

    #[inline]
    fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x < self.width && y < self.height {
            Some((y * self.width + x) as usize)
        } else {
            None
        }
    }

    #[inline]
    pub fn get(&self, x: u32, y: u32) -> f32 {
        self.index(x, y).map(|i| self.depth[i]).unwrap_or(f32::INFINITY)
    }

    #[inline]
    fn test_and_set(&mut self, x: u32, y: u32, z: f32) -> bool {
        let Some(i) = self.index(x, y) else { return false };
        if z < self.depth[i] {
            self.depth[i] = z;
            true
        } else {
            false
        }
    }
}

/// A projected vertex (screen coordinates + depth).
#[derive(Clone, Copy, Debug)]
struct Projected {
    x: f32,
    y: f32,
    z: f32,
}

/// Projects a world-space vertex through an MVP matrix into screen space.
fn project(v: Vec3, mvp: &Mat4, width: u32, height: u32) -> Projected {
    let ndc = mvp.transform_point(v);
    Projected {
        x: (ndc.x * 0.5 + 0.5) * width as f32,
        y: (0.5 - ndc.y * 0.5) * height as f32,
        z: ndc.z,
    }
}

/// Rasterizes one triangle using barycentric coordinates with a z-buffer.
fn rasterize_triangle(
    fb: &mut Framebuffer,
    zbuf: &mut ZBuffer,
    p0: Projected,
    p1: Projected,
    p2: Projected,
    color: Color,
) {
    let min_x = p0.x.min(p1.x).min(p2.x).floor().max(0.0) as u32;
    let max_x = p0.x.max(p1.x).max(p2.x).ceil().min(fb.width.saturating_sub(1) as f32) as u32;
    let min_y = p0.y.min(p1.y).min(p2.y).floor().max(0.0) as u32;
    let max_y = p0.y.max(p1.y).max(p2.y).ceil().min(fb.height.saturating_sub(1) as f32) as u32;

    let area = edge(p0.x, p0.y, p1.x, p1.y, p2.x, p2.y);
    if area.abs() < 1e-6 {
        return;
    }
    let inv_area = 1.0 / area;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let w0 = edge(p1.x, p1.y, p2.x, p2.y, px, py) * inv_area;
            let w1 = edge(p2.x, p2.y, p0.x, p0.y, px, py) * inv_area;
            let w2 = edge(p0.x, p0.y, p1.x, p1.y, px, py) * inv_area;
            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }
            let z = w0 * p0.z + w1 * p1.z + w2 * p2.z;
            if zbuf.test_and_set(x, y, z) {
                fb.set_pixel_raw(x, y, color);
            }
        }
    }
}

#[inline]
fn edge(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (bx - ax) * (py - ay) - (by - ay) * (px - ax)
}

/// Draws an indexed triangle mesh with flat shading.
///
/// `transform` places the mesh in world space, `view_proj` is the camera
/// view-projection matrix, and `light_dir` points toward the light source.
pub fn draw_mesh(
    fb: &mut Framebuffer,
    zbuf: &mut ZBuffer,
    vertices: &[Vertex],
    indices: &[u32],
    transform: &Mat4,
    view_proj: &Mat4,
    base_color: Color,
    light_dir: Vec3,
) {
    let mvp = *view_proj * *transform;
    let light = light_dir.normalize_or_zero();

    // Project all vertices once.
    let projected: Vec<Projected> = vertices
        .iter()
        .map(|v| project(v.position, &mvp, fb.width, fb.height))
        .collect();

    // Transform normals by the rotation part of the model matrix.
    let normal_transform = transform.rotation_matrix();

    for tri in indices.chunks_exact(3) {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        if i0 >= projected.len() || i1 >= projected.len() || i2 >= projected.len() {
            continue;
        }

        let n0 = normal_transform.transform_vector(vertices[i0].normal).normalize_or_zero();
        let n1 = normal_transform.transform_vector(vertices[i1].normal).normalize_or_zero();
        let n2 = normal_transform.transform_vector(vertices[i2].normal).normalize_or_zero();
        let face_normal = (n0 + n1 + n2).normalize_or_zero();
        let diffuse = face_normal.dot(light).max(0.0);
        let shade = 0.25 + 0.75 * diffuse;
        let color = base_color.scale_rgb(shade);

        rasterize_triangle(fb, zbuf, projected[i0], projected[i1], projected[i2], color);
    }
}

/// A vertex for the software 3D renderer.
#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zbuffer_near_wins() {
        let mut z = ZBuffer::new(2, 2);
        assert!(z.test_and_set(0, 0, 0.5));
        assert!(!z.test_and_set(0, 0, 0.8));
        assert!(z.test_and_set(0, 0, 0.2));
    }

    #[test]
    fn triangle_draws() {
        let mut fb = Framebuffer::new(32, 32);
        let mut z = ZBuffer::new(32, 32);
        let a = Projected { x: 4.0, y: 4.0, z: 0.5 };
        let b = Projected { x: 28.0, y: 4.0, z: 0.5 };
        let c = Projected { x: 16.0, y: 28.0, z: 0.5 };
        rasterize_triangle(&mut fb, &mut z, a, b, c, Color::RED);
        assert_eq!(fb.get_pixel(16, 16), Some(Color::RED));
    }
}
