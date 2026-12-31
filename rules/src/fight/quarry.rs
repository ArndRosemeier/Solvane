//! One mob that goes for another because it is hungry (host_prey.rs). It holds for these two
//! alone: their teams stay at peace, and nobody of either side joins in.
use super::{Fight, UnitId};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Quarry {
    hunter: UnitId,
    prey: UnitId,
    /// What the hunter bites its prey for, times its usual.
    might: f32,
}

impl Fight<'_> {
    /// `hunter` may fight `prey`, and `prey` may fight back, until one of them dies, leaves the
    /// fight or [`Fight::call_off`]. A bite does `might` times its usual harm.
    pub fn set_quarry(&mut self, hunter: UnitId, prey: UnitId, might: f32) {
        self.call_off(hunter);
        self.quarries.push(Quarry { hunter, prey, might });
    }

    /// The hunt of `hunter` is over, or that for `id` as prey.
    pub fn call_off(&mut self, id: UnitId) {
        self.quarries.retain(|q| q.hunter != id && q.prey != id);
    }

    /// Whether one of the two hunts the other.
    pub(super) fn hunts(&self, a: UnitId, b: UnitId) -> bool {
        self.quarries.iter().any(|q| (q.hunter, q.prey) == (a, b) || (q.hunter, q.prey) == (b, a))
    }

    /// How many times its usual harm a blow of `user` does to `target`.
    pub(super) fn bite(&self, user: UnitId, target: UnitId) -> f32 {
        self.quarries.iter().find(|q| (q.hunter, q.prey) == (user, target)).map_or(1.0, |q| q.might)
    }
}
