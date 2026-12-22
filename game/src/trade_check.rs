//! `SOLVANE_DEMO=trade`: the trading pass of a verify run. Once a vendor
//! stands in a drawn town, the player is put in front of them with coin in
//! the purse, opens their wares, buys the first thing they can afford,
//! sells it back, finds it on the buy-back page and buys it back; the
//! checks say whether each deal moved the coin and the things as it should.
//! `SOLVANE_VENDOR=<person id>` picks the vendor (default: the first who
//! comes). Then a second player, Bo, joins beside them and asks to trade:
//! both lay a piece of gear and coin on the table, accept, and the checks
//! say whether everything changed hands. Each step queues a screenshot (`trade-<step>.png` beside the
//! verify report).
//!
//! ```text
//! SOLVANE_DEMO=trade SOLVANE_START=valenport SOLVANE_VENDOR=odran_flint python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 1500 --width 1600 --height 900
//! ```

use crate::host::{Event, ExchangeOp, Host, TradeOp};
use crate::intent::{Intent, PlayerId};
use crate::townsfolk::{Folk, TALK_FRONT_M};
use crate::trade_ui::{Tab, TradeUi};
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::inventory::{ItemId, Loc};

/// Coin the demo puts in the purse first: enough for any table.
pub const PURSE: u64 = 50_000;
/// Seconds each step stays up (for its shot).
const HOLD_S: f32 = 4.0;
/// The vendor has this long to come (their people's looks dress on a thread).
const COME_S: f32 = 150.0;

#[derive(Default)]
pub struct TradeCheck {
    step: u8,
    at: f32,
    vendor: Option<String>,
    /// Coin before the deal of the current step.
    coin: u64,
    /// The thing bought, by its id in the bags.
    bought: Option<ItemId>,
    bought_name: String,
    pub deals: Vec<String>,
    pub problems: Vec<String>,
    refusals: Vec<String>,
    /// The second player of the exchange pass.
    bo: Option<PlayerId>,
    /// What Bo and the player lay on the table.
    swap: (String, String),
}

fn coin(host: &Host, who: PlayerId) -> u64 {
    host.inventory(who).map_or(0, |i| i.coin())
}

impl TradeCheck {
    /// What the host said about trades (to check the deals by).
    pub fn saw(&mut self, ev: &Event, who: PlayerId) {
        match ev {
            Event::Traded {
                who: w, what, coin, ..
            } if *w == who => {
                self.deals.push(format!("{what} {coin:+}"));
            }
            Event::TradeRefused { who: w, why } if *w == who => self.refusals.push(why.clone()),
            Event::ItemRefused { who: w, why } if *w == who => self.refusals.push(why.message()),
            _ => {}
        }
    }

    fn shot(world: &mut World, step: u8) {
        world.queue_screenshot(format!("../target/verify/solvane_game/trade-{step}.png"));
    }

