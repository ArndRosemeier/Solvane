//! Who lies on a quay and gets up with the water (`by_water` of a nest that `gets_up`,
//! docs/dungeons/high_water.md). While the water is low they sleep soundly, and nobody wakes them
//! by walking past. Once high water stands over them and a visitor is within `wakes_m`, on
//! whatever floor, they get up and keep their watch, wading. When the water has gone, whoever has
//! nobody to fight lies down again.

use super::super::Host;
use solvane_rules::fight::UnitId;

impl Host {
    pub(super) fn water_wakes(&mut self, camp: usize, now: f32) {
        let [x, z] = self.camps[camp].at;
        let at = [x, self.camps[camp].y.unwrap_or_default(), z];
        let high = self.dungeons.flooded(&self.camps[camp].id, at);
        if !high {
            self.lies_down(camp);
        }
        let Some((thing, hurt_at)) = self.nest_stands(camp).map(|m| (m.unit, m.hurt_at)) else { return };
        self.nest_mends(thing, hurt_at, now);
        let near = if high { self.near_the_water(camp, thing) } else { None };
        self.nest_opens(camp, near, now);
    }

    fn near_the_water(&self, camp: usize, thing: UnitId) -> Option<UnitId> {
        let (wakes_m, at) = (self.camps[camp].nest.as_ref()?.wakes_m, self.mobs.get(&thing)?.feet);
        let far = |p: [f32; 3]| (0..3).map(|k| (p[k] - at[k]).powi(2)).sum::<f32>().sqrt();
        self.players.values()
            .filter(|p| p.dead_since.is_none() && self.fight.foes(thing, p.unit))
            .map(|p| (far(p.feet), p.unit))
            .filter(|(m, _)| *m <= wakes_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, unit)| unit)
    }

    /// Whoever is up and has nobody to fight becomes the thing that lies there.
    fn lies_down(&mut self, camp: usize) {
        let up = self.nest_brood(camp).find(|m| self.fight.unit(m.unit).alive()).map(|m| (m.unit, m.returning));
        let Some((unit, false)) = up.filter(|(u, _)| !self.fight.unit(*u).engaged()) else { return };
        self.dematerialize_unit(camp, unit, false);
        self.nests.open.remove(&camp);
        self.materialize_slot(camp, 0);
    }
}

#[cfg(test)]
#[path = "water_tests.rs"]
mod tests;
