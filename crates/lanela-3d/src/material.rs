//! Materials for 3D rendering.

use lanela_math::Color;

#[derive(Clone, Debug, Default)]
pub struct Material {
    pub albedo: Color,
    pub metallic: f32,
    pub roughness: f32,
    pub emission: Color,
    pub texture_id: u64,
    pub normal_map_id: u64,
}

impl Material {
    pub fn new(albedo: Color) -> Self {
        Self { albedo, ..Default::default() }
    }

    pub fn unlit(color: Color) -> Self {
        Self { albedo: color, metallic: 0.0, roughness: 1.0, ..Default::default() }
    }
}
