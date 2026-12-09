//! `SOLVANE_DEMO=climb`: can the player climb? The nearest tall wall round
//! the start (a house, a town wall, a cliff) is found with rays; the player
//! is put a few steps before it, walks into it until the hands take hold,
//! climbs up for a while, then climbs back down (or has pulled up over the
//! top). The checks say whether each happened, and that climbing hurt
//! nobody.
//!
//! ```text
//! SOLVANE_DEMO=climb SOLVANE_START=oakhaven python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 2400 --shots 900,1200,1500
//! ```
//!
//! (Arnd, 2026-12-08: "we will also need climbing".)

use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use engine::prelude::*;

/// The world (and its towns) has this long to come in round the start.
const SETTLE_S: f32 = 4.0;
/// Walls are looked for this far round the player (m), until this time.
const SEARCH_M: f32 = 60.0;
const GIVE_UP_S: f32 = 40.0;
/// A wall to climb is at least this tall over the ground before it (m).
const TALL_M: f32 = 3.5;
/// How far before the wall the walk starts (m).
const RUN_UP_M: f32 = 2.5;
/// Seconds to take hold, to climb up, at most to climb down.
const GRAB_S: f32 = 4.0;
const UP_S: f32 = 3.0;
const DOWN_S: f32 = 12.0;

#[derive(Default)]
pub struct ClimbCheck {
    step: u8,
    at: f32,
    wall: Option<(Vec3, f32)>,
    start_y: f32,
    took_hold: bool,
    highest_m: f32,
    pulled_up: bool,
    down_again: bool,
    least_health: f32,
}

/// The nearest climbable wall face round `chest`: where to stand before it
/// (on the ground) and the facing into it.
fn find_wall(
    world: &World,
    me: EntityId,
    feet: Vec3,
    ground: &dyn Fn(f32, f32) -> f32,
) -> Option<(Vec3, f32)> {
    let mut best: Option<(f32, Vec3, f32)> = None;
    for k in 0..48 {
        let a = k as f32 / 48.0 * std::f32::consts::TAU;
        let dir = Vec3::new(a.sin(), 0.0, a.cos());
        let chest = feet + Vec3::Y * 1.2;
        let Some(hit) = world.cast_ray_ignoring(chest, dir, SEARCH_M, me) else {
            continue;
        };
        // Not the ground (a house, a town wall or a cliff stands still;
        // Engine never climbs moving bodies).
        if hit.normal.y.abs() > 0.3 {
            continue;
        }
        let face = Vec3::new(hit.normal.x, 0.0, hit.normal.z).normalize_or_zero();
        let stand = hit.point + face * RUN_UP_M;
        let stand = Vec3::new(stand.x, ground(stand.x, stand.z), stand.z);
        // Tall enough, straight up from where one stands before it.
        let up_hit = world.cast_ray_ignoring(stand + Vec3::Y * TALL_M, -face, RUN_UP_M + 0.6, me);
        if up_hit.is_none_or(|h| h.normal.y.abs() > 0.3) {
            continue;
        }
        // A clear way to it.
        if world
            .cast_ray_ignoring(stand + Vec3::Y * 0.6, -face, RUN_UP_M - 0.4, me)
            .is_some()
        {
            continue;
        }
        let yaw = (-face.x).atan2(-face.z).to_degrees();
        if best.is_none_or(|(d, ..)| hit.distance < d) {
            best = Some((hit.distance, stand, yaw));
        }
    }
    // Walls drawn as cheap solids (a palisade, a town wall) have colliders
    // only near a body, so rays from afar miss them: ask the index.
    for solid in world.solids_near(feet, SEARCH_M) {
        let Solid::Box {
            center,
            half,
            yaw_deg,
        } = solid
        else {
            continue;
        };
        let (sn, cs) = yaw_deg.to_radians().sin_cos();
        let (own_x, own_z) = (Vec3::new(cs, 0.0, -sn), Vec3::new(sn, 0.0, cs));
        for (n, depth, width) in [
            (own_x, half.x, half.z),
            (-own_x, half.x, half.z),
            (own_z, half.z, half.x),
            (-own_z, half.z, half.x),
        ] {
            if width < 0.6 {
                continue; // a post's side, not a wall
            }
            let face = center + n * depth;
            let stand = face + n * RUN_UP_M;
            let stand = Vec3::new(stand.x, ground(stand.x, stand.z), stand.z);
            let (bottom, top) = (center.y - half.y, center.y + half.y);
            if bottom > stand.y + 0.3 || top < stand.y + TALL_M || world.solid_blocks(stand, 0.5) {
                continue;
            }
            let d = (face - feet).with_y(0.0).length();
            if best.is_none_or(|(b, ..)| d < b) {
                best = Some((d, stand, (-n.x).atan2(-n.z).to_degrees()));
            }
        }
    }
    best.map(|(_, s, y)| (s, y))
}

