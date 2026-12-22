//! Runtime instantiation and rendering of `.lnl` scenes.
//!
//! A [`LoadedScene`] turns a parsed [`SceneFile`] into live
//! [`lanela_core::scene::Scene`] entities with transform and component data,
//! so games can query, mutate and draw scene objects without touching the
//! file format again.
//!
//! ```
//! use lanela_2d::camera::Camera2D;
//! use lanela_2d::sprite::Sprite;
//! use lanela_math::{Color, Rect, Vec2};
//! use lanela_render::framebuffer::Framebuffer;
//! use lanela_scene::runtime::{draw_2d, LoadedScene, SceneAssets};
//!
//! let loaded = LoadedScene::load_str(
//!     r#"scene "Level"
//!        object "Player" { position 100 50 0 sprite 1 tag "player" color 0x6495ED }"#,
//! ).unwrap();
//!
//! let player = loaded.find("Player").unwrap();
//! assert_eq!(player.def.name, "Player");
//! // ... mutate `loaded.scene.object_mut(player.entity)` each frame, then:
//!
//! let mut assets = SceneAssets::new();
//! assets.add_sprite(1, Sprite { id: 1, size: Vec2::splat(16.0), pivot: Vec2::splat(0.5), uv: Rect::ZERO });
//! let mut cam = Camera2D::new();
//! let mut fb = Framebuffer::new(200, 200);
//! draw_2d(&mut fb, &cam, &loaded, &assets, Color::WHITE);
//! ```

use crate::parse::{parse, ParseError};
use crate::scene::{ObjectDef, SceneFile};
use lanela_2d::camera::Camera2D;
use lanela_2d::sprite::{self, Sprite, SpriteInstance};
use lanela_3d::camera::Camera3D;
use lanela_3d::material::Material;
use lanela_3d::mesh::Mesh;
use lanela_core::entity::{MeshRef, Name, SpriteRef, Tags, Visible};
use lanela_core::scene::Scene;
use lanela_math::{Color, Mat4, Vec2, Vec3};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::mesh3d::{draw_mesh, ZBuffer};
use lanela_render::texture::Texture;
use std::collections::HashMap;
use std::fmt;
use std::path::Path;

/// Errors that can occur while loading a scene from disk.
#[derive(Debug)]
pub enum SceneLoadError {
    /// The file could not be read.
    Io(std::io::Error),
    /// The file could not be parsed.
    Parse(ParseError),
}

impl fmt::Display for SceneLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SceneLoadError::Io(e) => write!(f, "scene file error: {}", e),
            SceneLoadError::Parse(e) => write!(f, "scene parse error: {}", e),
        }
    }
}

impl std::error::Error for SceneLoadError {}

impl From<std::io::Error> for SceneLoadError {
    fn from(e: std::io::Error) -> Self {
        SceneLoadError::Io(e)
    }
}

impl From<ParseError> for SceneLoadError {
    fn from(e: ParseError) -> Self {
        SceneLoadError::Parse(e)
    }
}

/// A registry of the sprites, meshes, materials and textures that scene
/// objects refer to by id. Games populate it once; [`draw_2d`] / [`draw_3d`]
/// resolve ids through it. A sprite with a registered texture is drawn
/// textured; without one it falls back to a solid tinted quad.
#[derive(Clone, Debug, Default)]
pub struct SceneAssets {
    sprites: HashMap<u64, Sprite>,
    textures: HashMap<u64, Texture>,
    meshes: HashMap<u64, Mesh>,
    materials: HashMap<u64, Material>,
}

impl SceneAssets {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_sprite(&mut self, id: u64, sprite: Sprite) {
        self.sprites.insert(id, sprite);
    }

    pub fn sprite(&self, id: u64) -> Option<&Sprite> {
        self.sprites.get(&id)
    }

    /// Registers the texture drawn for sprite `id` (the same id used with
    /// [`add_sprite`](Self::add_sprite) and in `.lnl` `sprite` fields).
    pub fn add_texture(&mut self, sprite_id: u64, texture: Texture) {
        self.textures.insert(sprite_id, texture);
    }

    pub fn texture(&self, sprite_id: u64) -> Option<&Texture> {
        self.textures.get(&sprite_id)
    }

