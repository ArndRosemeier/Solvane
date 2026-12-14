//! SOLVANE_DEMO=recovery: the recovery gauges beside the portrait. The
//! player's health and mana drop to 15 % (the cheat Fill), they stand a few
//! seconds (low pools: a dim, slow gauge), then sit (faster, gold rim).
//!
//! ```text
//! SOLVANE_DEMO=recovery python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 600 --shots 300,540
//! ```

use crate::host::Host;
use crate::intent::{Cheat, Intent, PlayerId};
use crate::view;
use engine::prelude::*;

#[derive(Default)]
pub struct RecoveryCheck {
    step: u8,
    standing: Option<f32>,
    sitting: Option<f32>,
}

impl RecoveryCheck {
    pub fn from_setting(demo: Option<&str>) -> Option<RecoveryCheck> {
        (demo? == "recovery").then(RecoveryCheck::default)
    }

    pub fn step(&mut self, host: &Host, who: PlayerId, now: f32) -> Vec<Intent> {
        let level = || {
            view::combat(host, who)
                .and_then(|v| v.recovery.pool)
                .map(|g| g.level)
        };
        match self.step {
            0 if now > 2.0 => {
                self.step = 1;
                vec![Intent::Cheat(Cheat::Fill(0.15))]
            }
            1 if now > 5.0 => {
                self.standing = level();
                self.step = 2;
                vec![Intent::Meditate]
            }
            2 if now > 7.0 => {
                self.sitting = level();
                self.step = 3;
                vec![]
            }
            _ => vec![],
        }
    }

    pub fn check(&self, world: &mut World) {
        world.report("recovery step", self.step);
        if let Some(s) = self.standing {
            world.report("recovery standing level", s);
        }
        if let Some(s) = self.sitting {
            world.report("recovery sitting level", s);
        }
        if self.step >= 3 {
            let (Some(a), Some(b)) = (self.standing, self.sitting) else {
                world.check("the mana gauge shows", false);
                return;
            };
            world.check(
                "low mana recovers at under half of normal",
                a > 0.0 && a < 0.5,
            );
            world.check("sitting speeds the gauge up", b > a * 1.3);
        }
    }
}
