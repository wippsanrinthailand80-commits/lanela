//! Scene: a named collection of game objects.

use lanela_math::Vec3;
use crate::entity::GameObject;

/// A scene holds a collection of game objects.
#[derive(Default)]
pub struct Scene {
    pub name: String,
    objects: Vec<GameObject>,
    next_id: u64,
}

impl Scene {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), objects: Vec::new(), next_id: 0 }
    }

    pub fn spawn(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.objects.push(GameObject::new(id));
        id
    }

    pub fn spawn_at(&mut self, position: Vec3) -> u64 {
        let id = self.spawn();
        if let Some(go) = self.objects.iter_mut().find(|o| o.id == crate::entity::Entity(id)) {
            go.position = position;
        }
        id
    }

    pub fn object_count(&self) -> usize {
        self.objects.len()
    }

    pub fn objects(&self) -> &[GameObject] {
        &self.objects
    }

    pub fn object(&self, id: u64) -> Option<&GameObject> {
        self.objects.iter().find(|o| o.id == crate::entity::Entity(id))
    }

    pub fn object_mut(&mut self, id: u64) -> Option<&mut GameObject> {
        self.objects.iter_mut().find(|o| o.id == crate::entity::Entity(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_increments_count() {
        let mut scene = Scene::new("test");
        assert_eq!(scene.object_count(), 0);
        scene.spawn();
        scene.spawn_at(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(scene.object_count(), 2);
        let go = scene.object_mut(1).unwrap();
        assert!((go.position - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-6);
    }
}
