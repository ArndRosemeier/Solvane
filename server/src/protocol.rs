//! The messages between a client and the server, and how they are packed.
//!
//! Two channels: **reliable** (arrives, in order: joining, units coming into
//! and out of view, state changes, events, private data) and **datagrams**
//! (may be lost: positions, where the newest wins, and what players say into
//! their microphones). One reliable packet and at most one datagram of
//! positions per player per tick, and nothing when nothing changed. A voice is
//! passed on the moment it is heard ([`VOICE_MAX`]).

use crate::game::{ClientId, Game, UnitId};
use crate::motion::Motion;
use crate::wire::{Reader, Wire, WireError, Writer};

/// The protocol's version: a client and a server of different versions refuse each other.
pub const PROTO: u32 = 2;
/// The largest packet read, bytes.
pub const MAX_PACKET: usize = 1 << 20;
/// Positions are written relative to a point on this grid near the player, metres.
pub const ANCHOR_M: f32 = 64.0;

/// A positions datagram stays under this many bytes, so it crosses the
/// internet whole (a link carries about 1,200 bytes of UDP without cutting
/// it up); more units go in more datagrams.
pub const DATAGRAM_MAX: usize = 1100;

/// The largest piece of a voice, bytes. The server never looks inside: what
/// it holds is between the players' games.
pub const VOICE_MAX: usize = 400;

/// The first byte of a datagram to a client: what the rest is.
const POSITIONS: u8 = 0;
const VOICE: u8 = 1;

/// Client to server (reliable, but for `Voice`).
pub enum Up<G: Game> {
    Hello {
        proto: u32,
        build: String,
        name: String,
        character: G::Character,
    },
    Intent(G::Intent),
    Bye,
    /// The positions datagrams the client took in, by their number (not the
    /// tick: one tick may need several): the newest in `tick`, and bit `i`
    /// of `mask` for number `tick - 1 - i`. The server then knows what the
    /// client shows, and sends again what was lost.
    Ack {
        tick: u64,
        mask: u64,
    },
    /// A piece of what the player says, as a datagram: for everyone else in
    /// the world, at once.
    Voice(Vec<u8>),
}

/// Server to client, inside a reliable packet.
pub enum Down<G: Game> {
    Welcome {
        client: ClientId,
        hz: f32,
    },
    Refused {
        reason: String,
    },
    /// This unit is yours.
    You {
        unit: UnitId,
    },
    Enter {
        unit: UnitId,
        info: G::Info,
        state: G::State,
        motion: Motion,
    },
    Leave {
        unit: UnitId,
    },
    State {
        unit: UnitId,
        state: G::State,
    },
    Event(G::Event),
    Private(G::Private),
    Shared(G::Shared),
}

impl<G: Game> Up<G> {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        match self {
            Up::Hello {
                proto,
                build,
                name,
                character,
            } => {
                w.u8(1);
                w.varint(u64::from(*proto));
                w.str(build);
                w.str(name);
                character.put(&mut w);
            }
            Up::Intent(i) => {
                w.u8(2);
                i.put(&mut w);
            }
            Up::Bye => w.u8(3),
            Up::Ack { tick, mask } => {
                w.u8(4);
                w.varint(*tick);
                w.varint(*mask);
            }
            Up::Voice(piece) => {
                w.u8(5);
                w.raw(piece);
            }
        }
        w.into_bytes()
    }

    /// The voice in a message, if it is a piece of one: read without the rest
    /// of the game's data, between two ticks.
    pub(crate) fn voice(b: &[u8]) -> Option<Vec<u8>> {
        let mut r = Reader::new(b);
        (r.u8() == Ok(5)).then(|| voice(&mut r).ok()).flatten()
    }

    pub fn from_bytes(b: &[u8]) -> Result<Self, WireError> {
        if b.len() > MAX_PACKET {
            return Err(WireError("packet too large"));
        }
        let mut r = Reader::new(b);
        let up = match r.u8()? {
            1 => Up::Hello {
                proto: r.take()?,
                build: r.str(64)?,
                name: r.str(64)?,
                character: r.take()?,
            },
            2 => Up::Intent(r.take()?),
            3 => Up::Bye,
            4 => Up::Ack {
                tick: r.varint()?,
                mask: r.varint()?,
            },
            5 => Up::Voice(voice(&mut r)?),
            _ => return Err(WireError("unknown message")),
        };
        r.finish()?;
        Ok(up)
    }
}

impl<G: Game> Down<G> {
    pub fn put(&self, w: &mut Writer) {
        match self {
            Down::Welcome { client, hz } => {
                w.u8(1);
                client.put(w);
                w.f32(*hz);
            }
            Down::Refused { reason } => {
                w.u8(2);
                w.str(reason);
            }
            Down::You { unit } => {
                w.u8(3);
                unit.put(w);
            }
            Down::Enter {
                unit,
                info,
                state,
                motion,
            } => {
                w.u8(4);
                unit.put(w);
                info.put(w);
                state.put(w);
                motion.put(w);
            }
            Down::Leave { unit } => {
                w.u8(5);
                unit.put(w);
            }
            Down::State { unit, state } => {
                w.u8(6);
                unit.put(w);
                state.put(w);
            }
            Down::Event(e) => {
                w.u8(7);
                e.put(w);
            }
            Down::Private(p) => {
                w.u8(8);
                p.put(w);
            }
            Down::Shared(s) => {
                w.u8(9);
                s.put(w);
            }
        }
    }

