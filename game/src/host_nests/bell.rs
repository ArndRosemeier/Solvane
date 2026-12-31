//! An alarm bell (`rings` in an encounters file): a nest out of which nobody comes. It hears a
//! fight within `wakes_m`, winds itself up, which one sees and hears, and rings. Then those of
//! the next camp in `rings` who are not fighting yet come for the visitor, guards that stood
//! there like statues among them. It rings on while the fight lasts, one camp each time.
//! Whoever breaks it first, or is done before it has wound itself up, meets nobody else.
//! One that can be `held` (a great anvil) is silent while a visitor stands beside it.

use super::super::crew::CrewWord;
use super::super::{Host, UnitId};
use super::{interaction, Stirs, STRAINS_S};
use solvane_rules::fight::Side;

impl Host {
    /// One look at the bell of `camp`.
    pub(super) fn bell_hears(&mut self, camp: usize, bell: UnitId, now: f32) {
        let stirs = self.nests.open.get(&camp).and_then(|o| o.stirs);
        let held = self.bell_held(bell);
        if held && stirs.is_some() {
            self.crew_says(bell, CrewWord::CalmsDown);
        }
        let Some(foe) = self.fight_in_hearing(camp, bell).filter(|_| !held) else {
            if let Some(open) = self.nests.open.get_mut(&camp) {
                open.stirs = None;
            }
            return;
        };
        let Some(warns_s) = self.source(bell).map(|s| s.warns_s) else { return };
        match stirs {
            Some(s) if now - s.since >= warns_s => self.bell_rings(camp, bell, foe, now),
            Some(s) if now - s.strained >= STRAINS_S => {
                self.nests.open.entry(camp).or_default().stirs = Some(Stirs { strained: now, ..s });
                self.crew_says(bell, CrewWord::Strains);
            }
            Some(_) => {}
            None => {
                let due = self.nests.open.get(&camp).map_or(0., |o| o.next);
                if now >= due && self.bell_wakes(camp).is_some() {
                    self.nest_stirs(camp, bell, Some(foe), now);
                }
            }
        }
    }

    /// Somebody stands beside it who keeps it silent.
    fn bell_held(&self, bell: UnitId) -> bool {
        let Some(held) = self.source(bell).and_then(|s| s.held.as_ref()) else { return false };
        let at = self.mobs[&bell].feet;
        self.players.values().any(|p| p.dead_since.is_none() && interaction(at, p.feet) <= held.within_m)
    }

    /// The visitor of the nearest fight in its hearing. Blows on the thing itself are none, nor
    /// is what those fight who came out of it.
    pub(super) fn fight_in_hearing(&self, camp: usize, bell: UnitId) -> Option<UnitId> {
        let hears = self.camps[camp].nest.as_ref()?.wakes_m;
        let at = self.mobs[&bell].feet;
        self.mobs.awake().iter().map(|u| &self.mobs[u])
            .filter(|m| !m.source && m.camp != camp && self.fight.unit(m.unit).alive() && self.fight.unit(m.unit).engaged())
            .filter_map(|m| {
                let foe = self.fight.unit(m.unit).target().filter(|t| self.fight.unit(*t).side() == Side::Players)?;
                let far = interaction(at, m.feet).min(interaction(at, self.fight.unit(foe).pos()));
                (far <= hears && !self.gate_between(at, m.feet)).then_some((far, foe))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, foe)| foe)
    }

    /// Those of the next camp it calls, as long as somebody there has nothing else to do.
    fn bell_wakes(&self, camp: usize) -> Option<Vec<UnitId>> {
        self.camps[camp].nest.as_ref()?.rings.iter().find_map(|id| {
            let units = self.camp_mobs.get(self.camp_ids.get(id)?)?;
            let free = |u: &&UnitId| self.fight.unit(**u).alive() && !self.fight.unit(**u).engaged() && !self.mobs[*u].returning;
            let units: Vec<UnitId> = units.iter().filter(free).copied().collect();
            (!units.is_empty()).then_some(units)
        })
    }

    fn bell_rings(&mut self, camp: usize, bell: UnitId, foe: UnitId, now: f32) {
        let next = now + self.rules.ai.nests.rings_every_s;
        let called = self.bell_wakes(camp);
        let open = self.nests.open.entry(camp).or_default();
        (open.stirs, open.next) = (None, next);
        let Some(called) = called else { return };
        self.crew_says(bell, CrewWord::Hatches);
        for unit in called {
            self.fight.aggro(unit, foe);
        }
    }
}

#[cfg(test)]
#[path = "bell_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "hatch_tests.rs"]
mod hatch_tests;
