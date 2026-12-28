//! Party voice, between the microphone and the network and between the network
//! and the ear. It opens no device and no connection: the game does
//! (`game/src/voice_chat.rs`).
//!
//! - [`Speaker`]: the microphone's samples in, pieces to send out. Noise is
//!   taken away, a quiet voice is lifted, silence is not sent.
//! - [`Listener`]: a friend's pieces in, as they come, sound out, at the pace
//!   of the one who listens.
//!
//! A piece is 20 ms of Opus, about 80 bytes: `[number, u16][flags][opus]`.

mod listener;
mod speaker;

pub use listener::Listener;
pub use speaker::{Speaker, Talk};

/// Samples a second, mono.
pub const RATE: u32 = 48_000;
/// Samples in a piece: 20 ms.
pub const FRAME: usize = 960;
/// The largest piece, bytes (the server passes on nothing larger).
pub const PIECE_MAX: usize = 400;

/// The first piece after a silence.
const FIRST: u8 = 1;
/// The last piece before a silence.
const LAST: u8 = 2;
/// Bytes before the Opus data.
const HEAD: usize = 3;

/// How loud samples are: the root of their mean square.
fn loudness(samples: &[f32]) -> f32 {
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len().max(1) as f32).sqrt()
}

#[cfg(test)]
mod tests;
