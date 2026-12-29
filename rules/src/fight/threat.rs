//! The threat a unit holds against others.

use super::{Fight, Side, UnitId};

pub(super) enum ThreatChange {
    Notice,
    Add(f32),
    Set(f32),
    Taunt,
}

impl Fight<'_> {
    /// Whatever a pet gains, by orders, blows or taunts, its owner gains a
    /// share of (`combat.threat_pet_share`): too little to take the foe off
    /// the pet, enough that it knows who sent it when the pet is gone.
    pub(super) fn record_threat(&mut self, mob: UnitId, who: UnitId, change: ThreatChange) {
        let taunt = matches!(change, ThreatChange::Taunt).then(|| self.taunt_level(mob, who));
        let list = &mut self.units[mob].threat;
        let before = list.on(who);
        match change {
            ThreatChange::Notice => list.notice(who),
            ThreatChange::Add(value) => list.add(who, value),
            ThreatChange::Set(value) => list.set(who, value),
            ThreatChange::Taunt => list.set(who, taunt.unwrap_or(0.0).max(before)),
        }
        let held = list.on(who);
        if held <= 0.0 {
            return;
        }
        self.combat_refs.insert(mob);
        if held > before && self.units[mob].side == Side::Mobs {
            if let Some(owner) = self.pet_owner(who).filter(|o| self.can_target_foe(mob, *o)) {
                let share = (held - before) * self.rules.combat.threat_pet_share;
                self.units[mob].threat.add(owner, share);
            }
        }
    }

    /// Just above everyone who still stands. A pet's taunt does not make a foe forget the
    /// pets its owner lost before: that anger the new one has to earn past.
    fn taunt_level(&self, mob: UnitId, who: UnitId) -> f32 {
        let list = &self.units[mob].threat;
        let owner = self.pet_owner(who);
        let top = (list.0.iter())
            .filter(|h| self.units[h.who].alive)
            .map(|h| if Some(h.who) == owner { h.threat - h.grudge } else { h.threat })
            .fold(0.0, f32::max);
        top * 1.1 + 1.0
    }

    /// Whether a taunt by `who` turned `mob`: always, but for a pet whose
    /// owner the mob is angrier at (see [`Fight::taunt_level`]).
    pub(super) fn taunt_turns(&self, mob: UnitId, who: UnitId) -> bool {
        let list = &self.units[mob].threat;
        self.pet_owner(who).is_none_or(|o| list.on(who) > list.on(o))
    }

    /// `pet` is about to go (killed, dismissed, replaced, or its charm over):
    /// part of what each foe held against it passes to its owner
    /// (`combat.threat_pet_lost`), and what lost pets left there before
    /// doubles: the second pet has a little to beat, the third a lot more
    /// (Arnd, 2026-12-29).
    pub(super) fn leave_quarrels(&mut self, pet: UnitId) {
        let Some(owner) = self.pet_owner(pet) else { return };
        let part = self.rules.combat.threat_pet_lost;
        let foes: Vec<UnitId> = self.combat_refs.iter().copied().collect();
        for foe in foes {
            let held = self.units[foe].threat.on(pet);
            if held > 0.0 && self.units[foe].side == Side::Mobs && self.can_target_foe(foe, owner) {
                self.units[foe].threat.resent(owner, held * part);
            }
        }
    }
}

/// What a unit holds against one other.
#[derive(Clone, Copy, Debug)]
struct Held {
    who: UnitId,
    /// All of it; never 0.
    threat: f32,
    /// The part of it that lost pets left to their owner.
    grudge: f32,
}

/// Threat by unit, those with none left out: a world has thousands of units
/// and each holds threat against a handful (a number for every pair took
/// 67 MB in Veridia). Mutate only via Fight::record_threat, Fight::leave_quarrels
/// or reductions here.
#[derive(Clone, Debug, Default)]
pub(super) struct Threat(
    /// By unit, ascending.
    Vec<Held>,
);

impl Threat {
    pub fn on(&self, other: UnitId) -> f32 {
        self.find(other).map_or(0.0, |i| self.0[i].threat)
    }

    fn set(&mut self, other: UnitId, threat: f32) {
        match (self.find(other), threat == 0.0) {
            (Ok(i), true) => drop(self.0.remove(i)),
            (Ok(i), false) => {
                self.0[i].threat = threat;
                self.0[i].grudge = self.0[i].grudge.min(threat);
            }
            (Err(_), true) => {}
            (Err(i), false) => self.0.insert(i, Held { who: other, threat, grudge: 0.0 }),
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

    /// One more lost pet: the grudge so far doubles, and `more` comes on top.
    /// A pet's taunt does not outdo it.
    fn resent(&mut self, other: UnitId, more: f32) {
        let more = more + self.find(other).map_or(0.0, |i| self.0[i].grudge);
        self.add(other, more);
        if let Ok(i) = self.find(other) {
            self.0[i].grudge += more;
        }
    }

    pub(super) fn reduce(&mut self, other: UnitId, fraction: f32) {
        let left = 1.0 - fraction.clamp(0.0, 1.0);
        if let Ok(i) = self.find(other) {
            self.0[i].grudge *= left;
        }
        self.set(other, self.on(other) * left);
    }

    pub(super) fn forget(&mut self, other: UnitId) {
        self.set(other, 0.0);
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    /// Everyone it holds threat against, by unit number.
    pub fn iter(&self) -> impl Iterator<Item = (UnitId, f32)> + '_ {
        self.0.iter().map(|h| (h.who, h.threat))
    }

    /// The most it holds against anyone.
    pub fn top(&self) -> f32 {
        self.iter().map(|(_, t)| t).fold(0.0, f32::max)
    }

    fn find(&self, other: UnitId) -> Result<usize, usize> {
        self.0.binary_search_by_key(&other, |h| h.who)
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
