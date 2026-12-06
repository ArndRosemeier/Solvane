//! The demo's item pass and its self-checks: after the fight, loot the
//! kill, wear what is better (or take a piece off when nothing is), and open
//! the inventory screen so a verify run shoots it. Also the camera that
//! faces the player while the screen is open (the live paper doll).

use engine::prelude::*;
use solvane_rules::inventory::{ItemOp, PAPERDOLL};
use solvane_rules::items::Slot;

use crate::host::{upgrades, Host};
use crate::intent::{Intent, PlayerId};
use crate::inventory_ui::InventoryUi;
use solvane_areas::Area;

/// Seconds between the demo's steps, so each shows for a moment.
const STEP_S: f32 = 1.5;

/// What the sheet looked like, for "did equipping change it".
#[derive(Clone, Copy, PartialEq, Debug)]
struct SheetPrint {
    armor: f32,
    dps: f32,
    max_hp: f32,
    attack_power: f32,
}

#[derive(Default)]
pub struct ItemsCheck {
    /// When the fight ended (game seconds).
    done_at: Option<f32>,
    step: u32,
    next_at: f32,
    /// Before looting: things carried and coin.
    carried_before: Option<(usize, u64)>,
    sheet_before: Option<SheetPrint>,
    looted: bool,
    equipped: bool,
    sheet_changed: bool,
}

fn print(host: &Host, who: PlayerId) -> Option<SheetPrint> {
    let p = host.player(who)?;
    let s = host.fight().unit(p.unit).sheet();
    Some(SheetPrint {
        armor: s.armor,
        dps: s.weapon_dps,
        max_hp: s.max_hp,
        attack_power: s.attack_power,
    })
}

fn carried(host: &Host, who: PlayerId) -> Option<(usize, u64)> {
    let inv = host.inventory(who)?;
    let things = inv.cells().iter().filter(|(_, s)| s.is_some()).count();
    Some((things, inv.coin()))
}

impl ItemsCheck {
    /// The camera while the inventory is open: in front of the player,
    /// looking back at them, turned so they stand in the orrery on the
    /// left of the screen.
    pub fn doll_cam(&mut self, world: &mut World, area: &Area, feet: Vec3, yaw: f32) {
        // Horizontal half-view at 50 degrees vertical on a 16:9 screen is
        // about 40 degrees; the orrery's middle sits at 29 % of the width,
        // about 19 degrees left of the view's middle.
        const DIST: f32 = 3.2;
        const LEFT_DEG: f32 = 19.0;
        let y = yaw.to_radians();
        let ahead = Vec3::new(y.sin(), 0.0, y.cos());
        let mut eye = feet + ahead * DIST + Vec3::Y * 1.15;
        eye.y = eye.y.max(area.height(eye.x, eye.z) + 0.5);
        let chest = feet + Vec3::Y * 0.95;
        let to = chest - eye;
        let look_yaw = to.x.atan2(to.z).to_degrees();
        let pitch = (to.y / to.length().max(0.01)).asin().to_degrees();
        // Turning right lowers yaw and moves what is ahead to the left.
        world.look_first_person(eye, look_yaw - LEFT_DEG, pitch);
    }

    /// The demo's item steps once the bot's fight is over.
    pub fn demo(
        &mut self,
        host: &Host,
        who: PlayerId,
        ui: &mut InventoryUi,
        fight_done: bool,
        now: f32,
    ) -> Vec<Intent> {
        let mut out = vec![];
        if !fight_done {
            return out;
        }
        let start = *self.done_at.get_or_insert(now);
        if now < start + 1.0 || now < self.next_at {
            return out;
        }
        self.next_at = now + STEP_S;
        let Some(inv) = host.inventory(who) else {
            return out;
        };
        match self.step {
            // Loot everything on the kill.
            0 => {
                self.carried_before = carried(host, who);
                self.sheet_before = print(host, who);
                match host.lootable_near(who) {
                    Some(corpse) => out.push(Intent::Loot {
                        corpse: corpse as u32,
                        index: None,
                    }),
                    None => self.step += 1,
                }
            }
            // Wear the best upgrade; with none, take the helm off so the
            // sheet still has to change.
            1 => {
                let op = match upgrades(host.rules(), inv).first() {
                    Some(from) => ItemOp::Equip { from: *from },
                    None => {
                        let worn = (0..PAPERDOLL.len() as u8)
                            .filter(|i| inv.worn_at(*i).is_some())
                            .find(|i| matches!(PAPERDOLL[*i as usize], Slot::Head | Slot::Chest));
                        match worn {
                            Some(slot) => ItemOp::Unequip { slot },
                            None => {
                                self.step += 1;
                                return out;
                            }
                        }
                    }
                };
                out.push(Intent::Item(op));
                self.equipped = true;
                self.step += 1;
            }
            // Open the screen for the shot.
            2 => {
                ui.open = true;
                self.step += 1;
            }
            _ => {}
        }
        if self.step == 0 && host.lootable_near(who).is_none() {
            self.step = 1;
        }
        out
    }

    /// Checks and values for verify runs; `done` once the demo's fight is over.
    pub fn check(
        &mut self,
        world: &mut World,
        host: &Host,
        who: PlayerId,
        held_parts: usize,
        done: bool,
    ) {
        let now_carried = carried(host, who);
        if let (Some((n0, c0)), Some((n, c))) = (self.carried_before, now_carried) {
            self.looted |= n > n0 || c > c0;
        }
        if self.equipped {
            if let (Some(a), Some(b)) = (self.sheet_before, print(host, who)) {
                self.sheet_changed |= a != b;
            }
        }
        world.check("a weapon is in the hand", held_parts >= 1);
        if let Some(inv) = host.inventory(who) {
            world.report("items worn", inv.worn().len());
            world.report("coin", inv.coin());
        }
        if let Some((n, _)) = now_carried {
            world.report("things carried", n);
        }
        if let Some(p) = print(host, who) {
            world.report("sheet armour", p.armor);
            world.report("sheet weapon dps", p.dps);
        }
        world.report("held parts", held_parts);
        if done && self.step >= 3 {
            world.check("the kill's loot went into the bags", self.looted);
            world.check("equipping changed the character sheet", self.sheet_changed);
        }
    }
}
