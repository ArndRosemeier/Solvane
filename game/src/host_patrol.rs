//! Patrols on the host: camps on the move (`encounters.json` camp `patrol`).
//!
//! A patrol walks its route from the first point to the last and back,
//! its mobs in file behind and beside the one in front, and stops at each
//! point to look round. Where it is, is home: a mob walks back to its place
//! in the file after a fight and comes back to life there. While one of
//! them fights or walks back, the patrol waits for it. Pulling one pulls
//! them all, as in any camp.

use super::{flat, Host, LifeLook, TICK_HZ};
use crate::encounters::Patrol;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::UnitId;

/// A mob this far behind its place in the file holds the patrol up.
const STRAGGLE_M: f32 = 4.0;
/// Under this, a mob is at its place in the file.
const AT_PLACE_M: f32 = 0.6;
/// A turn sharper than this at a point is an about turn.
const ABOUT_TURN_DEG: f32 = 120.0;
/// How fast the file wheels round a corner (degrees a second): its outer
/// places move no faster than a walk.
const WHEEL_DPS: f32 = 25.0;

/// One patrol under way.
#[derive(Clone, Debug, PartialEq)]
pub struct PatrolWalk {
    /// The points it walks through (map frame, with the ground's height).
    pub route: Vec<[f32; 3]>,
    pub pause_s: [f32; 2],
    /// Where the head of the file is, and the way it faces (yaw degrees).
    pub at: [f32; 3],
    pub yaw_deg: f32,
    /// The point it walks to, and which way along the route.
    pub to: usize,
    pub back: bool,
    /// Stopped at a point until then (host seconds).
    pub pause_until: f32,
    /// The pace of its slowest walker (m/s).
    pub walk_mps: f32,
    /// Its mobs and their places in the file (metres right, behind).
    pub file: Vec<(UnitId, [f32; 2])>,
    /// Those that can look round (a `watch` clip) while it stands.
    pub watchers: Vec<UnitId>,
    pub rolls: u32,
}

impl PatrolWalk {
    /// Where a mob with place `slot` in the file stands now.
    pub fn place_of(&self, slot: [f32; 2]) -> [f32; 3] {
        let (s, c) = self.yaw_deg.to_radians().sin_cos();
        // Forward is (s, c) in x, z; its right (Y up) is (-c, s): facing
        // +z the right hand is on -x, facing +x (yaw 90) it is on +z.
        let (right, behind) = (slot[0], slot[1]);
        [
            self.at[0] - c * right - s * behind,
            self.at[1],
            self.at[2] + s * right - c * behind,
        ]
    }

    /// Stopped at a point.
    pub fn standing(&self, now: f32) -> bool {
        now < self.pause_until
    }
}

impl Host {
    /// Sets camp `camp` on its way along `patrol`; `floor(x, z, near_y)` is
    /// the ground (under the ground: the floor nearest `near_y`), `look`
    /// what each mob's model can do and how fast it walks.
    pub fn start_patrol(
        &mut self,
        camp: usize,
        patrol: &Patrol,
        floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
        look: impl Fn(&super::Mob) -> Result<LifeLook, String>,
    ) -> Result<(), String> {
        let at = self.camps[camp].at;
        let route = patrol
            .route
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (x, z) = (at[0] + p[0], at[1] + p[1]);
                let near = patrol.floors.as_ref().map(|f| f[i]);
                Ok([x, floor(x, z, near)?, z])
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut members: Vec<&super::Mob> = self.mobs.values().filter(|m| m.camp == camp).collect();
        members.sort_by_key(|m| m.variant);
        let mut file = Vec::new();
        let mut watchers = Vec::new();
        let mut walk_mps = f32::MAX;
        for m in members {
            let l = look(m)?;
            walk_mps = walk_mps.min(l.walk_mps);
            if l.can.contains(&LifeAct::Watch) {
                watchers.push(m.unit);
            }
            let slot = self.camps[camp].mobs[m.variant].at;
            file.push((m.unit, slot));
        }
        if file.is_empty() {
            return Err(format!("patrol {}: nobody walks it", self.camps[camp].id));
        }
        let mut walk = PatrolWalk {
            yaw_deg: yaw_of(route[0], route[1]),
            at: route[0],
            route,
            pause_s: patrol.pause_s,
            to: 1,
            back: false,
            pause_until: 0.0,
            walk_mps,
            file,
            watchers,
            rolls: 0,
        };
        // Everyone at its place in the file, facing the way.
        for &(unit, slot) in &walk.file {
            let p = walk.place_of(slot);
            let m = self.mobs.get_mut(&unit).expect("a mob of the patrol");
            m.home = p;
            m.home_yaw = walk.yaw_deg;
            m.feet = p;
            m.yaw_deg = walk.yaw_deg;
            self.fight.set_pos(unit, p);
        }
        walk.rolls = (camp as u32).wrapping_mul(7919);
        self.patrols.insert(camp, walk);
        Ok(())
    }

    /// The patrol of camp `camp`, if it is one.
    pub fn patrol(&self, camp: usize) -> Option<&PatrolWalk> {
        self.patrols.get(&camp)
    }

