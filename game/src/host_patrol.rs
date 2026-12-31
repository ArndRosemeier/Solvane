//! Patrols on the host: camps on the move (`encounters.json` camp `patrol`).
//!
//! A patrol walks its route from the first point to the last and back,
//! its mobs in file behind and beside the one in front, and stops at each
//! point to look round. Where it is, is home: a mob walks back to its place
//! in the file after a fight and comes back to life there. While one of
//! them fights or walks back, the patrol waits for it. Pulling one pulls
//! them all, as in any camp.

use super::{Host, LifeLook, TICK_HZ};
use crate::encounters::Patrol;
use solvane_base::flat;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::UnitId;
use std::collections::BTreeMap;

/// A mob this far behind its place in the file holds the patrol up.
const STRAGGLE_M: f32 = 4.0;
/// Under this, a mob is at its place in the file.
const AT_PLACE_M: f32 = 0.6;
/// A turn sharper than this at a point is an about turn.
const ABOUT_TURN_DEG: f32 = 120.0;
/// How fast the file wheels round a corner (degrees a second): its outer
/// places move no faster than a walk.
const WHEEL_DPS: f32 = 25.0;
/// How fast a walker closes the gap to its place (share of the gap a second).
const CLOSE_PER_S: f32 = 1.5;
/// Below this pace a walker has no way to go: it settles on its place.
const STILL_MPS: f32 = 0.05;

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
    /// Persistent formation offsets by camp slot (`variant`, `(right, behind)`).
    /// Survives sleep/dematerialization so far bodies and re-materialization
    /// place each walker at its exact file position with zero allocated units.
    pub slots: Vec<(usize, [f32; 2])>,
    /// Camp slots whose model can look round (`watch` clip) while standing.
    pub watcher_slots: Vec<usize>,
    /// Materialized mobs and their places in the file (metres right, behind).
    pub file: Vec<(UnitId, [f32; 2])>,
    /// Materialized units that can look round (a `watch` clip) while it stands.
    pub watchers: Vec<UnitId>,
    /// The route is walked once, and at its end they stay (a crew's pair: host_crew.rs).
    pub once: bool,
    /// It walks on while it sleeps too (what crosses the land: host_great.rs).
    pub walks_unseen: bool,
    /// How many times its usual pace, and its usual distance from each other, it walks.
    pub hurry: f32,
    pub close: f32,
    pub rolls: u32,
    /// How fast each mob's place moved over the last rules step (m/s, map
    /// frame), by unit: its walkers follow this, so they walk at an even
    /// pace instead of catching up with each step and stopping.
    pub place_vel: BTreeMap<UnitId, [f32; 3]>,
}

impl PatrolWalk {
    /// Where a mob with place `slot` in the file stands now.
    pub fn place_of(&self, slot: [f32; 2]) -> [f32; 3] {
        let [x, z] = Patrol::file_place([self.at[0], self.at[2]], self.yaw_deg, slot.map(|m| m * self.close));
        [x, self.at[1], z]
    }

    /// Formation offset of camp slot `variant` in this patrol's file.
    pub fn slot_offset(&self, variant: usize) -> Option<[f32; 2]> {
        self.slots.iter().find(|(v, _)| *v == variant).map(|(_, s)| *s)
    }

    /// Stopped at a point.
    pub fn standing(&self, now: f32) -> bool {
        now < self.pause_until
    }
}

