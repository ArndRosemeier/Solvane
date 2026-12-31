//! Winged beasts that sweep over a spot and breathe frost on it (vent `swoop`,
//! docs/dungeons/swoops.md). The beast is a mob like any other and stays on its perch: only its
//! body is away for a while (`bodies/sweeps.rs`), on the one clock all hazards share. So nothing
//! of a sweep is saved or sent, and it ends the moment the beast has something better to do.
use super::{Host, Mob, UnitId};
use solvane_areas::dungeon::{Flies, HazardZone};
use std::collections::BTreeMap;

/// How long its body is away from its perch (s), from the first shadow on.
pub const AWAY_S: f32 = 9.5;

/// A sweep that goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sweep {
    /// The middle of the spot, and from there to where the line of flight ends (x, z in m).
    pub over: [f32; 3],
    pub lane: [f32; 2],
    /// Seconds since its shadow came.
    pub since_s: f32,
}

impl Host {
    /// Whether `m` is the one who flies for `f`.
    fn flies(&self, m: &Mob, f: &Flies) -> bool {
        m.variant == 0 && self.camps.get(m.camp).is_some_and(|c| c.id == f.by)
    }

    /// Whoever fights, lies dead, serves somebody or is on its way home sweeps over nothing.
    fn free_to_fly(&self, m: &Mob) -> bool {
        let u = self.fight.unit(m.unit);
        u.alive() && !u.engaged() && !u.charmed() && !u.controlled() && !m.returning
    }

    /// Who sweeps over the spot of `f`, if it is free to.
    pub(super) fn sweeper(&self, f: &Flies) -> Option<UnitId> {
        let mut awake = self.mobs.awake().iter().filter_map(|u| self.mobs.get(u));
        awake.find(|m| self.flies(m, f)).filter(|m| self.free_to_fly(m)).map(|m| m.unit)
    }

    /// The same for every spot of `zones`, by its name.
    pub(super) fn sweepers<'a>(&self, zones: impl Iterator<Item = &'a HazardZone>) -> BTreeMap<String, UnitId> {
        zones.filter_map(|z| Some((z.id.clone(), self.sweeper(z.flies.as_ref()?)?))).collect()
    }

    /// The sweep `m` is on now.
    pub fn sweep_of(&self, m: &Mob) -> Option<Sweep> {
        let spot = self.swept_spots().find(|(_, f)| self.flies(m, f)).filter(|_| self.free_to_fly(m));
        let (z, f) = spot?;
        let quiet = z.period_s * (1. - z.warn_frac - z.active_frac);
        let since_s = (self.time_s() - quiet).rem_euclid(z.period_s);
        (since_s < AWAY_S).then_some(Sweep { over: z.center, lane: f.lane, since_s })
    }
}

#[cfg(test)]
#[path = "host_sweeps_tests.rs"]
mod tests;