    pub fn add_mesh(&mut self, id: u64, mesh: Mesh) {
        self.meshes.insert(id, mesh);
    }

    pub fn mesh(&self, id: u64) -> Option<&Mesh> {
        self.meshes.get(&id)
    }

    pub fn add_material(&mut self, id: u64, material: Material) {
        self.materials.insert(id, material);
    }

    pub fn material(&self, id: u64) -> Option<&Material> {
        self.materials.get(&id)
    }
}

/// One object from a loaded scene, bound to its entity id in the runtime
/// [`Scene`].
#[derive(Clone, Debug)]
pub struct LoadedObject {
    /// Entity id inside [`LoadedScene::scene`].
    pub entity: u64,
    /// The original definition from the scene file.
    pub def: ObjectDef,
}

/// A scene file instantiated into a runtime scene.
pub struct LoadedScene {
    pub name: String,
    /// The live entities: transforms plus `Name`/`Tags`/`Visible`/`SpriteRef`/
    /// `MeshRef` components.
    pub scene: Scene,
    /// All objects in file order, with their entity ids.
    pub objects: Vec<LoadedObject>,
}

impl fmt::Debug for LoadedScene {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadedScene")
            .field("name", &self.name)
            .field("objects", &self.objects.len())
            .finish()
    }
}

impl LoadedScene {
    /// Instantiates a parsed scene file into runtime entities.
    pub fn instantiate(file: SceneFile) -> Self {
        let mut scene = Scene::new(&file.name);
        let mut objects = Vec::with_capacity(file.objects.len());

        for def in file.objects {
            let entity = scene.spawn();
            if let Some(go) = scene.object_mut(entity) {
                go.position = def.position;
                go.rotation = def.rotation;
                go.scale = def.scale;
                go.add_component(Name::new(&def.name));
                if !def.tags.is_empty() {
                    go.add_component(Tags(def.tags.clone()));
                }
                if def.visible {
                    go.add_component(Visible);
                }
                if let Some(sprite_id) = def.sprite {
                    go.add_component(SpriteRef {
                        sprite_id,
                        tint: def.color.unwrap_or(Color::WHITE),
                    });
                }
                if let Some(mesh_id) = def.mesh {
                    go.add_component(MeshRef { mesh_id, material_id: def.material });
                }
            }
            objects.push(LoadedObject { entity, def });
        }

        Self { name: scene.name.clone(), scene, objects }
    }

    /// Parses `.lnl` text and instantiates it.
    pub fn load_str(src: &str) -> Result<Self, ParseError> {
        Ok(Self::instantiate(parse(src)?))
    }

    /// Reads a `.lnl` file from disk and instantiates it.
    pub fn load_file(path: &Path) -> Result<Self, SceneLoadError> {
        let src = std::fs::read_to_string(path)?;
        Ok(Self::instantiate(parse(&src)?))
    }

    /// Finds an object by its scene-file name.
    pub fn find(&self, name: &str) -> Option<&LoadedObject> {
        self.objects.iter().find(|o| o.def.name == name)
    }

    /// Finds all objects carrying a tag.
    pub fn find_by_tag(&self, tag: &str) -> Vec<&LoadedObject> {
        self.objects
            .iter()
            .filter(|o| {
                self.scene
                    .object(o.entity)
                    .and_then(|go| go.component::<Tags>())
                    .map(|t| t.has(tag))
                    .unwrap_or(false)
            })
            .collect()
    }

    /// Returns the runtime game object for a loaded object, if present.
    pub fn object(&self, loaded: &LoadedObject) -> Option<&lanela_core::entity::GameObject> {
        self.scene.object(loaded.entity)
    }

