//! Censers (`smoke` of a source in `mobs.json`, docs/dungeons/censers.md): while one burns, its
//! smoke lies round it on the floor. The dead who stand in it are stronger, and whoever of them
//! falls in it gets up once more. It is a thing one can hit (host_nests.rs): knocked over, it
//! spills its coals, which burn for whoever did it, and the smoke is gone.
//!
//! Nothing of this is saved: it stands and burns again when the dead of its place are back.

use super::crew::CrewWord;
use super::{Host, Pos, UnitId, TICK_HZ};
use solvane_rules::data::{Rank, Smoke};

/// So often a second the host looks who stands in the smoke.
const LOOKS_HZ: u64 = 4;
/// Nobody gets up for a visitor who is farther off than this (m).
const NEAR_M: f32 = 40.0;

impl Host {
    /// Everything that smokes now: the thing, where it stands and how far its smoke lies.
    pub fn censers(&self) -> impl Iterator<Item = (UnitId, Pos, &Smoke)> + '_ {
        self.mobs.awake().iter().filter_map(|u| {
            let m = &self.mobs[u];
            let smoke = self.rules.mobs.sources.kinds.get(&m.creature).filter(|_| m.source)?.smoke.as_ref()?;
            (!m.gone() && self.fight.unit(*u).alive()).then_some((*u, m.feet, smoke))
        })
    }

    pub(super) fn censer_tick(&mut self, now: f32) {
        if !self.tick.is_multiple_of(TICK_HZ as u64 / LOOKS_HZ) {
            return;
        }
        let burn: Vec<(UnitId, Pos, Smoke)> = self.censers().map(|(u, at, s)| (u, at, s.clone())).collect();
        if burn.is_empty() {
            return;
        }
        let dead: Vec<UnitId> = (self.mobs.awake().iter().copied())
            .filter(|u| !self.mobs[u].gone() && !self.mobs[u].lifeless() && self.fight.has_tag(*u, "undead") && !self.fight.unit(*u).charmed())
            .collect();
        for unit in dead {
            let feet = self.mobs[&unit].feet;
            let Some((by, _, smoke)) = burn.iter().find(|(_, at, s)| super::nests::interaction(*at, feet) <= s.radius_m) else { continue };
            if self.fight.unit(unit).alive() {
                if self.fight.status_remaining(unit, &smoke.stronger.id).is_none_or(|left| left < 1.0 / LOOKS_HZ as f32 + 0.3) {
                    self.fight.give_status(unit, &smoke.stronger);
                }
            } else if self.gets_up_in_smoke(unit, now) {
                self.smoke_raises(unit, *by);
            }
        }
    }

    /// It lies long enough, was never raised before, and is nobody with a name of their own.
    fn gets_up_in_smoke(&self, unit: UnitId, now: f32) -> bool {
        let m = &self.mobs[&unit];
        let lies = m.dead_since.is_some_and(|t| now - t >= self.rules.ai.nests.rises_s);
        lies && !self.fight.raised(unit) && !m.boss && m.rank != Rank::Boss
    }

    fn smoke_raises(&mut self, unit: UnitId, by: UnitId) {
        let feet = self.mobs[&unit].feet;
        let foe = (self.players.values())
            .filter(|p| p.dead_since.is_none())
            .map(|p| (p.unit, super::nests::interaction(feet, p.feet)))
            .filter(|(_, far)| *far <= NEAR_M)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((foe, _)) = foe {
            self.fight.rise(unit, self.rules.ai.nests.rises_health, by, Some(foe));
            self.fight.give_status(unit, &self.rules.ai.nests.gets_up.clone());
            self.crew_says(unit, CrewWord::GetsUp);
        }
    }

    /// Somebody knocked it over: its coals lie before it, and burn for whoever did.
    pub(super) fn censer_falls(&mut self, unit: UnitId, by: UnitId) {
        let Some(m) = self.mobs.get(&unit).filter(|m| m.source) else { return };
        let (feet, source) = (m.feet, self.rules.mobs.sources.kinds.get(&m.creature));
        if let Some(smoke) = source.and_then(|s| s.smoke.clone()) {
            self.fight.spill(by, feet, &smoke.spills);
            self.crew_says(unit, CrewWord::Hatches);
        }
    }
}

#[cfg(test)]
#[path = "host_censers_tests.rs"]
mod tests;
