//! A player's view of the server's world: the units in sight, each shown
//! smoothly between updates, their state, the events that reached them and
//! their private data. The game draws from this; it never ticks the world.

use crate::game::{ClientId, Game, UnitId};
use crate::motion::{Motion, Smoothed};
use crate::protocol::{self, Datagram, Down, Up, PROTO, VOICE_MAX};
use crate::transport::{Heard, Link};
use crate::wire::WireError;
use std::collections::BTreeMap;

/// A unit as this player sees it.
pub struct Unit<G: Game> {
    pub info: G::Info,
    pub state: G::State,
    pub motion: Smoothed,
    /// The tick of the last position applied (an older datagram is ignored).
    last_tick: u64,
}

/// What changed in the view, in the order it happened (for a game that
/// keeps its own copy of the world beside the view).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// A unit came into sight (or came back as another life of its id).
    Enter(UnitId),
    /// A unit went out of sight, or out of the world.
    Leave(UnitId),
    /// A unit's state changed.
    State(UnitId),
}

/// How the connection stands.
#[derive(Clone, Debug, PartialEq)]
pub enum Standing {
    /// Hello sent, no answer yet.
    Joining,
    /// In the world.
    In { client: ClientId, hz: f32 },
    /// Refused or closed, with why.
    Out(String),
}

pub struct View<G: Game, L: Link> {
    link: L,
    pub standing: Standing,
    /// This player's own unit (moved by the game, not by updates).
    pub you: Option<UnitId>,
    units: BTreeMap<UnitId, Unit<G>>,
    changes: Vec<Change>,
    events: Vec<G::Event>,
    private: Option<G::Private>,
    shared: Option<G::Shared>,
    tick: u64,
    /// The datagrams taken in, as an ack carries them, and whether one
    /// arrived since the last ack.
    heard: Option<(u64, u64)>,
    ack_due: bool,
    voices: Vec<(UnitId, Vec<u8>)>,
}

impl<G: Game, L: Link> View<G, L> {
    /// Joins over `link` as `name`, bringing `character`, from a game of version `build`.
    pub fn join(mut link: L, build: &str, name: &str, character: G::Character) -> Self {
        let hello = Up::<G>::Hello {
            proto: PROTO,
            build: build.to_string(),
            name: name.to_string(),
            character,
        };
        link.send(hello.to_bytes());
        View {
            link,
            standing: Standing::Joining,
            you: None,
            units: BTreeMap::new(),
            changes: vec![],
            events: vec![],
            private: None,
            shared: None,
            tick: 0,
            heard: None,
            ack_due: false,
            voices: vec![],
        }
    }

    /// Sends what the player wants.
    pub fn act(&mut self, intent: G::Intent) {
        if matches!(self.standing, Standing::In { .. }) {
            self.link.send(Up::<G>::Intent(intent).to_bytes());
        }
    }

    /// Sends a piece of what the player says (at most [`VOICE_MAX`] bytes) to
    /// everyone else in the world. It may be lost.
    pub fn say(&mut self, piece: Vec<u8>) {
        debug_assert!(!piece.is_empty() && piece.len() <= VOICE_MAX);
        if matches!(self.standing, Standing::In { .. }) {
            self.link.datagram(Up::<G>::Voice(piece).to_bytes());
        }
    }

    /// What the others said since the last call: whose unit, and the piece.
    pub fn take_voices(&mut self) -> Vec<(UnitId, Vec<u8>)> {
        std::mem::take(&mut self.voices)
    }

    /// Leaves the world.
    pub fn leave(&mut self) {
        self.link.send(Up::<G>::Bye.to_bytes());
        self.standing = Standing::Out("You left.".into());
    }

    /// Takes in what arrived, and lets `dt` seconds pass for the smoothing.
    /// Bad data from the server ends the connection with its reason.
    pub fn poll(&mut self, dt: f32) -> Result<(), WireError> {
        for h in self.link.poll() {
            let r = match h {
                Heard::Reliable(b) => self.reliable(&b),
                Heard::Datagram(b) => self.datagram(&b),
                Heard::Closed => {
                    if !matches!(self.standing, Standing::Out(_)) {
                        let why = self.link.why_closed();
                        self.standing = Standing::Out(
                            why.unwrap_or_else(|| "The server closed the connection.".into()),
                        );
                    }
                    Ok(())
                }
            };
            if let Err(e) = r {
                self.standing = Standing::Out(e.to_string());
                return Err(e);
            }
        }
        if let Some((tick, mask)) = self.heard.filter(|_| self.ack_due) {
            self.ack_due = false;
            self.link.send(Up::<G>::Ack { tick, mask }.to_bytes());
        }
        for u in self.units.values_mut() {
            u.motion.advance(dt);
        }
        Ok(())
    }