impl Host {
    /// Grounds a patrol's route points.
    fn patrol_route(
        at: [f32; 2],
        patrol: &Patrol,
        floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
    ) -> Result<Vec<[f32; 3]>, String> {
        if patrol.route.len() < 2 || patrol.floors.as_ref().is_some_and(|ys| ys.len() != patrol.route.len()) {
            return Err("invalid patrol route or floor count".into());
        }
        patrol
            .route
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (x, z) = (at[0] + p[0], at[1] + p[1]);
                let near = patrol.floors.as_ref().map(|f| f[i]);
                Ok([x, floor(x, z, near)?, z])
            })
            .collect()
    }

    /// Resolve the whole route before publishing a camp slot.
    pub(super) fn prepare_patrol(
        camp: &crate::encounters::Camp,
        patrol: &Patrol,
        floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
        looks: &[LifeLook],
    ) -> Result<PatrolWalk, String> {
        let route = Self::patrol_route(camp.at, patrol, floor)?;
        let mut slots = Vec::new();
        let mut watcher_slots = Vec::new();
        let mut walk_mps = f32::MAX;
        for (variant, cm) in camp.mobs.iter().enumerate() {
            let l = &looks[variant];
            walk_mps = walk_mps.min(l.walk_mps);
            if l.can.contains(&LifeAct::Watch) {
                watcher_slots.push(variant);
            }
            slots.push((variant, cm.at));
        }
        if slots.is_empty() {
            return Err(format!("patrol {}: nobody walks it", camp.id));
        }
        let walk = PatrolWalk {
            yaw_deg: flat::yaw_to(route[0], route[1]),
            at: route[0],
            route,
            pause_s: patrol.pause_s,
            to: 1,
            back: false,
            pause_until: 0.0,
            walk_mps,
            slots,
            watcher_slots,
            file: Vec::new(),
            watchers: Vec::new(),
            once: false,
            walks_unseen: false,
            hurry: 1.0,
            close: 1.0,
            rolls: super::named::camp_seed(&camp.id) as u32,
            place_vel: BTreeMap::new(),
        };
        Ok(walk)
    }

    /// Binds a materialized unit of `camp` slot `variant` into its patrol file.
    pub(super) fn patrol_bind_unit(
        &mut self,
        camp: usize,
        variant: usize,
        unit: UnitId,
    ) -> Option<([f32; 3], f32)> {
        let walk = self.patrols.get_mut(&camp)?;
        let offset = walk.slot_offset(variant)?;
        walk.file.retain(|(u, _)| *u != unit);
        walk.file.push((unit, offset));
        if walk.watcher_slots.contains(&variant) && !walk.watchers.contains(&unit) {
            walk.watchers.push(unit);
        }
        Some((walk.place_of(offset), walk.yaw_deg))
    }

    /// Unbinds a dematerialized unit from its patrol file while keeping the
    /// patrol's route position, facing, and variant slots intact.
    pub(super) fn patrol_unbind_unit(&mut self, camp: usize, unit: UnitId) {
        if let Some(walk) = self.patrols.get_mut(&camp) {
            walk.file.retain(|(u, _)| *u != unit);
            walk.watchers.retain(|u| *u != unit);
            walk.place_vel.remove(&unit);
        }
    }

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
        let route = Self::patrol_route(self.camps[camp].at, patrol, floor)?;
        let mut members: Vec<&super::Mob> = self.mobs.values().filter(|m| m.camp == camp).collect();
        members.sort_by_key(|m| m.variant);
        let mut slots = Vec::new();
        let mut watcher_slots = Vec::new();
        let mut file = Vec::new();
        let mut watchers = Vec::new();
        let mut walk_mps = f32::MAX;
        for m in members {
            let l = look(m)?;
            walk_mps = walk_mps.min(l.walk_mps);
            if l.can.contains(&LifeAct::Watch) {
                watcher_slots.push(m.variant);
                watchers.push(m.unit);
            }
            let slot = self.camps[camp].mobs[m.variant].at;
            slots.push((m.variant, slot));
            file.push((m.unit, slot));
        }
        if file.is_empty() {
            return Err(format!("patrol {}: nobody walks it", self.camps[camp].id));
        }
        let mut walk = PatrolWalk {
            yaw_deg: flat::yaw_to(route[0], route[1]),
            at: route[0],
            route,
            pause_s: patrol.pause_s,
            to: 1,
            back: false,
            pause_until: 0.0,
            walk_mps,
            slots,
            watcher_slots,
            file,
            watchers,
            once: false,
            walks_unseen: false,
            hurry: 1.0,
            close: 1.0,
            rolls: 0,
            place_vel: BTreeMap::new(),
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

    /// One rules step of every awake patrol: on along its route, or waiting.
    /// Sleeping patrols stay still until a player comes near, but for those that
    /// are on their way across the land.
    pub(super) fn patrol_tick(&mut self, now: f32) {
        let dt = 1.0 / TICK_HZ;
        let camps: Vec<usize> = self
            .patrols
            .iter()
            .filter(|&(&c, p)| p.walks_unseen || !self.camp_asleep(c))
            .map(|(&c, _)| c)
            .collect();
        for camp in camps {
            let mut p = self.patrols.remove(&camp).expect("listed above");
            if p.file.is_empty() && !p.walks_unseen {
                self.patrols.insert(camp, p);
                continue;
            }
            // It waits while one of its own fights, walks back, or lags.
            let held = p.file.iter().any(|(unit, slot)| {
                let Some(m) = self.mobs.get(unit) else {
                    return false;
                };
                let u = self.fight.unit(*unit);
                u.alive()
                    && !m.gone()
                    && (u.engaged()
                        || u.charmed()
                        || m.returning
                        || flat::dist(m.feet, p.place_of(*slot)) > STRAGGLE_M)
            });
            let standing = p.standing(now);
            if !held && !standing {
                let goal = p.route[p.to];
                let d = flat::dist(p.at, goal);
                let step = p.walk_mps * p.hurry * dt;
                if d <= step {
                    p.at = goal;
                    // At a corner or an end: a look round, then on (back
                    // at either end). A road's bends are walked through.
                    let last = p.route.len() - 1;
                    if (p.to == 0 && !p.once) || p.to == last || corner_deg(&p.route, p.to) > CORNER_DEG {
                        let roll = self.patrol_roll(&mut p);
                        p.pause_until = now + p.pause_s[0] + (p.pause_s[1] - p.pause_s[0]) * roll;
                    }
                    if p.once {
                        if p.to == last {
                            p.pause_until = f32::INFINITY;
                        }
                        p.to = (p.to + 1).min(last);
                        self.patrols.insert(camp, p);
                        continue;
                    }
                    if p.to == last {
                        p.back = true;
                    } else if p.to == 0 {
                        p.back = false;
                    }
                    p.to = if p.back { p.to - 1 } else { p.to + 1 };
                } else {
                    let yaw = flat::yaw_to(p.at, goal);
                    if crate::bot::angle_diff(yaw, p.yaw_deg).abs() > ABOUT_TURN_DEG {
                        // An about turn: each turns where it stands, so the
                        // file walks back the other way round (its places
                        // swung round the head would run them into it).
                        for f in &mut p.file {
                            f.1 = [-f.1[0], -f.1[1]];
                        }
                        for s in &mut p.slots {
                            s.1 = [-s.1[0], -s.1[1]];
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
                let Some(m) = self.mobs.get_mut(&unit) else {
                    continue;
                };
                if m.returning || busy || m.gone() {
                    m.act = LifeAct::Idle;
                    // Home moves with the file only while it is in it.
                    if !m.returning {
                        m.home = place;
                        m.home_yaw = p.yaw_deg;
                    }
                    continue;
                }
                // The place moves in rules steps; its pace is what a walker
                // keeps between them. An about turn swaps places at once:
                // no pace from that.
                let moved = [
                    (place[0] - m.home[0]) * TICK_HZ,
                    0.0,
                    (place[2] - m.home[2]) * TICK_HZ,
                ];
                let pace = moved[0].hypot(moved[2]);
                let vel = if pace <= p.walk_mps * p.hurry * 1.5 {
                    moved
                } else {
                    [0.0; 3]
                };
                p.place_vel.insert(unit, vel);
                m.home = place;
                m.home_yaw = p.yaw_deg;
                let at_place = flat::dist(m.feet, place) < AT_PLACE_M;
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
    ///
    /// Its place moves in rules steps (TICK_HZ) and bodies move every frame:
    /// chasing the place itself, a walker would reach it within a frame or
    /// two of each step and stand until the next, so its speed (and its
    /// clip) would flick between walk and stand. Instead it walks with its
    /// place's pace and closes the gap on top of that.
    pub(super) fn patrol_walk(&self, m: &super::Mob, run_mps: f32) -> Option<([f32; 3], f32)> {
        let p = self.patrols.get(&m.camp)?;
        let behind = flat::dist(m.feet, m.home);
        if behind > 1.5 {
            return Some((m.home, run_mps.max(p.walk_mps)));
        }
        let pv = p.place_vel.get(&m.unit).copied().unwrap_or([0.0; 3]);
        let v = [
            pv[0] + (m.home[0] - m.feet[0]) * CLOSE_PER_S,
            0.0,
            pv[2] + (m.home[2] - m.feet[2]) * CLOSE_PER_S,
        ];
        let pace = v[0].hypot(v[2]);
        if pace < STILL_MPS {
            return Some((m.home, pace.max(behind * CLOSE_PER_S)));
        }
        // A point a second ahead along that velocity, reached at that pace.
        Some(([m.feet[0] + v[0], m.home[1], m.feet[2] + v[2]], pace))
    }

    fn patrol_roll(&self, p: &mut PatrolWalk) -> f32 {
        p.rolls = p.rolls.wrapping_add(1);
        engine::rng::unit_of_u64(engine::rng::mix64(
            self.seed ^ (p.rolls as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5_5A5A,
        ))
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
    let a = flat::yaw_to(route[i - 1], route[i]);
    let b = flat::yaw_to(route[i], route[i + 1]);
    crate::bot::angle_diff(b, a).abs()
}
