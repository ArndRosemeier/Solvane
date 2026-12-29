//! A summon has its own combat target. The owner selects a unit to inspect;
//! only Attack copies that selection into the pet's orders.

use super::{Cc, Fight, UnitId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PetStance {
    Aggressive,
    #[default]
    Defensive,
    Passive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PetCommand {
    Attack,
    Stay,
    Follow,
    Stance(PetStance),
    /// Send the pet away: a summon vanishes, a charmed mob is let go.
    Dismiss,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Order {
    #[default]
    Assist,
    Attack,
    Stay,
    Recall,
}

/// Mutate only via Fight::command_pet and its combat transitions. The
/// committed target is the unit's normal target, including on the wire.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct PetOrders {
    stance: PetStance,
    order: Order,
}

impl PetOrders {
    pub(super) fn stance(self) -> PetStance {
        self.stance
    }

    pub(super) fn staying(self) -> bool {
        self.order == Order::Stay
    }

    // Guests present the host's target. They never decide whether to pursue.
    pub(super) fn mirrored(stance: PetStance, staying: bool) -> Self {
        Self {
            stance,
            order: if staying { Order::Stay } else { Order::Assist },
        }
    }
}

impl Fight<'_> {
    pub fn pet_stance(&self, owner: UnitId) -> PetStance {
        self.pet_of(owner)
            .map_or(PetStance::default(), |p| self.units[p].orders.stance())
    }

    pub fn pet_staying(&self, owner: UnitId) -> bool {
        self.pet_of(owner)
            .is_some_and(|p| self.units[p].orders.staying())
    }

    /// The host additionally checks range and sight at the time of the order.
    pub fn pet_can_attack(&self, owner: UnitId) -> bool {
        self.pet_attack_pair(owner).is_some()
    }

    fn pet_attack_pair(&self, owner: UnitId) -> Option<(UnitId, UnitId)> {
        Some((self.pet_of(owner)?, self.selected_foe(owner)?))
    }

    /// Commands apply to this owner's living pet only. Replacing the
    /// summon starts afresh. A bad Attack must not cancel a previous order.
    pub fn command_pet(&mut self, owner: UnitId, command: PetCommand) -> bool {
        let Some(pet) = self.pet_of(owner) else {
            return false;
        };
        if command == PetCommand::Dismiss {
            let name = self.units[pet].sheet.name.clone();
            // This order runs outside step, which normally reports lost effects.
            let before = self.events.is_some().then(|| self.status_sets());
            self.dismiss_pet(pet);
            if let Some(before) = before {
                self.statuses_gone(before);
            }
            self.say(|| format!("{name} is dismissed"));
            return true;
        }
        let mut orders = self.units[pet].orders;
        match command {
            PetCommand::Dismiss => unreachable!("handled above"),
            PetCommand::Attack => {
                let Some((_, target)) = self.pet_attack_pair(owner) else {
                    return false;
                };
                self.aggro(target, pet);
                orders.order = Order::Attack;
                self.set_pet_target(pet, Some(target));
            }
            PetCommand::Stay => orders.order = Order::Stay,
            PetCommand::Follow => {
                // Don't send the pet straight back to the same fight.
                orders.order = if self.units[owner].engaged {
                    Order::Recall
                } else {
                    Order::Assist
                };
            }
            PetCommand::Stance(stance) => {
                orders.stance = stance;
                if !orders.staying() {
                    orders.order = Order::Assist;
                }
            }
        }
        self.units[pet].orders = orders;
        self.choose_pet_target(owner, pet);
        true
    }

    pub(super) fn end_pet_encounter(&mut self, owner: UnitId) {
        if let Some(pet) = self.pet_of(owner) {
            if !self.units[pet].orders.staying() {
                self.units[pet].orders.order = Order::Assist;
            }
            self.set_pet_target(pet, None);
        }
    }

    fn set_pet_target(&mut self, pet: UnitId, target: Option<UnitId>) {
        if self.units[pet].target != target {
            self.stop_cast(pet);
            self.units[pet].target = target;
        }
    }

    pub(super) fn choose_pet_target(&mut self, owner: UnitId, pet: UnitId) {
        let target = self.pet_opponent(owner, pet);
        self.set_pet_target(pet, target);
    }

    fn pet_opponent(&mut self, owner: UnitId, pet: UnitId) -> Option<UnitId> {
        let orders = self.units[pet].orders;
        if !self.units[owner].engaged || matches!(orders.order, Order::Stay | Order::Recall) {
            return None;
        }
        let current = self.selected_foe(pet);
        if orders.order == Order::Attack {
            if current.is_some_and(|t| {
                self.units[t].holds_threat(owner, Some(pet)) || self.unnoticed(pet)
            }) {
                return current;
            }
            self.units[pet].orders.order = Order::Assist;
        }
        if orders.stance == PetStance::Passive {
            return None;
        }
        // The balance simulator's engage() starts a single encounter, with
        // no host and no other creatures to inspect. Preserve its rotation.
        if self.engage_new && self.space.is_none() {
            return self.selected_foe(owner);
        }

        // Defensive sticks with the first attacker. Aggressive gives priority
        // to an enemy still after the owner over one already held by the pet.
        let priority = |t: UnitId| {
            let enemy = &self.units[t];
            if !enemy.holds_threat(owner, Some(pet))
                || !self.foes(pet, t)
                || self.has_cc(t, Cc::Mez)
            {
                None
            } else if enemy.target == Some(owner) {
                Some(0)
            } else if orders.stance == PetStance::Defensive
                && current != Some(t)
                && enemy
                    .target
                    .is_some_and(|victim| victim != pet && self.units[victim].alive)
            {
                // Healing an ally can put us on a threat list. Defensive
                // waits for an attack before committing to a new foe.
                None
            } else if enemy.target != Some(pet) && enemy.threat_on(owner) > 0. {
                Some(1)
            } else {
                Some(2)
            }
        };
        if let Some(t) = current {
            if priority(t).is_some_and(|p| p == 0 || orders.stance == PetStance::Defensive) {
                return current;
            }
        }
        (0..self.units.len())
            .filter_map(|t| Some((priority(t)?, current != Some(t), t)))
            .min()
            .map(|(_, _, t)| t)
    }
}
