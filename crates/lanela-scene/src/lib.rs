//! `.lnl` scene file format for lanela.
//!
//! A simple, human-readable text format:
//!
//! ```text
//! # comment
//! scene "My Scene"
//!
//! object "Player" {
//!   position 0 1 0
//!   rotation 0 0 0
//!   scale 1 1 1
//!   sprite 42
//!   visible true
//!   tag "player"
//!   color 0x6495ED
//! }
//! ```
//!
//! Beyond parsing and writing, [`runtime`] instantiates scene files into live
//! game entities and draws them with the 2D/3D renderers. Loaded scenes can
//! be converted back with `LoadedScene::to_scene_file` / `save_file`, so
//! parse → mutate → write → parse roundtrips every property; the C ABI
//! exposes the same surface (including RGBA colors and write-back).

pub mod parse;
pub mod runtime;
pub mod scene;
pub mod write;

pub use parse::{parse, ParseError};
pub use runtime::{LoadedScene, SceneAssets, SceneLoadError};
pub use scene::{ObjectDef, SceneFile};
pub use write::write;