    /// Converts the live scene back into a [`SceneFile`], reflecting any
    /// mutations made to entities since loading (transforms, visibility,
    /// names, tags, sprite/mesh/material references and sprite tints).
    /// Properties no component tracks (a mesh object's `color`) carry over
    /// from the original definition. The result serializes with
    /// [`crate::write::write`] and re-parses to an equal file.
    pub fn to_scene_file(&self) -> SceneFile {
        let mut file = SceneFile { name: self.name.clone(), objects: Vec::with_capacity(self.objects.len()) };
        for obj in &self.objects {
            let mut def = obj.def.clone();
            if let Some(go) = self.scene.object(obj.entity) {
                def.position = go.position;
                def.rotation = go.rotation;
                def.scale = go.scale;
                def.visible = go.component::<Visible>().is_some();
                if let Some(name) = go.component::<Name>() {
                    def.name = name.0.clone();
                }
                if let Some(tags) = go.component::<Tags>() {
                    def.tags = tags.0.clone();
                }
                if let Some(sprite_ref) = go.component::<SpriteRef>() {
                    def.sprite = Some(sprite_ref.sprite_id);
                    // A white tint with no authored color stays colorless,
                    // so an unmutated scene writes back unchanged.
                    if sprite_ref.tint != Color::WHITE || def.color.is_some() {
                        def.color = Some(sprite_ref.tint);
                    }
                }
                if let Some(mesh_ref) = go.component::<MeshRef>() {
                    def.mesh = Some(mesh_ref.mesh_id);
                    def.material = mesh_ref.material_id;
                }
            }
            file.objects.push(def);
        }
        file
    }

    /// Writes the live scene back to a `.lnl` file at `path`
    /// (see [`to_scene_file`](Self::to_scene_file)).
    pub fn save_file(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, crate::write::write(&self.to_scene_file()))
    }
}

/// Draws every visible scene object that has a sprite, through a 2D camera.
///
/// `default_color` is used for objects whose scene definition has no color;
/// object colors modulate it (see [`sprite::draw_instance`]).
pub fn draw_2d(
    fb: &mut Framebuffer,
    cam: &Camera2D,
    loaded: &LoadedScene,
    assets: &SceneAssets,
    default_color: Color,
) {
    for obj in &loaded.objects {
        let Some(go) = loaded.scene.object(obj.entity) else { continue };
        if go.component::<Visible>().is_none() {
            continue;
        }
        let Some(sprite_ref) = go.component::<SpriteRef>() else { continue };

        // Unknown sprite ids fall back to a 16x16 placeholder so scenes still
        // show something when assets are missing.
        let sprite = assets
            .sprite(sprite_ref.sprite_id)
            .cloned()
            .unwrap_or_else(|| Sprite {
                id: sprite_ref.sprite_id,
                size: Vec2::splat(16.0),
                pivot: Vec2::splat(0.5),
                uv: lanela_math::Rect::ZERO,
            });

        let mut inst = SpriteInstance::new(sprite);
        inst.position = Vec2::new(go.position.x, go.position.y);
        inst.rotation = go.rotation.z;
        inst.scale = Vec2::new(go.scale.x, go.scale.y);
        inst.tint = sprite_ref.tint;
        // A registered texture is sampled across the sprite's quad (honoring
        // its UV rect and flips); otherwise the sprite is a solid tint.
        if let Some(texture) = assets.texture(sprite_ref.sprite_id) {
            sprite::draw_instance_textured(fb, cam, &inst, texture, default_color);
        } else {
            sprite::draw_instance(fb, cam, &inst, default_color);
        }
    }
}

