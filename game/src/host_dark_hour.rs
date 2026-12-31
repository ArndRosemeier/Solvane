//! The dark hour of a place (docs/dungeons/dark_hours.md): from time to time the light of some of
//! its wings turns, and whoever lives there is stronger until it is over. The place's own file
//! (`dark_hour` in `data/dungeons/<id>.json`) says when, how long and where; how much stronger is
//! in `ai.json` `dark_hour`. It hangs on the host's clock alone, so every guest draws the same
//! light (`dungeon/dark_light.rs`), and nothing of it is saved.
use super::{Event, Host, PlayerId, UnitId, TICK_HZ};
use solvane_areas::dungeon::HazardPhase;
use std::collections::BTreeMap;

/// So often a second the host looks who stands in it.
const LOOKS_HZ: u64 = 4;

/// Whom the host has told that the light turns: the place they were told of.
pub(super) type Told = BTreeMap<PlayerId, usize>;

impl Host {
    pub(super) fn dark_hour_tick(&mut self, now: f32) {
        if !self.tick.is_multiple_of(TICK_HZ as u64 / LOOKS_HZ) {
            return;
        }
        for (i, w) in self.dungeons.dark() {
            let Some(hour) = w.dark_hour() else { continue };
            let phase = hour.phase(now);
            let visitors: Vec<(PlayerId, [f32; 3])> = self.population_players().map(|(who, p)| (who, p.feet)).collect();
            for (who, feet) in visitors {
                let told = self.dark_told.get(&who) == Some(&i);
                if phase != HazardPhase::Dormant && !told && w.dark_at(feet) {
                    self.dark_told.insert(who, i);
                    self.emit(Event::LightTurns { who, says: hour.says.clone(), dark: true });
                } else if phase == HazardPhase::Dormant && told {
                    self.dark_told.remove(&who);
                    self.emit(Event::LightTurns { who, says: hour.over.clone(), dark: false });
                }
            }
            let Some(left) = hour.left_s(now) else { continue };
            let here: Vec<(UnitId, bool)> = (self.mobs.awake().iter())
                .filter(|&&u| self.camps.get(self.mobs[&u].camp).is_some_and(|c| self.dungeons.is_of(&c.id, i)))
                .filter(|&&u| self.fight.unit(u).alive() && !self.fight.unit(u).charmed())
                .map(|&u| (u, w.dark_at(self.mobs[&u].feet)))
                .collect();
            let mut stronger = self.rules.ai.dark_hour.stronger.clone();
            stronger.duration = left;
            for (unit, dark) in here {
                let has = self.fight.status_remaining(unit, &stronger.id).is_some();
                if dark && !has {
                    self.fight.give_status(unit, &stronger);
                } else if !dark && has {
                    self.fight.end_tagged(unit, &[&stronger.id]);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "host_dark_hour_tests.rs"]
mod tests;
