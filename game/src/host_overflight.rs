//! Something big that flies over the land (`great` in a region's file, `flies_over`). It is an
//! ordinary camp of one whose route lies high in the air (`Camp::flies`), so all the rest of the
//! host knows it as a mob on its patrol. Here is only what being up there means: it is really that
//! high for the fight, does nothing itself, and hunts. Whoever it sees in the open for some
//! seconds it comes down on, once, and then it fights on the ground like any other. Whoever
//! stands in a wood, under a rock or a roof, or is hidden, it leaves alone; so there is time to
//! get to cover between its shadow and its coming. After the fight it flies on.
//!
//! [`Mob::wing`] is all that others need of it: guests get it, nothing of it is saved.
use super::{Host, Mob, MobOrder, UnitId, TICK_HZ};
use crate::intent::PlayerId;
use engine::prelude::Vec2;
use serde::{Deserialize, Serialize};
use solvane_base::ease::smoothstep;
use solvane_base::flat;
use solvane_rules::fight::Posture;
use solvane_rules::world_rules::LifeAct;
use std::collections::{BTreeMap, BTreeSet};

/// How fast it flies along its way, and comes down on somebody (m/s).
pub(super) const CRUISE_MPS: f32 = 14.0;
const STOOP_MPS: f32 = 22.0;
/// How fast it gains height, loses it, and falls when it dies up there (m/s).
const CLIMBS_MPS: f32 = 12.0;
const SINKS_MPS: f32 = 20.0;
const FALLS_MPS: f32 = 26.0;
/// It sees people this far off (m, over the ground), and comes down on whom it has seen for so long (s).
const HUNTS_M: f32 = 75.0;
const LOOKS_S: f32 = 4.0;
/// So far short of them it lands (m).
const LANDS_M: f32 = 5.0;
/// With nobody left to fight it takes wing again after this (s).
const RESTS_S: f32 = 2.0;
/// How fast it turns (degrees a second).
const TURNS_DPS: f32 = 80.0;
/// How soon a body is at the height its host has it at (a second).
const FOLLOWS: f32 = 15.0;

/// On the wing: how high (the world's height, m), and whether it comes down on somebody.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wing {
    pub y: f32,
    pub stoops: bool,
}

/// By unit: what each that flies is up to.
pub(super) type Overs = BTreeMap<UnitId, Over>;

#[derive(Default)]
pub(super) struct Over {
    life: u32,
    /// Whom it has seen in the open, and for how long.
    seen: Option<(UnitId, f32)>,
    /// Whom it comes down on, and from how far and how high.
    prey: Option<(UnitId, f32, f32)>,
    /// Whom it has come down on already.
    had: BTreeSet<UnitId>,
    idle_s: f32,
}

impl Mob {
    /// Where its body is, `dt` after it was at `y`, over ground at `ground`. `None`: it walks.
    pub(super) fn on_the_wing(&self, y: f32, ground: f32, dt: Option<f32>) -> Option<f32> {
        let wing = self.wing?;
        let share = dt.map_or(1.0, |dt| 1.0 - (-FOLLOWS * dt).exp());
        Some((y + (wing.y - y) * share).max(ground))
    }
}

impl Host {
    /// Who is under cover now from whatever flies over: in a wood, under a rock or a roof.
    pub(super) fn set_covered(&mut self, covered: BTreeSet<PlayerId>) {
        self.covered = covered;
    }

    pub(super) fn overflight_tick(&mut self) {
        let flies = |u: &UnitId| self.camps.get(self.mobs[u].camp).is_some_and(|c| !c.flies.is_empty());
        let units: Vec<UnitId> = self.mobs.awake().iter().copied().filter(flies).collect();
        self.overs.retain(|u, _| units.contains(u));
        for unit in units {
            let life = self.fight.life(unit);
            let known = self.overs.remove(&unit).filter(|o| o.life == life);
            // It comes into the world up there.
            let (over, wing) = match known {
                Some(mut over) => {
                    let wing = self.flown(unit, &mut over);
                    (over, wing)
                }
                None => (Over { life, ..Over::default() }, Some(Wing { y: self.mobs[&unit].home[1], stoops: false })),
            };
            let m = self.mobs.get_mut(&unit).expect("it is awake");
            if m.wing.is_some() || wing.is_some() {
                (m.wing, m.aloft) = (wing, wing.is_some());
                self.fight.hold_posture(unit, wing.map(|_| Posture::Aloft));
            }
            // It goes back to its way by air.
            self.mobs.get_mut(&unit).expect("it is awake").returning = false;
            self.overs.insert(unit, over);
        }
    }

