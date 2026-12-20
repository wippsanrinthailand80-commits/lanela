//! 3x3 matrix, used for 2D transforms (with translation in the last column).

use std::ops::{Index, IndexMut, Mul};

/// A 3x3 matrix stored in column-major order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mat3 {
    /// Column-major storage: `m[col][row]`.
    pub m: [[f32; 3]; 3],
}

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };

    pub const ZERO: Mat3 = Mat3 { m: [[0.0; 3]; 3] };

    pub fn from_cols(c0: [f32; 3], c1: [f32; 3], c2: [f32; 3]) -> Self {
        Self { m: [c0, c1, c2] }
    }

    pub fn from_translation(t: super::Vec2) -> Self {
        let mut m = Self::IDENTITY;
        m.m[2][0] = t.x;
        m.m[2][1] = t.y;
        m
    }

    pub fn from_scale(s: super::Vec2) -> Self {
        let mut m = Self::IDENTITY;
        m.m[0][0] = s.x;
        m.m[1][1] = s.y;
        m
    }

    pub fn from_angle(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self {
            m: [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    pub fn from_translation_angle_scale(t: super::Vec2, angle: f32, s: super::Vec2) -> Self {
        let (sin, cos) = angle.sin_cos();
        let (sx, sy) = (s.x, s.y);
        Self {
            m: [
                [cos * sx, sin * sx, 0.0],
                [-sin * sy, cos * sy, 0.0],
                [t.x, t.y, 1.0],
            ],
        }
    }

    /// Builds a 2D affine matrix from a position, rotation and scale.
    pub fn from_pos_rot_scale(t: super::Vec2, angle: f32, s: super::Vec2) -> Self {
        Self::from_translation_angle_scale(t, angle, s)
    }

    pub fn transpose(self) -> Self {
        let mut out = Self::ZERO;
        for col in 0..3 {
            for row in 0..3 {
                out.m[col][row] = self.m[row][col];
            }
        }
        out
    }

    pub fn determinant(self) -> f32 {
        let m = &self.m;
        m[0][0] * (m[1][1] * m[2][2] - m[2][1] * m[1][2])
            - m[1][0] * (m[0][1] * m[2][2] - m[2][1] * m[0][2])
            + m[2][0] * (m[0][1] * m[1][2] - m[1][1] * m[0][2])
    }

    pub fn inverse(self) -> Option<Self> {
        let det = self.determinant();
        if det.abs() < 1e-8 {
            return None;
        }
        let inv_det = 1.0 / det;
        let m = &self.m;
        // Inverse of a 3x3 via adjugate.
        let c00 = (m[1][1] * m[2][2] - m[2][1] * m[1][2]) * inv_det;
        let c01 = (m[2][1] * m[0][2] - m[0][1] * m[2][2]) * inv_det;
        let c02 = (m[0][1] * m[1][2] - m[1][1] * m[0][2]) * inv_det;
        let c10 = (m[2][0] * m[1][2] - m[1][0] * m[2][2]) * inv_det;
        let c11 = (m[0][0] * m[2][2] - m[2][0] * m[0][2]) * inv_det;
        let c12 = (m[1][0] * m[0][2] - m[0][0] * m[1][2]) * inv_det;
        let c20 = (m[1][0] * m[2][1] - m[2][0] * m[1][1]) * inv_det;
        let c21 = (m[2][0] * m[0][1] - m[0][0] * m[2][1]) * inv_det;
        let c22 = (m[0][0] * m[1][1] - m[1][0] * m[0][1]) * inv_det;
        // Columns of the inverse are the transposed cofactors.
        Some(Self {
            m: [[c00, c01, c02], [c10, c11, c12], [c20, c21, c22]],
        })
    }

    /// Transforms a 2D point (w = 1).
    pub fn transform_point2(&self, p: super::Vec2) -> super::Vec2 {
        super::Vec2::new(
            self.m[0][0] * p.x + self.m[1][0] * p.y + self.m[2][0],
            self.m[0][1] * p.x + self.m[1][1] * p.y + self.m[2][1],
        )
    }

    /// Transforms a 2D direction (w = 0).
    pub fn transform_vector2(&self, v: super::Vec2) -> super::Vec2 {
        super::Vec2::new(
            self.m[0][0] * v.x + self.m[1][0] * v.y,
            self.m[0][1] * v.x + self.m[1][1] * v.y,
        )
    }
}

impl Mul for Mat3 {
    type Output = Mat3;
    fn mul(self, rhs: Mat3) -> Mat3 {
        let mut out = Mat3::ZERO;
        for col in 0..3 {
            for row in 0..3 {
                out.m[col][row] = self.m[0][row] * rhs.m[col][0]
                    + self.m[1][row] * rhs.m[col][1]
                    + self.m[2][row] * rhs.m[col][2];
            }
        }
        out
    }
}

impl Index<usize> for Mat3 {
    type Output = [f32; 3];
    fn index(&self, i: usize) -> &Self::Output {
        &self.m[i]
    }
}

impl IndexMut<usize> for Mat3 {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        &mut self.m[i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vec2;

    #[test]
    fn identity_is_neutral() {
        let p = Vec2::new(3.0, 4.0);
        assert_eq!(Mat3::IDENTITY.transform_point2(p), p);
    }

    #[test]
    fn translation_and_rotation() {
        let m = Mat3::from_translation(Vec2::new(10.0, 0.0));
        assert_eq!(m.transform_point2(Vec2::new(1.0, 1.0)), Vec2::new(11.0, 1.0));

        let r = Mat3::from_angle(std::f32::consts::FRAC_PI_2);
        let v = r.transform_point2(Vec2::new(1.0, 0.0));
        assert!(v.x.abs() < 1e-6);
        assert!((v.y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn inverse_roundtrip() {
        let m = Mat3::from_translation_angle_scale(
            Vec2::new(5.0, -3.0),
            0.7,
            Vec2::new(2.0, 0.5),
        );
        let inv = m.inverse().unwrap();
        let p = Vec2::new(1.5, -2.5);
        let back = inv.transform_point2(m.transform_point2(p));
        assert!((back - p).length() < 1e-4);
    }

    #[test]
    fn matrix_product_composes_transforms() {
        let t = Mat3::from_translation(Vec2::new(10.0, 20.0));
        let s = Mat3::from_scale(Vec2::new(2.0, 2.0));
        let p = Vec2::new(1.0, 1.0);
        // scale then translate
        let composed = t * s;
        assert_eq!(composed.transform_point2(p), Vec2::new(12.0, 22.0));
    }
}
