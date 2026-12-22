//! The in-memory representation of a `.lnl` scene file.

use lanela_math::{Color, Vec3};

/// A parsed scene file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneFile {
    pub name: String,
    pub objects: Vec<ObjectDef>,
}

/// A single object definition inside a scene.
///
/// These are exactly the properties the `.lnl` format carries: `name`,
/// `position`, `rotation`, `scale`, `sprite`, `mesh`, `material`,
/// `visible`, any number of `tag`s, and an optional `color`.
#[derive(Clone, Debug, PartialEq)]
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

    pub fn with_rotation(mut self, x: f32, y: f32, z: f32) -> Self {
        self.rotation = Vec3::new(x, y, z);
        self
    }

    pub fn with_scale(mut self, x: f32, y: f32, z: f32) -> Self {
        self.scale = Vec3::new(x, y, z);
        self
    }

    pub fn with_material(mut self, id: u64) -> Self {
        self.material = Some(id);
        self
    }

    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn with_tag(mut self, tag: &str) -> Self {
        self.tags.push(tag.to_string());
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}