impl ClimbCheck {
    /// The check, if `SOLVANE_DEMO` names it.
    pub fn from_setting(demo: Option<&str>) -> Option<ClimbCheck> {
        (demo? == "climb").then(|| ClimbCheck {
            least_health: 1.0,
            ..ClimbCheck::default()
        })
    }

    /// One frame of the check: what the player does now.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        world: &World,
        host: &mut Host,
        who: PlayerId,
        me: EntityId,
        feet: Vec3,
        ground: &dyn Fn(f32, f32) -> f32,
        now: f32,
    ) -> Vec<Intent> {
        let go = |forward: f32| Intent::Move {
            forward,
            right: 0.0,
        };
        let state = world.character(me).unwrap_or_default();
        if let Some(v) = crate::view::combat(host, who) {
            self.least_health = self.least_health.min(v.health);
        }
        if (2..=4).contains(&self.step) {
            self.took_hold |= state.climbing;
            self.pulled_up |= state.mantling;
            self.highest_m = self.highest_m.max(feet.y - self.start_y);
        }
        match self.step {
            0 if now > SETTLE_S => {
                match find_wall(world, me, feet, ground) {
                    Some((at, yaw)) => {
                        host.put_player(who, at.to_array(), yaw);
                        self.wall = Some((at, yaw));
                        self.step = 1;
                        self.at = now;
                    }
                    None if now > GIVE_UP_S => self.step = 5,
                    None => self.at = now,
                }
                vec![]
            }
            // Put down: walk at the wall.
            1 if now > self.at + 1.5 => {
                self.start_y = feet.y;
                self.step = 2;
                self.at = now;
                vec![go(1.0)]
            }
            2 if state.climbing || state.mantling => {
                self.step = 3;
                self.at = now;
                vec![]
            }
            2 if now > self.at + GRAB_S => {
                self.step = 5; // never took hold
                vec![go(0.0)]
            }
            // Up for a while, then back down.
            3 if now > self.at + UP_S => {
                self.step = 4;
                self.at = now;
                vec![go(-1.0)]
            }
            4 if (state.grounded && !state.climbing && !state.mantling)
                || now > self.at + DOWN_S =>
            {
                self.down_again = state.grounded;
                self.step = 5;
                vec![go(0.0)]
            }
            _ => vec![],
        }
    }

    /// The reports, and once the climb is over the checks.
    pub fn check(&self, world: &mut World) {
        world.report("climb step", self.step);
        world.report("climbed (m)", format!("{:.2}", self.highest_m));
        world.report("pulled up over the top", self.pulled_up);
        if self.step == 5 || self.wall.is_some() {
            world.check("a tall wall stands near the start", self.wall.is_some());
        }
        if self.step == 5 && self.wall.is_some() {
            world.check(
                "walking into the wall took hold",
                self.took_hold || self.pulled_up,
            );
            world.check("the player climbed up the wall", self.highest_m > 1.5);
            world.check(
                "the player came down again or got over the top",
                self.down_again || self.pulled_up,
            );
            world.check("climbing hurt nobody", self.least_health > 0.99);
        }
    }
}
