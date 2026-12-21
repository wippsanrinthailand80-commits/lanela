//! Sprites and sprite batching.

use crate::camera::Camera2D;
use lanela_math::{Color, Rect, Vec2};
use lanela_render::{framebuffer::Framebuffer, raster};

/// A reference to a sprite texture (identified by id in this software build).
#[derive(Clone, Copy, Debug, Default)]
pub struct Sprite {
    pub id: u64,
    pub size: Vec2,
    pub pivot: Vec2,
    pub uv: Rect,
}

/// A single sprite instance to be drawn.
#[derive(Clone, Copy, Debug)]
pub struct SpriteInstance {
    pub sprite: Sprite,
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
    pub tint: Color,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl SpriteInstance {
    pub fn new(sprite: Sprite) -> Self {
        Self {
            sprite,
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
            tint: Color::WHITE,
            flip_x: false,
            flip_y: false,
        }
    }

    /// Returns the axis-aligned bounding box of this instance in world space.
    pub fn bounds(&self) -> Rect {
        let w = self.sprite.size.x * self.scale.x;
        let h = self.sprite.size.y * self.scale.y;
        let px = self.position.x - self.sprite.pivot.x * w;
        let py = self.position.y - self.sprite.pivot.y * h;
        Rect::from_pos_size(Vec2::new(px, py), Vec2::new(w, h))
    }
}

/// A batch of sprite instances sharing the same texture.
#[derive(Clone, Debug, Default)]
pub struct SpriteBatch {
    pub texture_id: u64,
    pub instances: Vec<SpriteInstance>,
}

impl SpriteBatch {
    pub fn new(texture_id: u64) -> Self {
        Self { texture_id, instances: Vec::new() }
    }

    pub fn add(&mut self, instance: SpriteInstance) {
        self.instances.push(instance);
    }
}

/// Computes the four screen-space corners of a sprite instance.
///
/// The sprite is placed at `instance.position`, rotated around its pivot and
/// scaled; this engine has no texture sampler, so the quad is the sprite's
/// footprint. Returns corners in order: top-left, top-right, bottom-right,
/// bottom-left (before rotation).
pub fn screen_corners(cam: &Camera2D, inst: &SpriteInstance) -> [Vec2; 4] {
    let w = inst.sprite.size.x * inst.scale.x;
    let h = inst.sprite.size.y * inst.scale.y;
    // Offset of the sprite's top-left corner relative to its position,
    // following the pivot (in [0,1] units of the sprite size).
    let ox = -inst.sprite.pivot.x * w;
    let oy = -inst.sprite.pivot.y * h;

    let (cos, sin) = if inst.rotation == 0.0 {
        (1.0, 0.0)
    } else {
        (inst.rotation.cos(), inst.rotation.sin())
    };

    let local = [
        Vec2::new(ox, oy),
        Vec2::new(ox + w, oy),
        Vec2::new(ox + w, oy + h),
        Vec2::new(ox, oy + h),
    ];

    let mut out = [Vec2::ZERO; 4];
    for (i, p) in local.iter().enumerate() {
        let rx = p.x * cos - p.y * sin;
        let ry = p.x * sin + p.y * cos;
        let world = Vec2::new(inst.position.x + rx, inst.position.y + ry);
        out[i] = cam.world_to_screen(world);
    }
    out
}

/// Draws one sprite instance as a tinted quad through a 2D camera.
///
/// `color` is the base color; the instance tint modulates it, so a white tint
/// draws `color` unchanged.
pub fn draw_instance(fb: &mut Framebuffer, cam: &Camera2D, inst: &SpriteInstance, color: Color) {
    let corners = screen_corners(cam, inst);
    raster::fill_quad(fb, corners, color.modulate(inst.tint));
}

/// Draws the outline of one sprite instance (useful for debugging).
pub fn draw_instance_stroked(fb: &mut Framebuffer, cam: &Camera2D, inst: &SpriteInstance, color: Color) {
    let corners = screen_corners(cam, inst);
    raster::stroke_quad(fb, corners, color);
}

/// Draws every instance in a batch, sharing one base color.
pub fn draw_batch(fb: &mut Framebuffer, cam: &Camera2D, batch: &SpriteBatch, color: Color) {
    for inst in &batch.instances {
        draw_instance(fb, cam, inst, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_sprite() -> Sprite {
        Sprite { id: 1, size: Vec2::splat(10.0), pivot: Vec2::splat(0.5), uv: Rect::ZERO }
    }

    fn centered_camera() -> Camera2D {
        let mut cam = Camera2D::new();
        cam.viewport_width = 100.0;
        cam.viewport_height = 100.0;
        cam.position = Vec2::new(50.0, 50.0);
        cam
    }

    #[test]
    fn unrotated_sprite_corners_map_to_screen() {
        let cam = centered_camera();
        let mut inst = SpriteInstance::new(test_sprite());
        inst.position = Vec2::new(50.0, 50.0); // camera center -> screen center
        let corners = screen_corners(&cam, &inst);
        // 10x10 sprite centered on screen (50,50): corners at 45..55.
        assert!((corners[0].x - 45.0).abs() < 1e-4);
        assert!((corners[0].y - 45.0).abs() < 1e-4);
        assert!((corners[2].x - 55.0).abs() < 1e-4);
        assert!((corners[2].y - 55.0).abs() < 1e-4);
    }

    #[test]
    fn rotation_90_swaps_extents() {
        let cam = centered_camera();
        let mut sprite = test_sprite();
        sprite.size = Vec2::new(20.0, 10.0);
        let mut inst = SpriteInstance::new(sprite);
        inst.position = Vec2::new(50.0, 50.0);
        inst.rotation = std::f32::consts::FRAC_PI_2;
        let corners = screen_corners(&cam, &inst);
        // Edge lengths are preserved; the bounding box swaps instead.
        let min_x = corners.iter().map(|c| c.x).fold(f32::MAX, f32::min);
        let max_x = corners.iter().map(|c| c.x).fold(f32::MIN, f32::max);
        let min_y = corners.iter().map(|c| c.y).fold(f32::MAX, f32::min);
        let max_y = corners.iter().map(|c| c.y).fold(f32::MIN, f32::max);
        assert!((max_x - min_x - 10.0).abs() < 1e-3);
        assert!((max_y - min_y - 20.0).abs() < 1e-3);
    }

    #[test]
    fn draw_instance_paints_center() {
        let mut fb = Framebuffer::new(64, 64);
        let cam = centered_camera();
        let mut inst = SpriteInstance::new(test_sprite());
        inst.position = Vec2::new(50.0, 50.0);
        draw_instance(&mut fb, &cam, &inst, Color::RED);
        assert_eq!(fb.get_pixel(50, 50), Some(Color::RED));
        assert_eq!(fb.get_pixel(2, 2), Some(Color::TRANSPARENT));
    }
}
