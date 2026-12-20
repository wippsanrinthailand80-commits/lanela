//! Cameras: view/projection matrices for 2D and 3D.

use lanela_math::{Mat4, Vec2, Vec3};

/// A simple 2D orthographic camera.
#[derive(Clone, Debug)]
pub struct Camera2D {
    pub position: Vec2,
    pub zoom: f32,
    pub viewport_width: f32,
    pub viewport_height: f32,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            zoom: 1.0,
            viewport_width: 800.0,
            viewport_height: 600.0,
        }
    }
}

impl Camera2D {
    pub fn projection(&self) -> Mat4 {
        let w = self.viewport_width / self.zoom;
        let h = self.viewport_height / self.zoom;
        Mat4::orthographic(-w * 0.5, w * 0.5, -h * 0.5, h * 0.5, -1.0, 1.0)
    }

    pub fn view(&self) -> Mat4 {
        Mat4::from_translation(Vec3::new(-self.position.x, -self.position.y, 0.0))
    }

    pub fn view_projection(&self) -> Mat4 {
        self.projection() * self.view()
    }

    /// Converts screen space to world space.
    pub fn screen_to_world(&self, screen: Vec2) -> Vec2 {
        let wx = (screen.x - self.viewport_width * 0.5) / self.zoom + self.position.x;
        let wy = (screen.y - self.viewport_height * 0.5) / self.zoom + self.position.y;
        Vec2::new(wx, wy)
    }

    /// Converts world space to screen space.
    pub fn world_to_screen(&self, world: Vec2) -> Vec2 {
        Vec2::new(
            (world.x - self.position.x) * self.zoom + self.viewport_width * 0.5,
            (world.y - self.position.y) * self.zoom + self.viewport_height * 0.5,
        )
    }
}

/// A 3D perspective camera.
#[derive(Clone, Debug)]
pub struct Camera3D {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 0.0, 5.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            fov_y: std::f32::consts::FRAC_PI_3,
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 100.0,
        }
    }
}

impl Camera3D {
    pub fn view(&self) -> Mat4 {
        Mat4::look_at(self.position, self.target, self.up)
    }

    pub fn projection(&self) -> Mat4 {
        Mat4::perspective(self.fov_y, self.aspect, self.near, self.far)
    }

    pub fn view_projection(&self) -> Mat4 {
        self.projection() * self.view()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera2d_world_screen_roundtrip() {
        let cam = Camera2D {
            position: Vec2::new(10.0, 5.0),
            zoom: 2.0,
            viewport_width: 100.0,
            viewport_height: 100.0,
            ..Default::default()
        };
        let world = Vec2::new(20.0, 10.0);
        let screen = cam.world_to_screen(world);
        let back = cam.screen_to_world(screen);
        assert!((back - world).length() < 1e-4);
    }
}