    pub fn step(
        &mut self,
        world: &mut World,
        host: &mut Host,
        who: PlayerId,
        folk: &Folk,
        ui: &mut TradeUi,
        now: f32,
    ) -> Vec<Intent> {
        let mut out = vec![];
        let vendor = self.vendor.clone().unwrap_or_default();
        let held = now > self.at + HOLD_S;
        match self.step {
            0 => {
                let want = std::env::var("SOLVANE_VENDOR").ok();
                let book = host.quests();
                let g = (folk.givers().iter()).find(|g| {
                    let trades = book
                        .and_then(|b| b.person(&g.id))
                        .is_some_and(|p| p.trade.is_some());
                    trades && want.as_ref().is_none_or(|w| *w == g.id)
                });
                if let Some(g) = g.cloned() {
                    let y = g.yaw_deg.to_radians();
                    let (ahead, side) = (
                        Vec3::new(y.sin(), 0.0, y.cos()),
                        Vec3::new(y.cos(), 0.0, -y.sin()),
                    );
                    let at = g.feet + ahead * TALK_FRONT_M as f32 + side * 0.9;
                    let to = g.feet - at;
                    host.put_player(who, at.to_array(), flat::yaw_of(to));
                    host.grant_coin(who, PURSE);
                    self.vendor = Some(g.id.clone());
                    eprintln!("solvane: trade demo stands before {}", g.name);
                    (self.step, self.at) = (1, now);
                }
            }
            // A moment to settle, then open the wares.
            1 if now > self.at + 2.0 => {
                ui.open_with(&vendor);
                (self.step, self.at) = (2, now);
            }
            // The table as it opens; then buy the first thing within reach.
            2 if held => {
                Self::shot(world, 2);
                host.stall(&vendor);
                let level = host.player(who).map_or(1, |p| p.kit.level);
                let pick = host.stall_now(&vendor).and_then(|s| {
                    (s.wares.iter().enumerate())
                        .find(|(_, w)| w.thing.gear().is_some_and(|g| g.required_level <= level))
                        .map(|(i, w)| (i, w.thing.name().to_string()))
                });
                match pick {
                    Some((i, name)) => {
                        self.coin = coin(host, who);
                        self.bought_name = name;
                        out.push(Intent::Trade(TradeOp::Buy {
                            vendor: vendor.clone(),
                            ware: i as u32,
                            count: 1,
                        }));
                    }
                    None => self.problems.push("the table has nothing to buy".into()),
                }
                (self.step, self.at) = (3, now);
            }
            // Bought: it is in the bags and the coin went down. Sell it back.
            3 if now > self.at + 1.0 => {
                let inv = host.inventory(who);
                let found = inv.and_then(|inv| {
                    inv.cells()
                        .into_iter()
                        .find(|(_, s)| s.is_some_and(|s| s.thing.name() == self.bought_name))
                        .map(|(l, s)| (l, s.map(|s| s.id)))
                });
                let spent = self.coin.saturating_sub(coin(host, who));
                if spent == 0 {
                    self.problems.push("buying took no coin".into());
                }
                match found {
                    Some((at, id)) => {
                        self.bought = id;
                        Self::shot(world, 3);
                        self.coin = coin(host, who);
                        out.push(Intent::Trade(TradeOp::Sell {
                            vendor: vendor.clone(),
                            from: at,
                            count: 1,
                        }));
                    }
                    None => self
                        .problems
                        .push(format!("{} is not in the bags", self.bought_name)),
                }
                (self.step, self.at) = (4, now);
            }
            // Sold: paid less than it cost, and on the buy-back page.
            4 if now > self.at + 1.0 => {
                let got = coin(host, who).saturating_sub(self.coin);
                if got == 0 {
                    self.problems.push("selling paid nothing".into());
                }
                if host.buyback(who).is_empty() {
                    self.problems
                        .push("the sold thing is not on the buy-back list".into());
                }
                ui.show_tab(Tab::BuyBack);
                (self.step, self.at) = (5, now);
            }
            5 if held => {
                Self::shot(world, 5);
                self.coin = coin(host, who);
                out.push(Intent::Trade(TradeOp::BuyBack {
                    vendor: vendor.clone(),
                    index: 0,
                }));
                (self.step, self.at) = (6, now);
            }
            6 if now > self.at + 1.0 => {
                let back = host.inventory(who).is_some_and(|inv| {
                    inv.cells().into_iter().any(|(l, s)| {
                        matches!(l, Loc::Pack(_) | Loc::Bag { .. })
                            && s.is_some_and(|s| s.thing.name() == self.bought_name)
                    })
                });
                if !back {
                    self.problems
                        .push("buying back did not bring it back".into());
                }
                ui.show_tab(Tab::Wares);
                (self.step, self.at) = (7, now);
            }
            // Then a trade between players: Bo joins beside the player and asks.
            7 if held => {
                Self::shot(world, 7);
                ui.close();
                let me = host.player(who).map_or([0.0; 3], |p| p.feet);
                let bo = host.join("Bo Hartwell", [me[0] + 1.6, me[1], me[2]], 270.0);
                host.grant_coin(bo, 3_000);
                let chest =
                    solvane_rules::inventory::paperdoll_index(solvane_rules::items::Slot::Chest);
                host.apply_intent(
                    bo,
                    Intent::Item(solvane_rules::inventory::ItemOp::Unequip { slot: chest }),
                );
                host.apply_intent(bo, Intent::Exchange(ExchangeOp::Ask { with: who }));
                self.bo = Some(bo);
                (self.step, self.at) = (8, now);
            }
            // The asking card; say yes.
            8 if held => {
                Self::shot(world, 8);
                if host.exchange(who).is_none() {
                    self.problems
                        .push("Bo's asking did not reach the player".into());
                }
                out.push(Intent::Exchange(ExchangeOp::Answer { accept: true }));
                (self.step, self.at) = (9, now);
            }
            // Both lay things and coin on the table; Bo accepts first.
            9 if now > self.at + 1.0 => {
                let bo = self.bo.unwrap_or(who);
                let first = |p: PlayerId| {
                    host.inventory(p).and_then(|inv| {
                        inv.cells().into_iter().find_map(|(l, s)| {
                            s.filter(|s| s.thing.gear().is_some())
                                .map(|s| (l, s.thing.name().to_string()))
                        })
                    })
                };
                match (first(bo), first(who)) {
                    (Some((bl, bn)), Some((ml, mn))) => {
                        host.apply_intent(
                            bo,
                            Intent::Exchange(ExchangeOp::Put { from: bl, count: 1 }),
                        );
                        host.apply_intent(bo, Intent::Exchange(ExchangeOp::Coin(2_450)));
                        out.push(Intent::Exchange(ExchangeOp::Put { from: ml, count: 1 }));
                        out.push(Intent::Exchange(ExchangeOp::Coin(1_200)));
                        self.swap = (bn, mn);
                        self.coin = coin(host, who);
                    }
                    _ => self.problems.push("no gear in the bags to trade".into()),
                }
                (self.step, self.at) = (10, now);
            }
            10 if now > self.at + 1.0 => {
                let bo = self.bo.unwrap_or(who);
                host.apply_intent(bo, Intent::Exchange(ExchangeOp::Accept(true)));
                (self.step, self.at) = (11, now);
            }
            11 if held => {
                Self::shot(world, 11);
                out.push(Intent::Exchange(ExchangeOp::Accept(true)));
                (self.step, self.at) = (12, now);
            }
            // Swapped: Bo's thing in the bags, the player's gone, coin moved.
            12 if now > self.at + 1.0 => {
                let has = |p: PlayerId, name: &str| {
                    host.inventory(p).is_some_and(|inv| {
                        inv.cells()
                            .into_iter()
                            .any(|(_, s)| s.is_some_and(|s| s.thing.name() == name))
                    })
                };
                let bo = self.bo.unwrap_or(who);
                let (bn, mn) = self.swap.clone();
                if host.exchange(who).is_some() {
                    self.problems
                        .push("the exchange is still open after both accepted".into());
                } else if !has(who, &bn) || !has(bo, &mn) {
                    self.problems
                        .push(format!("the exchange did not swap {bn} and {mn}"));
                } else if coin(host, who) != self.coin + 2_450 - 1_200 {
                    self.problems
                        .push("the exchange moved the wrong coin".into());
                } else {
                    self.deals
                        .push(format!("swapped {mn} + 12 s for {bn} + 24 s 50 c"));
                }
                Self::shot(world, 12);
                (self.step, self.at) = (13, now);
            }
            _ => {}
        }
        out
    }

    /// The camera turned off the player's back, so the vendor shows beside them.
    pub fn cam_orbit(&self) -> Option<f32> {
        (self.step >= 1).then_some(-24.0)
    }

    pub fn check(&self, world: &mut World, now: f32) {
        world.check("a vendor came to town", self.step > 0 || now < COME_S);
        world.check("the trades went through", self.problems.is_empty());
        world.check(
            "the trade pass finished",
            self.step >= 13 || now < COME_S + 120.0,
        );
        world.report("trade_step", self.step);
        world.report("trade_vendor", self.vendor.clone().unwrap_or_default());
        world.report("trade_bought", self.bought_name.clone());
        world.report("trade_deals", self.deals.join("; "));
        world.report("trade_problems", self.problems.join("; "));
        world.report("trade_refusals", self.refusals.join("; "));
    }
}
