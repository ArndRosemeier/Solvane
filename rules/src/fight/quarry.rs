//! One mob that goes for another because it is hungry (host_prey.rs). It holds for these two
//! alone: their teams stay at peace, and nobody of either side joins in.
//! Also a mob a spell has turned on its own friend (`Cc::Turn`): the same, while the spell lasts.
use super::{Cc, Fight, UnitId};

/// How far a turned mob looks for a friend to go for, in metres.
pub const TURN_REACH_M: f32 = 20.0;
/// What the two do to each other, times their usual: they know each other's weak spots.
const TURNED_MIGHT: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Quarry {
    hunter: UnitId,
    prey: UnitId,
    /// What the hunter bites its prey for, times its usual.
    might: f32,
    /// A spell did it: both bite so hard, and it ends with the spell on the hunter.
    turned: bool,
}

impl Fight<'_> {
    /// `hunter` may fight `prey`, and `prey` may fight back, until one of them dies, leaves the
    /// fight or [`Fight::call_off`]. A bite does `might` times its usual harm.
    pub fn set_quarry(&mut self, hunter: UnitId, prey: UnitId, might: f32) {
        self.call_off(hunter);
        self.quarries.push(Quarry { hunter, prey, might, turned: false });
    }

    /// The nearest friend of `id` who fights beside it, within `m` metres.
    pub(super) fn friend_in_fight(&self, id: UnitId, m: f32) -> Option<UnitId> {
        (self.alive_units.iter().copied())
            .filter(|&f| f != id && self.units[f].engaged && self.friends(f, id) && !self.units[f].captive())
            .map(|f| (f, self.distance(id, f)))
            .filter(|(_, d)| *d <= m)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(f, _)| f)
    }

    /// `id` goes for the nearest of its friends until the spell on it ends.
    pub(super) fn turn_on_friend(&mut self, id: UnitId) {
        if let Some(friend) = self.friend_in_fight(id, TURN_REACH_M) {
            self.call_off(id);
            self.quarries.push(Quarry { hunter: id, prey: friend, might: TURNED_MIGHT, turned: true });
        }
    }

    fn holds(&self, q: &Quarry) -> bool {
        !q.turned || self.has_cc(q.hunter, Cc::Turn)
    }

    /// Whom `id` has to fight because a spell turned one of the two on the other.
    pub(super) fn turned_foe(&self, id: UnitId) -> Option<UnitId> {
        let q = self.quarries.iter().find(|q| q.turned && (q.hunter == id || q.prey == id) && self.holds(q))?;
        let other = if q.hunter == id { q.prey } else { q.hunter };
        // Who cannot be turned keeps its eyes on the players, and only takes the blows.
        let steady = q.prey == id && self.units[id].sheet.keeps_its_head();
        (self.units[other].alive && !steady).then_some(other)
    }

    /// The hunt of `hunter` is over, or that for `id` as prey.
    pub fn call_off(&mut self, id: UnitId) {
        self.quarries.retain(|q| q.hunter != id && q.prey != id);
    }

    /// Whether one of the two hunts the other.
    pub(super) fn hunts(&self, a: UnitId, b: UnitId) -> bool {
        self.quarries.iter().any(|q| ((q.hunter, q.prey) == (a, b) || (q.hunter, q.prey) == (b, a)) && self.holds(q))
    }

    /// How many times its usual harm a blow of `user` does to `target`.
    pub(super) fn bite(&self, user: UnitId, target: UnitId) -> f32 {
        let bites = |q: &&Quarry| {
            ((q.hunter, q.prey) == (user, target) || q.turned && (q.prey, q.hunter) == (user, target)) && self.holds(q)
        };
        self.quarries.iter().find(bites).map_or(1.0, |q| q.might)
    }
}
