//! `SOLVANE_DEMO=services`: the town services pass of a verify run. Once
//! the town's service people stand in a drawn town, the player (a level 10
//! paladin with coin) visits each in turn: the innkeeper (binds there, eats
//! a meal, rents a room with a gravestone waiting), the grave-keeper (their
//! window), the banker (puts a thing in the vault and takes it out again)
//! and the master of the Hall of Arms (learns what two levels brought).
//! Each window is shot (`services-<step>.png` beside the verify report) and
//! the checks say whether each service did what it should.
//!
//! ```text
//! SOLVANE_DEMO=services SOLVANE_START=valenport python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 3000 --width 1600 --height 900
//! ```

use crate::host::{Event, Host, ServiceOp, XpFrom};
use crate::intent::{Intent, PlayerId};
use crate::service_ui::ServiceUi;
use crate::townsfolk::{Folk, TALK_FRONT_M};
use crate::trade_ui::TradeUi;
use engine::prelude::*;
use solvane_rules::death::Gravestone;
use solvane_rules::inventory::{ItemOp, Loc};
use solvane_rules::services::Offer;

/// Coin the demo puts in the purse first.
const PURSE: u64 = 500_000;
/// Seconds each window stays up (for its shot).
const HOLD_S: f32 = 3.0;
/// The people have this long to come (their looks dress on a thread).
const COME_S: f32 = 150.0;

#[derive(Default)]
pub struct ServicesCheck {
    step: u8,
    at: f32,
    /// The person visited now.
    person: Option<String>,
    pub done: Vec<String>,
    pub problems: Vec<String>,
    refusals: Vec<String>,
    deposited: Option<Loc>,
}

impl ServicesCheck {
    /// What the host said (to check the services by).
    pub fn saw(&mut self, ev: &Event, who: PlayerId) {
        match ev {
            Event::Served {
                who: w,
                offer,
                paid,
                ..
            } if *w == who => {
                self.done.push(format!("{offer:?} {paid}"));
            }
            Event::Trained {
                who: w,
                ability,
                paid,
            } if *w == who => {
                self.done.push(format!("trained {ability} {paid}"));
            }
            Event::ServiceRefused { who: w, why } if *w == who => self.refusals.push(why.clone()),
            _ => {}
        }
    }

    fn shot(world: &mut World, step: u8) {
        world.queue_screenshot(format!("../target/verify/solvane_game/services-{step}.png"));
    }

    /// Puts the player before the first service person of `kind` in the town.
    fn visit(&mut self, host: &mut Host, who: PlayerId, folk: &Folk, kind: &str) -> bool {
        let book = host.quests();
        let g = (folk.givers().iter()).find(|g| {
            book.and_then(|b| b.person(&g.id))
                .is_some_and(|p| p.serves.as_deref() == Some(kind))
        });
        let Some(g) = g.cloned() else {
            return false;
        };
        let y = g.yaw_deg.to_radians();
        let (ahead, side) = (
            Vec3::new(y.sin(), 0.0, y.cos()),
            Vec3::new(y.cos(), 0.0, -y.sin()),
        );
        let at = g.feet + ahead * TALK_FRONT_M as f32 + side * 0.9;
        let to = g.feet - at;
        host.put_player(who, at.to_array(), to.x.atan2(to.z).to_degrees());
        eprintln!("solvane: services demo stands before {} ({kind})", g.name);
        self.person = Some(g.id.clone());
        true
    }

