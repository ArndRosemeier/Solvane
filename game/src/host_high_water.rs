//! High water (docs/dungeons/high_water.md): from time to time the canals of a place rise over
//! their quays. The place's own file (`high_water` in `data/dungeons/<id>.json`) says when, how
//! high and for how long. It hangs on the host's clock alone, so every guest draws the same water
//! (`dungeon/high_water.rs`), and nothing of it is saved. Who lies on a quay and gets up with the
//! water: `host_nests/water.rs`.
use super::{Event, Host, PlayerId, TICK_HZ};
use solvane_areas::dungeon::HazardPhase;
use std::collections::BTreeMap;

/// So often a second the host looks who is told.
const LOOKS_HZ: u64 = 4;

/// Whom the host has told that the water comes: the place they were told of.
pub(super) type Told = BTreeMap<PlayerId, usize>;

impl Host {
    pub(super) fn high_water_tick(&mut self, now: f32) {
        let looks = self.tick.is_multiple_of(TICK_HZ as u64 / LOOKS_HZ);
        for (i, w) in self.dungeons.canals() {
            w.set_water_clock(now);
            let Some(h) = w.high_water().filter(|_| looks) else { continue };
            let low = h.phase(now) == HazardPhase::Dormant;
            let visitors: Vec<(PlayerId, [f32; 3])> = self.population_players().map(|(who, p)| (who, p.feet)).collect();
            for (who, feet) in visitors {
                let told = self.water_told.get(&who) == Some(&i);
                if !low && !told && w.hears_high_water(feet) {
                    self.water_told.insert(who, i);
                    self.emit(Event::WaterTurns { who, says: h.says.clone(), rises: true });
                } else if low && told {
                    self.water_told.remove(&who);
                    self.emit(Event::WaterTurns { who, says: h.over.clone(), rises: false });
                }
            }
        }
    }
}
