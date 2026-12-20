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
//! }
//! ```

pub mod parse;
pub mod scene;
pub mod write;

pub use parse::{parse, ParseError};
pub use scene::{ObjectDef, SceneFile};
pub use write::write;
