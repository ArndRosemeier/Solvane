//! SOLVANE_DEMO=veil: a wizard casts Invisibility on themselves. The body
//! turns to glass that bends what is behind it (Engine `BodyLook::Veil`,
//! `data/fx.json` tag `invisible` -> `aura_veil`) and the staff in hand goes
//! unseen with it. Then a click on the buff icon ends it (`Intent::CancelBuff`)
//! and the body comes back.
//!
//! ```text
//! SOLVANE_DEMO=veil python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 780 --shots 300,480,720
//! ```

use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use crate::view;
use engine::prelude::*;

/// The class and level the demo plays (Invisibility is a level 4 utility).
pub const CLASS: &str = "wizard";
pub const LEVEL: u32 = 14;

#[derive(Default)]
pub struct VeilCheck {
    step: u8,
    /// While invisible: the body veiled, the buff on the bar.
    veiled: Option<(bool, bool)>,
    /// After the click: the body back, the buff gone, seen by mobs again.
    shown: Option<(bool, bool, bool)>,
}

impl VeilCheck {
    pub fn from_setting(demo: Option<&str>) -> Option<VeilCheck> {
        (demo? == "veil").then(VeilCheck::default)
    }

    /// `body`: the player's body entity.
    pub fn step(
        &mut self,
        world: &World,
        host: &Host,
        who: PlayerId,
        body: Option<EntityId>,
        now: f32,
    ) -> Vec<Intent> {
        let veils = || body.is_some_and(|b| world.body_fx().veils(b));
        let buff = || {
            view::combat(host, who)
                .is_some_and(|v| v.buffs.iter().any(|b| b.status == "invisibility"))
        };
        let unit = host.player(who).map(|p| p.unit);
        match self.step {
            0 if now > 2.0 => {
                self.step = 1;
                vec![Intent::UseAbility("invisibility".into())]
            }
            1 if now > 7.0 => {
                self.veiled = Some((veils(), buff()));
                self.step = 2;
                // What a click on the buff's icon sends.
                vec![Intent::CancelBuff("invisibility".into())]
            }
            2 if now > 10.0 => {
                let hidden = unit.is_some_and(|u| host.hidden(u));
                self.shown = Some((!veils(), !buff(), !hidden));
                self.step = 3;
                vec![]
            }
            _ => vec![],
        }
    }

    pub fn check(&self, world: &mut World) {
        world.report("veil step", self.step);
        if self.step >= 2 {
            let (veiled, buff) = self.veiled.unwrap_or_default();
            world.check("invisibility veils the body", veiled);
            world.check("invisibility shows on the buff bar", buff);
        }
        if self.step >= 3 {
            let (body, buff, seen) = self.shown.unwrap_or_default();
            world.check("a click on the buff brings the body back", body);
            world.check("a click on the buff takes it off the bar", buff);
            world.check("a click on the buff makes the player seen again", seen);
        }
    }
}
