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
    /// (chevrons lit, points per second).
    standing: Option<(f32, f32)>,
    sitting: Option<(f32, f32)>,
}

impl RecoveryCheck {
    pub fn from_setting(demo: Option<&str>) -> Option<RecoveryCheck> {
        (demo? == "recovery").then(RecoveryCheck::default)
    }

    pub fn step(&mut self, host: &Host, who: PlayerId, now: f32) -> Vec<Intent> {
        let level = || {
            view::combat(host, who)
                .and_then(|v| v.recovery.pool)
                .map(|g| (g.level, g.per_second))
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
        if let Some((lit, v)) = self.standing {
            world.report("recovery standing chevrons", lit);
            world.report("recovery standing per second", v);
        }
        if let Some((lit, v)) = self.sitting {
            world.report("recovery sitting chevrons", lit);
            world.report("recovery sitting per second", v);
        }
        if self.step >= 3 {
            let (Some(a), Some(b)) = (self.standing, self.sitting) else {
                world.check("the mana gauge shows", false);
                return;
            };
            // At 15 % mana the curve gives about 7 % of the best rate.
            world.check(
                "low mana lights under a third of the stack",
                a.0 > 0.0 && a.0 < 1.0,
            );
            world.check("sitting speeds recovery up", b.1 > a.1 * 1.3);
        }
    }
}
