//! The demo bot: plays the game through intents, like a player would, so a
//! verify run (which has no keyboard) exercises the same paths.
//!
//! It runs on the host's tick and only sends an intent when what it wants
//! changes. Engine-free.

use crate::host::Avatar;
use crate::intent::Intent;

/// A walk along `route`: stand a moment, run from point to point, jump once
/// on the way, walk the last few metres, then stop and face `last_yaw_deg`.
pub struct DemoBot {
    route: Vec<[f32; 2]>,
    leg: usize,
    jump_at_s: f32,
    walk_last_m: f32,
    last_yaw_deg: f32,
    want: Option<(f32, f32, bool)>,
    jumped: bool,
    stuck_s: f32,
    last_feet: [f32; 3],
    done: bool,
}

impl DemoBot {
    pub fn new(route: Vec<[f32; 2]>, last_yaw_deg: f32) -> Self {
        DemoBot {
            route,
            leg: 0,
            jump_at_s: 4.0,
            walk_last_m: 8.0,
            last_yaw_deg,
            want: None,
            jumped: false,
            stuck_s: 0.0,
            last_feet: [f32::NAN; 3],
            done: false,
        }
    }

    /// Has it walked the whole route?
    pub fn done(&self) -> bool {
        self.done
    }

    /// The intents for this tick, at `t` seconds, `dt` after the last call.
    pub fn step(&mut self, t: f32, dt: f32, me: &Avatar) -> Vec<Intent> {
        let mut out = vec![];
        let (x, z) = (me.feet[0], me.feet[2]);
        // Skip points already reached.
        while let Some(p) = self.route.get(self.leg) {
            if (p[0] - x).hypot(p[1] - z) < 2.0 {
                self.leg += 1;
            } else {
                break;
            }
        }
        let target = if t < 1.5 { None } else { self.route.get(self.leg).copied() };
        let (forward, yaw, walk) = match target {
            Some(p) => {
                let yaw = (p[0] - x).atan2(p[1] - z).to_degrees();
                let last = self.leg + 1 == self.route.len();
                (1.0, yaw, last && (p[0] - x).hypot(p[1] - z) < self.walk_last_m)
            }
            None if t < 1.5 => (0.0, me.yaw_deg, false),
            None => {
                self.done = true;
                (0.0, self.last_yaw_deg, false)
            }
        };
        if angle_diff(yaw, me.yaw_deg).abs() > 0.5 {
            out.push(Intent::Face { yaw_deg: yaw });
        }
        let want = (forward, 0.0, walk);
        if self.want != Some(want) {
            if self.want.map(|w| w.2) != Some(walk) {
                out.push(Intent::Walk(walk));
            }
            out.push(Intent::Move { forward, right: 0.0 });
            self.want = Some(want);
        }
        // One jump on the way, and another whenever it is stuck.
        let moved = (me.feet[0] - self.last_feet[0]).hypot(me.feet[2] - self.last_feet[2]);
        self.last_feet = me.feet;
        self.stuck_s = if forward > 0.0 && moved < 0.5 * dt { self.stuck_s + dt } else { 0.0 };
        if me.grounded && ((!self.jumped && t >= self.jump_at_s) || self.stuck_s > 0.6) {
            out.push(Intent::Jump);
            self.jumped = true;
            self.stuck_s = 0.0;
        }
        out
    }
}

/// `a - b` in degrees, in -180..180.
pub fn angle_diff(a: f32, b: f32) -> f32 {
    (a - b + 540.0).rem_euclid(360.0) - 180.0
}
