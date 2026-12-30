//! The lights that show the way to the next stop of an errand. They run from
//! the player along both rails, gather where the way leaves a deck and wait
//! there; whoever turns back finds them hurrying after.
use super::net::{Net, Route};
use engine::prelude::*;
use solvane_base::ease::smoothstep;

/// Lights that wait at the corner, and little groups that run to them.
const WAIT: usize = 5;
const RUN: usize = 3;
const GROUPS: usize = 7;
/// How many lights the guide has on each side of the way, and in all.
const SIDE: usize = WAIT + RUN * GROUPS;
pub(super) const LIGHTS: usize = SIDE * 2;
/// The waiting ones are never farther ahead than this.
const AHEAD_M: f32 = 27.;
/// Within this of a corner the next one is shown.
const REACHED_M: f32 = 7.;
const RUN_MPS: f32 = 6.;
const EVERY_S: f32 = 0.95;
/// Farther than this off the way it is looked for anew.
const LOST_M: f32 = 9.;

/// One light: where it is, where it was a moment ago (its tail), how much of it shows.
#[derive(Clone, Copy, Default)]
pub(super) struct Light {
    pub tail: [Vec3; super::TAIL],
    pub glow: f32,
}

pub(super) struct Guide {
    route: Option<Route>,
    goal: Vec3,
    /// How far along the way the player is, the farthest they were, the waiting ones.
    me: f32,
    best: f32,
    pack: f32,
    runners: [Option<f32>; GROUPS],
    next_s: f32,
    /// 1 when the player has just strayed, falling to 0.
    pub hurry: f32,
    /// How much of the whole shows.
    pub glow: f32,
    clock: f32,
    looked_s: f32,
    /// What each light was off its new line when the way changed under it.
    off: [Vec3; LIGHTS],
    pub lights: [Light; LIGHTS],
}

impl Default for Guide {
    fn default() -> Self {
        Self {
            route: None,
            goal: Vec3::ZERO,
            me: 0.,
            best: 0.,
            pack: 0.,
            runners: [None; GROUPS],
            next_s: 0.,
            hurry: 0.,
            glow: 0.,
            clock: 0.,
            looked_s: f32::INFINITY,
            off: [Vec3::ZERO; LIGHTS],
            lights: [Light::default(); LIGHTS],
        }
    }
}

impl Guide {
    /// Metres from the player to where the lights wait.
    #[cfg(test)]
    pub fn lead_m(&self) -> f32 {
        self.pack - self.me
    }

    /// The middle light of every group of them, the waiting ones of a side first.
    pub fn groups(&self) -> impl Iterator<Item = &Light> {
        self.lights.chunks(SIDE).flat_map(|side| {
            let (wait, run) = side.split_at(WAIT);
            [&wait[WAIT / 2]].into_iter().chain(run.chunks(RUN).map(|g| &g[RUN / 2]))
        })
    }

    pub fn step(&mut self, net: &Net, feet: Option<Vec3>, goal: Option<Vec3>, dt: f32) {
        self.clock += dt;
        self.looked_s += dt;
        self.hurry = (self.hurry - dt / 4.).max(0.);
        let on = match (feet, goal) {
            (Some(feet), Some(goal)) => self.follow(net, feet, goal),
            _ => false,
        };
        self.glow = (self.glow + if on { dt / 0.8 } else { -dt / 0.8 }).clamp(0., 1.);
        if self.glow == 0. && !on {
            self.route = None;
            return;
        }
        self.run(dt);
        self.draw(dt);
    }

