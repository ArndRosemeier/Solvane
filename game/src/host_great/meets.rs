//! What of the great things is more than one on its way: two that come from two sides, meet and
//! fight (`fights`), and one that breaks up through the ground (`comes_up`).
//!
//! The two walk the same way from its two ends, at one pace and without a stop, so they meet
//! beside whoever it leads past. They are the two sides of a place (host_sides.rs): players are
//! both sides' foes, and whoever struck down one of them is let be by the other. Whoever is left
//! walks on to the far end.

use super::*;
use crate::host::sides::SidePost;
use crate::host::crew::CrewWord;
use crate::host::Event;
use solvane_rules::UnitId;

/// So far from somebody it breaks up through the ground (m), and the least way it still goes then.
const UP_M: [f32; 2] = [75.0, 130.0];
const GOES_ON_M: f32 = 300.0;
/// The ground knocks so long before, this often (s).
const KNOCKS_S: f32 = 7.0;
const KNOCK_S: [f32; 2] = [1.3, 0.55];

/// Something is on its way up through the ground.
pub(super) struct Rising {
    pub asked: Asked,
    pub camps: Vec<Prepared>,
    at: Pos,
    up_at: f32,
    knock_at: f32,
}

impl Rising {
    pub fn new(asked: Asked, camps: Vec<Prepared>, ground: impl Fn(f32, f32) -> f32, now: f32) -> Option<Self> {
        let [x, z] = camps.first()?.camp.at;
        Some(Self { asked, camps, at: [x, ground(x, z), z], up_at: now + KNOCKS_S, knock_at: now })
    }

    /// Whether it breaks through now. Until then the ground knocks, faster and faster.
    pub fn is_up(&mut self, host: &mut Host) -> bool {
        let now = host.time_s();
        if now >= self.up_at {
            return true;
        }
        if now >= self.knock_at {
            let left = ((self.up_at - now) / KNOCKS_S).clamp(0.0, 1.0);
            self.knock_at = now + KNOCK_S[1] + (KNOCK_S[0] - KNOCK_S[1]) * left;
            host.emit(Event::GroundKnocks { at: self.at });
        }
        false
    }
}

impl Host {
    /// Those of camp `c` dig themselves out of the ground where they stand.
    pub(super) fn digs_out(&mut self, c: usize) {
        if self.camp_asleep(c) {
            self.wake_camp(c);
        }
        let moment = self.rules.ai.nests.gets_up.clone();
        let units: Vec<UnitId> = self.camp_mobs.get(&c).into_iter().flatten().copied().collect();
        for unit in units {
            self.fight.give_status(unit, &moment);
            self.crew_says(unit, CrewWord::GetsUp);
        }
    }

    /// Whether `camp` crosses the land: two such fight wherever they meet, whether
    /// somebody hears it or not, and none of them is too good for it.
    pub(in crate::host) fn on_its_way(&self, camp: usize) -> bool {
        self.camps.get(camp).is_some_and(|c| c.crosses)
    }
}

/// How far along `way` it comes nearest to one of `theirs`.
fn abreast(way: &Way, theirs: &[Pos]) -> f32 {
    let off = |s: f32| theirs.iter().map(|p| flat::dist(*p, way.at(s))).fold(f32::INFINITY, f32::min);
    let steps = (way.long() / STRIDE_M) as usize;
    (0..=steps).map(|i| i as f32 * STRIDE_M).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(0.0)
}

/// The part of `way` from `from` to `to` (m along it), with its bends.
fn part(way: &[[f32; 2]], from: f32, to: f32) -> Vec<[f32; 2]> {
    let line = Way::new(way);
    let mut out = vec![line.at(from)];
    let mut gone = 0.0;
    for pair in way.windows(2) {
        gone += flat::dist(pair[0], pair[1]);
        if gone > from + 1.0 && gone < to - 1.0 {
            out.push(pair[1]);
        }
    }
    out.push(line.at(to));
    out
}

/// The way of two that meet beside one of `theirs`: as long before it as after it.
pub(super) fn even(way: &[[f32; 2]], theirs: &[Pos]) -> Vec<[f32; 2]> {
    let line = Way::new(way);
    let mid = abreast(&line, theirs);
    let half = mid.min(line.long() - mid);
    part(way, mid - half, mid + half)
}

/// What is left of a way for somebody who comes up out of the ground on it, not far from one of
/// `theirs` and never near one of `players`.
pub(super) fn from_below(way: &[[f32; 2]], theirs: &[Pos], players: &[Pos], rng: &mut Rng) -> Option<Vec<[f32; 2]>> {
    let line = Way::new(way);
    let off = |s: f32, who: &[Pos]| who.iter().map(|p| flat::dist(*p, line.at(s))).fold(f32::INFINITY, f32::min);
    let last = ((line.long() - GOES_ON_M) / STRIDE_M).max(0.0) as usize;
    let good: Vec<f32> = (0..=last)
        .map(|i| i as f32 * STRIDE_M)
        .filter(|&s| off(s, theirs) <= UP_M[1] && off(s, players) >= UP_M[0])
        .collect();
    let s = *good.get((rng.next_u64() % good.len().max(1) as u64) as usize)?;
    Some(part(way, s, line.long()))
}

/// Makes the two camps of a fight out of one: the second comes the other way.
pub(super) fn against(one: &mut Camp, other: &mut Camp) {
    let place = one.id.clone();
    let names = [one.name.clone(), other.name.clone()];
    // The fight is over when one side is down to its last.
    let may_lose = [one.mobs.len(), other.mobs.len()].map(|n| Some(n as u32));
    for (side, camp) in [one, other].into_iter().enumerate() {
        camp.side = Some(SidePost { place: place.clone(), names: names.clone(), may_lose, clashes: vec![], side, apart: false });
        if let Some(p) = &mut camp.patrol {
            p.pause_s = [0.0; 2];
        }
    }
}
