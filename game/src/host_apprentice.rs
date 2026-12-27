//! The apprentice commits to a straight lane in the salt cellar. Only the
//! host chooses a direction and resolves contact. Guests draw the same lane
//! from the host tick, including when joining in the middle of a rush.
use super::{Host, MobOrder, Pos, UnitId, TICK_HZ};
use crate::dungeon::underways::apprentice::{SALT, SALT_RADIUS};
use engine::prelude::Vec2;
use serde::{Deserialize, Serialize};
use solvane_base::flat;
use solvane_rules::fight::{same_floor, Lunge, Posture};
use solvane_rules::world_rules::LifeAct;

const ID: &str = "escaped_apprentice";
/// The unobstructed disc inside the cellar, centred on the camp.
const RUN_M: f32 = 6.;

/// Turn back before the dry bend. A retreat must never drag the hunt
/// into the loft and onto the route used by beginners.
pub(super) fn past_cellar(m: &super::Mob) -> bool {
    m.creature == ID && flat::dist(m.feet, m.home) > 12.
}

#[derive(Default)]
pub(super) struct Hunt {
    pub(super) lane: Option<Lane>,
    struck: Vec<UnitId>,
    ready_at: u64,
    enabled: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub(super) struct Lane {
    unit: UnitId,
    life: u32,
    start: Pos,
    end: Pos,
    at: u64,
    salt: bool,
}

/// Progress in each phase stays at one during later phases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    pub unit: UnitId,
    pub start: Pos,
    pub end: Pos,
    pub radius: f32,
    pub windup: f32,
    pub travel: f32,
    pub recovery: f32,
    pub salted: bool,
}

fn xz(p: Pos) -> Vec2 {
    Vec2::new(p[0], p[2])
}

impl Lane {
    fn aim(host: &Host, unit: UnitId) -> Option<Self> {
        let mob = host.mob(unit)?;
        let target = host.fight.lunge_target(unit)?;
        let start = mob.feet;
        let spec = &host.rules.ai.lunge;
        if !same_floor(start, target)
            || !same_floor(start, mob.home)
            || flat::dist(start, mob.home) > RUN_M
        {
            return None;
        }
        let dir = (xz(target) - xz(start)).normalize_or_zero();
        if dir == Vec2::ZERO {
            return None;
        }
        // Keep the entire stroke in the clear disc. Both circles are
        // intersected along the locked ray, never along the target's path.
        let offset = xz(mob.home) - xz(start);
        let along = offset.dot(dir);
        let edge = along
            + (RUN_M * RUN_M - offset.length_squared() + along * along)
                .max(0.)
                .sqrt();
        let mut length = edge.min(spec.distance_m);
        if length < spec.radius_m {
            return None;
        }
        let salt = xz(SALT) - xz(start);
        let centre = salt.dot(dir);
        let chord = SALT_RADIUS * SALT_RADIUS - (salt - dir * centre).length_squared();
        // A snail just recovering in the salt can get out of it.
        let contact = centre - chord.max(0.).sqrt();
        let salted = chord >= 0. && contact > 0. && contact <= length;
        if salted {
            length = (contact + 0.4).min(length);
        }
        let end = xz(start) + dir * length;
        Some(Self {
            unit,
            life: host.fight.life(unit),
            start,
            end: [end.x, start[1], end.y],
            at: host.tick,
            salt: salted,
        })
    }

    fn sample(self, tick: u64, spec: &Lunge) -> Trail {
        let t = tick.saturating_sub(self.at) as f32 / TICK_HZ;
        let travel = t - spec.windup_s;
        let recovery = travel - spec.travel_s;
        let rest = if self.salt {
            spec.salt_recovery_s
        } else {
            spec.recovery_s
        };
        Trail {
            unit: self.unit,
            start: self.start,
            end: self.end,
            radius: spec.radius_m,
            windup: (t / spec.windup_s).clamp(0., 1.),
            travel: (travel / spec.travel_s).clamp(0., 1.),
            recovery: (recovery / rest).clamp(0., 1.),
            salted: self.salt && recovery >= 0.,
        }
    }

