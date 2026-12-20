//! 2D camera (orthographic).

use lanela_math::{Mat4, Vec2};

#[derive(Clone, Debug, Default)]
pub struct Camera2D {
    pub position: Vec2,
    pub zoom: f32,
    pub viewport_width: f32,
    pub viewport_height: f32,
}

impl Camera2D {
    pub fn new() -> Self {
        Self { position: Vec2::ZERO, zoom: 1.0, viewport_width: 800.0, viewport_height: 600.0 }
    }

    pub fn projection(&self) -> Mat4 {
        let w = self.viewport_width / self.zoom;
        let h = self.viewport_height / self.zoom;
        Mat4::orthographic(-w * 0.5, w * 0.5, -h * 0.5, h * 0.5, -1.0, 1.0)
    }

    pub fn view(&self) -> Mat4 {
        Mat4::from_translation(Vec2::new(-self.position.x, -self.position.y).extend(0.0))
    }

    pub fn view_projection(&self) -> Mat4 {
        self.projection() * self.view()
    }

    pub fn screen_to_world(&self, screen: Vec2) -> Vec2 {
        Vec2::new(
            (screen.x - self.viewport_width * 0.5) / self.zoom + self.position.x,
            (screen.y - self.viewport_height * 0.5) / self.zoom + self.position.y,
        )
    }

    pub fn world_to_screen(&self, world: Vec2) -> Vec2 {
        Vec2::new(
            (world.x - self.position.x) * self.zoom + self.viewport_width * 0.5,
            (world.y - self.position.y) * self.zoom + self.viewport_height * 0.5,
        )
    }
}
