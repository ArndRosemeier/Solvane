//! The demo's item pass and its self-checks: after the fight, loot the
//! kill, wear what is better (or take a piece off when nothing is), and open
//! the inventory screen so a verify run shoots it. Also the camera that
//! faces the player while the screen is open (the live paper doll).

use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::inventory::{ItemOp, Loc, Thing, PAPERDOLL};
use solvane_rules::items::Slot;

use crate::host::{upgrades, Host};
use crate::intent::{Intent, PlayerId};
use crate::inventory_ui::InventoryUi;
use solvane_rules::UnitId;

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
    /// Items-only demo: the one-hit-point foe being killed, kills tried, done.
    prey: Option<UnitId>,
    tries: u32,
    hunted: bool,
    /// The corpse the demo clicks this frame, whether it clicked one, and
    /// whether the click opened the loot window.
    click: Option<UnitId>,
    clicked: bool,
    opened: bool,
    /// Items-only demo: the player was put on the fang bounty with two Gnoll
    /// Fangs in the bags, and on the quest for the bone-cacklers' fetishes.
    /// Whether the kill's loot window showed its Bone Fetish as a quest
    /// item, and whether the bags screen marked fangs and fetish.
    on_quests: bool,
    fetish_on_body: Option<bool>,
    bags_marked: Option<bool>,
    /// Item events seen (for the report), and the last tick read.
    seen: Vec<String>,
    last_tick: Option<u64>,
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

/// How far the inventory screen's camera stands from the player, in metres.
pub const DOLL_CAM_M: f32 = 3.2;

impl ItemsCheck {
    /// The camera while the inventory is open: in front of the player,
    /// looking back at them, turned so they stand in the orrery on the
    /// left of the screen.
    pub fn doll_cam(&mut self, world: &mut World, me: EntityId, feet: Vec3, yaw: f32) {
        // Horizontal half-view at 50 degrees vertical on a 16:9 screen is
        // about 40 degrees; the orrery's middle sits at 29 % of the width,
        // about 19 degrees left of the view's middle.
        const DIST: f32 = DOLL_CAM_M;
        const LEFT_DEG: f32 = 19.0;
        let [sin, cos] = flat::toward(yaw);
        let ahead = Vec3::new(sin, 0.0, cos);
        let eye = crate::camera::eye(world, me, feet + Vec3::Y * 1.15, ahead * DIST);
        let chest = feet + Vec3::Y * 0.95;
        let to = chest - eye;
        let look_yaw = flat::yaw_of(to);
        let pitch = (to.y / to.length().max(0.01)).asin().to_degrees();
        // Turning right lowers yaw and moves what is ahead to the left.
        world.look_first_person(eye, look_yaw - LEFT_DEG, pitch);
    }

    /// A close-up of the player's face for painting portraits
    /// (`SOLVANE_SHOT=face`): the camera 0.75 m in front at eye height,
    /// 25 degrees to the player's left, the face a little left of the middle.
    pub fn face_cam(world: &mut World, feet: Vec3, yaw: f32, eye_m: f32) {
        let [sin, cos] = flat::toward(yaw + 25.0);
        let eye_at = feet + Vec3::Y * eye_m;
        let cam = eye_at + Vec3::new(sin, 0.0, cos) * 0.75 + Vec3::Y * 0.03;
        let to = eye_at - Vec3::Y * 0.08 - cam;
        let look_yaw = flat::yaw_of(to);
        let pitch = (to.y / to.length().max(0.01)).asin().to_degrees();
        world.look_first_person(cam, look_yaw, pitch);
    }

    /// The items-only demo (`SOLVANE_DEMO=items`, no walk and no long
    /// fight): kill a one-hit-point Redjaw bone-cackler in front of the
    /// player, again until one leaves loot (at most twelve; the first does:
    /// the fetish of the quest the demo is on). Returns the intents and whether
    /// the hunt is over.
    pub fn hunt(&mut self, host: &mut Host, who: PlayerId, now: f32) -> (Vec<Intent>, bool) {
        let mut out = vec![];
        if self.hunted || now < 3.0 {
            return (out, self.hunted);
        }
        if !self.on_quests {
            // On Maren Holt's fang bounty with two fangs looted earlier (as a
            // scout of the prey's level drops them), and on her quest for
            // the bone-cacklers' fetishes: the prey carries one.
            self.on_quests = true;
            let r = host.rules();
            let level = host
                .player(who)
                .map_or(1, |p| p.kit.level.saturating_sub(1).max(1));
            let value = (r.drop_context("redjaw_scout", level, false).ok()).map_or(1.0, |c| {
                r.loot.coin.at(c.mob_level as f32) * r.loot.ranks[&c.rank].coin
            }) * r.loot.trophy_value;
            let fang = Thing::Goods(r.trophy("gnoll", value.round().max(1.0) as u64));
            host.demo_quest(who, "fangs_for_the_yeomanry", vec![(fang, 2)]);
            host.demo_quest(who, "the_cacklers_stones", vec![]);
        }
        if host.lootable_near(who).is_some() || self.tries >= 12 {
            self.hunted = true;
            return (out, true);
        }
        if let Some(u) = self.prey {
            if host.mob(u).is_some_and(|m| m.dead_since.is_some()) {
                self.seen
                    .push(format!("t{} prey {u} died", host.tick_count()));
                self.prey = None;
            }
            return (out, false);
        }
        if let Some(u) = host.spawn_test_prey(who, "redjaw_bone_cackler", 1.8) {
            self.prey = Some(u);
            self.tries += 1;
            out.push(Intent::Target(Some(u as u32)));
            out.push(Intent::AutoAttack(true));
        }
        (out, false)
    }

