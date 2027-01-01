//! Living ownership and the order in which control is lost. A dead summon may
//! still name its owner (kill credit, guest snapshots). It no longer belongs
//! to the roster, so that link alone never authorizes a command.

use super::{Fight, Pastime, Rules, StatusDef, Unit, UnitId};

/// Mutate only via Fight::bind_pet / unbind_pet, or the host mirror.
#[derive(Clone, Debug, Default)]
pub(super) struct Roster(Vec<UnitId>);

impl Unit {
    pub fn minion(&self) -> bool {
        self.pet_kind().and_then(Rules::train_status).is_some()
    }

    pub(super) fn mirror_roster(&mut self, pets: &[UnitId]) {
        self.roster.0.clear();
        self.roster.0.extend_from_slice(pets);
    }
}

impl Fight<'_> {
    /// Every living follower, oldest first. Guest snapshots can arrive before
    /// either endpoint of the link. Insist that both already agree.
    pub fn pets_of(&self, owner: UnitId) -> impl DoubleEndedIterator<Item = UnitId> + '_ {
        self.units
            .get(owner)
            .into_iter()
            .flat_map(|u| u.roster.0.iter().copied())
            .filter(move |&id| {
                self.units
                    .get(id)
                    .is_some_and(|p| p.alive && p.owner == Some(owner))
            })
    }

    pub fn major_pets(&self, owner: UnitId) -> impl DoubleEndedIterator<Item = UnitId> + '_ {
        self.pets_of(owner).filter(|&p| !self.units[p].minion())
    }

    /// The most recent major pet supplies elemental damage and receives
    /// single-target pet spells. A procession never displaces it.
    pub fn pet_of(&self, owner: UnitId) -> Option<UnitId> {
        self.major_pets(owner).next_back()
    }

    pub(super) fn pet_owner(&self, id: UnitId) -> Option<UnitId> {
        let owner = self.units.get(id)?.owner?;
        self.pets_of(owner).any(|p| p == id).then_some(owner)
    }

    pub(super) fn holds_family_threat(&self, foe: UnitId, owner: UnitId) -> bool {
        let enemy = &self.units[foe];
        enemy.holds_threat(owner, None) || self.pets_of(owner).any(|p| enemy.holds_threat(p, None))
    }

    /// The one major pet displaced by this cast, if any. Only a specialist
    /// can field the different members of its own family together.
    pub fn pet_replaced_by(&self, owner: UnitId, kind: &str) -> Option<UnitId> {
        let rules = &self.rules.mobs.pet_rules;
        let collective = self
            .units
            .get(owner)?
            .sheet
            .tags
            .contains(&rules.collective_owner_tag)
            && self
                .rules
                .pet(kind)
                .is_ok_and(|p| p.tags.contains(&rules.collective_pet_tag));
        self.major_pets(owner).find(|&p| {
            let old = &self.units[p];
            !collective
                || old.pet_kind() == Some(kind)
                || !old.sheet.tags.contains(&rules.collective_pet_tag)
        })
    }

    pub(super) fn bind_pet(&mut self, owner: UnitId, pet: UnitId) {
        debug_assert_eq!(self.units[pet].owner, Some(owner));
        debug_assert!(!self.units[owner].roster.0.contains(&pet));
        self.units[owner].roster.0.push(pet);
        if !self.units[pet].minion() {
            self.refresh_pet_boon(owner);
        }
    }

    pub(super) fn unbind_pet(&mut self, pet: UnitId) {
        let Some(owner) = self.pet_owner(pet) else {
            return;
        };
        self.units[owner].roster.0.retain(|&p| p != pet);
        if let Some(status) = self.units[pet].pet_kind().and_then(Rules::train_status) {
            if !self
                .pets_of(owner)
                .any(|p| self.units[p].pet_kind() == self.units[pet].pet_kind())
            {
                let status = status.to_owned();
                self.units[owner].statuses.retain(|s| s.def.id != status);
                self.cap_hp(owner);
            }
        } else {
            self.refresh_pet_boon(owner);
        }
    }

    /// Release a living pet, ignoring stale or foreign ids. A charm breaks
    /// with the usual hostility, including when upkeep fails.
    pub fn release_one(&mut self, owner: UnitId, pet: UnitId) -> bool {
        if self.pet_owner(pet) != Some(owner) {
            return false;
        }
        self.dismiss_pet(pet);
        true
    }

    pub fn release_pet(&mut self, owner: UnitId) {
        for pet in self.pets_of(owner).collect::<Vec<_>>() {
            self.dismiss_pet(pet);
        }
    }

    pub(super) fn start_train(&mut self, owner: UnitId, status: &StatusDef) {
        if status.pastime.is_none() {
            return;
        }
        self.end_orphaned_train(owner);
        let Some(Pastime::Train { count, .. }) = status.pastime.as_deref() else {
            return;
        };
        let kind = Rules::minion_kind(&status.id);
        // A refresh never replaces members already killed or dismissed.
        if self
            .pets_of(owner)
            .any(|p| self.units[p].pet_kind() == Some(&kind))
        {
            return;
        }
        for _ in 0..*count {
            self.summon(owner, &kind).expect("train validated at load");
        }
    }

    /// Toggle, buff cancellation, cleansing, stacking and unlearning all
    /// withdraw the same followers. Never spawn from status polling.
    pub(super) fn end_orphaned_train(&mut self, owner: UnitId) {
        let gone: Vec<_> = self
            .pets_of(owner)
            .filter(|&pet| {
                self.units[pet]
                    .pet_kind()
                    .and_then(Rules::train_status)
                    .is_some_and(|id| !self.units[owner].statuses.iter().any(|s| s.def.id == id))
            })
            .collect();
        for pet in gone {
            self.dismiss_pet(pet);
        }
    }
}
