//! What every Solvane crate would otherwise write again. It sits below the
//! rules and the land, so it knows no game types and draws nothing.

pub mod crater;
pub mod files;
#[cfg(not(feature = "portable"))]
pub mod repo;
pub mod rng;
pub mod standing;
pub mod tide;
pub mod words;

pub use engine_procgen::{angle, ease, flat, srgb};
