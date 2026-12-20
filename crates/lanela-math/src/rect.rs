//! Axis-aligned 2D rectangle.

use super::Vec2;

/// An axis-aligned rectangle defined by its minimum and maximum corners.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    pub const ZERO: Rect = Rect { min: Vec2::ZERO, max: Vec2::ZERO };

    #[inline]
    pub fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }

    /// Creates a rect from top-left position and size.
    pub fn from_pos_size(pos: Vec2, size: Vec2) -> Self {
        Self { min: pos, max: pos + size }
    }

    /// Creates a rect from center and half-extents.
    pub fn from_center_half(center: Vec2, half: Vec2) -> Self {
        Self { min: center - half, max: center + half }
    }

    #[inline]
    pub fn from_x_y_w_h(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self::from_pos_size(Vec2::new(x, y), Vec2::new(w, h))
    }

    #[inline]
    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    #[inline]
    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }

    #[inline]
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.width(), self.height())
    }

    #[inline]
    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    #[inline]
    pub fn area(&self) -> f32 {
        self.width() * self.height()
    }

    #[inline]
    pub fn left(&self) -> f32 {
        self.min.x
    }

    #[inline]
    pub fn right(&self) -> f32 {
        self.max.x
    }

    #[inline]
    pub fn top(&self) -> f32 {
        self.min.y
    }

    #[inline]
    pub fn bottom(&self) -> f32 {
        self.max.y
    }

    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
    }

    pub fn intersection(&self, other: &Rect) -> Option<Rect> {
        if !self.intersects(other) {
            return None;
        }
        Some(Rect {
            min: self.min.max(other.min),
            max: self.max.min(other.max),
        })
    }

    pub fn union(&self, other: &Rect) -> Rect {
        Rect {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    pub fn grow(&self, amount: f32) -> Rect {
        let d = Vec2::splat(amount);
        Rect { min: self.min - d, max: self.max + d }
    }

    /// Returns the closest point on the rect to `p`.
    pub fn closest_point(&self, p: Vec2) -> Vec2 {
        p.clamp(self.min, self.max)
    }

    /// Expands the rect to include `p`.
    pub fn include(&mut self, p: Vec2) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_and_dims() {
        let r = Rect::from_x_y_w_h(1.0, 2.0, 3.0, 4.0);
        assert_eq!(r.width(), 3.0);
        assert_eq!(r.height(), 4.0);
        assert_eq!(r.center(), Vec2::new(2.5, 4.0));
        assert_eq!(r.right(), 4.0);
        assert_eq!(r.bottom(), 6.0);
    }

    #[test]
    fn contains_and_intersects() {
        let r = Rect::from_x_y_w_h(0.0, 0.0, 10.0, 10.0);
        assert!(r.contains(Vec2::new(5.0, 5.0)));
        assert!(!r.contains(Vec2::new(15.0, 5.0)));

        let other = Rect::from_x_y_w_h(5.0, 5.0, 10.0, 10.0);
        assert!(r.intersects(&other));
        let i = r.intersection(&other).unwrap();
        assert_eq!(i.min, Vec2::new(5.0, 5.0));
        assert_eq!(i.max, Vec2::new(10.0, 10.0));

        let far = Rect::from_x_y_w_h(100.0, 100.0, 1.0, 1.0);
        assert!(!r.intersects(&far));
        assert!(r.intersection(&far).is_none());
    }

    #[test]
    fn union_and_grow() {
        let a = Rect::from_x_y_w_h(0.0, 0.0, 2.0, 2.0);
        let b = Rect::from_x_y_w_h(5.0, 5.0, 2.0, 2.0);
        let u = a.union(&b);
        assert_eq!(u.min, Vec2::ZERO);
        assert_eq!(u.max, Vec2::new(7.0, 7.0));

        let g = a.grow(1.0);
        assert_eq!(g.min, Vec2::new(-1.0, -1.0));
        assert_eq!(g.max, Vec2::new(3.0, 3.0));
    }
}
