//! Tilemap: a grid of tile indices with an optional tileset.

use lanela_math::{Rect, Vec2};

/// A tilemap layer.
#[derive(Clone, Debug, Default)]
pub struct Tilemap {
    pub tile_size: Vec2,
    pub width: u32,
    pub height: u32,
    /// Tile indices; -1 means empty.
    pub tiles: Vec<i32>,
    pub tileset_id: u64,
}

impl Tilemap {
    pub fn new(width: u32, height: u32, tile_size: Vec2) -> Self {
        Self { tile_size, width, height, tiles: vec![-1; (width * height) as usize], tileset_id: 0 }
    }

    pub fn index(&self, x: u32, y: u32) -> usize {
        ((y * self.width) + x) as usize
    }

    pub fn get(&self, x: u32, y: u32) -> Option<i32> {
        if x < self.width && y < self.height {
            Some(self.tiles[self.index(x, y)])
        } else {
            None
        }
    }

    pub fn set(&mut self, x: u32, y: u32, tile: i32) {
        if x < self.width && y < self.height {
            let i = self.index(x, y);
            self.tiles[i] = tile;
        }
    }

    /// Returns the world-space rect of a tile.
    pub fn tile_rect(&self, x: u32, y: u32) -> Rect {
        Rect::from_pos_size(
            Vec2::new(x as f32 * self.tile_size.x, y as f32 * self.tile_size.y),
            self.tile_size,
        )
    }

    /// Converts world position to tile coordinates.
    pub fn world_to_tile(&self, pos: Vec2) -> Option<(u32, u32)> {
        let x = (pos.x / self.tile_size.x) as u32;
        let y = (pos.y / self.tile_size.y) as u32;
        if x < self.width && y < self.height {
            Some((x, y))
        } else {
            None
        }
    }
}
