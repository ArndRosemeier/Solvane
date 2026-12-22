//! SOLVANE_DEMO=keep python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 4400
//! Start outside the portcullis. Walk the actual controller, no warps or jumps.
use super::*;
use solvane_base::flat;

pub(super) struct Walk {
    origin: Vec2,
    abbey: Option<solvane_areas::continent::veyn::Cloister>,
    court_y: f32,
    leg: usize,
    elapsed: f32,
    start: f32,
    blocked: f32,
    done: bool,
    feast: bool,
    bell: bool,
    procession: Vec<([f32; 2], Option<&'static str>)>,
    pub sentry: bool,
    pub sentry_states: BTreeSet<String>,
}

impl Walk {
    pub fn new(land: &solvane_areas::continent::Continent) -> EngineResult<Self> {
        use solvane_game::dungeon::veyn;
        if setting("SOLVANE_DEMO").as_deref() == Some("veyn") {
            let q = land.cloister().ok_or_else(|| bad("missing abbey"))?;
            return Ok(Self {
                abbey: Some(q),
                origin: Vec2::ZERO,
                court_y: q.floor(),
                leg: 0,
                elapsed: 0.,
                start: 0.,
                blocked: 0.,
                done: false,
                sentry_states: BTreeSet::new(),
                bell: false,
                procession: veyn::CIRCUIT
                    .iter()
                    .map(|&(uv, id)| (q.world(uv), id))
                    .collect(),
                feast: true,
                sentry: false,
            });
        }
        let p = land
            .map
            .places
            .iter()
            .find(|p| p.id == solvane_game::dungeon::keep::SITE)
            .ok_or_else(|| bad("missing Keep"))?;
        let vault = setting("SOLVANE_KEEP_VAULT").as_deref() == Some("1");
        let bell = vault || setting("SOLVANE_KEEP_BELL").as_deref() == Some("1");
        Ok(Self {
            abbey: None,
            origin: Vec2::from(p.at),
            court_y: land.height(p.at[0], p.at[1]),
            leg: 0,
            elapsed: 0.,
            start: 0.,
            blocked: 0.,
            done: false,
            sentry_states: BTreeSet::new(),
            bell,
            procession: if vault {
                solvane_game::dungeon::keep::access::vault_procession()
            } else {
                solvane_game::dungeon::keep::access::procession(bell)
            },
            feast: bell || setting("SOLVANE_KEEP_FEAST").as_deref() == Some("1"),
            sentry: setting("SOLVANE_KEEP_WAKE").as_deref() == Some("1"),
        })
    }

    pub fn yaw(&self) -> f32 {
        self.abbey
            .map_or(if self.sentry { 90. } else { 0. }, |q| q.yaw())
    }

    pub fn start(&self) -> [f32; 2] {
        if let Some(q) = self.abbey {
            q.world(solvane_game::dungeon::veyn::START)
        } else if self.sentry {
            (self.origin + Vec2::new(2., 0.)).to_array()
        } else {
            (self.origin - Vec2::Y * 23.).to_array()
        }
    }

