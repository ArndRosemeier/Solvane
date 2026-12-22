//! Every mob of this world, and which of them are there to be seen.
//!
//! Whether a mob is gone (faded, dozing, held or parked) stands on the mob
//! and in the set of those awake, which the tick and the guests' snapshots
//! walk. Both are private here: [`Mobs::set_gone`] writes them together.

use super::Mob;
use crate::host::UnitId;
use std::collections::{BTreeMap, BTreeSet};

/// Whether a mob is gone from the world. Only [`Mobs`] changes it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gone(bool);

impl Gone {
    /// For a mob about to be added ([`Mobs::insert`]).
    pub(super) fn from_the_start(gone: bool) -> Self {
        Self(gone)
    }
}

impl Mob {
    /// Gone from the world: neither living in it nor lying as a corpse.
    pub fn gone(&self) -> bool {
        self.gone.0
    }
}

/// Reads like the map it holds.
#[derive(Default)]
pub(super) struct Mobs {
    all: BTreeMap<UnitId, Mob>,
    /// Exactly those of `all` that are not gone.
    awake: BTreeSet<UnitId>,
}

impl std::ops::Deref for Mobs {
    type Target = BTreeMap<UnitId, Mob>;
    fn deref(&self) -> &Self::Target {
        &self.all
    }
}

impl Mobs {
    /// Adds a mob under its own unit, in place of any that was there.
    pub(super) fn insert(&mut self, mob: Mob) {
        let (unit, gone) = (mob.unit, mob.gone());
        self.all.insert(unit, mob);
        self.set_gone(unit, gone);
    }

    pub(super) fn remove(&mut self, unit: UnitId) -> Option<Mob> {
        self.awake.remove(&unit);
        self.all.remove(&unit)
    }

    pub(super) fn get_mut(&mut self, unit: &UnitId) -> Option<&mut Mob> {
        self.all.get_mut(unit)
    }

    pub(super) fn values_mut(&mut self) -> impl Iterator<Item = &mut Mob> {
        self.all.values_mut()
    }

    /// Calls `each` with every mob that is awake, by unit.
    pub(super) fn each_awake(&mut self, mut each: impl FnMut(&mut Mob)) {
        for unit in &self.awake {
            if let Some(m) = self.all.get_mut(unit) {
                each(m);
            }
        }
    }

    /// Takes a mob out of the world's sight, or puts it back. A unit that is
    /// no mob stays as it is.
    pub(super) fn set_gone(&mut self, unit: UnitId, gone: bool) {
        let Some(m) = self.all.get_mut(&unit) else {
            return;
        };
        m.gone = Gone(gone);
        if gone {
            self.awake.remove(&unit);
        } else {
            self.awake.insert(unit);
        }
    }

    pub(super) fn awake(&self) -> &BTreeSet<UnitId> {
        &self.awake
    }
}