    fn position(self, travel: f32) -> Pos {
        let p = xz(self.start).lerp(xz(self.end), travel);
        [p.x, self.start[1], p.y]
    }
}

impl Host {
    pub(super) fn enable_hunt(&mut self) {
        self.hunt.enabled = true;
    }

    pub fn apprentice_trail(&self) -> Option<Trail> {
        let lane = self.hunt.lane?;
        let t = lane.sample(self.tick, &self.rules.ai.lunge);
        (t.recovery < 1.).then_some(t)
    }

    pub(super) fn hunt_tick(&mut self) {
        if !self.hunt.enabled || self.tick < self.hunt.ready_at {
            return;
        }
        if self.hunt.lane.is_none() {
            // Search only active slots. A streamed camp can return in a
            // different slot, and only its current occupant owns the lane.
            self.hunt.ready_at = self.tick + 5;
            let Some(&camp) = self.camp_ids.get(ID) else {
                return;
            };
            let Some(unit) = self.mobs.awake().iter().copied().find(|id| {
                let m = &self.mobs[id];
                m.camp == camp && m.creature == ID
            }) else {
                return;
            };
            let Some(lane) = Lane::aim(self, unit) else {
                return;
            };
            self.hunt.ready_at = self.tick;
            self.routes.clear(unit);
            self.hunt.struck.clear();
            self.hunt.lane = Some(lane);
        }
        let lane = self.hunt.lane.unwrap();
        let id = lane.unit;
        let spec = &self.rules.ai.lunge;
        let trail = lane.sample(self.tick, spec);
        let u = self.fight.unit(id);
        if trail.recovery >= 1.
            || self.fight.life(id) != lane.life
            || !self.fight.can_follow(id)
            || !u.engaged()
            || u.charmed()
            || self
                .mobs
                .get(&id)
                .is_none_or(|m| m.returning || m.gone() || m.creature != ID)
        {
            if self.fight.life(id) == lane.life {
                self.fight.hold_posture(id, None);
            }
            self.hunt.lane = None;
            self.hunt.ready_at = self.tick + (spec.cooldown_s * TICK_HZ).ceil() as u64;
            return;
        }
        let posture = if trail.travel >= 1. {
            Posture::Exposed
        } else {
            Posture::Plated((xz(lane.end) - xz(lane.start)).normalize().to_array())
        };
        self.fight.hold_posture(id, Some(posture));
        let next = lane.position(trail.travel);
        self.fight.set_pos(id, next);
        let prev = lane.sample(self.tick - 1, spec);
        if trail.travel > prev.travel {
            self.fight
                .sweep_lane(id, lane.position(prev.travel), next, &mut self.hunt.struck);
        }
    }

    /// Keep the body on the warning, including when it passes its target.
    /// The normal chase order would stop short or turn towards a sidestep.
    pub(super) fn rush_order(&mut self, unit: UnitId, dt: f32) -> Option<MobOrder> {
        let lane = self
            .hunt
            .lane
            .filter(|l| l.unit == unit && l.life == self.fight.life(unit))?;
        let m = self.mobs.get_mut(&unit)?;
        let u = self.fight.unit(unit);
        if !u.alive() || !u.engaged() || m.returning {
            return None;
        }
        let delta = xz(u.pos()) - xz(m.feet);
        let speed = flat::dist(lane.start, lane.end) / self.rules.ai.lunge.travel_s;
        let v = (delta / dt.max(0.001)).clamp_length_max(speed * 1.25);
        m.yaw_deg = flat::yaw_to(lane.start, lane.end);
        m.speed_mps = v.length();
        Some(MobOrder {
            velocity: [v.x, 0., v.y],
            yaw_deg: m.yaw_deg,
            teleport: None,
            act: LifeAct::Idle,
            slip: None,
        })
    }
}

#[cfg(test)]
#[path = "host_apprentice/tests.rs"]
mod tests;
