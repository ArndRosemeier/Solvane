//! Nests, egg sacs and graves (`nests` in an encounters file, `encounters/crew.rs`; `ai.json`
//! `nests` has the numbers). Each is a camp whose first mob is the thing itself: it stands
//! there, does nothing and can be destroyed from near or far. The others are inside until a
//! visitor comes close or makes a noise. Then they come out, a brood at a time, for as long
//! as it stands and somebody is near.
//!
//! Nothing of this is saved. When the camp sleeps or the game is loaded, whoever lives is
//! inside again, and the dead stay dead like everybody else's.

use super::perception::Quarry;
use super::crew::CrewWord;
use super::{Host, Mob, Pos, UnitId, TICK_HZ};
use solvane_base::flat;
use std::collections::BTreeMap;

/// How often a nest is looked at (ticks): twice a second.
const LOOKS: u64 = TICK_HZ as u64 / 2;

/// One that is awake.
#[derive(Default)]
struct Open {
    /// So many of its broods are out.
    out: usize,
    /// The next may come from then on.
    next: f32,
}

#[derive(Default)]
pub(super) struct Nests(BTreeMap<usize, Open>);

impl Host {
    /// Whether this slot of a nest is out: the thing itself at the density it is made for, and
    /// whoever has come out of it.
    pub(super) fn nest_slot_out(&self, camp: usize, slot: usize) -> bool {
        let Some(part) = self.camps.get(camp).and_then(|c| c.nest.as_ref()) else { return true };
        let there = part.from <= self.crew_density() && !(slot == 0 && self.nest_empty(camp));
        there && (slot == 0 || self.nests.0.get(&camp).is_some_and(|open| part.brood[slot - 1] < open.out))
    }

    /// Somebody lay there and got up, or was struck down since: nothing is left to see.
    fn nest_empty(&self, camp: usize) -> bool {
        let c = &self.camps[camp];
        c.nest.as_ref().is_some_and(|n| n.gets_up)
            && (self.nests.0.get(&camp).is_some_and(|o| o.out > 0) || self.dead_timers.contains_key(&(c.id.clone(), 1)))
    }

    /// The thing itself, while it stands.
    fn nest_stands(&self, camp: usize) -> Option<&Mob> {
        let units = self.camp_mobs.get(&camp)?;
        units.iter().map(|u| &self.mobs[u]).find(|m| m.variant == 0 && !m.gone() && self.fight.unit(m.unit).alive())
    }

    /// Those of a nest who came out and are not gone yet, dead or alive.
    fn nest_brood(&self, camp: usize) -> impl Iterator<Item = &Mob> {
        let units = self.camp_mobs.get(&camp).into_iter().flatten();
        units.map(|u| &self.mobs[u]).filter(|m| m.variant != 0 && !m.gone())
    }

    pub(super) fn nest_tick(&mut self, now: f32) {
        if !self.tick.is_multiple_of(LOOKS) {
            return;
        }
        let awake = &self.awake_camps;
        self.nests.0.retain(|c, _| awake.contains(c));
        let nests: Vec<usize> = awake.iter().copied().filter(|c| self.camps[*c].nest.is_some()).collect();
        for camp in nests {
            let Some(thing) = self.nest_stands(camp) else { continue };
            let (unit, hurt_at) = (thing.unit, thing.hurt_at);
            if self.fight.unit(unit).engaged() && now - hurt_at > self.rules.ai.nests.mends_s {
                self.fight.disengage(unit);
                self.fight.refill(unit);
            }
            if let Some(foe) = self.near_nest(camp) {
                self.nest_rises(camp, foe, now);
                self.nest_hatches(camp, foe, now);
            }
        }
    }

    /// Whom those inside go for: the nearest visitor who wakes it, or who is still about.
    fn near_nest(&self, camp: usize) -> Option<UnitId> {
        let part = self.camps[camp].nest.as_ref()?;
        let thing = self.nest_stands(camp)?;
        let awake = self.nests.0.get(&camp).is_some_and(|o| o.out > 0);
        // Whoever sneaks or is hidden comes nearer, just as with any enemy.
        let plain = |q: &Quarry| Quarry { sneaking: 0., stealth: 0., lit: false, ..*q };
        let quiet = |q: &Quarry| self.notice_radius(thing, &Quarry { lit: false, ..*q }) / self.notice_radius(thing, &plain(q)).max(0.1);
        self.players.iter()
            .filter(|(_, p)| p.dead_since.is_none() && self.fight.foes(thing.unit, p.unit))
            .filter_map(|(who, p)| {
                let far = interaction(thing.feet, p.feet);
                let within = part.wakes_m * if awake { self.rules.ai.nests.stays_awake } else { quiet(&self.quarry(*who)?) };
                let open = far <= within && self.fight.open_between(thing.feet, p.feet) && !self.gate_between(thing.feet, p.feet);
                open.then_some((far, p.unit))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, unit)| unit)
    }