    /// Keeps the way true to where the player is; false when there is none.
    fn follow(&mut self, net: &Net, feet: Vec3, goal: Vec3) -> bool {
        if let Some(route) = &self.route {
            let (me, off) = route.middle.near(feet, self.me - 14., self.me + 34.);
            let moved = goal.distance(self.goal) > 1.5;
            // In a well or in the air nobody is lost.
            if !moved && (off < LOST_M || net.locate(feet).is_none()) {
                self.me = me;
                self.best = self.best.max(me);
                if me < self.best - 2.5 {
                    self.hurry = 1.;
                    self.best = me;
                }
                return true;
            }
        }
        // Not every frame, for somebody who stands where no floor is.
        if self.looked_s < 0.5 {
            return self.route.is_some();
        }
        self.looked_s = 0.;
        let Some(route) = net.route(feet, goal) else {
            return net.locate(feet).is_none() && self.route.is_some();
        };
        let fresh = self.route.is_none() || self.glow == 0.;
        // Whoever strayed has the lights come after them, not begin anew.
        if !fresh {
            self.hurry = 1.;
            let first = self.lights[0].tail[0];
            self.pack = route.middle.near(first, 0., AHEAD_M).0;
        } else {
            self.pack = 0.;
        }
        self.runners = [None; GROUPS];
        (self.route, self.goal, self.me, self.best) = (Some(route), goal, 0., 0.);
        if !fresh {
            let was = self.lights;
            self.off = [Vec3::ZERO; LIGHTS];
            self.draw(0.);
            for n in (0..LIGHTS).filter(|n| n % SIDE < WAIT) {
                self.off[n] = was[n].tail[0] - self.lights[n].tail[0];
            }
        } else {
            self.off = [Vec3::ZERO; LIGHTS];
        }
        true
    }

    fn run(&mut self, dt: f32) {
        let Some(route) = &self.route else { return };
        let end = route.middle.len();
        let corner = route.stops.iter().copied().find(|&s| s > self.me + REACHED_M).unwrap_or(end);
        let goal = corner.min(self.me + AHEAD_M).min(end);
        let quick = 9. * (1. + self.hurry);
        self.pack += ((goal - self.pack) * 1.6).clamp(-quick, quick) * dt;
        for r in &mut self.runners {
            if let Some(at) = r {
                *at += RUN_MPS * (1. + self.hurry) * dt;
            }
            r.take_if(|at| *at - RUN as f32 * 0.8 > self.pack || *at < self.me - 6.);
        }
        self.next_s -= dt * (1. + self.hurry);
        if self.next_s <= 0. && self.pack > self.me + 4. {
            self.next_s = EVERY_S;
            if let Some(free) = self.runners.iter_mut().find(|r| r.is_none()) {
                *free = Some(self.me + 0.6);
            }
        }
    }

    fn draw(&mut self, dt: f32) {
        let Some(route) = &self.route else { return };
        let end = route.middle.len();
        // At the very end they go round what one was sent to.
        let there = smoothstep(end - 3., end - 0.4, self.pack);
        for (n, light) in self.lights.iter_mut().enumerate() {
            let (side, k) = (n / SIDE, n % SIDE);
            let track = &route.sides[side];
            self.off[n] *= (-5. * dt).exp();
            let off = self.off[n];
            if k < WAIT {
                let turn = k as f32 / WAIT as f32 + side as f32 * 0.1;
                let put = |back: f32| {
                    let t = self.clock - back;
                    let a = std::f32::consts::TAU * (turn + t * 0.33);
                    let rail = track.at(self.pack - 0.25 * k as f32) + Vec3::new(a.sin() * 0.3, (a * 2. + k as f32).sin() * 0.13 + 0.14, a.cos() * 0.3);
                    let b = std::f32::consts::TAU * (turn + t * 0.21);
                    let ring = self.goal + Vec3::new(b.sin() * 1.15, 1.35 + 0.5 * (b * 1.5 + k as f32 * 2.).sin(), b.cos() * 1.15);
                    rail.lerp(ring, there) + off
                };
                light.tail = std::array::from_fn(|j| put(j as f32 * 0.09));
                light.glow = self.glow * (0.85 + 0.15 * (self.clock * 3. + k as f32 * 1.7).sin());
            } else {
                let (group, place) = ((k - WAIT) / RUN, (k - WAIT) % RUN);
                let Some(at) = self.runners[group].map(|at| at - place as f32 * 0.8) else {
                    light.glow = 0.;
                    continue;
                };
                let hop = |s: f32| Vec3::Y * 0.05 * (s * 2.1 + place as f32).sin();
                let step = 0.12 * (1. + self.hurry * 0.6);
                light.tail = std::array::from_fn(|j| {
                    let s = (at - j as f32 * step).max(self.me);
                    track.at(s) + hop(s)
                });
                light.glow = self.glow * smoothstep(self.me + 0.8, self.me + 4., at) * smoothstep(self.pack, self.pack - 1., at);
            }
        }
    }
}
