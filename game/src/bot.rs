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
    /// A route point counts as reached this close (metres).
    pub reach_m: f32,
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
            reach_m: 2.0,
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
            if (p[0] - x).hypot(p[1] - z) < self.reach_m {
                self.leg += 1;
            } else {
                break;
            }
        }
        let target = if t < 1.5 {
            None
        } else {
            self.route.get(self.leg).copied()
        };
        let (forward, yaw, walk) = match target {
            Some(p) => {
                let yaw = (p[0] - x).atan2(p[1] - z).to_degrees();
                let last = self.leg + 1 == self.route.len();
                (
                    1.0,
                    yaw,
                    last && (p[0] - x).hypot(p[1] - z) < self.walk_last_m,
                )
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
            out.push(Intent::Move {
                forward,
                right: 0.0,
            });
            self.want = Some(want);
        }
        // One jump on the way, and another whenever it is stuck.
        let moved = (me.feet[0] - self.last_feet[0]).hypot(me.feet[2] - self.last_feet[2]);
        self.last_feet = me.feet;
        self.stuck_s = if forward > 0.0 && moved < 0.5 * dt {
            self.stuck_s + dt
        } else {
            0.0
        };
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

/// The fighting demo: walk towards a camp, pull its first foe with a
/// ranged opener, fight it in melee with auto-attack and the kit's strikes,
/// heal when low, and stop when it is dead. Plays through intents only.
pub struct FightBot {
    walk: DemoBot,
    /// The opener (cast from range), the strike, the heals (first usable wins).
    pub opener: Option<String>,
    pub strike: Option<String>,
    pub heals: Vec<String>,
    /// Tab target from this far (metres to the camp).
    pub engage_m: f32,
    camp: [f32; 2],
    phase: FightPhase,
    last_use_s: f32,
    want: Option<(f32, f32)>,
    pub kills: u32,
    pub used: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FightPhase {
    Approach,
    Pull,
    Melee,
    Done,
}

impl FightBot {
    /// Walk `route`, then fight at `camp`.
    pub fn new(route: Vec<[f32; 2]>, camp: [f32; 2]) -> Self {
        let mut walk = DemoBot::new(route, 0.0);
        // Route corners hug walls: reach them, don't cut across.
        walk.reach_m = 0.6;
        FightBot {
            walk,
            opener: None,
            strike: None,
            heals: vec![],
            engage_m: 24.0,
            camp,
            phase: FightPhase::Approach,
            last_use_s: -9.0,
            want: None,
            kills: 0,
            used: vec![],
        }
    }

    pub fn phase(&self) -> FightPhase {
        self.phase
    }

    fn go(&mut self, out: &mut Vec<Intent>, forward: f32) {
        if self.want != Some((forward, 0.0)) {
            out.push(Intent::Move {
                forward,
                right: 0.0,
            });
            self.want = Some((forward, 0.0));
        }
    }

    /// The intents for this tick. `target_at` is where the current target
    /// stands, if there is one.
    pub fn step(
        &mut self,
        t: f32,
        dt: f32,
        me: &Avatar,
        v: &crate::view::CombatView,
        target_at: Option<[f32; 3]>,
    ) -> Vec<Intent> {
        let mut out = vec![];
        let to_camp = (self.camp[0] - me.feet[0]).hypot(self.camp[1] - me.feet[2]);
        if self.phase == FightPhase::Approach {
            if to_camp > self.engage_m && !v.in_combat && !self.walk.done() {
                return self.walk.step(t, dt, me);
            }
            self.want = None;
            self.go(&mut out, 0.0);
            out.push(Intent::TabTarget);
            self.phase = FightPhase::Pull;
            return out;
        }
        if self.phase == FightPhase::Done {
            self.go(&mut out, 0.0);
            return out;
        }
        let Some(target) = v.target.as_ref() else {
            out.push(Intent::TabTarget);
            return out;
        };
        if target.dead {
            self.kills += 1;
            self.phase = FightPhase::Done;
            out.push(Intent::AutoAttack(false));
            self.go(&mut out, 0.0);
            return out;
        }
        if let Some(at) = target_at {
            let yaw = (at[0] - me.feet[0]).atan2(at[2] - me.feet[2]).to_degrees();
            if angle_diff(yaw, me.yaw_deg).abs() > 2.0 {
                out.push(Intent::Face { yaw_deg: yaw });
            }
        }
        let slot = |id: &Option<String>| {
            id.as_ref()
                .and_then(|id| v.slots.iter().find(|s| &s.ability == id))
        };
        let ready = |s: &crate::view::SlotView| {
            s.usable && s.cooldown_left <= 0.0 && v.gcd <= 0.0 && v.cast.is_none()
        };
        let casting = v.cast.is_some();
        let can_send = t - self.last_use_s > 0.4;
        let use_it = |id: &str, out: &mut Vec<Intent>, used: &mut Vec<String>| {
            out.push(Intent::UseAbility(id.to_string()));
            used.push(id.to_string());
        };
        match self.phase {
            FightPhase::Pull => {
                let opener = slot(&self.opener).cloned();
                match opener {
                    Some(o) if target.distance_m <= o.range_m - 1.0 => {
                        self.go(&mut out, 0.0);
                        if ready(&o) && can_send {
                            use_it(&o.ability, &mut out, &mut self.used);
                            self.last_use_s = t;
                        } else if !casting && v.in_combat {
                            self.phase = FightPhase::Melee;
                            out.push(Intent::AutoAttack(true));
                        }
                    }
                    Some(_) if !casting => self.go(&mut out, 1.0),
                    None => {
                        self.phase = FightPhase::Melee;
                        out.push(Intent::AutoAttack(true));
                    }
                    _ => {}
                }
            }
            FightPhase::Melee => {
                let reach = slot(&self.strike).map_or(3.0, |s| s.range_m);
                if !casting {
                    self.go(
                        &mut out,
                        if target.distance_m > reach - 0.6 {
                            1.0
                        } else {
                            0.0
                        },
                    );
                }
                if !v.auto_attack {
                    out.push(Intent::AutoAttack(true));
                }
                if can_send {
                    let heal = (v.health < 0.5)
                        .then(|| {
                            self.heals
                                .iter()
                                .filter_map(|h| v.slots.iter().find(|s| &s.ability == h))
                                .find(|s| ready(s))
                                .cloned()
                        })
                        .flatten();
                    if let Some(h) = heal {
                        self.go(&mut out, 0.0);
                        use_it(&h.ability, &mut out, &mut self.used);
                        self.last_use_s = t;
                    } else if let Some(s) = slot(&self.strike).filter(|s| ready(s)).cloned() {
                        use_it(&s.ability, &mut out, &mut self.used);
                        self.last_use_s = t;
                    }
                }
            }
            _ => {}
        }
        out
    }
}
