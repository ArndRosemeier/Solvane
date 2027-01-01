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
    /// A roster row, including a defensive minion. Checked on the host.
    DismissOne(UnitId),
    /// Look after this major pet: spells on "your pet" go to it.
    Choose(UnitId),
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

    pub fn staying(&self, id: UnitId) -> bool {
        self.units.get(id).is_some_and(|u| u.orders.staying())
    }

    /// Recall a stranded follower without changing the others.
    pub fn recall_one(&mut self, owner: UnitId, pet: UnitId) -> bool {
        self.pet_owner(pet) == Some(owner) && self.order_one(owner, pet, PetCommand::Follow)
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

    /// Combat orders go to the major summons together. Even a forged guest
    /// order cannot send a minion to pull a distant enemy.
    pub fn command_pet(&mut self, owner: UnitId, command: PetCommand) -> bool {
        if let PetCommand::Choose(pet) = command {
            return self.choose_pet(owner, pet);
        }
        let dismiss = match command {
            PetCommand::DismissOne(pet) => Some(pet),
            PetCommand::Dismiss => self.pet_of(owner),
            _ => None,
        };
        if let Some(pet) = dismiss {
            if self.pet_owner(pet) != Some(owner) {
                return false;
            }
            let name = self.units[pet].sheet.name.clone();
            // This order runs outside step, which normally reports lost effects.
            let before = self.events.is_some().then(|| self.status_sets());
            self.release_one(owner, pet);
            if let Some(before) = before {
                self.statuses_gone(before);
            }
            self.say(|| format!("{name} is dismissed"));
            return true;
        }
        let pets: Vec<_> = self.major_pets(owner).collect();
        !pets.is_empty() && pets.into_iter().all(|pet| self.order_one(owner, pet, command))
    }

    fn order_one(&mut self, owner: UnitId, pet: UnitId, command: PetCommand) -> bool {
        let mut orders = self.units[pet].orders;
        match command {
            PetCommand::Dismiss | PetCommand::DismissOne(_) | PetCommand::Choose(_) => unreachable!("handled above"),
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
        for pet in self.pets_of(owner).collect::<Vec<_>>() {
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
        if self.engage_new && self.space.is_none() && !self.units[pet].minion() {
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
                && enemy.target.is_some_and(|victim| {
                    self.units[victim].alive && self.pet_owner(victim) != Some(owner)
                })
            {
                // Healing an ally can put us on a threat list. Defensive
                // waits for an attack on this owner or one of its pets.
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
        self.combat_refs.iter().copied()
            .filter_map(|t| Some((priority(t)?, current != Some(t), t)))
            .min()
            .map(|(_, _, t)| t)
    }
}
