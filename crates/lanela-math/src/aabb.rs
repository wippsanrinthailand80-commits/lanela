//! Axis-aligned 3D bounding box.

use super::{Vec3, Vec4};

/// An axis-aligned 3D bounding box defined by its minimum and maximum corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb3 {
    pub min: Vec3,
    pub max: Vec3,
}

impl Default for Aabb3 {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Aabb3 {
    /// A box that contains nothing (inverted min/max).
    pub const EMPTY: Aabb3 = Aabb3 {
        min: Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
        max: Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
    };

    #[inline]
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    pub fn from_center_half(center: Vec3, half: Vec3) -> Self {
        Self { min: center - half, max: center + half }
    }

    pub fn from_center_size(center: Vec3, size: Vec3) -> Self {
        Self::from_center_half(center, size * 0.5)
    }

    /// Builds a box that encloses the given points.
    pub fn from_points(points: &[Vec3]) -> Self {
        let mut b = Self::EMPTY;
        for p in points {
            b.include(*p);
        }
        b
    }

    #[inline]
    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    #[inline]
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    #[inline]
    pub fn half_extents(&self) -> Vec3 {
        self.size() * 0.5
    }

    #[inline]
    pub fn volume(&self) -> f32 {
        let s = self.size();
        s.x * s.y * s.z
    }

    pub fn is_empty(&self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y || self.min.z > self.max.z
    }

    pub fn contains(&self, p: Vec3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }

    pub fn intersects(&self, other: &Aabb3) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }

    pub fn intersection(&self, other: &Aabb3) -> Option<Aabb3> {
        if !self.intersects(other) {
            return None;
        }
        Some(Aabb3 {
            min: self.min.max(other.min),
            max: self.max.min(other.max),
        })
    }

    pub fn union(&self, other: &Aabb3) -> Aabb3 {
        if self.is_empty() {
            return *other;
        }
        if other.is_empty() {
            return *self;
        }
        Aabb3 {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    pub fn grow(&self, amount: f32) -> Aabb3 {
        let d = Vec3::splat(amount);
        Aabb3 { min: self.min - d, max: self.max + d }
    }

    pub fn include(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }

    pub fn include_aabb(&mut self, other: &Aabb3) {
        if other.is_empty() {
            return;
        }
        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);
    }

    /// Returns the closest point on the box to `p`.
    pub fn closest_point(&self, p: Vec3) -> Vec3 {
        p.clamp(self.min, self.max)
    }

    /// Transforms this AABB by a matrix and returns the enclosing AABB.
    pub fn transformed(&self, m: &super::Mat4) -> Aabb3 {
        // Transform all 8 corners and take the bounding box.
        let mut out = Self::EMPTY;
        for i in 0..8 {
            let corner = Vec3::new(
                if i & 1 == 0 { self.min.x } else { self.max.x },
                if i & 2 == 0 { self.min.y } else { self.max.y },
                if i & 4 == 0 { self.min.z } else { self.max.z },
            );
            out.include(m.transform_point(corner));
        }
        out
    }

    /// Expands the box by a 4D homogeneous point (w used for clipping).
    pub fn include_vec4(&mut self, p: Vec4) {
        let v = p.xyz();
        self.include(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_and_dims() {
        let b = Aabb3::from_center_size(Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, 4.0, 6.0));
        assert_eq!(b.min, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(b.max, Vec3::new(2.0, 4.0, 6.0));
        assert_eq!(b.volume(), 48.0);
        assert!(!b.is_empty());
    }

    #[test]
    fn empty_box() {
        assert!(Aabb3::EMPTY.is_empty());
        assert!(!Aabb3::EMPTY.contains(Vec3::ZERO));
        let a = Aabb3::from_center_size(Vec3::ZERO, Vec3::ONE);
        assert_eq!(Aabb3::EMPTY.union(&a), a);
        assert_eq!(a.union(&Aabb3::EMPTY), a);
    }

    #[test]
    fn intersects_and_closest() {
        let a = Aabb3::from_center_size(Vec3::ZERO, Vec3::splat(2.0));
        let b = Aabb3::from_center_size(Vec3::new(1.5, 0.0, 0.0), Vec3::splat(2.0));
        assert!(a.intersects(&b));
        let i = a.intersection(&b).unwrap();
        assert!((i.max.x - 1.0).abs() < 1e-6);

        let c = Aabb3::from_center_size(Vec3::new(10.0, 0.0, 0.0), Vec3::splat(2.0));
        assert!(!a.intersects(&c));

        let cp = a.closest_point(Vec3::new(5.0, 5.0, 5.0));
        assert_eq!(cp, Vec3::ONE);
    }

    #[test]
    fn transformed_expands() {
        let b = Aabb3::from_center_size(Vec3::ZERO, Vec3::splat(2.0));
        let m = crate::Mat4::from_angle_y(std::f32::consts::FRAC_PI_4);
        let t = b.transformed(&m);
        // Rotating an axis-aligned cube by 45 degrees grows its AABB.
        assert!(t.size().x > b.size().x);
    }
}
