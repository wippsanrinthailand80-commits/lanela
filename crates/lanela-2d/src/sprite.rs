//! Sprites and sprite batching.

use lanela_math::{Color, Rect, Vec2};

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
