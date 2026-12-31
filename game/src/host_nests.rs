//! Nests, egg sacs and graves (`nests` in an encounters file, `encounters/crew.rs`; `ai.json`
//! `nests` has the numbers). Each is a camp whose first mob is the thing itself: it stands
//! there, does nothing and can be destroyed from near or far. The others are inside until a
//! visitor comes close or makes a noise. Then it stirs for a few seconds, which one sees and
//! hears, and they come out, a brood at a time, for as long as it stands and somebody is near.
//! One that `breaks` (a loose wall) is gone when they have come through it, and until then
//! it fills its place (`blocks`).
//! Out of some rot creeps over the floor (`creeps`, creep.rs).
//! Those who lie on a quay get up with the water alone (water.rs).
//! Graves that lie with a `captain` open when he calls (captain.rs). Out of an alarm bell nobody
//! comes: it calls another camp (bell.rs). Over a bowl priests sing a rite, and what they call
//! comes through when nobody disturbs them (rite.rs). Out of a hatch that `hears` a fight one
//! at a time comes to mend whoever fights there.
//!
//! Nothing of this is saved. When the camp sleeps or the game is loaded, whoever lives is
//! inside again, and the dead stay dead like everybody else's.

use super::perception::Quarry;
use super::crew::CrewWord;
use super::{Host, Mob, Pos, UnitId, TICK_HZ};
use crate::space::TownCover;
use engine::settlement::solids::SolidBox;
use solvane_base::flat;
use solvane_rules::data::SourceDef;
use solvane_rules::fight::Cause;
use std::collections::BTreeMap;

/// How often a nest is looked at (ticks): twice a second.
const LOOKS: u64 = TICK_HZ as u64 / 2;

/// It is seen and heard to stir this often (s).
const STRAINS_S: f32 = 1.0;

/// One that is awake.
#[derive(Default)]
struct Open {
    /// So many of its broods are out.
    out: usize,
    /// The next may come from then on.
    next: f32,
    stirs: Option<Stirs>,
    rot: creep::Rot,
}

/// The next brood is about to come out.
#[derive(Clone, Copy)]
struct Stirs {
    since: f32,
    strained: f32,
    /// Whose noise woke it: they come out even if nobody is near.
    woken_by: Option<UnitId>,
}

#[derive(Default)]
pub(super) struct Nests {
    open: BTreeMap<usize, Open>,
    /// Those that stand in the way, and where.
    walls: TownCover,
    walling: Vec<UnitId>,
}

impl Nests {
    fn awake(&self, camp: usize) -> bool {
        self.open.get(&camp).is_some_and(|o| o.out > 0 || o.stirs.is_some() || o.rot.is_out())
    }

    pub(super) fn walls(&self) -> &TownCover {
        &self.walls
    }
}

impl Host {
    /// Whether this slot of a nest is out: the thing itself at the density it is made for, and
    /// whoever has come out of it.
    pub(super) fn nest_slot_out(&self, camp: usize, slot: usize) -> bool {
        let Some(part) = self.camps.get(camp).and_then(|c| c.nest.as_ref()) else { return true };
        let there = part.from <= self.crew_density() && !(slot == 0 && (self.nest_empty(camp) || self.captain_fell_before(camp)));
        there && (slot == 0 || self.nests.open.get(&camp).is_some_and(|open| part.brood[slot - 1] < open.out))
    }

