//! `SOLVANE_DEMO=swim`: can the player swim? The player is put on a shore
//! with deep water before it, walks in until they float, swims out, dives,
//! comes up, turns round and swims back until they stand in the shallows
//! again. The checks say whether each of those happened, that the water
//! sounds were asked for, and that a short dive does not drown anyone.
//!
//! ```text
//! SOLVANE_DEMO=swim python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 2400 --shots 900,1500
//! ```
//!
//! (Swimming was missing: Arnd, 2026-12-08.)

use crate::host::{Event, Host, WaterChange};
use crate::intent::{Intent, PlayerId};
use engine::prelude::*;

/// The world has this long to stream in round the start.
const SETTLE_S: f32 = 3.0;
/// How far round the start a shore is looked for (m).
const SEARCH_M: f32 = 900.0;
/// The water this far out from the shore spot must be this deep (m).
const OUT_M: f32 = 16.0;
const DEEP_M: f32 = 2.6;
/// Time to swim out, to dive, to come up, and at most to get back (s).
const OUT_S: f32 = 4.0;
const DIVE_S: f32 = 2.5;
const UP_S: f32 = 3.0;
const BACK_S: f32 = 25.0;

/// The land the check reads: ground height and water surface at (x, z).
pub trait Shore {
    fn ground(&self, x: f32, z: f32) -> f32;
    fn water(&self, x: f32, z: f32) -> Option<f32>;
    /// Water depth at (x, z) (0 on dry land).
    fn depth(&self, x: f32, z: f32) -> f32 {
        self.water(x, z)
            .map_or(0.0, |w| (w - self.ground(x, z)).max(0.0))
    }
}

impl Shore for solvane_areas::continent::Continent {
    fn ground(&self, x: f32, z: f32) -> f32 {
        self.height(x, z)
    }
    fn water(&self, x: f32, z: f32) -> Option<f32> {
        self.water_level(x, z)
    }
}

/// Where the swim starts: dry feet, facing deep water down a gentle
/// beach. The nearest such spot to `near`.
pub fn find_shore(land: &dyn Shore, near: Vec3) -> Option<(Vec3, f32)> {
    const RING_M: f32 = 8.0;
    const DIRS: usize = 16;
    let mut r = 0.0;
    while r <= SEARCH_M {
        let n = ((std::f32::consts::TAU * r / RING_M).ceil() as usize).max(1);
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (x, z) = (near.x + r * a.cos(), near.z + r * a.sin());
            if land.depth(x, z) > 0.05 || land.water(x, z).is_none() {
                continue; // in the water, or nowhere near any
            }
            for k in 0..DIRS {
                let b = k as f32 / DIRS as f32 * std::f32::consts::TAU;
                let (dx, dz) = (b.sin(), b.cos()); // yaw b faces (sin, cos)
                if land.depth(x + dx * OUT_M, z + dz * OUT_M) < DEEP_M {
                    continue;
                }
                // Down a beach, not off a cliff: no step over 0.8 m.
                let mut last = land.ground(x, z);
                let gentle = (1..=OUT_M as usize).all(|m| {
                    let g = land.ground(x + dx * m as f32, z + dz * m as f32);
                    let ok = (g - last).abs() < 0.8;
                    last = g;
                    ok
                });
                if gentle {
                    return Some((Vec3::new(x, land.ground(x, z), z), b.to_degrees()));
                }
            }
        }
        r += RING_M;
    }
    None
}

#[derive(Default)]
pub struct SwimCheck {
    step: u8,
    at: f32,
    shore: Option<(Vec3, f32)>,
    searched: bool,
    swam: bool,
    under: bool,
    came_up: bool,
    stood_again: bool,
    deepest_m: f32,
    least_breath: f32,
    least_health: f32,
    splashes: u32,
    dives: u32,
    strokes: u32,
}

impl SwimCheck {
    /// The check, if `SOLVANE_DEMO` names it.
    pub fn from_setting(demo: Option<&str>) -> Option<SwimCheck> {
        (demo? == "swim").then(|| SwimCheck {
            least_breath: 1.0,
            least_health: 1.0,
            ..SwimCheck::default()
        })
    }