    /// One tick of it. `None`: it is on the ground.
    fn flown(&mut self, unit: UnitId, over: &mut Over) -> Option<Wing> {
        const DT: f32 = 1.0 / TICK_HZ;
        let (m, u) = (&self.mobs[&unit], self.fight.unit(unit));
        if !u.alive() {
            // Struck dead up there it falls.
            let y = m.wing?.y - FALLS_MPS * DT;
            return (y > m.feet[1] - 3.0).then_some(Wing { y, stoops: false });
        }
        let foe = u.target().filter(|_| u.engaged() && !m.returning);
        let Some(Wing { y, .. }) = m.wing else {
            over.idle_s = if foe.is_some() || u.charmed() || u.controlled() { 0.0 } else { over.idle_s + DT };
            if over.idle_s < RESTS_S {
                return None;
            }
            over.idle_s = 0.0;
            let y = m.feet[1];
            self.routes.clear(unit);
            return Some(Wing { y, stoops: false });
        };
        // Whoever hurts it from below has it down on them at once.
        let new = match (over.prey, foe) {
            (None, Some(foe)) => Some(foe),
            (None, None) => self.found(unit, over, DT),
            _ => None,
        };
        if let Some(prey) = new {
            over.prey = Some((prey, flat::dist(m.feet, self.fight.unit(prey).pos()).max(1.0), y));
        }
        over.prey = over.prey.filter(|(prey, ..)| foe == Some(*prey) || self.in_the_open(unit, *prey));
        let Some((prey, from_m, from_y)) = over.prey else {
            let up = (self.mobs[&unit].home[1] - y).clamp(-SINKS_MPS * DT, CLIMBS_MPS * DT);
            return Some(Wing { y: y + up, stoops: false });
        };
        let to = self.fight.unit(prey).pos();
        let left = flat::dist(self.mobs[&unit].feet, to) - LANDS_M;
        if left < 0.8 && y < to[1] + 1.2 {
            (over.prey, over.seen) = (None, None);
            over.had.insert(prey);
            if foe.is_none() {
                self.pull_along(vec![(unit, prey)]);
            }
            return None;
        }
        let height = smoothstep(0.0, 1.0, (left / from_m).clamp(0.0, 1.0));
        let want = to[1] + (from_y - to[1]) * height;
        Some(Wing { y: y + (want - y).clamp(-SINKS_MPS * DT, 0.0), stoops: true })
    }

    /// Whom it has had in sight for long enough now.
    fn found(&self, unit: UnitId, over: &mut Over, dt: f32) -> Option<UnitId> {
        let feet = self.mobs[&unit].feet;
        let off = |u: &UnitId| flat::dist(feet, self.fight.unit(*u).pos());
        let seen = (self.players.values().map(|p| p.unit))
            .filter(|u| !over.had.contains(u) && off(u) < HUNTS_M && self.in_the_open(unit, *u))
            .min_by(|a, b| off(a).total_cmp(&off(b)));
        let Some(seen) = seen else {
            over.seen = None;
            return None;
        };
        let s = over.seen.filter(|(u, _)| *u == seen).map_or(0.0, |(_, s)| s) + dt;
        over.seen = Some((seen, s));
        (s >= LOOKS_S).then_some(seen)
    }

    /// Whether `unit`, high up, can see the player `prey` and wants them.
    fn in_the_open(&self, unit: UnitId, prey: UnitId) -> bool {
        let Some((who, p)) = self.players.iter().find(|(_, p)| p.unit == prey) else { return false };
        let wants = || self.quarry(*who).is_some_and(|q| self.notice_radius(&self.mobs[&unit], &q) > 0.0);
        p.dead_since.is_none()
            && !p.swim.under
            && !self.covered.contains(who)
            && !self.fight.unnoticed(prey)
            && !self.hidden_from(prey, unit)
            && self.fight.sees(unit, prey)
            && wants()
    }

    /// Leads the body along its way through the air, or down.
    pub(super) fn overflight_order(&mut self, unit: UnitId, dt: f32) -> Option<MobOrder> {
        let m = self.mobs.get(&unit)?;
        m.wing.filter(|_| self.fight.unit(unit).alive())?;
        let to = |at: [f32; 3]| Vec2::new(at[0] - m.feet[0], at[2] - m.feet[2]);
        let v = match self.overs.get(&unit).and_then(|o| o.prey) {
            Some((prey, ..)) => {
                let way = to(self.fight.unit(prey).pos());
                way.normalize_or_zero() * ((way.length() - LANDS_M) * 3.0).clamp(0.0, STOOP_MPS)
            }
            None => {
                let on = self.patrols.get(&m.camp).and_then(|p| p.place_vel.get(&unit)).copied().unwrap_or_default();
                (Vec2::new(on[0], on[2]) + to(m.home)).clamp_length_max(CRUISE_MPS * 1.6)
            }
        };
        let m = self.mobs.get_mut(&unit)?;
        if v.length() > 0.5 {
            let turn = crate::bot::angle_diff(flat::yaw_of([v.x, v.y]), m.yaw_deg);
            m.yaw_deg += turn.clamp(-TURNS_DPS * dt, TURNS_DPS * dt);
        }
        m.speed_mps = v.length();
        Some(MobOrder { velocity: [v.x, 0.0, v.y], yaw_deg: m.yaw_deg, teleport: None, act: LifeAct::Idle, slip: None })
    }
}

#[cfg(test)]
#[path = "host_overflight/tests.rs"]
mod tests;