/// Draws every visible scene object that has a mesh, through a 3D camera,
/// with a z-buffer and a directional light.
pub fn draw_3d(
    fb: &mut Framebuffer,
    zbuf: &mut ZBuffer,
    cam: &Camera3D,
    loaded: &LoadedScene,
    assets: &SceneAssets,
    light_dir: Vec3,
) {
    let view_proj = cam.view_projection();

    for obj in &loaded.objects {
        let Some(go) = loaded.scene.object(obj.entity) else { continue };
        if go.component::<Visible>().is_none() {
            continue;
        }
        let Some(mesh_ref) = go.component::<MeshRef>() else { continue };
        let Some(mesh) = assets.mesh(mesh_ref.mesh_id) else { continue };

        let color = mesh_ref
            .material_id
            .and_then(|id| assets.material(id).map(|m| m.albedo))
            .or(obj.def.color)
            .unwrap_or(Color::WHITE);

        let transform = Mat4::from_pos_rot_scale(
            go.position,
            Mat4::from_euler_xyz(go.rotation.x, go.rotation.y, go.rotation.z),
            go.scale,
        );

        let verts: Vec<lanela_render::mesh3d::Vertex> = mesh
            .vertices
            .iter()
            .map(|v| lanela_render::mesh3d::Vertex { position: v.position, normal: v.normal })
            .collect();
        draw_mesh(fb, zbuf, &verts, &mesh.indices, &transform, &view_proj, color, light_dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanela_math::Rect;

    const SRC: &str = r#"
scene "Test Level"
object "Player" {
  position 100 50 0
  scale 1 1 1
  sprite 1
  visible true
  tag "player"
  tag "hero"
  color 0x6495ED
}
object "Hidden" {
  position 10 10 0
  sprite 1
  visible false
}
"#;

    #[test]
    fn instantiate_binds_components() {
        let loaded = LoadedScene::load_str(SRC).unwrap();
        assert_eq!(loaded.name, "Test Level");
        assert_eq!(loaded.objects.len(), 2);

        let player = loaded.find("Player").unwrap();
        let go = loaded.object(player).unwrap();
        assert_eq!(go.position, Vec3::new(100.0, 50.0, 0.0));
        assert_eq!(go.component::<Name>().unwrap().0, "Player");
        let tags = go.component::<Tags>().unwrap();
        assert!(tags.has("player") && tags.has("hero"));
        assert!(go.component::<Visible>().is_some());
        let sprite_ref = go.component::<SpriteRef>().unwrap();
        assert_eq!(sprite_ref.sprite_id, 1);
        assert_eq!(sprite_ref.tint, Color::from_hex(0x6495ED));

        // Hidden objects get no Visible component.
        let hidden = loaded.find("Hidden").unwrap();
        assert!(loaded.object(hidden).unwrap().component::<Visible>().is_none());
    }

    #[test]
    fn find_by_tag() {
        let loaded = LoadedScene::load_str(SRC).unwrap();
        let heroes = loaded.find_by_tag("hero");
        assert_eq!(heroes.len(), 1);
        assert_eq!(heroes[0].def.name, "Player");
        assert!(loaded.find_by_tag("nobody").is_empty());
    }

    #[test]
    fn draw_2d_paints_visible_sprites_only() {
        let mut assets = SceneAssets::new();
        assets.add_sprite(
            1,
            Sprite { id: 1, size: Vec2::splat(10.0), pivot: Vec2::splat(0.5), uv: Rect::ZERO },
        );

        let loaded = LoadedScene::load_str(SRC).unwrap();
        // Center the camera on the player so it lands mid-frame.
        let mut cam = Camera2D::new();
        cam.viewport_width = 200.0;
        cam.viewport_height = 200.0;
        cam.position = Vec2::new(100.0, 50.0);

        let mut fb = Framebuffer::new(200, 200);
        draw_2d(&mut fb, &cam, &loaded, &assets, Color::WHITE);

        // Player sits at the camera center -> screen (100, 100), tinted
        // cornflower blue.
        let c = fb.get_pixel(100, 100).unwrap();
        assert!((c.r - 0x64 as f32 / 255.0).abs() < 0.01);
        // The hidden object at world (10,10) maps to screen (10, 60) and must
        // not be drawn.
        assert_eq!(fb.get_pixel(10, 60), Some(Color::TRANSPARENT));
    }

    #[test]
    fn draw_2d_uses_placeholder_for_missing_assets() {
        let loaded = LoadedScene::load_str(SRC).unwrap();
        let cam = Camera2D::new(); // centered at origin, 800x600
        let mut fb = Framebuffer::new(800, 600);
        let assets = SceneAssets::new(); // empty: sprite 1 is missing
        draw_2d(&mut fb, &cam, &loaded, &assets, Color::WHITE);
        // Player at world (100,50) -> screen (500, 350) with 16x16 placeholder.
        assert_eq!(fb.get_pixel(500, 350).unwrap().a, 1.0);
    }

    #[test]
    fn draw_2d_samples_registered_texture() {
        let mut assets = SceneAssets::new();
        assets.add_sprite(
            1,
            Sprite { id: 1, size: Vec2::splat(10.0), pivot: Vec2::splat(0.5), uv: Rect::ZERO },
        );
        // 2x1 texture: red left, blue right. No scene color -> white tint.
        assets.add_texture(
            1,
            Texture::from_pixels(2, 1, vec![Color::RED, Color::BLUE]).unwrap(),
        );

        let loaded = LoadedScene::load_str(
            r#"scene "T" object "P" { position 100 50 0 sprite 1 visible true }"#,
        )
        .unwrap();
        let mut cam = Camera2D::new();
        cam.viewport_width = 200.0;
        cam.viewport_height = 200.0;
        cam.position = Vec2::new(100.0, 50.0);

        let mut fb = Framebuffer::new(200, 200);
        draw_2d(&mut fb, &cam, &loaded, &assets, Color::WHITE);
        // Player at screen (100,100), 10x10 sprite: texel halves split at x=100.
        assert_eq!(fb.get_pixel(97, 100), Some(Color::RED));
        assert_eq!(fb.get_pixel(103, 100), Some(Color::BLUE));
    }

    #[test]
    fn draw_3d_paints_meshes() {
        let mut assets = SceneAssets::new();
        assets.add_mesh(1, Mesh::cube());
        assets.add_material(1, Material::new(Color::RED));

        let src = r#"
scene "3D"
object "Box" { position 0 0 0 mesh 1 material 1 scale 2 2 2 }
"#;
        let loaded = LoadedScene::load_str(src).unwrap();

        let mut cam = Camera3D::new();
        cam.aspect = 1.0;
        cam.position = Vec3::new(0.0, 0.0, 5.0);
        cam.look_at(cam.position, Vec3::ZERO, Vec3::Y);

        let mut fb = Framebuffer::new(64, 64);
        let mut zbuf = ZBuffer::new(64, 64);
        draw_3d(&mut fb, &mut zbuf, &cam, &loaded, &assets, Vec3::new(0.5, 0.5, 1.0));

        // The cube covers the screen center.
        let c = fb.get_pixel(32, 32).unwrap();
        assert!(c.r > 0.2 && c.g < 0.1 && c.b < 0.1, "expected red-ish, got {:?}", c);
    }

    #[test]
    fn to_scene_file_unmutated_matches_parsed_file() {
        let loaded = LoadedScene::load_str(SRC).unwrap();
        let back = loaded.to_scene_file();
        assert_eq!(back, crate::parse::parse(SRC).unwrap());
    }

    #[test]
    fn save_file_reflects_runtime_mutations() {
        use lanela_core::entity::Visible as VisibleComp;
        let mut loaded = LoadedScene::load_str(SRC).unwrap();
        let player = loaded.find("Player").unwrap().entity;
        {
            let go = loaded.scene.object_mut(player).unwrap();
            go.position = Vec3::new(111.0, 222.0, 0.0);
            go.rotation.z = 0.5;
            go.add_component(Tags(vec!["moved".into()]));
            go.remove_component::<VisibleComp>();
        }
        let file = loaded.to_scene_file();
        let p = &file.objects[0];
        assert_eq!(p.position, Vec3::new(111.0, 222.0, 0.0));
        assert_eq!(p.rotation.z, 0.5);
        assert_eq!(p.tags, vec!["moved"]);
        assert!(!p.visible);
        assert_eq!(p.sprite, Some(1));
        assert_eq!(p.color, Some(Color::from_hex(0x6495ED)));

        // Saved and reloaded, the mutated scene comes back equal.
        let dir = std::env::temp_dir().join("lanela_scene_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("mutated.lnl");
        loaded.save_file(&path).unwrap();
        let reloaded = LoadedScene::load_file(&path).unwrap();
        assert_eq!(reloaded.to_scene_file(), file);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn load_file_roundtrips_through_write() {
        let mut file = SceneFile::default();
        file.name = "Disk".into();
        file.objects.push(ObjectDef::new("A").with_position(1.0, 2.0, 3.0));
        let dir = std::env::temp_dir().join("lanela_scene_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("scene.lnl");
        std::fs::write(&path, crate::write::write(&file)).unwrap();

        let loaded = LoadedScene::load_file(&path).unwrap();
        assert_eq!(loaded.name, "Disk");
        assert_eq!(loaded.find("A").unwrap().def.position, Vec3::new(1.0, 2.0, 3.0));
        std::fs::remove_file(&path).ok();
    }
}