    fn reliable(&mut self, b: &[u8]) -> Result<(), WireError> {
        let (tick, items) = protocol::read_reliable::<G>(b)?;
        self.tick = self.tick.max(tick);
        for d in items {
            match d {
                Down::Welcome { client, hz } => self.standing = Standing::In { client, hz },
                Down::Refused { reason } => self.standing = Standing::Out(reason),
                Down::You { unit } => self.you = Some(unit),
                Down::Enter {
                    unit,
                    info,
                    state,
                    motion,
                } => {
                    self.units.insert(
                        unit,
                        Unit {
                            info,
                            state,
                            motion: Smoothed::new(motion),
                            last_tick: tick,
                        },
                    );
                    self.changes.push(Change::Enter(unit));
                }
                Down::Leave { unit } => {
                    if self.units.remove(&unit).is_some() {
                        self.changes.push(Change::Leave(unit));
                    }
                }
                Down::State { unit, state } => {
                    if let Some(u) = self.units.get_mut(&unit) {
                        u.state = state;
                        self.changes.push(Change::State(unit));
                    }
                }
                Down::Event(e) => self.events.push(e),
                Down::Private(p) => self.private = Some(p),
                Down::Shared(s) => self.shared = Some(s),
            }
        }
        Ok(())
    }

    /// Notes a datagram's tick for the next ack (see `Up::Ack`).
    fn note(&mut self, tick: u64) {
        self.ack_due = true;
        let Some((newest, mask)) = self.heard else {
            self.heard = Some((tick, 0));
            return;
        };
        self.heard = Some(match tick.cmp(&newest) {
            std::cmp::Ordering::Greater => {
                // The old newest becomes bit `shift - 1`, older ones move up.
                let shift = tick - newest;
                let mask = match shift {
                    1..=63 => (mask << shift) | (1 << (shift - 1)),
                    64 => 1 << 63,
                    _ => 0,
                };
                (tick, mask)
            }
            std::cmp::Ordering::Less if newest - tick <= 64 => {
                (newest, mask | 1 << (newest - tick - 1))
            }
            _ => (newest, mask),
        });
    }

    fn datagram(&mut self, b: &[u8]) -> Result<(), WireError> {
        let (number, tick, list) = match protocol::read_datagram(b)? {
            Datagram::Voice(unit, piece) => {
                if self.voices.len() < crate::server::VOICES_KEPT {
                    self.voices.push((unit, piece));
                }
                return Ok(());
            }
            Datagram::Positions {
                number,
                tick,
                units,
            } => (number, tick, units),
        };
        self.note(number);
        self.tick = self.tick.max(tick);
        for (unit, m) in list {
            if let Some(u) = self.units.get_mut(&unit).filter(|u| tick >= u.last_tick) {
                u.motion.update(m);
                u.last_tick = tick;
            }
        }
        Ok(())
    }

    /// The units in sight.
    pub fn units(&self) -> impl Iterator<Item = (UnitId, &Unit<G>)> {
        self.units.iter().map(|(id, u)| (*id, u))
    }

    pub fn unit(&self, id: UnitId) -> Option<&Unit<G>> {
        self.units.get(&id)
    }

    /// Where a unit is drawn now, and which way it faces.
    pub fn shown(&self, id: UnitId) -> Option<([f32; 3], f32)> {
        self.units.get(&id).map(|u| u.motion.shown())
    }

    /// The last position update of a unit, as sent.
    pub fn last_motion(&self, id: UnitId) -> Option<Motion> {
        self.units.get(&id).map(|u| *u.motion.last())
    }

    /// What changed since the last call, in order.
    pub fn take_changes(&mut self) -> Vec<Change> {
        std::mem::take(&mut self.changes)
    }

    /// The events since the last call, in order.
    pub fn take_events(&mut self) -> Vec<G::Event> {
        std::mem::take(&mut self.events)
    }

    pub fn shared(&self) -> Option<&G::Shared> {
        self.shared.as_ref()
    }

    pub fn private(&self) -> Option<&G::Private> {
        self.private.as_ref()
    }

    /// The server tick of the newest packet heard (reliable or positions).
    pub fn tick(&self) -> u64 {
        self.tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::acked;
    use crate::transport::memory;

    struct Nothing;
    impl Game for Nothing {
        type Character = String;
        type Intent = String;
        type Info = String;
        type State = String;
        type Event = String;
        type Private = String;
        type Shared = String;
    }

    #[test]
    fn an_ack_covers_exactly_the_datagrams_that_arrived() {
        let net = memory::network();
        let mut v = View::<Nothing, _>::join(net.connect(), "x", "x", String::new());
        let arrived = [4u64, 12, 8, 80, 140, 100, 77];
        for t in arrived {
            v.note(t);
        }
        let (tick, mask) = v.heard.unwrap();
        assert_eq!(tick, 140);
        for sent in 1..=150 {
            // 4, 12 and 8 are more than 64 ticks behind 140: no longer covered.
            let want = [80, 140, 100, 77].contains(&sent);
            assert_eq!(acked(tick, mask, sent), want, "tick {sent}");
        }
    }
}
