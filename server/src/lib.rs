//! Solvane's game server: one world, ticked in one place, and each player
//! sent only what is near them, at a low rate, guessed ahead and packed
//! small (the plan: <https://claude.ai/artifact/4Xe7xb6nHgYx6rerWK5RBd>).
//!
//! It is a fresh start beside the co-op that ships today (`coop/`,
//! `game/src/coop.rs`, `game/src/host_net.rs`), which it does not touch and
//! does not use. Nothing in the game uses it yet; `SOLVANE_CHANGES.md` beside
//! this crate lists what Solvane must change to run on it.
//!
//! - [`Simulation`]: the world the server ticks (the game fills it in).
//! - [`Server`]: ticks it and sends each player their share.
//! - [`View`]: a player's side: the units in sight, shown smoothly.
//! - [`transport`]: how the bytes travel ([`transport::memory`] in one process).
//!
//! Standard library only, and no Engine: the same server runs in a thread of
//! the game and as its own program on another machine.

pub mod client;
pub mod game;
pub mod interest;
pub mod motion;
pub mod protocol;
pub mod server;
pub mod transport;
pub mod wire;

pub use client::{Change, Standing, View};
pub use game::{ClientId, Game, Live, Reach, Simulation, UnitId};
pub use interest::Rates;
pub use motion::{Drift, Motion};
pub use server::{Server, Settings, TickStats};
pub use wire::{Reader, Wire, WireError, Writer};