    /// Somebody lay there and got up, or was struck down since: nothing is left to see.
    fn nest_empty(&self, camp: usize) -> bool {
        let c = &self.camps[camp];
        c.nest.as_ref().is_some_and(|n| n.gets_up)
            && (self.nests.open.get(&camp).is_some_and(|o| o.out > 0) || self.dead_timers.contains_key(&(c.id.clone(), 1)))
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
        self.nests.open.retain(|c, _| awake.contains(c));
        let nests: Vec<usize> = awake.iter().copied().filter(|c| self.camps[*c].nest.is_some()).collect();
        for camp in nests {
            if self.camps[camp].nest.as_ref().is_some_and(|n| n.captain.is_some()) {
                self.captain_calls(camp, now);
                continue;
            }
            if self.camps[camp].nest.as_ref().is_some_and(|n| n.by_water) {
                self.water_wakes(camp, now);
                continue;
            }
            let Some(thing) = self.nest_stands(camp) else { continue };
            let (unit, hurt_at) = (thing.unit, thing.hurt_at);
            self.nest_mends(unit, hurt_at, now);
            if self.camps[camp].nest.as_ref().is_some_and(|n| !n.rings.is_empty()) {
                self.bell_hears(camp, unit, now);
                continue;
            }
            if self.camps[camp].nest.as_ref().is_some_and(|n| n.rite.is_some()) {
                self.rite_goes_on(camp, unit, now);
                continue;
            }
            self.nest_struck(camp, unit, now);
            let near = if self.hears(unit) { self.fight_in_hearing(camp, unit) } else { self.near_nest(camp) };
            if let Some(foe) = near {
                self.nest_rises(camp, foe, unit, now);
            }
            self.nest_opens(camp, near, now);
            self.nest_creeps(camp, unit, near.is_some(), now);
        }
        self.nests_wall();
    }

    /// Whom a blow wakes stirs at once, for whoever struck.
    fn nest_struck(&mut self, camp: usize, thing: UnitId, now: f32) {
        if self.nests.awake(camp) || !self.source(thing).is_some_and(|s| s.wakes_struck) || self.nest_next(camp).is_none() {
            return;
        }
        let worst = self.fight.unit(thing).threats().max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((foe, _)) = worst {
            self.nest_stirs(camp, thing, Some(foe), now);
        }
    }

    /// It waits for a fight, not for a visitor: a hatch that menders come out of.
    fn hears(&self, thing: UnitId) -> bool {
        self.source(thing).is_some_and(|s| s.hears)
    }

    /// Nobody has hurt it for a while: it is whole again.
    fn nest_mends(&mut self, thing: UnitId, hurt_at: f32, now: f32) {
        if self.fight.unit(thing).engaged() && now - hurt_at > self.rules.ai.nests.mends_s {
            self.fight.disengage(thing);
            self.fight.refill(thing);
        }
    }

    fn source(&self, thing: UnitId) -> Option<&SourceDef> {
        self.rules.mobs.sources.kinds.get(&self.mobs.get(&thing)?.creature)
    }

    /// The next brood stirs, and comes out when that has lasted long enough. When everybody
    /// has gone before, it calms down again.
    fn nest_opens(&mut self, camp: usize, near: Option<UnitId>, now: f32) {
        let Some(thing) = self.nest_stands(camp).map(|m| m.unit) else { return };
        let Some(warns_s) = self.source(thing).map(|s| s.warns_s) else { return };
        let stirs = self.nests.open.get(&camp).and_then(|o| o.stirs);
        let woken_by = stirs.and_then(|s| s.woken_by).filter(|u| self.fight.unit(*u).alive());
        let Some(foe) = near.or(woken_by) else {
            if let Some(open) = self.nests.open.get_mut(&camp) {
                open.stirs = None;
            }
            return;
        };
        match stirs {
            Some(s) if now - s.since >= warns_s => self.nest_hatches(camp, thing, foe, now),
            Some(s) if now - s.strained >= STRAINS_S => {
                let open = self.nests.open.get_mut(&camp).expect("it stirs");
                open.stirs = Some(Stirs { strained: now, ..s });
                self.crew_says(thing, CrewWord::Strains);
            }
            Some(_) => {}
            None => {
                let due = self.nests.open.get(&camp).map_or(0., |o| o.next) - warns_s;
                if now >= due && self.nest_next(camp).is_some() {
                    self.nest_stirs(camp, thing, None, now);
                }
            }
        }
    }

    fn nest_stirs(&mut self, camp: usize, thing: UnitId, woken_by: Option<UnitId>, now: f32) {
        self.nests.open.entry(camp).or_default().stirs = Some(Stirs { since: now, strained: now, woken_by });
        self.crew_says(thing, CrewWord::Stirs);
    }

    /// Where a thing that blocks its place stands, while it does.
    fn nest_wall(&self, m: &Mob) -> Option<SolidBox> {
        let [wide, high, deep] = self.rules.mobs.sources.kinds.get(&m.creature)?.blocks.filter(|_| m.source)?;
        let stands = !m.gone() && self.fight.unit(m.unit).alive();
        let [x, y, z] = m.home;
        stands.then(|| SolidBox {
            center: [x, y + high * 0.5, z].map(f64::from),
            half: [wide, high, deep].map(|m| f64::from(m) * 0.5),
            yaw_deg: f64::from(m.home_yaw),
            pitch_deg: 0.0,
        })
    }

