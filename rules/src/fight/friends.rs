//! What a fighter knows of its own side: who of them is near, who is hurt,
//! who has just fallen, and whether the alarm is up. Conditions of a rotation
//! read it (`friend_hurt`, `alone`, `alarm_up`, `recent` `friend_died`), for
//! mobs and for players' companions alike.

use super::{Aim, Fight, Side, UnitId, EV_FRIEND_DIED};

impl Fight<'_> {
    /// The living of `id`'s side within `songs.range` of it, itself and pets left out.
    fn friends_near(&self, id: UnitId) -> impl Iterator<Item = UnitId> + '_ {
        let reach = self.rules.combat.songs.range;
        self.alive_units.iter().copied().filter(move |&o| {
            o != id
                && self.units[o].owner.is_none()
                && self.friends(o, id)
                && self.distance(id, o) <= reach
        })
    }

    /// The friend near `id` who has lost the largest share of their health,
    /// and the share they have left. Nobody unhurt.
    pub(super) fn most_hurt_friend(&self, id: UnitId) -> Option<(UnitId, f32)> {
        self.friends_near(id)
            .map(|o| (o, self.units[o].hp / self.max_hp(o)))
            .filter(|(_, left)| *left < 0.999)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Nobody of its side is near: it stands alone.
    pub(super) fn alone(&self, id: UnitId) -> bool {
        self.friends_near(id).next().is_none()
    }

    /// Two or more enemies fight `id` or its pet, or did in this fight less
    /// than `lingers` seconds ago: how much of that time is left.
    pub fn outnumbered(&self, id: UnitId, lingers: f32) -> Option<f32> {
        self.units[id].crowd_at.map(|at| lingers - (self.t - at)).filter(|left| *left >= 0.)
    }

    pub(super) fn count_foes(&mut self, id: UnitId) {
        if self.units[id].side != Side::Players || self.units[id].owner.is_some() {
            return;
        }
        if !self.units[id].engaged {
            self.units[id].crowd_at = None;
            return;
        }
        let pet = self.pet_of(id);
        let fights = |o: &&UnitId| {
            let u = &self.units[**o];
            u.engaged && u.target.is_some_and(|t| t == id || Some(t) == pet) && self.foes(**o, id)
        };
        if self.alive_units.iter().filter(fights).nth(1).is_some() {
            self.units[id].crowd_at = Some(self.t);
        }
    }

    /// `id` has just died: its friends who are near saw it, and a mob lies
    /// there to be raised (`Effects::raise_fallen`).
    pub(super) fn mourn(&mut self, id: UnitId) {
        if self.units[id].side == Side::Mobs && self.units[id].owner.is_none() {
            self.fallen.insert(id);
        }
        let near: Vec<UnitId> = self.friends_near(id).collect();
        for o in near {
            self.units[o].events.insert(EV_FRIEND_DIED, self.t);
        }
    }

    /// Whom a step of a rotation is aimed at.
    pub(super) fn aimed_at(&self, id: UnitId, aim: Aim) -> Option<UnitId> {
        match aim {
            Aim::Foe => self.units[id].target,
            Aim::HurtFriend => self.most_hurt_friend(id).map(|(o, _)| o),
        }
    }

    /// The alarm is up for this unit, or calm again. Whoever keeps a den's
    /// peace says so (the game's `Host::raise_alarm`); the fight only lets a
    /// rotation ask (`alarm_up`, `alarm_down`).
    pub fn set_alarmed(&mut self, id: UnitId, on: bool) {
        self.units[id].alarmed = on;
    }

    pub fn alarmed(&self, id: UnitId) -> bool {
        self.units[id].alarmed
    }
}
