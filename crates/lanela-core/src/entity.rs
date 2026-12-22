//! Entities and components: a lightweight ECS-style building block.

use lanela_math::{Mat4, Vec3};
use std::any::{Any, TypeId};
use std::collections::HashMap;

/// A unique entity identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Entity(pub u64);

impl Entity {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// A trait for component data stored on entities.
pub trait Component: Send + Sync + 'static {}

impl<T: Send + Sync + 'static> Component for T {}

/// An entity with a transform and a bag of typed components.
pub struct GameObject {
    pub id: Entity,
    pub position: Vec3,
    pub rotation: Vec3, // Euler angles in radians
    pub scale: Vec3,
    components: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl GameObject {
    pub fn new(id: u64) -> Self {
        Self {
            id: Entity::new(id),
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
            components: HashMap::new(),
        }
    }

    pub fn add_component<T: Component>(&mut self, comp: T) {
        self.components.insert(TypeId::of::<T>(), Box::new(comp));
    }

    pub fn component<T: Component>(&self) -> Option<&T> {
        self.components
            .get(&TypeId::of::<T>())
            .and_then(|b| b.downcast_ref::<T>())
    }

    pub fn component_mut<T: Component>(&mut self) -> Option<&mut T> {
        self.components
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.downcast_mut::<T>())
    }

    /// Removes and returns a component, if present.
    pub fn remove_component<T: Component>(&mut self) -> Option<T> {
        self.components
            .remove(&TypeId::of::<T>())
            .and_then(|b| b.downcast::<T>().ok())
            .map(|b| *b)
    }

    /// Returns the world transform matrix.
    pub fn transform(&self) -> Mat4 {
        Mat4::from_pos_rot_scale(
            self.position,
            Mat4::from_euler_xyz(self.rotation.x, self.rotation.y, self.rotation.z),
            self.scale,
        )
    }
}

/// A tag component marking an object as visible.
#[derive(Clone, Copy, Debug, Default)]
pub struct Visible;

/// A tag component marking an object as collidable.
#[derive(Clone, Copy, Debug, Default)]
pub struct Collidable;

/// A sprite reference component (2D).
#[derive(Clone, Copy, Debug)]
pub struct SpriteRef {
    pub sprite_id: u64,
    pub tint: lanela_math::Color,
}

impl Default for SpriteRef {
    fn default() -> Self {
        Self { sprite_id: 0, tint: lanela_math::Color::WHITE }
    }
}

/// A mesh reference component (3D).
#[derive(Clone, Copy, Debug)]
pub struct MeshRef {
    pub mesh_id: u64,
    /// Material id, or `None` to fall back to the object's own color.
    pub material_id: Option<u64>,
}

impl Default for MeshRef {
    fn default() -> Self {
        Self { mesh_id: 0, material_id: None }
    }
}

/// Example velocity component used by tests.
#[derive(Clone, Copy, Debug, Default)]
pub struct Velocity {
    pub dx: f32,
    pub dy: f32,
}

/// The name of a game object, as assigned in a `.lnl` scene file.
#[derive(Clone, Debug, Default)]
pub struct Name(pub String);

impl Name {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }
}

/// Gameplay tags attached to a game object.
#[derive(Clone, Debug, Default)]
pub struct Tags(pub Vec<String>);

impl Tags {
    pub fn has(&self, tag: &str) -> bool {
        self.0.iter().any(|t| t == tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_get_component() {
        let mut go = GameObject::new(1);
        go.add_component(Velocity { dx: 1.0, dy: 0.0 });
        assert_eq!(go.component::<Velocity>().unwrap().dx, 1.0);
        assert!(go.component::<Visible>().is_none());
        go.add_component(Visible);
        assert!(go.component::<Visible>().is_some());
        assert!(go.remove_component::<Visible>().is_some());
        assert!(go.component::<Visible>().is_none());
        assert!(go.remove_component::<Visible>().is_none());
    }

    #[test]
    fn transform_is_settable() {
        let mut go = GameObject::new(2);
        go.position = Vec3::new(1.0, 2.0, 3.0);
        let t = go.transform();
        assert!((t.translation() - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-4);
    }

    #[test]
    fn name_and_tags_components() {
        let mut go = GameObject::new(3);
        go.add_component(Name::new("Player"));
        go.add_component(Tags(vec!["hero".into(), "player".into()]));
        assert_eq!(go.component::<Name>().unwrap().0, "Player");
        let tags = go.component::<Tags>().unwrap();
        assert!(tags.has("hero"));
        assert!(!tags.has("villain"));
    }
}
