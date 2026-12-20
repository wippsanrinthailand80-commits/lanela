//! The in-memory representation of a `.lnl` scene file.

use lanela_math::{Color, Vec3};

/// A parsed scene file.
#[derive(Clone, Debug, Default)]
pub struct SceneFile {
    pub name: String,
    pub objects: Vec<ObjectDef>,
}

/// A single object definition inside a scene.
#[derive(Clone, Debug)]
pub struct ObjectDef {
    pub name: String,
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
    pub sprite: Option<u64>,
    pub mesh: Option<u64>,
    pub material: Option<u64>,
    pub visible: bool,
    pub tags: Vec<String>,
    pub color: Option<Color>,
}

impl Default for ObjectDef {
    fn default() -> Self {
        Self {
            name: String::new(),
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
            sprite: None,
            mesh: None,
            material: None,
            visible: true,
            tags: Vec::new(),
            color: None,
        }
    }
}

impl ObjectDef {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), ..Default::default() }
    }

    pub fn with_position(mut self, x: f32, y: f32, z: f32) -> Self {
        self.position = Vec3::new(x, y, z);
        self
    }

    pub fn with_sprite(mut self, id: u64) -> Self {
        self.sprite = Some(id);
        self
    }

    pub fn with_mesh(mut self, id: u64) -> Self {
        self.mesh = Some(id);
        self
    }
}