    /// What the host said happened (the water changes).
    pub fn saw(&mut self, e: &Event, who: PlayerId) {
        if let Event::Water { who: w, change } = e {
            if *w == who {
                match change {
                    WaterChange::Entered => self.splashes += 1,
                    WaterChange::Dived => self.dives += 1,
                    _ => {}
                }
            }
        }
    }

    /// A swim stroke was heard (the clip's stroke event reached the sounds).
    pub fn stroke(&mut self) {
        self.strokes += 1;
    }

    /// One frame of the check: what the player does now.
    pub fn step(
        &mut self,
        host: &mut Host,
        who: PlayerId,
        feet: Vec3,
        land: &dyn Shore,
        now: f32,
    ) -> Vec<Intent> {
        let go = |forward: f32| Intent::Move {
            forward,
            right: 0.0,
        };
        if let Some(p) = host.player(who) {
            let s = p.swim;
            if self.step >= 2 {
                self.swam |= s.swimming;
                self.under |= s.under;
                self.came_up |= self.under && s.swimming && !s.under;
                self.stood_again |= self.step == 5 && !s.swimming;
            }
            self.least_breath = self
                .least_breath
                .min(crate::host::breath_left(host.rules(), s.breath_used_s));
        }
        if let Some(v) = crate::view::combat(host, who) {
            self.least_health = self.least_health.min(v.health);
        }
        if let Some(w) = land.water(feet.x, feet.z) {
            self.deepest_m = self.deepest_m.max(w - feet.y);
        }
        let swimming = host.player(who).is_some_and(|p| p.swim.swimming);
        match self.step {
            0 if now > SETTLE_S => {
                self.searched = true;
                self.shore = find_shore(land, feet);
                match self.shore {
                    Some((at, yaw)) => {
                        host.put_player(who, at.to_array(), yaw);
                        self.step = 1;
                        self.at = now;
                    }
                    None => self.step = 6,
                }
                vec![]
            }
            // Wait to be put down (the ground there may still stream in).
            1 if now > self.at + 2.0
                && self
                    .shore
                    .is_some_and(|(at, _)| (feet - at).with_y(0.0).length() < 1.5) =>
            {
                self.step = 2;
                self.at = now;
                vec![go(1.0)]
            }
            // Walk in, then swim out a little.
            2 if swimming && now > self.at + 1.0 => {
                self.step = 3;
                self.at = now;
                vec![]
            }
            2 if now > self.at + BACK_S => {
                self.step = 6; // never floated
                vec![go(0.0)]
            }
            3 if now > self.at + OUT_S => {
                self.step = 4;
                self.at = now;
                vec![Intent::SwimAim(-45.0)]
            }
            // Dive by looking down, then come up.
            4 if now > self.at + DIVE_S => {
                self.step = 5;
                self.at = now;
                let yaw = self.shore.map_or(0.0, |(_, y)| y) + 180.0;
                vec![Intent::SwimAim(0.0), Intent::Rise(1.0), Intent::Face { yaw_deg: yaw }]
            }
            5 if now > self.at + UP_S => {
                if !swimming || now > self.at + BACK_S {
                    self.step = 6;
                    vec![go(0.0), Intent::Rise(0.0)]
                } else {
                    vec![Intent::Rise(0.0)]
                }
            }
            _ => vec![],
        }
    }

    /// The reports, and once the swim is over the checks.
    pub fn check(&self, world: &mut World) {
        world.report("swim step", self.step);
        world.report(
            "deepest water under the feet (m)",
            format!("{:.2}", self.deepest_m),
        );
        world.report("least breath left", format!("{:.2}", self.least_breath));
        world.report("water splashes", self.splashes);
        world.report("dives", self.dives);
        world.report("swim strokes heard", self.strokes);
        if self.searched {
            world.check(
                "a shore with deep water stands near the start",
                self.shore.is_some(),
            );
        }
        if self.step == 6 && self.shore.is_some() {
            world.check("the player floated in deep water", self.swam);
            world.check("walking in splashed", self.splashes > 0);
            world.check(
                "the player dived (head under)",
                self.under && self.dives > 0,
            );
            world.check("the player came up again", self.came_up);
            world.check("swimming made strokes", self.strokes > 0);
            world.check("the player stood again in the shallows", self.stood_again);
            world.check(
                "a short dive did not drown anyone",
                self.least_health > 0.99,
            );
        }
    }
}
