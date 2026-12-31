//! A pair that goes `veiled`: out of a fight nothing shows of it but a shimmer in the air. The veil
//! is a status like any other, so its look, its end and what a guest sees of it come from there
//! (`ai.json` `crew.veil`, `fx.json`). It falls as they are about to strike.
use super::Band;
use crate::host::{Host, UnitId};
use solvane_base::flat;
use std::collections::BTreeMap;

/// Renewed when less than this is left of it (s): they think twice a second.
const REFRESH_S: f32 = 1.2;

/// Until when (s) each of them does without it.
#[derive(Default)]
pub(super) struct Veil(BTreeMap<UnitId, f32>);

impl Host {
    pub(super) fn crew_veils(&mut self, band: &mut Band, now: f32) {
        let veiled = (0..band.crew.pairs.len()).filter(|i| band.crew.pairs[*i].veiled);
        let units: Vec<UnitId> = veiled.flat_map(|i| self.crew_units(band, Some(i))).collect();
        band.veil.0.retain(|u, until| units.contains(u) && now < *until);
        for u in units {
            if self.shows_itself(u) {
                band.veil.0.insert(u, now + self.rules.ai.crew.veil_back_s);
                let id = self.rules.ai.crew.veil.id.clone();
                self.fight.end_tagged(u, &[&id]);
            } else if !band.veil.0.contains_key(&u) {
                let veil = &self.rules.ai.crew.veil;
                if self.fight.status_remaining(u, &veil.id).is_none_or(|left| left < REFRESH_S) {
                    let veil = veil.clone();
                    self.fight.give_status(u, &veil);
                }
            }
        }
    }

    /// Whether this one is about to strike, or was found out.
    fn shows_itself(&self, u: UnitId) -> bool {
        let unit = self.fight.unit(u);
        let near = |t: UnitId| flat::dist(self.fight.unit(t).pos(), unit.pos()) <= self.rules.ai.crew.veil_drops_m;
        unit.charmed() || unit.engaged() && (unit.casting() || unit.hp() < self.fight.max_hp(u) || unit.target().is_some_and(near))
    }

    /// Whether nothing shows of it but a shimmer.
    pub(in crate::host) fn goes_veiled(&self, u: UnitId) -> bool {
        self.fight.status_remaining(u, &self.rules.ai.crew.veil.id).is_some()
    }
}
