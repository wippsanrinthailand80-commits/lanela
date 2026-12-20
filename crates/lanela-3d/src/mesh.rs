//! Meshes: vertex buffers and index buffers.

use lanela_math::Vec3;

/// A single vertex with position, normal, texture coordinates and color.
#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: lanela_math::Vec2,
    pub color: lanela_math::Color,
}

/// A mesh with indexed triangles.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub name: String,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), vertices: Vec::new(), indices: Vec::new() }
    }

    pub fn add_triangle(&mut self, v0: Vertex, v1: Vertex, v2: Vertex) {
        let base = self.vertices.len() as u32;
        self.vertices.push(v0);
        self.vertices.push(v1);
        self.vertices.push(v2);
        self.indices.push(base);
        self.indices.push(base + 1);
        self.indices.push(base + 2);
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// Builds a unit cube centered at the origin.
    pub fn cube() -> Self {
        let mut m = Mesh::new("cube");
        let s = 0.5;
        let verts = [
            // positions
            Vec3::new(-s, -s, -s), Vec3::new(s, -s, -s), Vec3::new(s, s, -s), Vec3::new(-s, s, -s),
            Vec3::new(-s, -s, s), Vec3::new(s, -s, s), Vec3::new(s, s, s), Vec3::new(-s, s, s),
        ];
        let normals = [
            Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0),
        ];
        // back face
        m.add_triangle(v(verts[0], normals[0]), v(verts[1], normals[0]), v(verts[2], normals[0]));
        m.add_triangle(v(verts[2], normals[0]), v(verts[3], normals[0]), v(verts[0], normals[0]));
        // front face
        m.add_triangle(v(verts[4], normals[1]), v(verts[5], normals[1]), v(verts[6], normals[1]));
        m.add_triangle(v(verts[6], normals[1]), v(verts[7], normals[1]), v(verts[4], normals[1]));
        // bottom
        m.add_triangle(v(verts[0], normals[2]), v(verts[4], normals[2]), v(verts[5], normals[2]));
        m.add_triangle(v(verts[5], normals[2]), v(verts[1], normals[2]), v(verts[0], normals[2]));
        // top
        m.add_triangle(v(verts[3], normals[3]), v(verts[2], normals[3]), v(verts[6], normals[3]));
        m.add_triangle(v(verts[6], normals[3]), v(verts[7], normals[3]), v(verts[3], normals[3]));
        // left
        m.add_triangle(v(verts[0], normals[4]), v(verts[3], normals[4]), v(verts[7], normals[4]));
        m.add_triangle(v(verts[7], normals[4]), v(verts[4], normals[4]), v(verts[0], normals[4]));
        // right
        m.add_triangle(v(verts[1], normals[5]), v(verts[5], normals[5]), v(verts[6], normals[5]));
        m.add_triangle(v(verts[6], normals[5]), v(verts[2], normals[5]), v(verts[1], normals[5]));
        m
    }

    /// Builds a unit sphere (approx).
    pub fn sphere(latitude_bands: u32, longitude_bands: u32) -> Self {
        let mut m = Mesh::new("sphere");
        for lat in 0..=latitude_bands {
            let theta = lat as f32 * std::f32::consts::PI / latitude_bands as f32;
            let sin_theta = theta.sin();
            let cos_theta = theta.cos();
            for lon in 0..=longitude_bands {
                let phi = lon as f32 * 2.0 * std::f32::consts::PI / longitude_bands as f32;
                let sin_phi = phi.sin();
                let cos_phi = phi.cos();
                let x = cos_phi * sin_theta;
                let y = cos_theta;
                let z = sin_phi * sin_theta;
                let pos = Vec3::new(x, y, z);
                m.vertices.push(Vertex { position: pos, normal: pos, uv: lanela_math::Vec2::new(lon as f32 / longitude_bands as f32, lat as f32 / latitude_bands as f32), color: lanela_math::Color::WHITE });
            }
        }
        for lat in 0..latitude_bands {
            for lon in 0..longitude_bands {
                let first = lat * (longitude_bands + 1) + lon;
                let second = first + longitude_bands + 1;
                m.indices.push(first);
                m.indices.push(second);
                m.indices.push(first + 1);
                m.indices.push(second);
                m.indices.push(second + 1);
                m.indices.push(first + 1);
            }
        }
        m
    }
}

fn v(pos: Vec3, normal: Vec3) -> Vertex {
    Vertex { position: pos, normal, uv: lanela_math::Vec2::ZERO, color: lanela_math::Color::WHITE }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_has_triangles() {
        let cube = Mesh::cube();
        assert_eq!(cube.triangle_count(), 12);
        assert_eq!(cube.vertices.len(), 36); // 12 triangles * 3 vertices
    }

    #[test]
    fn sphere_builds() {
        let sphere = Mesh::sphere(8, 16);
        assert!(sphere.triangle_count() > 0);
        assert!(!sphere.vertices.is_empty());
    }
}
