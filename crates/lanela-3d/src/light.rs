//! Lights.

use lanela_math::{Color, Vec3};

#[derive(Clone, Debug, Default)]
pub struct Light {
    pub kind: LightKind,
    pub color: Color,
    pub intensity: f32,
    pub position: Vec3,
    pub direction: Vec3,
    pub range: f32,
    pub inner_angle: f32,
    pub outer_angle: f32,
}

#[derive(Clone, Debug, Default)]
pub enum LightKind {
    #[default]
    Directional,
    Point,
    Spot,
}

impl Light {
    pub fn directional(color: Color, direction: Vec3, intensity: f32) -> Self {
        Self { kind: LightKind::Directional, color, intensity, direction: direction.normalize(), ..Default::default() }
    }

    pub fn point(color: Color, position: Vec3, intensity: f32, range: f32) -> Self {
        Self { kind: LightKind::Point, color, intensity, position, range, ..Default::default() }
    }

    pub fn spot(color: Color, position: Vec3, direction: Vec3, intensity: f32, range: f32, outer_angle: f32) -> Self {
        Self { kind: LightKind::Spot, color, intensity, position, direction: direction.normalize(), range, outer_angle, inner_angle: outer_angle * 0.7, ..Default::default() }
    }
}