    /// One rules step of every patrol: on along its route, or waiting.
    pub(super) fn patrol_tick(&mut self, now: f32) {
        let dt = 1.0 / TICK_HZ;
        let camps: Vec<usize> = self.patrols.keys().copied().collect();
        for camp in camps {
            let mut p = self.patrols.remove(&camp).expect("listed above");
            // It waits while one of its own fights, walks back, or lags.
            let held = p.file.iter().any(|(unit, slot)| {
                let m = &self.mobs[unit];
                let u = self.fight.unit(*unit);
                u.alive()
                    && !m.gone
                    && (u.engaged() || m.returning || flat(m.feet, p.place_of(*slot)) > STRAGGLE_M)
            });
            let standing = p.standing(now);
            if !held && !standing {
                let goal = p.route[p.to];
                let d = flat(p.at, goal);
                let step = p.walk_mps * dt;
                if d <= step {
                    p.at = goal;
                    // At a corner or an end: a look round, then on (back
                    // at either end). A road's bends are walked through.
                    let last = p.route.len() - 1;
                    if p.to == 0 || p.to == last || corner_deg(&p.route, p.to) > CORNER_DEG {
                        let roll = self.patrol_roll(&mut p);
                        p.pause_until = now + p.pause_s[0] + (p.pause_s[1] - p.pause_s[0]) * roll;
                    }
                    if p.to == last {
                        p.back = true;
                    } else if p.to == 0 {
                        p.back = false;
                    }
                    p.to = if p.back { p.to - 1 } else { p.to + 1 };
                } else {
                    let yaw = yaw_of(p.at, goal);
                    if crate::bot::angle_diff(yaw, p.yaw_deg).abs() > ABOUT_TURN_DEG {
                        // An about turn: each turns where it stands, so the
                        // file walks back the other way round (its places
                        // swung round the head would run them into it).
                        for f in &mut p.file {
                            f.1 = [-f.1[0], -f.1[1]];
                        }
                        p.yaw_deg = yaw;
                    }
                    // The file wheels round a corner at a walk, then goes on.
                    let turn = crate::bot::angle_diff(yaw, p.yaw_deg);
                    let wheel = WHEEL_DPS * dt;
                    p.yaw_deg += turn.clamp(-wheel, wheel);
                    if turn.abs() < WHEEL_DPS * dt * 2.0 {
                        p.yaw_deg = yaw;
                        let f = step / d;
                        for i in 0..3 {
                            p.at[i] += (goal[i] - p.at[i]) * f;
                        }
                    }
                }
            }
            let standing = p.standing(now) || held;
            for &(unit, slot) in &p.file {
                let place = p.place_of(slot);
                let u = self.fight.unit(unit);
                let busy = !u.alive() || u.engaged();
                let m = self.mobs.get_mut(&unit).expect("a mob of the patrol");
                if m.returning || busy || m.gone {
                    m.act = LifeAct::Idle;
                    // Home moves with the file only while it is in it.
                    if !m.returning {
                        m.home = place;
                        m.home_yaw = p.yaw_deg;
                    }
                    continue;
                }
                m.home = place;
                m.home_yaw = p.yaw_deg;
                let at_place = flat(m.feet, place) < AT_PLACE_M;
                m.act = if !at_place || !standing {
                    LifeAct::Walk
                } else if p.watchers.contains(&unit) && !held {
                    LifeAct::Watch
                } else {
                    LifeAct::Idle
                };
            }
            self.patrols.insert(camp, p);
        }
    }

    /// Where a mob of a patrol walks, and how fast: to its place in the
    /// file, at the patrol's pace, faster when it lags.
    pub(super) fn patrol_walk(&self, m: &super::Mob, run_mps: f32) -> Option<([f32; 3], f32)> {
        let p = self.patrols.get(&m.camp)?;
        let behind = flat(m.feet, m.home);
        let pace = if behind > 1.5 {
            run_mps.max(p.walk_mps)
        } else {
            p.walk_mps * (1.0 + behind)
        };
        Some((m.home, pace))
    }

    fn patrol_roll(&self, p: &mut PatrolWalk) -> f32 {
        p.rolls = p.rolls.wrapping_add(1);
        let mut x = self.seed ^ (p.rolls as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5_5A5A;
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// A route point turning more than this is a corner, where a patrol
/// stops to look round; it walks on through gentler bends (a road's).
const CORNER_DEG: f32 = 35.0;

/// How far the route turns at point `i` (degrees; 0 at either end).
fn corner_deg(route: &[[f32; 3]], i: usize) -> f32 {
    if i == 0 || i + 1 >= route.len() {
        return 0.0;
    }
    let a = yaw_of(route[i - 1], route[i]);
    let b = yaw_of(route[i], route[i + 1]);
    crate::bot::angle_diff(b, a).abs()
}

/// Yaw degrees from `a` facing `b` (0 faces +z, 90 faces +x).
fn yaw_of(a: [f32; 3], b: [f32; 3]) -> f32 {
    (b[0] - a[0]).atan2(b[2] - a[2]).to_degrees()
}
