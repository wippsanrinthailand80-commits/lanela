//! 4x4 matrix, the workhorse for 3D transforms and the rendering pipeline.

use std::ops::{Index, IndexMut, Mul, MulAssign};

use super::{Vec3, Vec4};

/// A 4x4 matrix stored in column-major order (OpenGL convention).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
    /// Column-major storage: `m[col][row]`.
    pub m: [[f32; 4]; 4],
}

impl Default for Mat4 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Mat4 {
    pub const IDENTITY: Mat4 = Mat4 {
        m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    pub const ZERO: Mat4 = Mat4 { m: [[0.0; 4]; 4] };

    pub fn from_cols(c0: [f32; 4], c1: [f32; 4], c2: [f32; 4], c3: [f32; 4]) -> Self {
        Self { m: [c0, c1, c2, c3] }
    }

    pub fn from_translation(t: Vec3) -> Self {
        let mut m = Self::IDENTITY;
        m.m[3][0] = t.x;
        m.m[3][1] = t.y;
        m.m[3][2] = t.z;
        m
    }

    pub fn from_scale(s: Vec3) -> Self {
        let mut m = Self::IDENTITY;
        m.m[0][0] = s.x;
        m.m[1][1] = s.y;
        m.m[2][2] = s.z;
        m
    }

    pub fn from_angle_x(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, c, s, 0.0],
                [0.0, -s, c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn from_angle_y(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self {
            m: [
                [c, 0.0, -s, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [s, 0.0, c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn from_angle_z(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self {
            m: [
                [c, s, 0.0, 0.0],
                [-s, c, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Composes rotation around all three axes (applied X, then Y, then Z).
    pub fn from_euler_xyz(x: f32, y: f32, z: f32) -> Self {
        Self::from_angle_z(z) * Self::from_angle_y(y) * Self::from_angle_x(x)
    }

    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let t = 1.0 - c;
        let a = axis.normalize();
        Self {
            m: [
                [t * a.x * a.x + c, t * a.x * a.y + s * a.z, t * a.x * a.z - s * a.y, 0.0],
                [t * a.x * a.y - s * a.z, t * a.y * a.y + c, t * a.y * a.z + s * a.x, 0.0],
                [t * a.x * a.z + s * a.y, t * a.y * a.z - s * a.x, t * a.z * a.z + c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Right-handed perspective projection matrix.
    pub fn perspective(fov_y_radians: f32, aspect: f32, near: f32, far: f32) -> Self {
        let f = 1.0 / (fov_y_radians * 0.5).tan();
        let nf = 1.0 / (near - far);
        Self {
            m: [
                [f / aspect, 0.0, 0.0, 0.0],
                [0.0, f, 0.0, 0.0],
                [0.0, 0.0, (far + near) * nf, -1.0],
                [0.0, 0.0, 2.0 * far * near * nf, 0.0],
            ],
        }
    }

    /// Right-handed orthographic projection matrix.
    pub fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        let lr = 1.0 / (left - right);
        let bt = 1.0 / (bottom - top);
        let nf = 1.0 / (near - far);
        Self {
            m: [
                [-2.0 * lr, 0.0, 0.0, 0.0],
                [0.0, -2.0 * bt, 0.0, 0.0],
                [0.0, 0.0, 2.0 * nf, 0.0],
                [(left + right) * lr, (top + bottom) * bt, (far + near) * nf, 1.0],
            ],
        }
    }

    /// Right-handed look-at view matrix.
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Self {
        let f = (target - eye).normalize();
        let s = f.cross(up).normalize();
        let u = s.cross(f);
        Self {
            m: [
                [s.x, u.x, -f.x, 0.0],
                [s.y, u.y, -f.y, 0.0],
                [s.z, u.z, -f.z, 0.0],
                [-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0],
            ],
        }
    }

    pub fn transpose(self) -> Self {
        let mut out = Self::ZERO;
        for col in 0..4 {
            for row in 0..4 {
                out.m[col][row] = self.m[row][col];
            }
        }
        out
    }

    pub fn determinant(self) -> f32 {
        let m = &self.m;
        let a00 = m[0][0];
        let a01 = m[0][1];
        let a02 = m[0][2];
        let a03 = m[0][3];
        let a10 = m[1][0];
        let a11 = m[1][1];
        let a12 = m[1][2];
        let a13 = m[1][3];
        let a20 = m[2][0];
        let a21 = m[2][1];
        let a22 = m[2][2];
        let a23 = m[2][3];
        let a30 = m[3][0];
        let a31 = m[3][1];
        let a32 = m[3][2];
        let a33 = m[3][3];

        let b00 = a00 * a11 - a10 * a01;
        let b01 = a00 * a12 - a10 * a02;
        let b02 = a00 * a13 - a10 * a03;
        let b03 = a01 * a12 - a11 * a02;
        let b04 = a01 * a13 - a11 * a03;
        let b05 = a02 * a13 - a12 * a03;
        let b06 = a20 * a31 - a30 * a21;
        let b07 = a20 * a32 - a30 * a22;
        let b08 = a20 * a33 - a30 * a23;
        let b09 = a21 * a32 - a31 * a22;
        let b10 = a21 * a33 - a31 * a23;
        let b11 = a22 * a33 - a32 * a23;

        b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06
    }

    pub fn inverse(self) -> Option<Self> {
        let m = &self.m;
        let a00 = m[0][0];
        let a01 = m[0][1];
        let a02 = m[0][2];
        let a03 = m[0][3];
        let a10 = m[1][0];
        let a11 = m[1][1];
        let a12 = m[1][2];
        let a13 = m[1][3];
        let a20 = m[2][0];
        let a21 = m[2][1];
        let a22 = m[2][2];
        let a23 = m[2][3];
        let a30 = m[3][0];
        let a31 = m[3][1];
        let a32 = m[3][2];
        let a33 = m[3][3];

        let b00 = a00 * a11 - a10 * a01;
        let b01 = a00 * a12 - a10 * a02;
        let b02 = a00 * a13 - a10 * a03;
        let b03 = a01 * a12 - a11 * a02;
        let b04 = a01 * a13 - a11 * a03;
        let b05 = a02 * a13 - a12 * a03;
        let b06 = a20 * a31 - a30 * a21;
        let b07 = a20 * a32 - a30 * a22;
        let b08 = a20 * a33 - a30 * a23;
        let b09 = a21 * a32 - a31 * a22;
        let b10 = a21 * a33 - a31 * a23;
        let b11 = a22 * a33 - a32 * a23;

        let det = b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06;
        if det.abs() < 1e-8 {
            return None;
        }
        let inv_det = 1.0 / det;

        Some(Self {
            m: [
                [
                    (a11 * b11 - a12 * b10 + a13 * b09) * inv_det,
                    (a02 * b10 - a01 * b11 - a03 * b09) * inv_det,
                    (a31 * b05 - a32 * b04 + a33 * b03) * inv_det,
                    (a22 * b04 - a21 * b05 - a23 * b03) * inv_det,
                ],
                [
                    (a12 * b08 - a10 * b11 - a13 * b07) * inv_det,
                    (a00 * b11 - a02 * b08 + a03 * b07) * inv_det,
                    (a32 * b02 - a30 * b05 - a33 * b01) * inv_det,
                    (a20 * b05 - a22 * b02 + a23 * b01) * inv_det,
                ],
                [
                    (a10 * b10 - a11 * b08 + a13 * b06) * inv_det,
                    (a01 * b08 - a00 * b10 - a03 * b06) * inv_det,
                    (a30 * b04 - a31 * b02 + a33 * b00) * inv_det,
                    (a21 * b02 - a20 * b04 - a23 * b00) * inv_det,
                ],
                [
                    (a11 * b07 - a10 * b09 - a12 * b06) * inv_det,
                    (a00 * b09 - a01 * b07 + a02 * b06) * inv_det,
                    (a31 * b01 - a30 * b03 - a32 * b00) * inv_det,
                    (a20 * b03 - a21 * b01 + a22 * b00) * inv_det,
                ],
            ],
        })
    }

    /// Transforms a point (w = 1) and performs the perspective divide.
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let v = self.transform_vec4(Vec4::new(p.x, p.y, p.z, 1.0));
        let w = if v.w.abs() > 1e-6 { v.w } else { 1.0 };
        Vec3::new(v.x / w, v.y / w, v.z / w)
    }

    /// Transforms a direction (w = 0), ignoring translation.
    pub fn transform_vector(&self, v: Vec3) -> Vec3 {
        let out = self.transform_vec4(Vec4::new(v.x, v.y, v.z, 0.0));
        Vec3::new(out.x, out.y, out.z)
    }

    /// Transforms a point keeping `w` (used by the projection pipeline).
    pub fn transform_vec4(&self, v: Vec4) -> Vec4 {
        let m = &self.m;
        Vec4::new(
            m[0][0] * v.x + m[1][0] * v.y + m[2][0] * v.z + m[3][0] * v.w,
            m[0][1] * v.x + m[1][1] * v.y + m[2][1] * v.z + m[3][1] * v.w,
            m[0][2] * v.x + m[1][2] * v.y + m[2][2] * v.z + m[3][2] * v.w,
            m[0][3] * v.x + m[1][3] * v.y + m[2][3] * v.z + m[3][3] * v.w,
        )
    }

    /// Returns the translation component.
    pub fn translation(&self) -> Vec3 {
        Vec3::new(self.m[3][0], self.m[3][1], self.m[3][2])
    }

    pub fn set_translation(&mut self, t: Vec3) {
        self.m[3][0] = t.x;
        self.m[3][1] = t.y;
        self.m[3][2] = t.z;
    }

    /// Decomposes the upper-left 3x3 into a rotation matrix (assumes no shear/scale).
    pub fn rotation_matrix(&self) -> Mat4 {
        let mut m = Self::IDENTITY;
        for col in 0..3 {
            for row in 0..3 {
                m.m[col][row] = self.m[col][row];
            }
        }
        m
    }

    /// Composes translate * rotate * scale into one matrix.
    pub fn from_pos_rot_scale(translation: Vec3, rotation: Mat4, scale: Vec3) -> Self {
        let s = Self::from_scale(scale);
        let r = rotation.rotation_matrix();
        let t = Self::from_translation(translation);
        t * r * s
    }
}

impl Mul for Mat4 {
    type Output = Mat4;
    fn mul(self, rhs: Mat4) -> Mat4 {
        let mut out = Mat4::ZERO;
        for col in 0..4 {
            for row in 0..4 {
                out.m[col][row] = self.m[0][row] * rhs.m[col][0]
                    + self.m[1][row] * rhs.m[col][1]
                    + self.m[2][row] * rhs.m[col][2]
                    + self.m[3][row] * rhs.m[col][3];
            }
        }
        out
    }
}

impl MulAssign for Mat4 {
    fn mul_assign(&mut self, rhs: Mat4) {
        *self = *self * rhs;
    }
}

impl Index<usize> for Mat4 {
    type Output = [f32; 4];
    fn index(&self, i: usize) -> &Self::Output {
        &self.m[i]
    }
}

impl IndexMut<usize> for Mat4 {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        &mut self.m[i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_neutral() {
        let p = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(Mat4::IDENTITY.transform_point(p), p);
    }

    #[test]
    fn translation_moves_points() {
        let m = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
        let p = m.transform_point(Vec3::ZERO);
        assert_eq!(p, Vec3::new(1.0, 2.0, 3.0));
        // Directions are unaffected by translation.
        let d = m.transform_vector(Vec3::Y);
        assert_eq!(d, Vec3::Y);
    }

    #[test]
    fn inverse_roundtrip() {
        let m = Mat4::from_translation(Vec3::new(3.0, -2.0, 5.0))
            * Mat4::from_angle_y(1.1)
            * Mat4::from_scale(Vec3::new(2.0, 3.0, 0.5));
        let inv = m.inverse().unwrap();
        let p = Vec3::new(0.3, -1.2, 4.0);
        let back = inv.transform_point(m.transform_point(p));
        assert!((back - p).length() < 1e-3);
    }

    #[test]
    fn identity_inverse_is_identity() {
        assert_eq!(Mat4::IDENTITY.inverse().unwrap(), Mat4::IDENTITY);
    }

    #[test]
    fn look_at_puts_target_in_front() {
        let view = Mat4::look_at(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y);
        let p = view.transform_point(Vec3::ZERO);
        // Target should land on the -z axis in view space.
        assert!(p.x.abs() < 1e-6);
        assert!(p.y.abs() < 1e-6);
        assert!(p.z < 0.0);
    }

    #[test]
    fn perspective_maps_near_far() {
        let proj = Mat4::perspective(std::f32::consts::FRAC_PI_2, 1.0, 0.1, 100.0);
        let near = proj.transform_point(Vec3::new(0.0, 0.0, -0.1));
        let far = proj.transform_point(Vec3::new(0.0, 0.0, -100.0));
        // After perspective divide, NDC z should be -1 (near) and +1 (far) in OpenGL.
        assert!((near.z + 1.0).abs() < 1e-4, "near.z = {}", near.z);
        assert!((far.z - 1.0).abs() < 1e-4, "far.z = {}", far.z);
    }
}