    /// Everything of this kind that is awake: the game puts a body there (`nests_shown.rs`).
    pub fn nest_walls(&self) -> impl Iterator<Item = (UnitId, SolidBox)> + '_ {
        self.mobs.awake().iter().filter_map(|u| Some((*u, self.nest_wall(&self.mobs[u])?)))
    }

    /// Nobody walks through one either (`Host::into_gate`).
    fn nests_wall(&mut self) {
        let (now, boxes): (Vec<_>, Vec<_>) = self.nest_walls().unzip();
        if now != self.nests.walling {
            (self.nests.walling, self.nests.walls) = (now, TownCover::new(boxes));
        }
    }

    /// Whom those inside go for: the nearest visitor who wakes it, or who is still about.
    fn near_nest(&self, camp: usize) -> Option<UnitId> {
        let part = self.camps[camp].nest.as_ref()?;
        let thing = self.nest_stands(camp)?;
        let awake = self.nests.awake(camp);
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

    /// The next brood and the slots of those who are left of it, if there is one and not too
    /// many are out.
    fn nest_next(&self, camp: usize) -> Option<(usize, Vec<usize>)> {
        let (camp_id, part) = (&self.camps[camp].id, self.camps[camp].nest.as_ref()?);
        let from = self.nests.open.get(&camp).map_or(0, |o| o.out);
        // The dead of an earlier visit stay dead.
        let lives = |slot: usize| !self.dead_timers.contains_key(&(camp_id.clone(), slot)) && !self.slot_is_materialized(camp, slot);
        let (next, slots) = (from..part.brood.last().map_or(0, |b| b + 1))
            .map(|next| (next, (1..=part.brood.len()).filter(|s| part.brood[s - 1] == next && lives(*s)).collect::<Vec<_>>()))
            .find(|(_, slots)| !slots.is_empty())?;
        let out = self.nest_brood(camp).filter(|m| self.fight.unit(m.unit).alive()).count();
        let most = if self.nest_stands(camp).is_some_and(|m| self.hears(m.unit)) { 1 } else { self.rules.ai.nests.at_once };
        (out == 0 || out + slots.len() <= most).then_some((next, slots))
    }

    /// They come out and go for `foe`. A thing that breaks does so now.
    fn nest_hatches(&mut self, camp: usize, thing: UnitId, foe: UnitId, now: f32) {
        let every_s = self.rules.ai.nests.every_s;
        let next = self.nest_next(camp);
        let open = self.nests.open.entry(camp).or_default();
        open.stirs = None;
        let Some((brood, slots)) = next else { return };
        (open.out, open.next) = (brood + 1, now + every_s);
        // Whoever lay there was the thing itself.
        let gets_up = self.camps[camp].nest.as_ref().is_some_and(|n| n.gets_up).then(|| self.rules.ai.nests.gets_up.clone());
        let breaks = self.source(thing).is_some_and(|s| s.breaks);
        // What it was struck for in its sleep, it was struck for.
        let wounds = (self.fight.max_hp(thing) - self.fight.unit(thing).hp()).max(0.);
        if gets_up.is_some() {
            self.dematerialize_unit(camp, thing, false);
        } else {
            self.crew_says(thing, CrewWord::Hatches);
        }
        // Whom the water wakes keeps his watch, and has to see somebody first.
        let by_water = self.camps[camp].nest.as_ref().is_some_and(|n| n.by_water);
        for slot in slots {
            if let Some(unit) = self.materialize_slot(camp, slot) {
                if !by_water {
                    self.fight.aggro(unit, foe);
                }
                if let Some(moment) = &gets_up {
                    self.fight.give_status(unit, moment);
                    self.crew_says(unit, CrewWord::GetsUp);
                    if wounds > 0. {
                        let most = self.fight.unit(unit).hp() - 1.;
                        self.fight.harm(unit, wounds.min(most), Cause::Status(moment.id.clone()));
                    }
                }
            }
        }
        if breaks {
            let all = self.fight.unit(thing).hp() + 1.0;
            self.fight.harm(thing, all, Cause::Status("breaks_open".into()));
            self.drain_fight();
        }
    }

    /// Whoever fell gets up once more, as long as `by` stands: the bones it came from, or its captain.
    fn nest_rises(&mut self, camp: usize, foe: UnitId, by: UnitId, now: f32) {
        let ai = &self.rules.ai.nests;
        if !self.camps[camp].nest.as_ref().is_some_and(|n| n.rises) {
            return;
        }
        let up = self.nest_brood(camp).filter(|m| self.fight.unit(m.unit).alive()).count();
        let lies = |m: &&Mob| !self.fight.raised(m.unit) && m.dead_since.is_some_and(|t| now - t >= ai.rises_s);
        let next = self.nest_brood(camp).find(lies).map(|m| m.unit).filter(|_| up < ai.at_once);
        if let Some(unit) = next {
            self.fight.rise(unit, ai.rises_health, by, Some(foe));
            self.fight.give_status(unit, &self.rules.ai.nests.gets_up.clone());
        }
    }

    /// A noise at `at` wakes the nests in earshot; of those that answer to one caller
    /// (`called_by`) the nearest alone. One that listens for a fight does not mind a noise.
    pub(super) fn nests_hear(&mut self, at: Pos, foe: UnitId) -> bool {
        let earshot = self.rules.ai.social.earshot;
        let hears = |c: &usize| {
            self.camps[*c].nest.as_ref().is_some_and(|n| n.captain.is_none() && n.rings.is_empty() && n.rite.is_none() && !n.by_water) && !self.nests.awake(*c) && self.nest_stands(*c).is_some_and(|m| !self.hears(m.unit) && super::sleep::camp_dist(at, m.feet, true) <= earshot)
        };
        let mut heard: Vec<usize> = self.awake_camps.iter().copied().filter(hears).collect();
        let far = |c: usize| self.nest_stands(c).map_or(f32::INFINITY, |m| super::sleep::camp_dist(at, m.feet, true));
        heard.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
        let mut called = std::collections::BTreeSet::new();
        heard.retain(|c| self.camps[*c].nest.as_ref().and_then(|n| n.called_by.clone()).is_none_or(|by| called.insert(by)));
        let now = self.time_s();
        for &camp in &heard {
            if let (Some(thing), Some(_)) = (self.nest_stands(camp).map(|m| m.unit), self.nest_next(camp)) {
                self.nest_stirs(camp, thing, Some(foe), now);
            }
        }
        !heard.is_empty()
    }

    /// Somebody of `camp` calls: of the nests that answer to it, the one nearest to `foe` wakes.
    pub(super) fn nest_answers(&mut self, camp: usize, foe: UnitId) -> bool {
        let Some(caller) = self.camps.get(camp).map(|c| c.id.clone()) else { return false };
        let at = self.fight.unit(foe).pos();
        let answers = |c: &usize| {
            let part = self.camps[*c].nest.as_ref();
            part.is_some_and(|n| n.called_by.as_ref() == Some(&caller)) && !self.nests.awake(*c) && self.nest_next(*c).is_some()
        };
        let next = (self.awake_camps.iter().copied().filter(answers))
            .filter_map(|c| self.nest_stands(c).map(|m| (c, m.unit, super::sleep::camp_dist(at, m.feet, true))))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((camp, thing, _)) = next {
            let now = self.time_s();
            self.nest_stirs(camp, thing, Some(foe), now);
        }
        next.is_some()
    }
}

/// Over the ground, unless they stand on different floors.
pub(super) fn interaction(a: Pos, b: Pos) -> f32 {
    if solvane_rules::fight::same_floor(a, b) { flat::dist(a, b) } else { f32::INFINITY }
}

#[path = "host_nests/bell.rs"]
mod bell;
#[path = "host_nests/captain.rs"]
mod captain;
#[path = "host_nests/rite.rs"]
mod rite;
#[path = "host_nests/creep.rs"]
mod creep;
#[path = "host_nests/water.rs"]
mod water;
pub use creep::CREEPING_ROT;

#[cfg(test)]
#[path = "host_nests/tests.rs"]
mod tests;