    fn ask(&self, offer: Offer, ability: Option<String>) -> Intent {
        Intent::Service(ServiceOp {
            person: self.person.clone().unwrap_or_default(),
            offer,
            ability,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        world: &mut World,
        host: &mut Host,
        who: PlayerId,
        folk: &Folk,
        services: &mut ServiceUi,
        trade: &mut TradeUi,
        now: f32,
    ) -> Vec<Intent> {
        let mut out = vec![];
        let held = now > self.at + HOLD_S;
        let person = self.person.clone().unwrap_or_default();
        match self.step {
            // The innkeeper, with coin, two levels to learn and a stone waiting.
            0 => {
                if self.visit(host, who, folk, "innkeeper") {
                    host.grant_coin(who, PURSE);
                    let need = host.rules().xp_to_next(10) + host.rules().xp_to_next(11);
                    host.grant_xp(
                        who,
                        need,
                        XpFrom::Quest {
                            id: "services demo".into(),
                        },
                    );
                    let world_name = host.world_name().to_string();
                    host.set_gravestone_for_demo(
                        who,
                        Gravestone {
                            world: world_name,
                            feet: [0.0, 0.0, 0.0],
                            coin: 1234,
                        },
                    );
                    (self.step, self.at) = (1, now);
                }
            }
            1 if now > self.at + 2.0 => {
                services.open_with(&person);
                (self.step, self.at) = (2, now);
            }
            2 if held => {
                Self::shot(world, 2);
                out.push(self.ask(Offer::Bind, None));
                out.push(self.ask(Offer::Meal, None));
                (self.step, self.at) = (3, now);
            }
            3 if held => {
                let p = host.player(who);
                let fed = p.is_some_and(|p| host.fight().has_tag(p.unit, "well_fed"));
                if !fed {
                    self.problems.push("the meal left no Well-Fed".into());
                }
                out.push(self.ask(Offer::Room, None));
                (self.step, self.at) = (4, now);
            }
            4 if held => {
                Self::shot(world, 4);
                if host.player(who).is_some_and(|p| p.kit.gravestone.is_some()) {
                    self.problems
                        .push("the room left the gravestone standing".into());
                }
                services.close();
                if self.visit(host, who, folk, "grave_keeper") {
                    services.open_with(&self.person.clone().unwrap_or_default());
                }
                (self.step, self.at) = (5, now);
            }
            5 if held => {
                Self::shot(world, 5);
                services.close();
                if self.visit(host, who, folk, "banker") {
                    trade.open_bank(&self.person.clone().unwrap_or_default());
                }
                (self.step, self.at) = (6, now);
            }
            // Something worn off into the bags, then into the vault.
            6 if held => {
                let slot = (0..20u8).find(|i| {
                    host.inventory(who)
                        .is_some_and(|inv| inv.get(Loc::Worn(*i)).is_some())
                });
                if let Some(slot) = slot {
                    host.apply_intent(who, Intent::Item(ItemOp::Unequip { slot }));
                }
                let from = (host
                    .inventory(who)
                    .map(|i| i.cells())
                    .unwrap_or_default()
                    .into_iter())
                .find_map(|(l, s)| s.map(|_| l));
                if let Some(from) = from {
                    out.push(Intent::Item(ItemOp::Move {
                        from,
                        to: Loc::Vault(0),
                    }));
                    self.deposited = Some(from);
                } else {
                    self.problems.push("nothing to put in the vault".into());
                }
                (self.step, self.at) = (7, now);
            }
            7 if held => {
                Self::shot(world, 7);
                if host
                    .inventory(who)
                    .is_some_and(|i| i.get(Loc::Vault(0)).is_none())
                {
                    self.problems.push("the vault took nothing".into());
                }
                if let Some(to) = self.deposited {
                    out.push(Intent::Item(ItemOp::Move {
                        from: Loc::Vault(0),
                        to,
                    }));
                }
                (self.step, self.at) = (8, now);
            }
            8 if held => {
                if host
                    .inventory(who)
                    .is_some_and(|i| i.get(Loc::Vault(0)).is_some())
                {
                    self.problems.push("the vault gave nothing back".into());
                }
                trade.close_bank();
                let hall = host.player(who).and_then(|p| {
                    host.rules()
                        .hall_of(&p.kit.class)
                        .map(|(k, _)| k.to_string())
                });
                let book = host.quests();
                let master = (folk.givers().iter()).find(|g| {
                    book.and_then(|b| b.person(&g.id))
                        .is_some_and(|p| p.hall.is_some() && p.hall == hall)
                });
                match master.cloned() {
                    Some(g) => {
                        self.visit(host, who, folk, "trainer");
                        // The right hall's master, not the first trainer.
                        self.person = Some(g.id.clone());
                        let y = g.yaw_deg.to_radians();
                        let at = g.feet + Vec3::new(y.sin(), 0.0, y.cos()) * TALK_FRONT_M as f32;
                        let to = g.feet - at;
                        host.put_player(who, at.to_array(), to.x.atan2(to.z).to_degrees());
                        services.open_with(&g.id);
                    }
                    None => self
                        .problems
                        .push("no master of the player's hall in this town".into()),
                }
                (self.step, self.at) = (9, now);
            }
            9 if held => {
                Self::shot(world, 9);
                let first = host
                    .desk(who, &person)
                    .ok()
                    .and_then(|d| {
                        (d.lessons.iter())
                            .find(|l| l.lore == crate::host::Lore::Learn)
                            .map(|l| l.ability.clone())
                    });
                match first {
                    Some(a) => out.push(self.ask(Offer::Train, Some(a))),
                    None => self
                        .problems
                        .push("the hall master had nothing to teach".into()),
                }
                (self.step, self.at) = (10, now);
            }
            10 if held => {
                Self::shot(world, 10);
                services.close();
                if !self.done.iter().any(|d| d.starts_with("trained")) {
                    self.problems.push("nothing was learned".into());
                }
                (self.step, self.at) = (11, now);
            }
            _ => {}
        }
        out
    }

    pub fn check(&self, world: &mut World, now: f32) {
        world.check(
            "the service people came to town",
            self.step > 0 || now < COME_S,
        );
        world.check(
            "the services did what they should",
            self.problems.is_empty(),
        );
        world.check(
            "the services pass finished",
            self.step >= 11 || now < COME_S + 90.0,
        );
        world.report("services_step", self.step);
        world.report("services_done", self.done.join("; "));
        world.report("services_problems", self.problems.join("; "));
        world.report("services_refusals", self.refusals.join("; "));
    }
}
