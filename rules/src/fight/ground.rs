//! What an ability leaves on the ground (`Effects::ground`): spilt oil that
//! holds the feet, a fire, hands out of the earth. It works once a second on
//! its owner's foes who stand in it, after a delay in which one can step out,
//! and it ends with its owner. Oil burns for whoever lights it, so a player's
//! spark turns it against those who spilt it.
//!
//! Also here: which way a unit looks, and the fallen who are raised. The
//! effects themselves are applied by `Fight::apply_effects` alone.

use super::{same_floor, Ability, Cause, Fight, FightEvent, Pos, Side, UnitId};
use crate::data::{Condition, DamageType, GroundFx, ObjectAt, RaiseFallenFx, Rank};
use std::sync::Arc;

/// Seconds between two times it works on somebody.
const BEAT_S: f32 = 1.0;
/// Whoever looks at most so far past somebody (degrees) still looks at them.
const FACES_DEG: f32 = 75.0;
/// From here on it is their back.
const BACK_DEG: f32 = 105.0;

/// A patch on the ground now.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub id: u32,
    pub by: UnitId,
    pub at: Pos,
    /// Fight time it begins to work, and ends.
    pub from: f32,
    pub until: f32,
    pub fx: Arc<GroundFx>,
    next: f32,
    cause: Option<Cause>,
}

/// Whom one patch works on in this step, and with what.
pub(super) struct Due {
    pub by: UnitId,
    pub fx: Arc<GroundFx>,
    pub inside: Vec<UnitId>,
    pub cause: Option<Cause>,
}

