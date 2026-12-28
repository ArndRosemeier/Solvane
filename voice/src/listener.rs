//! From pieces that come late, twice, out of order or never, to sound.

use crate::{loudness, FIRST, FRAME, HEAD, LAST, PIECE_MAX, RATE};
use opus_pure::OpusDecoder;
use std::collections::BTreeMap;

/// Pieces gathered before the first is played: what the network may be late
/// by. It grows when it was not enough and shrinks after calm sentences.
const HOLD: std::ops::RangeInclusive<usize> = 3..=10;
/// More than this over the hold, and the sound lags behind the speaker: quiet
/// pieces are left out until it does not.
const BEHIND: usize = 3;
/// Pieces made up in a row before the voice is taken to have ended.
const MADE_UP: u32 = 6;
/// Pieces kept at most: a second.
const KEPT: usize = 50;
/// A number this far off is no late piece but another count.
const ANOTHER_COUNT: i64 = 500;
/// A piece quieter than this can be left out unnoticed.
const QUIET: f32 = 0.004;

pub(crate) struct Piece {
    last: bool,
    opus: Vec<u8>,
}

/// Puts one friend's voice together again.
pub struct Listener {
    opus: OpusDecoder,
    /// By number, counted on past 65,535.
    pub(crate) waiting: BTreeMap<i64, Piece>,
    /// The next piece to play, while a voice plays.
    next: Option<i64>,
    /// The newest number seen, and the last one played.
    newest: Option<i64>,
    played: i64,
    pub(crate) hold: usize,
    /// Pieces' time spent waiting for the hold to fill.
    held: usize,
    made_up: u32,
    /// Whether this sentence had to wait for a piece.
    stumbled: bool,
    sound: Vec<f32>,
    at: usize,
}

impl Listener {
    pub fn new() -> Result<Self, String> {
        Ok(Listener {
            opus: OpusDecoder::new(RATE as i32, 1)
                .map_err(|e| format!("the voice decoder did not start: {e}"))?,
            waiting: BTreeMap::new(),
            next: None,
            newest: None,
            played: -1,
            hold: *HOLD.start(),
            held: 0,
            made_up: 0,
            stumbled: false,
            sound: vec![0.0; FRAME],
            at: FRAME,
        })
    }

    /// A piece that arrived. One that makes no sense is left out: it comes
    /// from another machine.
    pub fn take(&mut self, piece: &[u8]) {
        if piece.len() <= HEAD || piece.len() > PIECE_MAX {
            return;
        }
        let number = u16::from_le_bytes([piece[0], piece[1]]);
        let flags = piece[2];
        let mut at = match self.newest {
            None => i64::from(number),
            Some(n) => n + i64::from(number.wrapping_sub(n as u16) as i16),
        };
        // Their game started anew: no first piece comes a second late.
        let anew = flags & FIRST != 0 && at + (KEPT as i64) < self.played;
        if anew || self.newest.is_some_and(|n| (at - n).abs() > ANOTHER_COUNT) {
            self.waiting.clear();
            self.next = None;
            at = i64::from(number) + (self.played / 65_536 + 2) * 65_536;
            self.newest = Some(at);
            self.played = at - 1;
        }
        self.newest = Some(self.newest.map_or(at, |n| n.max(at)));
        if self.played >= 0 && at <= self.played {
            // Too late: its time was filled with something made up.
            self.stumbled |= self.next.is_some();
            return;
        }
        if self.waiting.len() < KEPT {
            self.waiting.insert(
                at,
                Piece {
                    last: flags & LAST != 0,
                    opus: piece[HEAD..].to_vec(),
                },
            );
        }
    }

    /// Whether a voice is heard now.
    pub fn speaking(&self) -> bool {
        self.next.is_some()
    }

    /// How loud the voice is now, 0 to 1.
    pub fn level(&self) -> f32 {
        (loudness(&self.sound) * 4.0).min(1.0)
    }

    /// The next samples, mono; silence while nobody speaks. Call it at the
    /// pace they are played.
    pub fn fill(&mut self, out: &mut [f32]) {
        for s in out {
            if self.at == self.sound.len() {
                self.advance();
                self.at = 0;
            }
            *s = self.sound[self.at];
            self.at += 1;
        }
    }

    /// Makes the next 20 ms.
    fn advance(&mut self) {
        if self.next.is_none() && !self.ready() {
            self.sound.fill(0.0);
            return;
        }
        let Some((&first, _)) = self.waiting.first_key_value() else {
            return self.missing(None);
        };
        let next = *self.next.get_or_insert(first);
        if first != next {
            return self.missing(Some(first));
        }
        self.play(next);
        // Behind the speaker: leave out what nobody misses.
        while self.waiting.len() > self.hold + BEHIND && self.next.is_some() {
            let far_behind = self.waiting.len() > self.hold + 3 * BEHIND;
            if loudness(&self.sound) > QUIET && !far_behind {
                break;
            }
            let Some(&first) = self.waiting.keys().next() else {
                break;
            };
            self.play(first);
        }
    }

    /// Whether enough has come to start.
    fn ready(&mut self) -> bool {
        if self.waiting.is_empty() {
            self.held = 0;
            return false;
        }
        self.held += 1;
        let whole = self.waiting.values().any(|p| p.last);
        whole || self.waiting.len() >= self.hold || self.held > self.hold
    }

    fn play(&mut self, number: i64) {
        let Some(piece) = self.waiting.remove(&number) else {
            return;
        };
        if self.opus.decode(&piece.opus, FRAME, &mut self.sound).ok() != Some(FRAME) {
            // Damaged, or not Opus at all.
            self.sound.fill(0.0);
        }
        self.played = number;
        self.made_up = 0;
        self.next = Some(number + 1);
        if piece.last {
            self.end();
        }
    }

    /// The piece due is not there. `later`: one after it is, so it is lost;
    /// otherwise it may only be late, and the voice waits for it.
    fn missing(&mut self, later: Option<i64>) {
        self.made_up += 1;
        let next = self.next.unwrap_or(self.played + 1);
        let follows = later
            .filter(|l| *l == next + 1)
            .and_then(|l| self.waiting.get(&l));
        let made = match follows {
            // The next one carries a rough copy of it.
            Some(p) => self.opus.decode_fec(&p.opus, FRAME, &mut self.sound),
            None => self.opus.decode(&[], FRAME, &mut self.sound),
        };
        if made.ok() != Some(FRAME) {
            self.sound.fill(0.0);
        }
        if later.is_some() {
            self.played = next;
            self.next = Some(next + 1);
        } else {
            self.stumbled = true;
        }
        if self.made_up > MADE_UP {
            for (i, s) in self.sound.iter_mut().enumerate() {
                *s *= 1.0 - i as f32 / FRAME as f32;
            }
            self.end();
        }
    }

    /// The sentence is over.
    fn end(&mut self) {
        self.next = None;
        self.held = 0;
        self.made_up = 0;
        let hold = if self.stumbled {
            self.hold + 2
        } else {
            self.hold - 1
        };
        self.hold = hold.clamp(*HOLD.start(), *HOLD.end());
        self.stumbled = false;
    }
}
