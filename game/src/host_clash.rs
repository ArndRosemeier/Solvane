//! Where two sides of one place meet: named ground between their homes
//! (`clashes` in the place's own file). Now and then, once a player is near
//! enough to hear it, a few of each side walk there and fight. The rest of
//! both sides stays out of it, so that one player alone can walk into it.
//! When one side lost enough on this visit, they still come, stare at each
//! other across the ground and go home again.

use super::super::{named, Host, Mob};
use super::{Quarrel, SideId};
use solvane_base::flat;
use solvane_rules::UnitId;

/// A piece of ground where the two sides of a place meet.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Clash {
    /// Its middle, on the floor, in world metres.
    pub at: [f32; 3],
    /// How many of each side come. Left out: `ai.json` → `factions.sides.clash.size`.
    #[serde(default)]
    pub size: Option<usize>,
}

/// Those who are on their way to a clash or in it.
#[derive(Clone, Debug)]
pub(super) struct Meeting {
    /// Who comes, and where each of them goes.
    who: Vec<(UnitId, [f32; 3])>,
    at: [f32; 3],
    until: f32,
}

impl Quarrel {
    /// The place in the meeting that `unit` goes to.
    fn goes_to(&self, unit: UnitId) -> Option<[f32; 3]> {
        self.meeting.as_ref()?.who.iter().find(|(u, _)| *u == unit).map(|(_, to)| *to)
    }
}

impl Host {
    /// Once a second: who meets, and who has had enough.
    pub(super) fn clash_tick(&mut self, n: usize, now: f32) {
        let Some(meeting) = &self.quarrels[n].meeting else {
            if now >= self.quarrels[n].next_clash {
                self.call_clash(n, now);
            }
            return;
        };
        let comes = |unit: UnitId| {
            let left = self.mobs.get(&unit).is_none_or(|m| m.returning || m.gone());
            !left && self.fight.unit(unit).alive()
        };
        let sides = |side: usize| meeting.who.iter().any(|(u, _)| comes(*u) && self.side_of(*u) == Some((n * 2 + side) as SideId));
        let fights = meeting.who.iter().any(|(u, _)| self.fight.unit(*u).engaged());
        if (sides(0) && sides(1) && now < meeting.until) || fights {
            return;
        }
        let Some(over) = self.quarrels[n].meeting.take() else { return };
        for (unit, _) in over.who {
            let idle = self.fight.unit(unit).alive() && !self.fight.unit(unit).engaged();
            if let Some(m) = self.mobs.get_mut(&unit).filter(|m| idle && !m.gone()) {
                self.routes.clear(unit);
                m.returning = true;
            }
        }
        let [least, most] = self.rules.ai.factions.sides.clash.every_s;
        let roll = named::roll(named::camp_seed(&self.quarrels[n].place), self.tick);
        self.quarrels[n].next_clash = now + least + (most - least) * roll;
    }

    /// Has a few of each side set out for the first ground a player hears.
    fn call_clash(&mut self, n: usize, now: f32) {
        let ai = &self.rules.ai.factions.sides.clash;
        let Some(ground) = self.quarrels[n].clashes.iter().copied().find(|c| self.heard(c.at)) else {
            return;
        };
        let mut parties = [0, 1].map(|side| self.free_for_clash((n * 2 + side) as SideId, ground.at));
        // As many of one side as of the other.
        let size = parties.iter().map(Vec::len).fold(ground.size.unwrap_or(ai.size), usize::min);
        if size == 0 {
            return;
        }
        let mut who = vec![];
        for party in &mut parties {
            party.truncate(size);
            // Each party stands on the side it comes from, its people beside each other.
            let from = self.mobs[&party[0]].feet;
            let yaw = flat::yaw_to(ground.at, from);
            let row = flat::Turn::deg(yaw);
            for (i, unit) in party.iter().enumerate() {
                let beside = (i as f32 - (size - 1) as f32 * 0.5) * ai.beside_m;
                let [x, z] = row.to_world([beside, ai.apart_m * 0.5]);
                who.push((*unit, [ground.at[0] + x, ground.at[1], ground.at[2] + z]));
            }
        }
        self.quarrels[n].meeting = Some(Meeting { who, at: ground.at, until: now + ai.lasts_s });
    }

    /// Who of side `id` could go to a clash at `at`, the nearest first.
    fn free_for_clash(&self, id: SideId, at: [f32; 3]) -> Vec<UnitId> {
        let reach = self.rules.ai.factions.sides.clash.reach_m;
        let mut free: Vec<(f32, UnitId)> = (self.mobs.awake().iter())
            .filter_map(|u| self.mobs.get(u))
            .filter(|m| self.side_of(m.unit) == Some(id) && !self.keeps_apart(m) && !m.returning && !m.gone())
            .filter(|m| self.crew_spares(m.camp))
            .filter(|m| {
                let u = self.fight.unit(m.unit);
                u.alive() && !u.engaged() && !u.charmed()
            })
            .map(|m| (flat::dist(m.feet, at), m.unit))
            .filter(|(off, _)| *off <= reach)
            .collect();
        free.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        free.into_iter().map(|(_, unit)| unit).collect()
    }

    /// Whether the crew of `camp` has it to spare: those who keep the home stay
    /// there, and under an alarm all of them have the visitor on their minds.
    fn crew_spares(&self, camp: usize) -> bool {
        let part = self.camps.get(camp).and_then(|c| c.crew.as_ref());
        part.is_none_or(|p| p.pair.is_some()) && !self.crew_alarm_up(camp)
    }

    /// The way of `m` to a clash, and how fast it goes.
    pub(in super::super) fn clash_walk(&self, m: &Mob) -> Option<([f32; 3], f32)> {
        let to = self.quarrel_of(m.unit)?.goes_to(m.unit)?;
        Some((to, self.rules.ai.factions.sides.clash.march_mps))
    }

    /// Where `m` looks while it waits at a clash: at the other side.
    pub(in super::super) fn clash_yaw(&self, m: &Mob) -> Option<f32> {
        let q = self.quarrel_of(m.unit)?;
        q.goes_to(m.unit)?;
        Some(flat::yaw_to(m.feet, q.meeting.as_ref()?.at))
    }

    /// Whether `unit` lets the fight of its side at a clash be: others were sent.
    pub(in super::super) fn stays_out(&self, unit: UnitId) -> bool {
        self.quarrel_of(unit).is_some_and(|q| q.meeting.is_some() && q.goes_to(unit).is_none())
    }

    fn quarrel_of(&self, unit: UnitId) -> Option<&Quarrel> {
        self.quarrels.get(self.side_of(unit)? as usize / 2)
    }
}

#[cfg(test)]
#[path = "host_clash_tests.rs"]
mod tests;