impl Fight<'_> {
    /// What lies on the ground now.
    pub fn ground(&self) -> &[Patch] {
        &self.ground
    }

    /// A patch that hurts `id` where it stands, now or in a moment: get out.
    pub fn bad_ground(&self, id: UnitId) -> Option<&Patch> {
        self.ground.iter().find(|p| self.foes(p.by, id) && self.stands_in(id, p.at, p.fx.radius))
    }

    fn stands_in(&self, id: UnitId, at: Pos, radius: f32) -> bool {
        let pos = self.units[id].pos;
        same_floor(pos, at) && self.space_distance(pos, at) <= radius
    }

    pub(super) fn lay_ground(&mut self, by: UnitId, target: UnitId, fx: &GroundFx) {
        let at = match fx.at {
            ObjectAt::User => self.units[by].pos,
            ObjectAt::Target => self.units[target].pos,
        };
        self.put_ground(by, at, fx, self.cause.clone());
    }

    /// Something that stands there lays `fx` round itself, without an ability.
    pub fn spread_ground(&mut self, by: UnitId, fx: &GroundFx, cause: Cause) {
        let at = self.units[by].pos;
        self.put_ground(by, at, fx, Some(cause));
    }

    /// Something of the world spills this, and it works for whoever did it.
    pub fn spill(&mut self, by: UnitId, at: Pos, fx: &GroundFx) {
        self.put_ground(by, at, fx, None);
    }

    fn put_ground(&mut self, by: UnitId, at: Pos, fx: &GroundFx, cause: Option<Cause>) {
        self.patches_laid = self.patches_laid.wrapping_add(1);
        let from = self.t + fx.delay;
        let id = self.patches_laid;
        self.ground.push(Patch { id, by, at, from, until: from + fx.duration, fx: Arc::new(fx.clone()), next: from, cause });
        let (kind, radius, delay, seconds) = (fx.kind.clone(), fx.radius, fx.delay, fx.duration);
        self.emit(|_| FightEvent::GroundLaid { id, by, kind, at, radius, delay, seconds });
    }

    /// Takes away what is over, and says on whom the rest works now.
    pub(super) fn ground_due(&mut self) -> Vec<Due> {
        if self.ground.is_empty() {
            return vec![];
        }
        let now = self.t;
        let (stay, over): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.ground).into_iter().partition(|p| p.until > now && self.units[p.by].alive);
        self.ground = stay;
        for p in over {
            self.emit(|_| FightEvent::GroundGone { id: p.id });
        }
        let mut due = vec![];
        let mut burning = vec![];
        for i in 0..self.ground.len() {
            if self.ground[i].next > now {
                continue;
            }
            self.ground[i].next = if self.ground[i].fx.springs { now } else { self.ground[i].next + BEAT_S };
            let p = self.ground[i].clone();
            if let Some(d) = &p.fx.inside.damage {
                burning.push((p.by, p.at, p.fx.radius, d.dtype));
            }
            let mut inside: Vec<UnitId> = (self.alive_units.iter().copied())
                .filter(|&u| {
                    // It never wakes a camp nobody meant to fight.
                    (self.units[u].side == Side::Players || self.units[u].engaged)
                        && self.can_target_foe(p.by, u)
                        && self.stands_in(u, p.at, p.fx.radius)
                })
                .collect();
            if p.fx.springs && !inside.is_empty() {
                let far = |u: &UnitId| self.space_distance(self.units[*u].pos, p.at);
                inside.sort_by(|a, b| far(a).total_cmp(&far(b)));
                inside.truncate(1);
                self.ground[i].until = now;
            }
            if !inside.is_empty() {
                due.push(Due { by: p.by, fx: p.fx, inside, cause: p.cause });
            }
        }
        for (by, at, radius, dtype) in burning {
            self.kindle(by, at, radius, dtype);
        }
        due
    }

    /// Something of kind `dtype` by `by` came down within `radius` of `at`:
    /// ground that takes fire from it burns, for `by`.
    pub(super) fn kindle(&mut self, by: UnitId, at: Pos, radius: f32, dtype: DamageType) {
        while let Some(i) = self.ground.iter().position(|p| {
            p.fx.lit_by == Some(dtype) && same_floor(p.at, at) && self.space_distance(p.at, at) <= p.fx.radius + radius
        }) {
            let p = self.ground.remove(i);
            self.emit(|_| FightEvent::GroundGone { id: p.id });
            let lit = p.fx.lit.as_deref().expect("`lit` checked with `lit_by` at load");
            self.put_ground(by, p.at, lit, p.cause);
        }
    }

    /// Which way unit `id` looks (degrees; 0 is +Z, 90 is +X), or `None`: at its target.
    pub fn set_yaw(&mut self, id: UnitId, yaw_deg: Option<f32>) {
        self.units[id].yaw_deg = yaw_deg;
    }

    /// How far `who` looks past `at` (degrees), where it has a heading of its own.
    fn off_deg(&self, who: UnitId, at: UnitId) -> Option<f32> {
        let yaw = self.units[who].yaw_deg?;
        let (a, b) = (self.units[who].pos, self.units[at].pos);
        Some(solvane_base::angle::turn_deg(yaw, solvane_base::flat::yaw_to(a, b)).abs())
    }

    pub(super) fn looks_toward(&self, who: UnitId, at: UnitId) -> bool {
        self.off_deg(who, at).map_or(self.units[who].target == Some(at), |d| d <= FACES_DEG)
    }

    pub(super) fn turns_back(&self, who: UnitId, at: UnitId) -> bool {
        self.off_deg(who, at).map_or(self.units[who].target != Some(at), |d| d >= BACK_DEG)
    }

    /// The target of a cast that needs its eyes, or its back, has turned round.
    pub(super) fn turned_round(&self, user: UnitId, ab: &Ability, target: UnitId) -> bool {
        ab.requires.iter().any(|c| match c {
            Condition::TargetFaces => !self.looks_toward(target, user),
            Condition::TargetTurnsBack => !self.turns_back(target, user),
            _ => false,
        })
    }

    /// Which way `id` has to look so that a cast now aimed at it comes to nothing.
    pub(super) fn wants_turned(&self, id: UnitId) -> Option<f32> {
        self.alive_units.iter().find_map(|&o| {
            let c = self.units[o].cast.as_ref().filter(|c| c.target == id && c.ability.dodgeable)?;
            let to = solvane_base::flat::yaw_to(self.units[id].pos, self.units[o].pos);
            c.ability.requires.iter().find_map(|r| match r {
                Condition::TargetFaces => Some(to + 180.0),
                Condition::TargetTurnsBack => Some(to),
                _ => None,
            })
        })
    }

    /// The nearest friend of `id` that fell in this fight and can be raised.
    pub(super) fn fallen_friend(&self, id: UnitId, range: f32) -> Option<UnitId> {
        (self.fallen.iter().copied())
            .filter(|&u| {
                let v = &self.units[u];
                !v.raised
                    && matches!(v.sheet.rank, Some(Rank::Minion | Rank::Standard | Rank::Veteran))
                    && self.friends(u, id)
            })
            .map(|u| (u, self.distance(id, u)))
            .filter(|(_, d)| *d <= range)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(u, _)| u)
    }

    pub(super) fn raise_fallen(&mut self, by: UnitId, fx: &RaiseFallenFx) {
        let Some(unit) = self.fallen_friend(by, fx.range) else {
            return;
        };
        let foe = self.units[by].target;
        self.rise(unit, fx.health, by, foe);
    }

    /// The fallen `unit` gets up with this share of its health, because of `by`, and goes for
    /// `foe`. Its death was paid for already.
    pub fn rise(&mut self, unit: UnitId, health: f32, by: UnitId, foe: Option<UnitId>) {
        self.revive(unit, health);
        self.units[unit].raised = true;
        if let Some(foe) = foe.filter(|&t| self.units[t].alive && self.foes(t, unit)) {
            self.aggro(unit, foe);
        }
        self.emit(|_| FightEvent::Raised { unit, by });
    }

    /// It has been raised since it last came into the world: its death was
    /// paid for already.
    pub fn raised(&self, id: UnitId) -> bool {
        self.units[id].raised
    }

    /// Nothing is left of `id` to raise (its corpse has faded).
    pub fn bury(&mut self, id: UnitId) {
        self.fallen.remove(&id);
    }
}