    pub fn step(&mut self, world: &mut World, host: &mut Host, who: PlayerId, dt: f32) {
        if self.done {
            return;
        }
        self.elapsed += dt;
        if self.elapsed < 2. {
            return;
        }
        if self.sentry {
            let seen = &self.sentry_states;
            if self.leg == 0 && seen.contains("perch") {
                host.apply_intent(who, Intent::Cheat(Cheat::AggroOff(false)));
                self.leg = 1;
                self.start = self.elapsed;
            }
            if self.elapsed > 12. || (self.leg == 1 && self.elapsed - self.start > 4.) {
                self.done = true;
                world.check(
                    "the perched sentry wakes and attacks",
                    ["perch", "wake", "attack"]
                        .iter()
                        .all(|s| seen.contains(*s)),
                );
                world.request_exit();
            }
            return;
        }
        let [x, y, z] = host.player(who).unwrap().feet;
        let here = Vec2::new(x, z) - self.origin;
        use solvane_game::dungeon::keep::crypt::{BALCONY, CELL, COURT_X, DEPTH, ENTRY_X};
        let goals = [
            [0., -7.],
            [0., -15.],
            [-12., -15.],
            [-13.05, -1.65],
            [0., 0.],
            [COURT_X, 7.],
            [COURT_X, 15.95],
            [ENTRY_X, 15.95],
            [ENTRY_X, -6.45],
            [ENTRY_X, -29.],
            [ENTRY_X, CELL],
            [ENTRY_X, -29.],
            [ENTRY_X, -6.45],
            [ENTRY_X, 15.95],
            [COURT_X, 15.95],
            [COURT_X, 7.],
            [3., -3.1],
            [0., -3.1],
            [0., -15.],
        ];
        let waypoint = |i: usize| {
            if self.feast {
                self.procession[i]
            } else {
                (goals[i], None)
            }
        };
        let (goal, fixture) = waypoint(self.leg);
        let count = if self.feast {
            self.procession.len()
        } else {
            goals.len()
        };
        let delta = Vec2::from(goal) - here;
        let mut arrived = delta.length() < 0.42;
        let mut valid = self.elapsed - self.start
            < if self.abbey.is_some() || self.procession.len() > 38 {
                15.
            } else {
                9.
            };
        if arrived {
            if let Some(id) = fixture {
                use solvane_game::dungeon::keep::access::{RELIQUARY, SLUICE};
                if id == RELIQUARY
                    && !host.sluice().revealed()
                    && host.sluice().active()
                    && self.elapsed - self.start < 40.
                {
                    host.apply_intent(
                        who,
                        Intent::Move {
                            forward: 0.,
                            right: 0.,
                        },
                    );
                    return;
                }
                valid = (valid || (id == RELIQUARY && self.elapsed - self.start < 40.))
                    && host.near_mechanism(who) == Some(id);
                if valid {
                    host.apply_intent(who, Intent::Interact(id.into()));
                    valid &= if id == solvane_game::dungeon::veyn::PYRE {
                        host.pyre_remaining(id) > 0.
                    } else if id == SLUICE {
                        host.sluice().active()
                    } else {
                        host.mechanism_open(id)
                    };
                }
            }
        }
        if !self.feast && self.leg == 0 {
            valid &= here.y < -10.;
            if (-11. ..-10.).contains(&here.y) {
                self.blocked += dt;
            }
            arrived = self.blocked > 0.6;
        }
        if let Some(q) = self.abbey.filter(|_| arrived) {
            if let Some(expected) = q.crypt_floor(goal[0], goal[1]) {
                valid &= (y - expected).abs() < 0.45;
                if fixture == Some(solvane_game::dungeon::veyn::NICHE) {
                    world.report("veyn_crypt_depth_m", self.court_y - y);
                    world.check("the numbered niche stands on the lower floor", valid);
                }
            }
        }
        if arrived && self.bell && goal == [0., 60.] {
            world.report("keep_belfry_rise_m", y - self.court_y);
            valid &= (y - self.court_y - 4.54).abs() < 0.15;
        }
        if arrived && self.bell && fixture == Some(solvane_game::dungeon::keep::access::BOX) {
            let known = &host.player(who).unwrap().kit.discovered;
            valid &=
                known.contains("duskhollow_last_toast") && known.contains("duskhollow_unbound");
            world.check(
                "the spectral feast and the unbound index are recorded",
                valid,
            );
        }
        if self.abbey.is_none() && arrived && self.leg == 4 {
            let found = host
                .player(who)
                .unwrap()
                .kit
                .discovered
                .contains("duskhollow_last_reins");
            world.check("the stable wisps enter the Wonders book", found);
            valid &= found;
        }
        if self.abbey.is_none() && arrived && self.leg == 6 {
            world.report("keep_gallery_rise_m", y - self.court_y);
            valid &= (y - self.court_y - BALCONY).abs() < 0.12;
        }
        if arrived && !self.feast && self.leg == 10 {
            world.report("keep_crypt_depth_m", self.court_y - y);
            valid &= (y - self.court_y - DEPTH).abs() < 0.3;
        }
        if arrived && !self.feast && self.leg == 15 {
            valid &= (y - self.court_y).abs() < 0.35;
        }
        if arrived && !self.feast && self.leg == 16 {
            if let Some(id) = host.near_mechanism(who).map(str::to_owned) {
                host.apply_intent(who, Intent::Interact(id.clone()));
                valid &= host.mechanism_open(&id);
            } else {
                valid = false;
            }
        }
        if arrived || !valid {
            println!(
                "{} leg {} at {x},{y},{z} elapsed {} valid {valid}",
                if self.abbey.is_some() { "veyn" } else { "keep" },
                self.leg,
                self.elapsed
            );
            self.start = self.elapsed;
            self.leg += 1;
        }
        world.report(
            if self.abbey.is_some() {
                "veyn_legs"
            } else {
                "keep_legs"
            },
            self.leg as u32,
        );
        world.report("keep_blocked_s", self.blocked);
        if !valid || self.leg == count {
            self.done = true;
            world.check(
                if self.abbey.is_some() {
                    "read the register, identify VII, reach the reliquary and return through the drain"
                } else if self.feast {
                    "take the seal, descend to the pantry and return by the kitchen bars"
                } else {
                    "the bars stop the player, who opens them from the court and returns"
                },
                valid && self.leg == count,
            );
            host.apply_intent(
                who,
                Intent::Move {
                    forward: 0.,
                    right: 0.,
                },
            );
            world.request_exit();
        } else {
            let d = Vec2::from(waypoint(self.leg).0) - here;
            host.apply_intent(
                who,
                Intent::Face {
                    yaw_deg: flat::yaw_of(d),
                },
            );
            host.apply_intent(
                who,
                Intent::Move {
                    forward: 1.,
                    right: 0.,
                },
            );
        }
    }
}
