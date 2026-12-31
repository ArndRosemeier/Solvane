//! A rite (`rite` in an encounters file, docs/dungeons/rites.md): priests sing over a bowl, and
//! a light climbs out of it. They begin when a visitor is near enough to see it. Whoever leaves
//! them alone until it stands at its full height meets what comes through. A blow on one of
//! them ends the song, and the light sinks; when they are dead, or the bowl is spilt, nobody
//! comes. After one rite they begin the next, as long as the bowl has a brood left.
//!
//! How far it is stands as a status on the bowl, so that every guest sees the same light
//! (`rites_shown::RiteLights`).

use super::super::crew::CrewWord;
use super::super::{Host, Pos, UnitId};
use super::Stirs;
use solvane_rules::world_rules::LifeAct;

impl Host {
    /// Every bowl over which a light stands now: where, how much of the rite is sung (0 to 1),
    /// and how high the light is at the end (m).
    pub fn rites(&self) -> impl Iterator<Item = (UnitId, Pos, f32, f32)> + '_ {
        let def = &self.rules.ai.nests.rite;
        self.mobs.awake().iter().filter_map(|u| {
            let m = self.mobs.get(u).filter(|m| m.source && !m.gone())?;
            let rite = self.camps.get(m.camp)?.nest.as_ref()?.rite.as_ref()?;
            let unit = self.fight.unit(*u);
            let sung = unit.statuses(self.fight.time()).find(|(s, ..)| s.id == def.id)?.2;
            unit.alive().then_some((*u, m.feet, sung as f32 / def.max_stacks as f32, rite.light_m))
        })
    }

    /// One look at the rite of `camp`.
    pub(super) fn rite_goes_on(&mut self, camp: usize, bowl: UnitId, now: f32) {
        let foe = self.sees_rite(camp, bowl);
        let singers = self.singers(camp);
        let next = self.nest_next(camp).is_some();
        let stirs = self.nests.open.get(&camp).and_then(|o| o.stirs);
        let rests = self.nests.open.get(&camp).is_some_and(|o| now < o.next);
        let sings = foe.is_some() && next && !rests && !singers.is_empty();
        for u in &singers {
            self.mobs.get_mut(u).expect("they stand there").act = if sings { LifeAct::Chant } else { LifeAct::Idle };
        }
        let Some(foe) = foe.filter(|_| sings) else {
            if let Some(open) = self.nests.open.get_mut(&camp) {
                open.stirs = None;
            }
            return;
        };
        let part_s = self.rules.ai.nests.rite_part_s();
        match stirs {
            None => {
                self.nest_stirs(camp, bowl, None, now);
                self.rite_grows(bowl);
            }
            Some(s) if now - s.since >= self.rules.ai.nests.rite_s => self.nest_hatches(camp, bowl, foe, now),
            Some(s) if now - s.strained >= part_s => {
                self.nests.open.entry(camp).or_default().stirs = Some(Stirs { strained: s.strained + part_s, ..s });
                self.rite_grows(bowl);
                self.crew_says(bowl, CrewWord::Strains);
            }
            Some(_) => {}
        }
    }

    fn rite_grows(&mut self, bowl: UnitId) {
        let more = self.rules.ai.nests.rite.clone();
        self.fight.give_status(bowl, &more);
    }

    /// The nearest visitor within `wakes_m`, over the stairs and terraces too: a light is seen
    /// from afar, and from below.
    fn sees_rite(&self, camp: usize, bowl: UnitId) -> Option<UnitId> {
        let reach = self.camps[camp].nest.as_ref()?.wakes_m;
        let at = self.mobs[&bowl].feet;
        self.players.values()
            .filter(|p| p.dead_since.is_none() && self.fight.foes(bowl, p.unit))
            .map(|p| (p.unit, super::super::sleep::camp_dist(at, p.feet, true)))
            .filter(|(_, far)| *far <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(unit, _)| unit)
    }

    /// The priests who can sing: whoever is of one kind with the first of their camp (the others
    /// guard them), or nobody while one of the camp fights.
    fn singers(&self, camp: usize) -> Vec<UnitId> {
        let by = self.camps[camp].nest.as_ref().and_then(|n| n.rite.as_ref()).and_then(|r| self.camp_ids.get(&r.by));
        let units = by.and_then(|c| self.camp_mobs.get(c)).into_iter().flatten().copied();
        let units: Vec<UnitId> = units.collect();
        let Some(priest) = units.first().and_then(|u| self.mobs.get(u)).map(|m| m.creature.clone()) else { return vec![] };
        let lives: Vec<UnitId> = units.into_iter().filter(|u| !self.mobs[u].gone() && self.fight.unit(*u).alive()).collect();
        let free = |u: &UnitId| !self.fight.unit(*u).engaged() && !self.mobs[u].returning;
        if lives.iter().all(free) {
            lives.into_iter().filter(|u| self.mobs[u].creature == priest).collect()
        } else {
            vec![]
        }
    }

    /// Somebody spilt the bowl: its priests come for them.
    pub(in super::super) fn rite_spilt(&mut self, bowl: UnitId, by: UnitId) {
        let Some(camp) = self.mobs.get(&bowl).filter(|m| m.source).map(|m| m.camp) else { return };
        if self.camps[camp].nest.as_ref().is_some_and(|n| n.rite.is_some()) {
            for unit in self.singers(camp) {
                self.fight.aggro(unit, by);
            }
        }
    }
}

#[cfg(test)]
#[path = "rite_tests.rs"]
mod tests;