    /// The demo's item steps once the bot's fight is over.
    pub fn demo(
        &mut self,
        host: &Host,
        who: PlayerId,
        ui: &mut InventoryUi,
        fight_done: bool,
        looting: Option<UnitId>,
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
            // Click the kill's body, as a player would: its loot window opens.
            0 => {
                self.carried_before = carried(host, who);
                self.sheet_before = print(host, who);
                self.click = host.lootable_near(who);
                self.clicked = self.click.is_some();
                self.step += if self.clicked { 1 } else { 2 };
            }
            // Take everything from the open window.
            1 => {
                self.opened = looting.is_some();
                if self.on_quests {
                    self.fetish_on_body = looting
                        .and_then(|c| {
                            crate::item_view::loot(
                                host,
                                who,
                                &crate::loot_click::LootFrom::Corpse(c),
                            )
                        })
                        .map(|l| (l.things.iter()).any(|c| c.name == "Bone Fetish" && c.quest));
                }
                if let Some(corpse) = looting.or(host.lootable_near(who)) {
                    out.push(Intent::Loot {
                        corpse: corpse as u32,
                        index: None,
                    });
                }
                self.step += 1;
            }
            // Wear the best upgrade; with none, take the helm off so the
            // sheet still has to change.
            2 => {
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
            // Open the screen for the shot, with the first worn bag open.
            3 => {
                ui.open = true;
                if inv.get(Loc::BagSlot(0)).is_some() {
                    ui.open_bag(0);
                }
                self.step += 1;
            }
            _ => {}
        }
        out
    }

    /// The corpse the demo clicked since the last call.
    pub fn take_click(&mut self) -> Option<UnitId> {
        self.click.take()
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
        for e in host.recent_events() {
            if self.last_tick.is_some_and(|t| e.tick <= t) {
                continue;
            }
            use crate::host::Event as E;
            let line = match &e.event {
                E::LootReady { corpse, best, .. } => Some(format!("ready {corpse} {best:?}")),
                E::Looted {
                    corpse,
                    coin,
                    things,
                    ..
                } => Some(format!("looted {corpse} {coin}c {}", things.join("+"))),
                E::LootEmpty { corpse } => Some(format!("empty {corpse}")),
                E::Equipped { .. } => Some("equipped".into()),
                E::ItemRefused { why, .. } => Some(format!("refused {why:?}")),
                E::Refused { why, .. } => Some(format!("refused {why:?}")),
                _ => None,
            };
            if let Some(l) = line {
                self.seen.push(format!("t{} {l}", e.tick));
            }
        }
        self.last_tick = host
            .recent_events()
            .last()
            .map(|e| e.tick)
            .or(self.last_tick);
        world.report("item events", self.seen.join(" | "));
        world.report("held parts", held_parts);
        if let Some(p) = host.player(who) {
            let corpses: Vec<String> = host
                .corpses()
                .map(|(u, c)| {
                    let d = host.mob(u).map_or(-1.0, |m| flat::dist(m.feet, p.feet));
                    format!(
                        "{u}: {} things at {d:.1} m (owner {})",
                        c.things.len(),
                        c.owner.0
                    )
                })
                .collect();
            world.report("corpses with loot", corpses.join(" | "));
            world.report(
                "hunt",
                format!(
                    "tries {} prey {:?} hunted {} who {}",
                    self.tries, self.prey, self.hunted, who.0
                ),
            );
        }
        if self.clicked && self.step >= 2 {
            world.check("clicking the kill's body opened its loot", self.opened);
        }
        if self.on_quests && self.step >= 4 && self.bags_marked.is_none() {
            self.bags_marked = crate::item_view::inventory(host, who).map(|v| {
                ["Gnoll Fang", "Bone Fetish"].iter().all(|name| {
                    (v.cells.iter().filter_map(|(_, c)| c.as_ref()))
                        .any(|c| c.name == *name && c.quest)
                })
            });
        }
        if let Some(shown) = self.fetish_on_body {
            world.check("the body's Bone Fetish is shown as a quest item", shown);
        }
        if let Some(marked) = self.bags_marked {
            world.check(
                "fang and fetish in the bags are marked as quest items",
                marked,
            );
        }
        if done && self.step >= 4 {
            let bag = crate::item_view::inventory(host, who)
                .and_then(|v| v.bags.first().map(|b| (b.card.is_some(), b.cells.len())));
            world.report("first bag slot (worn, cells)", format!("{bag:?}"));
            world.check(
                "the bag found on a body is worn and adds its cells",
                bag.is_some_and(|(worn, n)| worn && n > 0),
            );
            world.check("the kill's loot went into the bags", self.looted);
            world.check("equipping changed the character sheet", self.sheet_changed);
        }
    }
}
