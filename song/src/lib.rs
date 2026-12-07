//! The bard's music (systems/MUSIC.md): every song the bard keeps up is a part of ONE
//! improvised piece. `Music` is `data/music.json`, checked; `Weaver` composes and plays
//! it, sample by sample, with its own synthesizer. No window, no sound device: the game
//! and the listening page both feed its samples to theirs.

pub mod data;
pub mod dsp;
pub mod measure;
pub mod mixer;
pub mod patch;
pub mod piece;
pub mod rng;
pub mod theory;
pub mod voice;
pub mod weaver;

pub use data::{Gesture, Lane, Music, Style, LANES, STYLES};
pub use piece::{Part, PartNote, Piece};
pub use weaver::{Event, Note, Weaver};
