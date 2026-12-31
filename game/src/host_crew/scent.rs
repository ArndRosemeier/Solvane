//! A crew that `scents`: beasts that share a hole and live each by itself. Nobody warns anybody
//! there and nobody is missed. Where blood is spilt, whoever's it is, the next of them smells it
//! after a while, says so from afar and comes to feed, alone. While it feeds its head is down.
use super::{Band, CrewWord, Task, Walk};
use crate::host::{Host, Pos, UnitId};
use solvane_base::flat;
use std::collections::BTreeSet;

/// Blood a storey above or below their ways (m) is somebody else's.
const STOREY_M: f32 = 8.0;

#[derive(Default)]
pub(super) struct Scent {
    /// Bodies whose blood counts no more, because one has come for it or will.
    known: BTreeSet<UnitId>,
    /// Where it was spilt last, and since when.
    fresh: Option<(Pos, f32)>,
}

impl Walk {
    /// Whether it stands over a body: `due` before `until` marks that it got there.
    pub(super) fn feeds(&self) -> bool {
        self.task == Task::Blood && self.due < self.until
    }
}

impl Host {
    pub(super) fn crew_scents(&mut self, band: &mut Band, now: f32) {
        self.blood_flows(band, now);
        let ai = &self.rules.ai.crew;
        let Some((at, since)) = band.scent.fresh else { return };
        if now - since < ai.scent_s || band.alarm.is_some() || band.leaving.is_some() {
            return;
        }
        if now - since > ai.scent_lasts_s {
            band.scent.fresh = None;
            return;
        }
        let pairs: Vec<Vec<UnitId>> = (0..band.walks.len()).map(|i| self.crew_units(band, Some(i))).collect();
        let busy = |u: &UnitId| self.fight.unit(*u).engaged() || self.fight.unit(*u).charmed() || self.mobs[u].returning;
        // One at a time: whoever fights, or is on its way to a body, comes first.
        let waits = |(i, units): (usize, &Vec<UnitId>)| !units.is_empty() && (band.walks[i].task == Task::Blood || units.iter().any(busy));
        if pairs.iter().enumerate().any(waits) {
            return;
        }
        let free = |i: &usize| !pairs[*i].is_empty() && matches!(band.walks[*i].task, Task::Rest | Task::Round);
        let Some(next) = (0..pairs.len()).find(free) else { return };
        band.scent.fresh = None;
        let to = band.net.nearest(at);
        let from = band.net.points[to];
        let then = if flat::dist(from, at) > 1.5 && self.fight.open_between(from, at) { vec![at] } else { vec![] };
        self.send_pair(band, next, Task::Blood, to, then);
        self.crew_says(pairs[next][0], CrewWord::Scents);
    }

    /// Blood that nobody of them has noticed yet: their own, and that of everybody who falls near
    /// one of their ways.
    fn blood_flows(&self, band: &mut Band, now: f32) {
        let ai = &self.rules.ai.crew;
        let lies = |u: &UnitId| self.mobs.get(u).is_some_and(|m| m.dead_since.is_some() && !m.gone());
        band.scent.known.retain(|u| lies(u));
        let near = |at: Pos| band.net.points.iter().any(|p| flat::dist(*p, at) <= ai.scent_m && (p[1] - at[1]).abs() <= STOREY_M);
        let all = self.awake_camps.iter().filter_map(|c| self.camp_mobs.get(c)).flatten();
        for u in all.filter(|u| lies(u)) {
            let at = self.mobs[u].feet;
            if near(at) && band.scent.known.insert(*u) {
                band.scent.fresh = Some((at, now));
            }
        }
    }

    /// It has come to the body. How long it stays with its head down (s).
    pub(super) fn crew_feeds(&mut self, band: &mut Band, by: UnitId, now: f32) -> f32 {
        let (at, ai) = (self.mobs[&by].feet, &self.rules.ai.crew);
        let stays = ai.feeds_s;
        for b in band.bodies.values_mut().filter(|b| flat::dist(at, b.at) < 4.0) {
            (b.found, b.until) = (true, now + stays);
        }
        self.crew_says(by, CrewWord::Feeds);
        stays
    }
}
