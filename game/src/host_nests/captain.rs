//! Graves whose dead lie with their captain (`captain` in an encounters file). He calls them
//! while he fights: one gets up at a time, and whoever falls gets up once more. When the
//! captain falls, everybody falls with him, also those who still lie there. So whoever beats
//! him first has less to do, and whoever breaks the bones before he notices has it too.

use super::super::crew::CrewWord;
use super::super::{Host, UnitId};
use solvane_base::flat;
use solvane_rules::fight::Cause;

#[derive(Clone, Copy, PartialEq)]
enum Captain {
    /// He fights this one.
    Fights(UnitId, UnitId),
    Rests,
    Fell,
}

impl Host {
    fn grave_captain(&self, id: &str) -> Captain {
        let Some(&camp) = self.camp_ids.get(id) else { return Captain::Rests };
        let units = self.camp_mobs.get(&camp).into_iter().flatten();
        let first = units.filter_map(|u| self.mobs.get(u)).find(|m| m.variant == 0);
        match first {
            Some(m) if self.fight.unit(m.unit).alive() => {
                let foe = self.fight.unit(m.unit).target().filter(|_| self.fight.unit(m.unit).engaged());
                foe.map_or(Captain::Rests, |foe| Captain::Fights(m.unit, foe))
            }
            Some(_) => Captain::Fell,
            None if self.dead_timers.contains_key(&(id.to_owned(), 0)) => Captain::Fell,
            None => Captain::Rests,
        }
    }

    /// He was beaten on an earlier visit: nothing lies here that could get up.
    pub(super) fn captain_fell_before(&self, camp: usize) -> bool {
        let of = self.camps[camp].nest.as_ref().and_then(|n| n.captain.as_ref());
        of.is_some_and(|id| self.dead_timers.contains_key(&(id.clone(), 0)))
    }

    /// One look at such a grave.
    pub(super) fn captain_calls(&mut self, camp: usize, now: f32) {
        let Some((id, wakes_m)) = self.camps[camp].nest.as_ref().and_then(|n| Some((n.captain.clone()?, n.wakes_m))) else { return };
        let thing = self.nest_stands(camp).map(|m| (m.unit, m.hurt_at, m.feet));
        if let Some((unit, hurt_at, _)) = thing {
            self.nest_mends(unit, hurt_at, now);
        }
        let (captain, foe) = match self.grave_captain(&id) {
            Captain::Fights(captain, foe) => (captain, foe),
            Captain::Fell => return self.graves_fall(camp),
            Captain::Rests => return self.nest_opens(camp, None, now),
        };
        self.nest_rises(camp, foe, captain, now);
        let Some((_, _, lies)) = thing else { return };
        let stirs = self.nests.open.get(&camp).is_some_and(|o| o.stirs.is_some());
        let near = flat::dist(self.mobs[&captain].feet, lies) <= wakes_m;
        if !stirs && (!near || self.nest_next(camp).is_none() || self.crew_is_up(&id)) {
            return;
        }
        if !stirs {
            self.crew_says(captain, CrewWord::Pipes);
        }
        self.nest_opens(camp, Some(foe), now);
    }

    /// Whether one of the captain's dead is up, is about to get up, or will once more.
    fn crew_is_up(&self, captain: &str) -> bool {
        let of = |c: usize| self.camps[c].nest.as_ref().filter(|n| n.captain.as_deref() == Some(captain));
        self.awake_camps.iter().filter_map(|c| Some((*c, of(*c)?))).any(|(c, n)| {
            let stirs = self.nests.open.get(&c).is_some_and(|o| o.stirs.is_some());
            stirs || self.nest_brood(c).any(|m| self.fight.unit(m.unit).alive() || n.rises && !self.fight.raised(m.unit))
        })
    }

    /// The captain is dead, and nothing holds them up any more.
    fn graves_fall(&mut self, camp: usize) {
        let up: Vec<UnitId> = self.nest_brood(camp).map(|m| m.unit).filter(|u| self.fight.unit(*u).alive()).collect();
        if let Some(first) = up.first() {
            self.crew_says(*first, CrewWord::Slackens);
        }
        for unit in up.into_iter().chain(self.nest_stands(camp).map(|m| m.unit)) {
            let all = self.fight.unit(unit).hp() + 1.0;
            self.fight.harm(unit, all, Cause::Status("captain_fell".into()));
        }
        self.drain_fight();
    }
}

#[cfg(test)]
#[path = "captain_tests.rs"]
mod tests;
