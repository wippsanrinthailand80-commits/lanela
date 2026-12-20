//! Scalar helpers.

/// Clamps `v` into `[min, max]`.
pub fn clamp(v: f32, min: f32, max: f32) -> f32 {
    v.max(min).min(max)
}

/// Clamps `v` into `[0, 1]`.
pub fn clamp01(v: f32) -> f32 {
    clamp(v, 0.0, 1.0)
}

/// Linear interpolation between `a` and `b` by `t` (not clamped).
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Inverse of [`lerp`]: returns the `t` such that `lerp(a, b, t) == v`.
pub fn inverse_lerp(a: f32, b: f32, v: f32) -> f32 {
    if (b - a).abs() < f32::EPSILON {
        0.0
    } else {
        (v - a) / (b - a)
    }
}

/// Smooth Hermite interpolation between 0 and 1.
pub fn smoothstep(edge0: f32, edge1: f32, v: f32) -> f32 {
    let t = clamp01(inverse_lerp(edge0, edge1, v));
    t * t * (3.0 - 2.0 * t)
}

/// Moves `current` toward `target` by at most `max_delta`.
pub fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    if (target - current).abs() <= max_delta {
        target
    } else {
        current + (target - current).signum() * max_delta
    }
}

/// Wraps `v` into `[0, range)` for positive `range`.
pub fn wrap(v: f32, range: f32) -> f32 {
    let r = v % range;
    if r < 0.0 {
        r + range
    } else {
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_and_lerp() {
        assert_eq!(clamp(5.0, 0.0, 3.0), 3.0);
        assert_eq!(clamp(-1.0, 0.0, 3.0), 0.0);
        assert!((lerp(0.0, 10.0, 0.25) - 2.5).abs() < 1e-6);
        assert!((inverse_lerp(0.0, 10.0, 2.5) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn wrap_handles_negatives() {
        assert!((wrap(-0.5, 2.0) - 1.5).abs() < 1e-6);
        assert!((wrap(2.5, 2.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn move_towards_clamps() {
        assert_eq!(move_towards(0.0, 5.0, 10.0), 5.0);
        assert_eq!(move_towards(0.0, 5.0, 1.0), 1.0);
        assert_eq!(move_towards(5.0, 0.0, 1.0), 4.0);
    }
}