    /// The next brood comes out and goes for `foe`, if there is one and not too many are out.
    fn nest_hatches(&mut self, camp: usize, foe: UnitId, now: f32) {
        let ai = &self.rules.ai.nests;
        let (every_s, at_once) = (ai.every_s, ai.at_once);
        let Some(part) = self.camps[camp].nest.clone() else { return };
        let broods = part.brood.last().map_or(0, |b| b + 1);
        let out = self.nest_brood(camp).filter(|m| self.fight.unit(m.unit).alive()).count();
        let open = self.nests.0.entry(camp).or_default();
        if now < open.next {
            return;
        }
        while self.nests.0[&camp].out < broods {
            let next = self.nests.0[&camp].out;
            let id = self.camps[camp].id.clone();
            // The dead of an earlier visit stay dead.
            let lives = |h: &Self, slot: usize| !h.dead_timers.contains_key(&(id.clone(), slot)) && !h.slot_is_materialized(camp, slot);
            let slots: Vec<usize> = (1..=part.brood.len()).filter(|s| part.brood[s - 1] == next && lives(self, *s)).collect();
            if !slots.is_empty() && out + slots.len() > at_once {
                return;
            }
            let open = self.nests.0.get_mut(&camp).expect("opened above");
            (open.out, open.next) = (next + 1, now + every_s);
            if slots.is_empty() {
                continue;
            }
            let thing = self.nest_stands(camp).map(|m| m.unit);
            if let Some(thing) = thing.filter(|_| part.gets_up) {
                self.dematerialize_unit(camp, thing, false);
            }
            for slot in slots {
                if let Some(unit) = self.materialize_slot(camp, slot) {
                    self.fight.aggro(unit, foe);
                    if part.gets_up {
                        self.fight.give_status(unit, &self.rules.ai.nests.gets_up.clone());
                        self.crew_says(unit, CrewWord::GetsUp);
                    }
                }
            }
            if let Some(thing) = thing.filter(|_| !part.gets_up) {
                self.crew_says(thing, CrewWord::Hatches);
            }
            return;
        }
    }

    /// Whoever fell gets up once more, as long as the bones it came from are whole.
    fn nest_rises(&mut self, camp: usize, foe: UnitId, now: f32) {
        let ai = &self.rules.ai.nests;
        if !self.camps[camp].nest.as_ref().is_some_and(|n| n.rises) {
            return;
        }
        let up = self.nest_brood(camp).filter(|m| self.fight.unit(m.unit).alive()).count();
        let lies = |m: &&Mob| !self.fight.raised(m.unit) && m.dead_since.is_some_and(|t| now - t >= ai.rises_s);
        let next = self.nest_brood(camp).find(lies).map(|m| m.unit).filter(|_| up < ai.at_once);
        if let (Some(unit), Some(thing)) = (next, self.nest_stands(camp).map(|m| m.unit)) {
            self.fight.rise(unit, ai.rises_health, thing, Some(foe));
            self.fight.give_status(unit, &self.rules.ai.nests.gets_up.clone());
        }
    }

    /// A noise at `at` wakes the nests in earshot.
    pub(super) fn nests_hear(&mut self, at: Pos, foe: UnitId) -> bool {
        let earshot = self.rules.ai.social.earshot;
        let hears = |c: &usize| {
            let sleeps = self.nests.0.get(c).is_none_or(|o| o.out == 0);
            self.camps[*c].nest.is_some() && sleeps && self.nest_stands(*c).is_some_and(|m| super::sleep::camp_dist(at, m.feet, true) <= earshot)
        };
        let heard: Vec<usize> = self.awake_camps.iter().copied().filter(hears).collect();
        let now = self.time_s();
        for camp in &heard {
            self.nest_hatches(*camp, foe, now);
        }
        !heard.is_empty()
    }
}

/// Over the ground, unless they stand on different floors.
fn interaction(a: Pos, b: Pos) -> f32 {
    if solvane_rules::fight::same_floor(a, b) { flat::dist(a, b) } else { f32::INFINITY }
}

#[cfg(test)]
#[path = "host_nests/tests.rs"]
mod tests;
