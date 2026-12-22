//! Meshes: vertex buffers and index buffers.

use lanela_math::Vec3;

/// A single vertex with position, normal, texture coordinates and color.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: lanela_math::Vec2,
    pub color: lanela_math::Color,
}

/// A mesh with indexed triangles.
#[derive(Clone, Debug, Default, PartialEq)]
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

    /// Adds a quad (two triangles: a-b-c, a-c-d) with per-corner vertices.
    pub fn add_quad(&mut self, a: Vertex, b: Vertex, c: Vertex, d: Vertex) {
        self.add_triangle(a, b, c);
        self.add_triangle(a, c, d);
    }

    /// Computes smooth (area-weighted) vertex normals from the triangles,
    /// discarding any normals the vertices already carry. Vertices shared
    /// via indices get blended normals; duplicated seam/photo vertices
    /// keep their own.
    pub fn compute_normals(&mut self) {
        for v in &mut self.vertices {
            v.normal = Vec3::ZERO;
        }
        for tri in self.indices.chunks_exact(3) {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0 >= self.vertices.len() || i1 >= self.vertices.len() || i2 >= self.vertices.len() {
                continue;
            }
            let (a, b, c) = (
                self.vertices[i0].position,
                self.vertices[i1].position,
                self.vertices[i2].position,
            );
            let n = (b - a).cross(c - a);
            self.vertices[i0].normal += n;
            self.vertices[i1].normal += n;
            self.vertices[i2].normal += n;
        }
        for v in &mut self.vertices {
            let len = v.normal.length();
            v.normal = if len > 1e-8 { v.normal / len } else { Vec3::new(0.0, 1.0, 0.0) };
        }
    }

    /// Axis-aligned bounding box of all vertices (`EMPTY` when no vertices).
    pub fn aabb(&self) -> lanela_math::Aabb3 {
        let points: Vec<Vec3> = self.vertices.iter().map(|v| v.position).collect();
        lanela_math::Aabb3::from_points(&points)
    }

    /// Builds a ground plane in the XZ plane facing +Y, centered at the
    /// origin, with UVs spanning 0..1.
    pub fn plane(width: f32, depth: f32) -> Self {
        let (x, z) = (width * 0.5, depth * 0.5);
        let n = Vec3::Y;
        let mut m = Mesh::new("plane");
        m.add_quad(
            v_uv(Vec3::new(-x, 0.0, -z), n, 0.0, 0.0),
            v_uv(Vec3::new(x, 0.0, -z), n, 1.0, 0.0),
            v_uv(Vec3::new(x, 0.0, z), n, 1.0, 1.0),
            v_uv(Vec3::new(-x, 0.0, z), n, 0.0, 1.0),
        );
        m
    }

    /// Builds a Y-axis cylinder with caps, centered at the origin.
    pub fn cylinder(radius: f32, height: f32, segments: u32) -> Self {
        let segments = segments.max(3);
        let (hh, mut m) = (height * 0.5, Mesh::new("cylinder"));
        let ring = |i: u32, y: f32| {
            let a = i as f32 * std::f32::consts::TAU / segments as f32;
            let (s, c) = a.sin_cos();
            Vertex {
                position: Vec3::new(radius * c, y, radius * s),
                normal: Vec3::new(c, 0.0, s),
                uv: lanela_math::Vec2::new(i as f32 / segments as f32, if y > 0.0 { 1.0 } else { 0.0 }),
                color: lanela_math::Color::WHITE,
            }
        };
        for i in 0..segments {
            let j = i + 1;
            // Side quad (two triangles, radial normals).
            m.add_quad(ring(i, -hh), ring(j, -hh), ring(j, hh), ring(i, hh));
            // Top cap fan (+Y) and bottom cap fan (-Y).
            let top_c = Vertex { position: Vec3::new(0.0, hh, 0.0), normal: Vec3::Y, uv: lanela_math::Vec2::splat(0.5), color: lanela_math::Color::WHITE };
            let bot_c = Vertex { position: Vec3::new(0.0, -hh, 0.0), normal: -Vec3::Y, uv: lanela_math::Vec2::splat(0.5), color: lanela_math::Color::WHITE };
            let cap = |p: Vertex, n: Vec3| Vertex { normal: n, ..p };
            m.add_triangle(top_c, cap(ring(i, hh), Vec3::Y), cap(ring(j, hh), Vec3::Y));
            m.add_triangle(bot_c, cap(ring(j, -hh), -Vec3::Y), cap(ring(i, -hh), -Vec3::Y));
        }
        m
    }

    /// Builds a Y-axis cone (apex up, base down) centered at the origin.
    pub fn cone(radius: f32, height: f32, segments: u32) -> Self {
        let segments = segments.max(3);
        let (hh, mut m) = (height * 0.5, Mesh::new("cone"));
        let apex = Vertex { position: Vec3::new(0.0, hh, 0.0), normal: Vec3::Y, uv: lanela_math::Vec2::new(0.5, 1.0), color: lanela_math::Color::WHITE };
        let base_point = |i: u32| {
            let a = i as f32 * std::f32::consts::TAU / segments as f32;
            let (s, c) = a.sin_cos();
            // Outward slope normal of the cone surface: (h·cosθ, r, h·sinθ).
            let side = Vec3::new(c * height, radius, s * height).normalize_or_zero();
            Vertex {
                position: Vec3::new(radius * c, -hh, radius * s),
                normal: side,
                uv: lanela_math::Vec2::new(i as f32 / segments as f32, 0.0),
                color: lanela_math::Color::WHITE,
            }
        };
        let base_c = Vertex { position: Vec3::new(0.0, -hh, 0.0), normal: -Vec3::Y, uv: lanela_math::Vec2::splat(0.5), color: lanela_math::Color::WHITE };
        for i in 0..segments {
            let j = i + 1;
            m.add_triangle(base_point(j), base_point(i), apex);
            m.add_triangle(base_c, base_point(i), Vertex { normal: -Vec3::Y, ..base_point(i) });
        }
        m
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

fn v_uv(pos: Vec3, normal: Vec3, u: f32, vcoord: f32) -> Vertex {
    Vertex { position: pos, normal, uv: lanela_math::Vec2::new(u, vcoord), color: lanela_math::Color::WHITE }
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

    #[test]
    fn plane_cylinder_cone_build() {
        let plane = Mesh::plane(4.0, 2.0);
        assert_eq!(plane.triangle_count(), 2);
        assert_eq!(plane.aabb().min, Vec3::new(-2.0, 0.0, -1.0));
        assert_eq!(plane.aabb().max, Vec3::new(2.0, 0.0, 1.0));

        let cyl = Mesh::cylinder(0.5, 2.0, 8);
        // Per segment: 2 side + 1 top + 1 bottom triangles.
        assert_eq!(cyl.triangle_count(), 8 * 4);
        let bb = cyl.aabb();
        assert!((bb.max.x - 0.5).abs() < 1e-6 && (bb.max.y - 1.0).abs() < 1e-6);

        let cone = Mesh::cone(1.0, 2.0, 6);
        assert_eq!(cone.triangle_count(), 6 * 2);
        assert!((cone.aabb().max.y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn compute_normals_gives_unit_face_normals() {
        // One flat triangle in the XZ plane, normals intentionally wrong.
        let mut m = Mesh::new("tri");
        m.add_triangle(
            v(Vec3::ZERO, Vec3::X),
            v(Vec3::new(1.0, 0.0, 0.0), Vec3::X),
            v(Vec3::new(0.0, 0.0, 1.0), Vec3::X),
        );
        m.compute_normals();
        for vtx in &m.vertices {
            assert!((vtx.normal.length() - 1.0).abs() < 1e-6);
            assert!(vtx.normal.y.abs() > 0.99, "normal should be ±Y, got {:?}", vtx.normal);
        }
    }
}