    pub fn take(r: &mut Reader) -> Result<Self, WireError> {
        Ok(match r.u8()? {
            1 => Down::Welcome {
                client: r.take()?,
                hz: r.f32()?,
            },
            2 => Down::Refused {
                reason: r.str(512)?,
            },
            3 => Down::You { unit: r.take()? },
            4 => Down::Enter {
                unit: r.take()?,
                info: r.take()?,
                state: r.take()?,
                motion: r.take()?,
            },
            5 => Down::Leave { unit: r.take()? },
            6 => Down::State {
                unit: r.take()?,
                state: r.take()?,
            },
            7 => Down::Event(r.take()?),
            8 => Down::Private(r.take()?),
            9 => Down::Shared(r.take()?),
            _ => return Err(WireError("unknown message")),
        })
    }
}

/// One tick's reliable messages for one player: `[tick][count][message...]`.
pub fn reliable_packet<G: Game>(tick: u64, items: &[Down<G>]) -> Vec<u8> {
    let mut w = Writer::new();
    w.varint(tick);
    w.varint(items.len() as u64);
    for d in items {
        d.put(&mut w);
    }
    w.into_bytes()
}

pub fn read_reliable<G: Game>(b: &[u8]) -> Result<(u64, Vec<Down<G>>), WireError> {
    if b.len() > MAX_PACKET {
        return Err(WireError("packet too large"));
    }
    let mut r = Reader::new(b);
    let tick = r.varint()?;
    let n = r.count()?;
    let items = (0..n)
        .map(|_| Down::take(&mut r))
        .collect::<Result<_, _>>()?;
    r.finish()?;
    Ok((tick, items))
}

/// The rest of a message as a piece of a voice.
fn voice(r: &mut Reader) -> Result<Vec<u8>, WireError> {
    let piece = r.rest();
    if piece.is_empty() || piece.len() > VOICE_MAX {
        return Err(WireError("a voice of the wrong size"));
    }
    Ok(piece.to_vec())
}

/// The datagram that brings a piece of `speaker`'s voice to a client.
pub fn voice_datagram(speaker: UnitId, piece: &[u8]) -> Vec<u8> {
    let mut w = Writer::new();
    w.u8(VOICE);
    speaker.put(&mut w);
    w.raw(piece);
    w.into_bytes()
}

/// The point positions are written from: `at` on the [`ANCHOR_M`] grid.
pub fn anchor(at: [f32; 3]) -> [f32; 3] {
    at.map(|v| (v / ANCHOR_M).floor() * ANCHOR_M)
}

/// One tick's positions for one player: `[0][number][tick][anchor][count][unit, motion...]`.
pub struct Positions {
    w: Writer,
    anchor: [f32; 3],
    count: u64,
}

impl Positions {
    pub fn new(anchor: [f32; 3]) -> Self {
        Positions {
            w: Writer::new(),
            anchor,
            count: 0,
        }
    }

    pub fn add(&mut self, unit: UnitId, m: &Motion) {
        unit.put(&mut self.w);
        m.put_at(&mut self.w, self.anchor);
        self.count += 1;
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Whether one more unit could take it past [`DATAGRAM_MAX`].
    pub fn full(&self) -> bool {
        self.w.len() + 48 > DATAGRAM_MAX
    }

    /// The datagram: `number` counts this player's datagrams (acks name
    /// it), `tick` orders updates of one unit.
    pub fn finish(self, number: u64, tick: u64) -> Vec<u8> {
        let mut w = Writer::new();
        w.u8(POSITIONS);
        w.varint(number);
        w.varint(tick);
        for a in self.anchor {
            w.f32(a);
        }
        w.varint(self.count);
        let mut out = w.into_bytes();
        out.extend(self.w.into_bytes());
        out
    }
}

/// What a datagram to a client holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Datagram {
    /// Where units are.
    Positions {
        number: u64,
        tick: u64,
        units: Vec<(UnitId, Motion)>,
    },
    /// A piece of what this unit's player says.
    Voice(UnitId, Vec<u8>),
}

pub fn read_datagram(b: &[u8]) -> Result<Datagram, WireError> {
    if b.len() > MAX_PACKET {
        return Err(WireError("packet too large"));
    }
    let mut r = Reader::new(b);
    match r.u8()? {
        POSITIONS => {}
        VOICE => return Ok(Datagram::Voice(r.take()?, voice(&mut r)?)),
        _ => return Err(WireError("unknown datagram")),
    }
    let number = r.varint()?;
    let tick = r.varint()?;
    let anchor = [r.f32()?, r.f32()?, r.f32()?];
    let n = r.count()?;
    let units = (0..n)
        .map(|_| Ok((r.take()?, Motion::take_at(&mut r, anchor)?)))
        .collect::<Result<_, WireError>>()?;
    r.finish()?;
    Ok(Datagram::Positions {
        number,
        tick,
        units,
    })
}
