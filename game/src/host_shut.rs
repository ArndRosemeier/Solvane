//! What a shut door means for everybody who is no player: nobody goes through it, neither walking
//! nor slipping nor leaping nor by the fight's own steps, and nobody notices or calls anybody
//! through it. Shut is what [`super::mechanisms`] holds shut: the leaf and the masonry round it, until
//! it opens. (Engine's bodies hold a mob in the game's own world; a pet has none, nor has a mob on
//! the game server.)

use super::mechanisms::Mechanisms;
use super::snag::STUCK_S;
use super::{Host, Mob, MobOrder, Pos};
use crate::space::{eye, TownCover};
use engine::glam::Vec3;
use solvane_base::flat;
use solvane_rules::UnitId;

/// A body stops so far before the leaf (m). Less than the room Engine's bodies take, so that
/// one of those still slides along it.
const STOPS_M: f32 = 0.3;
/// The low line over the feet, which a rail stops too (m).
const LOW_M: f32 = 0.5;

impl Mechanisms {
    /// Is a shut gate, door or grate in the way between two places, at the height of the eyes?
    pub(super) fn gate_between(&self, a: Pos, b: Pos) -> bool {
        self.shut().blocks(eye(a), eye(b))
    }

    /// Does a step from `a` to `b` lead into one? (A rail counts. Who stands in one may leave.)
    fn into_gate(&self, a: Pos, b: Pos) -> bool {
        steps_into(self.shut(), a, b)
    }
}

/// Does a step from `a` to `b` lead into one of `boxes`?
pub(super) fn steps_into(boxes: &TownCover, a: Pos, b: Pos) -> bool {
    let left = flat::dist(a, b);
    if left < 1e-4 {
        return false;
    }
    let from = Vec3::from_array(a);
    let to = from + (Vec3::from_array(b) - from) * (1.0 + STOPS_M / left);
    let blocks = |p: Vec3, q: Vec3| boxes.blocks(p, q) && !boxes.blocks(p, p);
    blocks(eye(a), eye(to.to_array())) || blocks(from + Vec3::Y * LOW_M, to + Vec3::Y * LOW_M)
}

impl Host {
    pub(super) fn gate_between(&self, a: Pos, b: Pos) -> bool {
        self.mechanisms.gate_between(a, b)
    }

    pub(super) fn into_gate(&self, a: Pos, b: Pos) -> bool {
        self.mechanisms.into_gate(a, b) || steps_into(self.nests.walls(), a, b)
    }

    /// `order` of the mob `unit`, but for a step or a slip through a shut door.
    pub(super) fn stopped_by_gate(&mut self, unit: UnitId, mut order: MobOrder, dt: f32) -> MobOrder {
        let Some(feet) = self.mobs.get(&unit).map(|m| m.feet).filter(|_| order.teleport.is_none()) else {
            return order;
        };
        let [vx, vy, vz] = order.velocity;
        let slips = order.slip.is_some_and(|to| self.into_gate(feet, to));
        let walks = self.into_gate(feet, [feet[0] + vx * dt, feet[1] + vy * dt, feet[2] + vz * dt]);
        if walks {
            self.knock(unit, feet, order.velocity);
        }
        let Some(m) = self.mobs.get_mut(&unit).filter(|_| slips || walks) else {
            return order;
        };
        if slips {
            order.slip = None;
            m.snag.refused();
        }
        if walks {
            order.velocity = [0.0; 3];
            m.speed_mps = 0.0;
        }
        order
    }

    /// The mobs that get nowhere because whom they are after is out of sight behind a shut door:
    /// they give up. A charmed one goes back to its charmer.
    pub(super) fn shut_off(&mut self, now: f32) -> Vec<UnitId> {
        let behind = |m: &&Mob| {
            let u = self.fight.unit(m.unit);
            m.snag.stuck(now, STUCK_S)
                && u.alive()
                && u.engaged()
                && u.target().is_some_and(|t| {
                    self.gate_between(m.feet, self.fight.unit(t).pos()) && !self.fight.sees(m.unit, t)
                })
        };
        let held = self.mobs.awake().iter().map(|unit| &self.mobs[unit]).filter(behind).map(|m| m.unit);
        let (charmed, held): (Vec<_>, Vec<_>) = held.partition(|unit| self.fight.unit(*unit).charmed());
        for unit in charmed {
            self.pet_turns_back(unit);
        }
        held
    }

    /// The fight has moved the mobs ahead of their bodies: none of them strikes from the far side
    /// of a shut door.
    pub(super) fn keep_behind_gates(&mut self) {
        for unit in self.mobs.awake() {
            let feet = self.mobs[unit].feet;
            if self.into_gate(feet, self.fight.unit(*unit).pos()) {
                self.fight.set_pos(*unit, feet);
            }
        }
    }
}

#[cfg(test)]
#[path = "host_shut/tests.rs"]
mod tests;
