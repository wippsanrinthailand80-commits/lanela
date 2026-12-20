//! Quarz math: vectors, matrices, colors and geometry helpers.
//!
//! Everything is `f32` and column-major, matching the conventions used by
//! OpenGL-style graphics pipelines.

pub mod aabb;
pub mod color;
pub mod mat3;
pub mod mat4;
pub mod rect;
pub mod scalar;
pub mod vec2;
pub mod vec3;
pub mod vec4;

pub use aabb::Aabb3;
pub use color::Color;
pub use mat3::Mat3;
pub use mat4::Mat4;
pub use rect::Rect;
pub use vec2::Vec2;
pub use vec3::Vec3;
pub use vec4::Vec4;

/// The mathematical constant pi as `f32`.
pub const PI: f32 = std::f32::consts::PI;

/// Converts degrees to radians.
pub fn deg_to_rad(deg: f32) -> f32 {
    deg * PI / 180.0
}

/// Converts radians to degrees.
pub fn rad_to_deg(rad: f32) -> f32 {
    rad * 180.0 / PI
}
