//! SOLVANE_DEMO=death: the player walks a few metres off, falls (the cheat
//! Die), lies at the body with the release panel up, releases and wakes at
//! the bind point (where they joined), then runs back to the gravestone and
//! recovers it. Shots of the panel and of the stone.
//!
//! ```text
//! SOLVANE_DEMO=death python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 1500 --shots 420,620,900
//! ```

use crate::host::{Event, Host};
use crate::intent::{Cheat, Intent, PlayerId};
use engine::prelude::*;
use solvane_rules::death::Recover;

#[derive(Default)]
pub struct DeathCheck {
    step: u8,
    at: f32,
    home: [f32; 3],
    fell_at: Option<[f32; 3]>,
    woke_home: bool,
    recovered: bool,
    fractured_after_release: bool,
}

impl DeathCheck {
    pub fn from_setting(demo: Option<&str>) -> Option<DeathCheck> {
        (demo? == "death").then(DeathCheck::default)
    }

    pub fn saw(&mut self, e: &Event, who: PlayerId) {
        match e {
            Event::Fell { who: w, at, .. } if *w == who => self.fell_at = Some(*at),
            Event::Recovered {
                who: w,
                how: Recover::WalkBack,
                ..
            } if *w == who => self.recovered = true,
            _ => {}
        }
    }

    pub fn step(&mut self, host: &mut Host, who: PlayerId, feet: Vec3, now: f32) -> Vec<Intent> {
        let Some(p) = host.player(who) else {
            return vec![];
        };
        match self.step {
            // Remember where they joined (their bind point), walk off east.
            0 if now > 3.0 => {
                self.home = p.home;
                self.step = 1;
                self.at = now;
                vec![
                    Intent::Face { yaw_deg: 90.0 },
                    Intent::Move {
                        forward: 1.0,
                        right: 0.0,
                    },
                ]
            }
            1 if now > self.at + 3.0 => {
                self.step = 2;
                self.at = now;
                vec![
                    Intent::Move {
                        forward: 0.0,
                        right: 0.0,
                    },
                    Intent::Cheat(Cheat::Die),
                ]
            }
            // Lies at the body (the panel shows), then releases.
            2 if now > self.at + 4.0 => {
                self.step = 3;
                self.at = now;
                vec![Intent::Release]
            }
            3 if now > self.at + 2.0 => {
                let d = (0..3)
                    .map(|i| (p.feet[i] - self.home[i]).powi(2))
                    .sum::<f32>();
                self.woke_home = p.dead_since.is_none() && d.sqrt() < 2.0;
                self.fractured_after_release = p.kit.gravestone.is_some();
                self.step = 4;
                self.at = now;
                // Back to the stone.
                let to = self.fell_at.unwrap_or(self.home);
                let yaw = (to[0] - feet.x).atan2(to[2] - feet.z).to_degrees();
                vec![
                    Intent::Face { yaw_deg: yaw },
                    Intent::Move {
                        forward: 1.0,
                        right: 0.0,
                    },
                ]
            }
            4 if self.recovered || now > self.at + 15.0 => {
                self.step = 5;
                vec![Intent::Move {
                    forward: 0.0,
                    right: 0.0,
                }]
            }
            _ => vec![],
        }
    }

    pub fn check(&self, world: &mut World) {
        world.report("death step", self.step);
        if self.step >= 5 {
            world.check(
                "a gravestone stood where the player fell",
                self.fell_at.is_some(),
            );
            world.check("release woke the player at the bind point", self.woke_home);
            world.check(
                "the echo stayed torn until the stone was reached",
                self.fractured_after_release,
            );
            world.check("walking back to the stone recovered it", self.recovered);
        }
    }
}
