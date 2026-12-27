//! The threat a unit holds against others.

use super::{Fight, Side, UnitId};

pub(super) enum ThreatChange {
    Notice,
    Add(f32),
    Set(f32),
    Taunt,
}

impl Fight<'_> {
    /// Orders, damage and taunts all implicate the charmer. Give them one
    /// entry without taking the target from the pet or building up each hit.
    pub(super) fn record_threat(&mut self, mob: UnitId, who: UnitId, change: ThreatChange) {
        let list = &mut self.units[mob].threat;
        match change {
            ThreatChange::Notice => list.notice(who),
            ThreatChange::Add(value) => list.add(who, value),
            ThreatChange::Set(value) => list.set(who, value),
            ThreatChange::Taunt => list.set(who, list.top() * 1.1 + 1.0),
        }
        if list.on(who) <= 0.0 {
            return;
        }
        self.combat_refs.insert(mob);
        if self.units[who].charmed() && self.units[mob].side == Side::Mobs {
            if let Some(owner) = self.pet_owner(who).filter(|o| self.can_target_foe(mob, *o)) {
                self.units[mob].threat.notice(owner);
            }
        }
    }
}

/// Threat by unit, those with none left out: a world has thousands of units
/// and each holds threat against a handful (a number for every pair took
/// 67 MB in Veridia). Mutate only via Fight::record_threat or reductions here.
#[derive(Clone, Debug, Default)]
pub(super) struct Threat(
    /// By unit, ascending; never 0.
    Vec<(UnitId, f32)>,
);

impl Threat {
    pub fn on(&self, other: UnitId) -> f32 {
        self.find(other).map_or(0.0, |i| self.0[i].1)
    }

    fn set(&mut self, other: UnitId, threat: f32) {
        match (self.find(other), threat == 0.0) {
            (Ok(i), true) => drop(self.0.remove(i)),
            (Ok(i), false) => self.0[i].1 = threat,
            (Err(_), true) => {}
            (Err(i), false) => self.0.insert(i, (other, threat)),
        }
    }

    fn notice(&mut self, other: UnitId) {
        if self.on(other) <= 0.0 {
            self.set(other, 1.0);
        }
    }

    fn add(&mut self, other: UnitId, more: f32) {
        self.set(other, self.on(other) + more);
    }

    pub(super) fn reduce(&mut self, other: UnitId, fraction: f32) {
        self.set(other, self.on(other) * (1.0 - fraction.clamp(0.0, 1.0)));
    }

    pub(super) fn forget(&mut self, other: UnitId) {
        self.set(other, 0.0);
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    /// Everyone it holds threat against, by unit number.
    pub fn iter(&self) -> impl Iterator<Item = (UnitId, f32)> + '_ {
        self.0.iter().copied()
    }

    /// The most it holds against anyone.
    pub fn top(&self) -> f32 {
        self.iter().map(|(_, t)| t).fold(0.0, f32::max)
    }

    fn find(&self, other: UnitId) -> Result<usize, usize> {
        self.0.binary_search_by_key(&other, |(u, _)| *u)
    }
}

#[test]
fn threat_keeps_only_those_it_is_held_against() {
    let mut t = Threat::default();
    assert_eq!((t.on(4000), t.top()), (0.0, 0.0));
    t.add(4000, 2.0);
    t.add(7, 1.0);
    t.add(4000, 3.0);
    assert_eq!(t.iter().collect::<Vec<_>>(), [(7, 1.0), (4000, 5.0)]);
    assert_eq!((t.on(7), t.on(8), t.top()), (1.0, 0.0, 5.0));
    t.set(7, 0.0);
    t.set(9, 0.0);
    assert_eq!(t.0.len(), 1, "none is not kept");
    t.clear();
    assert_eq!(t.on(4000), 0.0);
}
