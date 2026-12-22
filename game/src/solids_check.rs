//! `SOLVANE_DEMO=tree` and `SOLVANE_DEMO=fence`: does the land stop the
//! player? The player is put five metres before the nearest tree trunk (or
//! stretch of fence) with a clear way to it and walks straight at its
//! middle; the check says whether the body came up against it and never
//! into it.
//!
//! ```text
//! SOLVANE_DEMO=tree python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 600 --shots 560
//! SOLVANE_DEMO=fence SOLVANE_START=oakhaven python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 600 --shots 560
//! ```
//!
//! (Trees, rocks, fences and hedges were drawn only: Arnd walked through
//! them, 2026-12-07.)

use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use engine::glam::Vec2;
use engine::prelude::*;
use solvane_base::flat;

/// The world has this long to stream in round the start.
const SETTLE_S: f32 = 3.0;
/// How long the player walks at the thing.
const WALK_S: f32 = 5.0;
/// How far before the thing the walk starts (m).
const RUN_UP_M: f32 = 5.0;
/// How far round the start a thing is looked for (m).
const SEARCH_M: f32 = 90.0;
/// The player's capsule (m).
const BODY_M: f32 = 0.3;

pub struct SolidsCheck {
    fence: bool,
    step: u8,
    at: f32,
    thing: Option<Solid>,
    /// The nearest the player's middle came to it on the walk (m).
    closest: f32,
}

/// How far (x, z) `p` is from the solid's footprint (0 inside it).
fn gap(solid: &Solid, p: Vec3) -> f32 {
    const FAR: f32 = 50.0;
    solid
        .push_out(Vec2::new(p.x, p.z), FAR)
        .map_or(FAR, |out| (FAR - out.length()).max(0.0))
}

/// The middle of a solid's footprint.
fn middle(solid: &Solid) -> Vec3 {
    match *solid {
        Solid::Post { foot, .. } => foot,
        Solid::Box { center, .. } => center,
    }
}

impl SolidsCheck {
    /// The check `SOLVANE_DEMO` names, if it names one.
    pub fn from_setting(demo: Option<&str>) -> Option<SolidsCheck> {
        let fence = match demo? {
            "tree" => false,
            "fence" => true,
            _ => return None,
        };
        Some(SolidsCheck {
            fence,
            step: 0,
            at: 0.0,
            thing: None,
            closest: f32::MAX,
        })
    }

    fn wanted(&self, s: &Solid) -> bool {
        match *s {
            // A trunk: tall and no wider than a tree.
            Solid::Post { radius, height, .. } => !self.fence && height > 3.0 && radius < 1.2,
            // A stretch of fence or hedge: long, low and thin.
            Solid::Box { half, .. } => self.fence && half.x < 0.5 && half.y < 1.3 && half.z > 0.6,
        }
    }

    /// A place [`RUN_UP_M`] before `s`, on the side `feet` is on, with a
    /// clear way to it; and the yaw that faces it from there.
    fn run_up(
        world: &World,
        s: &Solid,
        feet: Vec3,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> Option<(Vec3, f32)> {
        let mid = middle(s);
        let away = match *s {
            Solid::Post { .. } => (feet - mid).with_y(0.0).try_normalize()?,
            Solid::Box { yaw_deg, .. } => {
                // Its own X runs across it.
                let (sn, cs) = yaw_deg.to_radians().sin_cos();
                let across = Vec3::new(cs, 0.0, -sn);
                if (feet - mid).dot(across) < 0.0 {
                    -across
                } else {
                    across
                }
            }
        };
        let reach = gap(s, mid + away * 20.0);
        let surface = 20.0 - reach; // from its middle to its outline, this way
        let on = |d: f32| {
            let p = mid + away * (surface + d);
            Vec3::new(p.x, ground(p.x, p.z), p.z)
        };
        let (start, close) = (on(RUN_UP_M), on(0.9));
        // Level enough to walk, nothing standing at the start or on the way.
        if (start.y - close.y).abs() > 1.5 || world.solid_blocks(start, 0.6) {
            return None;
        }
        if world.slide(start, close, 0.45) != close {
            return None;
        }
        Some((start, flat::yaw_of(-away)))
    }

    /// One frame of the check: what the player does now.
    pub fn step(
        &mut self,
        world: &World,
        host: &mut Host,
        who: PlayerId,
        feet: Vec3,
        ground: &dyn Fn(f32, f32) -> f32,
        now: f32,
    ) -> Vec<Intent> {
        let go = |forward: f32| Intent::Move {
            forward,
            right: 0.0,
        };
        if let (2, Some(s)) = (self.step, &self.thing) {
            self.closest = self.closest.min(gap(s, feet));
        }
        match self.step {
            0 if now > SETTLE_S => {
                let mut near: Vec<Solid> = world
                    .solids_near(feet, SEARCH_M)
                    .into_iter()
                    .filter(|s| self.wanted(s))
                    .collect();
                near.sort_by(|a, b| gap(a, feet).total_cmp(&gap(b, feet)));
                let found = near
                    .iter()
                    .find_map(|s| Self::run_up(world, s, feet, ground).map(|r| (*s, r)));
                if let Some((s, (start, yaw))) = found {
                    host.put_player(who, start.to_array(), yaw);
                    self.thing = Some(s);
                    self.step = 1;
                    self.at = now;
                } else if now > SETTLE_S + 20.0 {
                    self.step = 3; // nothing came: the check fails
                }
                vec![]
            }
            1 if now > self.at + 0.5 => {
                self.step = 2;
                self.at = now;
                vec![go(1.0)]
            }
            2 if now > self.at + WALK_S => {
                self.step = 3;
                vec![go(0.0)]
            }
            _ => vec![],
        }
    }

    /// The reports, and once the walk is over the checks.
    pub fn check(&self, world: &mut World, feet: Vec3) {
        let name = if self.fence { "fence" } else { "tree" };
        let (all, colliders) = world.solid_count();
        world.report("solids", all);
        world.report("solid colliders near bodies", colliders);
        let Some(s) = &self.thing else {
            world.check(
                format!("a {name} with a clear way to it stands near the start"),
                self.step < 3,
            );
            return;
        };
        world.report(
            format!("metres from the {name}"),
            format!("{:.2}", gap(s, feet)),
        );
        world.report(
            format!("nearest to the {name} (m)"),
            format!("{:.2}", self.closest),
        );
        if self.step == 3 {
            // Walked straight at its middle: the body came up against it and
            // never into it (it may slide off round a trunk and go on).
            world.check(
                format!("the player walked up to the {name}"),
                self.closest < BODY_M + 0.3,
            );
            world.check(
                format!("the {name} stopped the player"),
                self.closest > BODY_M - 0.12,
            );
        }
    }
}
