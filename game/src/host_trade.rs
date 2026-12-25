//! The host's side of trading: vendors' tables, buying, selling, buying
//! back and repairs.
//!
//! A vendor is a named person of `quests.json` with a `trade`
//! (`economy.json` → `trades`). Their table is laid out by the rules
//! (`Rules::vendor_stock`) for the Solvanic day and the town's market
//! ([`super::Books`]: its region's level band, a capital or not), and
//! what is bought from it is gone until the next day. Prices come from the
//! rules only ([`Rules::trade_mod`], `buy_price`, `sell_price`): a player
//! never names a price, they name what they want ([`TradeOp`]).
//!
//! Every change to a player's things is still one `ItemOp` through
//! `Inventory::apply`; this file only decides which op at which price.
//! Things sold stay on the player's buy-back list (the last
//! [`BUYBACK_KEPT`]), to be bought back at what the vendor paid.

use super::{Event, Host, Refused};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_rules::inventory::{ItemOp, Loc, Thing};
use solvane_rules::trade::{Market, SoldOff, Ware};
use std::collections::BTreeMap;

pub use solvane_rules::trade::Sold;

/// Things kept on a player's buy-back list.
pub const BUYBACK_KEPT: usize = 12;

/// How far from a vendor a player may trade, metres (a little more than
/// talking, so a step back does not shut the window).
pub const TRADE_M: f32 = super::TALK_M + 1.5;

/// What a player asks of a vendor (a quests.json person id).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum TradeOp {
    Horse {
        vendor: String,
    },
    /// Buy `count` of ware `ware` (its index on the table).
    Buy {
        vendor: String,
        ware: u32,
        count: u32,
    },
    /// Sell `count` of the stack at `from`.
    Sell {
        vendor: String,
        from: Loc,
        count: u32,
    },
    /// Buy back entry `index` of the player's buy-back list.
    BuyBack {
        vendor: String,
        index: u32,
    },
    /// Mend one thing, or everything worn (`None`).
    Repair {
        vendor: String,
        at: Option<Loc>,
    },
}

impl TradeOp {
    pub fn vendor(&self) -> &str {
        match self {
            TradeOp::Horse { vendor }
            | TradeOp::Buy { vendor, .. }
            | TradeOp::Sell { vendor, .. }
            | TradeOp::BuyBack { vendor, .. }
            | TradeOp::Repair { vendor, .. } => vendor,
        }
    }
}

/// A vendor's table for one day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stall {
    pub day: u64,
    pub wares: Vec<Ware>,
}

/// Trading state on the host (buy-back lists live on the players).
#[derive(Default)]
pub struct Trading {
    markets: BTreeMap<String, Market>,
    stalls: BTreeMap<String, Stall>,
    /// Wares taken off tables, by vendor and day: a table laid out again
    /// (a co-op guest's copy, or after the day's table was dropped) keeps
    /// them gone.
    sold: BTreeMap<(String, u64), Vec<(u32, u32)>>,
}

/// A vendor as a player meets them now: who, and at what price modifier.
#[derive(Clone, Debug, PartialEq)]
pub struct Counter {
    pub vendor: String,
    pub trade: String,
    /// The price modifier (negative: cheaper to buy, better to sell).
    pub m: f32,
    /// The tier of the player's standing with the vendor's faction, and its name.
    pub standing: Option<(String, String)>,
}

impl Host {
    /// Each town's market (place id -> its region's level band, capital):
    /// where vendors' tables come from.
    pub(crate) fn set_markets(&mut self, markets: BTreeMap<String, Market>) {
        self.trading.markets = markets;
    }

    /// Puts coin in `who`'s purse (demos and the cheat menu; a player
    /// never asks for coin).
    pub fn grant_coin(&mut self, who: PlayerId, copper: u64) {
        if let Some(p) = self.players.get_mut(&who) {
            let _ = p.inventory.apply(self.rules, ItemOp::Coin(copper));
        }
    }

    /// The world clock (seconds of world time, `WorldSave::clock_s`): the
    /// game sets it every frame, so the day a table belongs to is the
    /// world's day and still means that day after a save is loaded.
    pub fn set_clock(&mut self, clock_s: f64) {
        self.clock_s = clock_s;
        self.keep_captain();
    }

    /// The world clock as last set ([`Host::set_clock`]).
    pub fn clock_s(&self) -> f64 {
        self.clock_s
    }

    /// The Solvanic day now (tables are laid out anew each day).
    pub fn trade_day(&self) -> u64 {
        self.rules.world.time_of(self.clock_s).0
    }

    /// Seconds of world time until the tables are laid out anew.
    pub fn restock_in_s(&self) -> f64 {
        let day_s = self.rules.world.clock.day_s;
        day_s - self.clock_s.rem_euclid(day_s)
    }

    /// What was taken off vendors' tables today, for the world's save.
    pub fn sold_off(&self) -> Vec<SoldOff> {
        let day = self.trade_day();
        (self.trading.sold.iter())
            .filter(|((_, d), _)| *d == day)
            .map(|((vendor, day), wares)| SoldOff {
                vendor: vendor.clone(),
                day: *day,
                wares: wares.clone(),
            })
            .collect()
    }

    /// Puts back what a saved world had taken off vendors' tables (an
    /// older day's sales are history and are left out).
    pub fn restore_sold_off(&mut self, sold: &[SoldOff]) {
        let day = self.trade_day();
        for s in sold.iter().filter(|s| s.day >= day) {
            (self.trading.sold.entry((s.vendor.clone(), s.day)))
                .or_default()
                .extend(s.wares.iter().copied());
            self.trading.stalls.remove(&s.vendor);
        }
    }

    /// A guest's copy: what the host says went off the tables, in place of
    /// what this copy had. The tables that differ are laid out anew.
    pub(super) fn mirror_sold_off(&mut self, sold: &[SoldOff]) {
        let told: BTreeMap<(String, u64), Vec<(u32, u32)>> = (sold.iter())
            .map(|s| ((s.vendor.clone(), s.day), s.wares.clone()))
            .collect();
        if told == self.trading.sold {
            return;
        }
        let had = std::mem::replace(&mut self.trading.sold, told);
        let laid: Vec<String> = self.trading.stalls.keys().cloned().collect();
        for vendor in laid {
            let day = self.trading.stalls[&vendor].day;
            let key = (vendor, day);
            if had.get(&key) != self.trading.sold.get(&key) {
                self.trading.stalls.remove(&key.0);
                self.stall(&key.0);
            }
        }
    }

    /// Whether `who` may trade with `vendor` now, and at what price; the
    /// line for the player if not.
    pub fn counter(&self, who: PlayerId, vendor: &str) -> Result<Counter, String> {
        let book = self.quests().ok_or("There is no one to trade with")?;
        let person = book.person(vendor).ok_or(Refused::NoOne.message())?;
        let trade = (person.trade.clone()).ok_or(format!("{} does not trade", person.name))?;
        let p = self.player(who).ok_or(Refused::UnknownPlayer.message())?;
        if p.dead_since.is_some() {
            return Err(Refused::Dead.message().into());
        }
        let at = self.quest_person(vendor).ok_or(Refused::NoOne.message())?;
        if super::interaction_distance(p.feet, at) > TRADE_M {
            return Err(format!("You are too far from {}", person.name));
        }
        let standing = person.faction.as_deref().map(|f| self.standing_of(who, f));
        let m = self.rules.trade_mod(standing, &p.kit.race).ok_or_else(|| {
            let mut line = format!("{} will not trade with you", person.name);
            if let Some(dealer) = book
                .people_of(&person.town)
                .find(|p| p.independent_merchant())
            {
                line.push_str(&format!(". Try {} at the market.", dealer.name));
            }
            line
        })?;
        let m = if p.kit.quests.market_friend(vendor) {
            m.min(
                self.rules
                    .price_mod("warmly", &p.kit.race)
                    .map_err(|e| e.0)?
                    .unwrap_or(m),
            )
        } else {
            m
        };
        let standing = person.faction.as_deref().zip(standing).map(|(f, s)| {
            let tier = self.rules.tier_of(s);
            let name = self
                .rules
                .faction(f)
                .map_or(f.to_string(), |d| d.name.clone());
            (tier.id.clone(), format!("{name} {}", tier.consider))
        });
        Ok(Counter {
            vendor: vendor.to_string(),
            trade,
            m,
            standing,
        })
    }

    /// `vendor`'s table today (laid out the first time it is asked for each day).
    pub fn stall(&mut self, vendor: &str) -> Option<&Stall> {
        let day = self.trade_day();
        let fresh = self
            .trading
            .stalls
            .get(vendor)
            .is_some_and(|s| s.day == day);
        if !fresh {
            let p = self.quests()?.person(vendor)?.clone();
            let trade = p.trade.as_deref()?;
            let market = if p.underways().is_some() {
                Market {
                    levels: [10, 14],
                    capital: false,
                }
            } else if p.event().is_some() {
                // The wares are for whoever lives by that strand.
                let events = &self.rules.events;
                events.ship.market(
                    self.events()
                        .now
                        .as_ref()
                        .filter(|n| p.event() == Some(n.kind.id()))?,
                )
            } else {
                *self.trading.markets.get(&p.town)?
            };
            match self.rules.vendor_stock(trade, vendor, market, day) {
                Ok(mut wares) => {
                    let gone = self.trading.sold.get(&(vendor.to_string(), day));
                    for (i, n) in gone.into_iter().flatten() {
                        if let Some(l) = wares.get_mut(*i as usize).and_then(|w| w.left.as_mut()) {
                            *l = l.saturating_sub(*n);
                        }
                    }
                    // Older days' sales are history.
                    self.trading.sold.retain(|(_, d), _| *d >= day);
                    self.trading
                        .stalls
                        .insert(vendor.to_string(), Stall { day, wares });
                }
                Err(e) => {
                    eprintln!("solvane: {vendor}'s table: {e}");
                    return None;
                }
            }
        }
        self.trading.stalls.get(vendor)
    }

    /// `vendor`'s table as it was last laid out (for views; see [`Host::stall`]).
    pub fn stall_now(&self, vendor: &str) -> Option<&Stall> {
        self.trading.stalls.get(vendor)
    }

    /// What `who` sold lately, newest first.
    pub fn buyback(&self, who: PlayerId) -> &[Sold] {
        self.players.get(&who).map_or(&[], |p| p.buyback.as_slice())
    }

    /// `n` of ware `ware` of `vendor`'s table of `day` went (bought by someone).
    pub(super) fn ware_sold(&mut self, vendor: &str, day: u64, ware: u32, n: u32) {
        (self.trading.sold.entry((vendor.to_string(), day)))
            .or_default()
            .push((ware, n));
        if let Some(w) = (self.trading.stalls.get_mut(vendor))
            .filter(|s| s.day == day)
            .and_then(|s| s.wares.get_mut(ware as usize))
        {
            if let Some(l) = &mut w.left {
                *l = l.saturating_sub(n);
            }
        }
    }

    fn trade_refused(&mut self, who: PlayerId, why: String) {
        self.emit(Event::TradeRefused { who, why });
    }

    pub(super) fn trade(&mut self, who: PlayerId, op: TradeOp) {
        let counter = match self.counter(who, op.vendor()) {
            Ok(c) => c,
            Err(why) => return self.trade_refused(who, why),
        };
        let rules = self.rules;
        let level = self.players.get(&who).map_or(1, |p| p.kit.level);
        let (item_op, said, after) = match &op {
            TradeOp::Horse { .. } => {
                let Some((horse, price)) = self.horse_offer(who, &counter) else {
                    return self.trade_refused(who, "No riding horse available".into());
                };
                if level < rules.world.mounts.from_level {
                    return self.trade_refused(
                        who,
                        format!("Riding requires level {}", rules.world.mounts.from_level),
                    );
                }
                (
                    ItemOp::Pay(price),
                    horse.name.clone(),
                    After::Horse(horse.id.clone()),
                )
            }
            TradeOp::Buy {
                vendor,
                ware,
                count,
            } => {
                let Some(stall) = self.stall(vendor) else {
                    return self.trade_refused(who, "There is nothing for sale".into());
                };
                let Some(w) = stall.wares.get(*ware as usize).cloned() else {
                    return self.trade_refused(who, "That is no longer for sale".into());
                };
                if w.left.is_some_and(|l| l < *count) || *count == 0 {
                    return self.trade_refused(who, "That is no longer for sale".into());
                }
                let value = match rules.ware_value(&w, level) {
                    Ok(v) => v,
                    Err(e) => return self.trade_refused(who, e.0),
                };
                let thing = match &w.thing {
                    Thing::Bag(_) => match rules.vendor_bag(level) {
                        Ok(b) => Thing::Bag(b),
                        Err(e) => return self.trade_refused(who, e.0),
                    },
                    t => t.clone(),
                };
                let price = rules.buy_price(value, *count, counter.m);
                let name = thing.name().to_string();
                (
                    ItemOp::Buy {
                        thing,
                        count: *count,
                        price,
                    },
                    name,
                    After::Bought {
                        ware: *ware,
                        count: *count,
                    },
                )
            }
            TradeOp::Sell { from, count, .. } => {
                let Some(s) = self.players.get(&who).and_then(|p| p.inventory.get(*from)) else {
                    return self.trade_refused(who, "There is nothing there".into());
                };
                let count = (*count).min(s.count).max(1);
                let price = rules.sell_price(s.thing.value(), count, counter.m);
                let sold = Sold {
                    thing: s.thing.clone(),
                    count,
                    price,
                    durability: s.durability,
                };
                (
                    ItemOp::Sell {
                        from: *from,
                        count,
                        price,
                    },
                    sold.thing.name().to_string(),
                    After::Sold(sold),
                )
            }
            TradeOp::BuyBack { index, .. } => {
                let Some(s) = self.buyback(who).get(*index as usize).cloned() else {
                    return self.trade_refused(who, "That is gone".into());
                };
                (
                    ItemOp::Buy {
                        thing: s.thing.clone(),
                        count: s.count,
                        price: s.price,
                    },
                    s.thing.name().to_string(),
                    After::BoughtBack(*index as usize, s.durability),
                )
            }
            TradeOp::Repair { at, .. } => {
                if !rules.trade(&counter.trade).is_ok_and(|t| t.repairs) {
                    return self.trade_refused(who, "This vendor does not mend things".into());
                }
                let op = match at {
                    Some(at) => ItemOp::Repair { at: *at },
                    None => ItemOp::RepairAll,
                };
                (op, String::new(), After::Repaired)
            }
        };
        if let Err(why) = self.bank_allows(who, &item_op) {
            return self.trade_refused(who, why);
        }
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        let done = match p.inventory.apply(rules, item_op) {
            Ok(d) => d,
            Err(why) => return self.emit(Event::ItemRefused { who, why }),
        };
        let (worn_changed, sold) = self.finish_trade(who, &counter, &done, after);
        if worn_changed {
            self.refit(who);
        }
        self.quest_items(who);
        self.emit(Event::Traded {
            who,
            vendor: counter.vendor,
            what: said,
            coin: done.coin,
            sold,
        });
    }

    fn finish_trade(
        &mut self,
        who: PlayerId,
        counter: &Counter,
        done: &solvane_rules::inventory::Done,
        after: After,
    ) -> (bool, Option<(u64, u32, u32)>) {
        let rules = self.rules;
        let p = self.players.get_mut(&who).unwrap();
        let mut worn_changed = done.worn_changed;
        let mut sold = None;
        match after {
            After::Horse(id) => p.kit.mount = Some(id),
            After::Bought { ware, count } => {
                // A bag goes straight onto the back when a bag slot is free.
                if let Some(id) = done.added {
                    p.inventory.wear_bag(rules, id);
                }
                let day = self.trade_day();
                let limited = (self.trading.stalls.get(&counter.vendor))
                    .and_then(|s| s.wares.get(ware as usize))
                    .is_some_and(|w| w.left.is_some());
                if limited {
                    self.ware_sold(&counter.vendor, day, ware, count);
                    sold = Some((day, ware, count));
                }
            }
            After::Sold(s) => {
                p.buyback.insert(0, s);
                p.buyback.truncate(BUYBACK_KEPT);
            }
            After::BoughtBack(i, durability) => {
                // It comes back as worn as it went.
                if let Some(id) = done.added {
                    if let Some(at) = p.inventory.find(id) {
                        p.inventory.set_durability(at, durability);
                    }
                }
                if i < p.buyback.len() {
                    p.buyback.remove(i);
                }
            }
            After::Repaired => worn_changed |= done.coin != 0,
        }
        (worn_changed, sold)
    }
}

/// What a trade does once the item op went through.
enum After {
    Horse(String),
    Bought { ware: u32, count: u32 },
    Sold(Sold),
    BoughtBack(usize, f32),
    Repaired,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use solvane_rules::quests::QuestBook;

    use std::sync::Arc;

    use solvane_rules::data::Rarity;
    use solvane_rules::test_rules as rules;

    /// A host with the smith of Valenport at the origin and Ava before him.
    fn smithy() -> (Host, PlayerId) {
        let book = QuestBook::load(
            solvane_base::repo::data().join("world/veridia/quests.json"),
            rules(),
        )
        .unwrap();
        let mut h = Host::new(rules(), crate::host::OpenGround, "Downs", vec![]);
        h.set_quests(Arc::new(book));
        h.set_quest_person("odran_flint", [0.0, 0.0, 0.0]);
        let markets = [(
            "valenport".to_string(),
            Market {
                levels: [1, 5],
                capital: true,
            },
        )];
        h.set_markets(markets.into_iter().collect());
        let me = h.join("Ava", [0.0, 0.0, 2.0], 180.0);
        h.grant_coin(me, 100_000);
        (h, me)
    }

    #[test]
    fn the_captain_sells_only_while_the_stall_is_up() {
        use solvane_rules::happenings::{EventsState, Happening, Kind};
        let (mut h, me) = smithy();
        let def = &rules().events.ship;
        let [x, z, _] = def.landings[0].stall;
        let now = Happening {
            kind: Kind::MerchantShip,
            at: [x, 1.0, z],
            way: vec![],
            leg: Default::default(),
            starts_s: 100.0,
            ends_s: 100.0 + rules().events.kinds[&Kind::MerchantShip].lasts_s,
            level: 12,
        };
        let sailing = now.starts_s + 10.0;
        let ashore = now.starts_s + def.sails_s + def.rows_s + 60.0;
        let gone = now.ends_s - 10.0;
        h.restore_events(&EventsState {
            now: Some(now),
            ..Default::default()
        });
        h.put_player(me, [x + 1.0, 1.0, z], 0.0);
        for (clock, sells) in [(sailing, false), (ashore, true), (gone, false)] {
            h.set_clock(clock);
            assert_eq!(h.counter(me, &def.captain).is_ok(), sells, "at {clock}");
        }
        h.set_clock(ashore);
        let wares = &h.stall(&def.captain).unwrap().wares;
        let fine: Vec<_> = wares.iter().filter(|w| w.loom_forged).collect();
        assert_eq!(
            fine.len(),
            rules().economy.vendors.procedural_stock as usize
        );
        for w in fine {
            let Thing::Gear(item) = &w.thing else {
                panic!("{:?} is no gear", w.thing)
            };
            assert!(
                (10..=15).contains(&item.ilvl) && item.rarity >= Rarity::Rare,
                "{} {:?}",
                item.ilvl,
                item.rarity
            );
        }
    }

    #[test]
    fn riding_purchase_uses_the_counter_and_charges_only_once() {
        let (mut h, me) = smithy();
        let vendor = "pell_harrow";
        let buy = Intent::Trade(TradeOp::Horse {
            vendor: vendor.into(),
        });
        h.set_quest_person(vendor, [0.0; 3]);
        let before = coin(&h, me);
        h.apply_intent(me, buy.clone());
        assert_eq!(coin(&h, me), before);
        assert!(h.player(me).unwrap().kit.mount.is_none());
        let level = rules().world.mounts.from_level;
        h.apply_intent(me, Intent::Cheat(crate::intent::Cheat::SetLevel(level)));
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Horse {
                vendor: "odran_flint".into(),
            }),
        );
        assert!(h.player(me).unwrap().kit.mount.is_none());
        h.stall(vendor).unwrap();
        let view = crate::item_view::trade(&h, me, vendor).unwrap();
        let price = view.wares.iter().find(|row| row.horse).unwrap().price;
        assert!(price > 0);
        h.grant_coin(me, price);
        let coins = coin(&h, me);
        h.set_quest_person(vendor, [100.0; 3]);
        h.apply_intent(me, buy.clone());
        assert_eq!(coin(&h, me), coins);
        h.set_quest_person(vendor, [0.0; 3]);
        h.apply_intent(me, buy.clone());
        h.apply_intent(me, buy);
        assert_eq!(coin(&h, me), coins - price);
        h.apply_intent(me, Intent::Ride);
        assert!(h.player(me).unwrap().ride.mounted);
        assert!(!crate::item_view::trade(&h, me, vendor)
            .unwrap()
            .wares
            .iter()
            .any(|r| r.horse));
    }

    fn coin(h: &Host, me: PlayerId) -> u64 {
        h.inventory(me).unwrap().coin()
    }

    #[test]
    fn buy_sell_and_buy_back_move_coin_and_things_and_empty_the_table() {
        let (mut h, me) = smithy();
        let wares = h.stall("odran_flint").unwrap().wares.len();
        let start = coin(&h, me);
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Buy {
                vendor: "odran_flint".into(),
                ware: 0,
                count: 1,
            }),
        );
        let paid = start - coin(&h, me);
        assert!(paid > 0, "buying costs coin");
        let name = h.stall_now("odran_flint").unwrap().wares[0]
            .thing
            .name()
            .to_string();
        assert_eq!(h.stall_now("odran_flint").unwrap().wares[0].left, Some(0));
        let at = (h.inventory(me).unwrap().cells().into_iter())
            .find(|(_, s)| s.is_some_and(|s| s.thing.name() == name))
            .map(|(l, _)| l)
            .expect("bought into the bags");
        // A second buy of a sold-out piece is refused and costs nothing.
        let before = coin(&h, me);
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Buy {
                vendor: "odran_flint".into(),
                ware: 0,
                count: 1,
            }),
        );
        assert_eq!(coin(&h, me), before);
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Sell {
                vendor: "odran_flint".into(),
                from: at,
                count: 1,
            }),
        );
        let got = coin(&h, me) - before;
        assert!(
            got > 0 && got < paid,
            "sold for less than it cost: {got} of {paid}"
        );
        assert_eq!(h.buyback(me).len(), 1);
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::BuyBack {
                vendor: "odran_flint".into(),
                index: 0,
            }),
        );
        assert_eq!(coin(&h, me), before, "bought back for what was paid");
        assert!(h.buyback(me).is_empty());
        assert_eq!(h.stall_now("odran_flint").unwrap().wares.len(), wares);
        let ev: Vec<Event> = h.take_events().into_iter().map(|e| e.event).collect();
        assert_eq!(
            ev.iter()
                .filter(|e| matches!(e, Event::Traded { .. }))
                .count(),
            3
        );
        assert!(ev.iter().any(|e| matches!(e, Event::TradeRefused { .. })));
    }

    #[test]
    fn an_umbral_necromancer_can_sell_despite_the_senate() {
        let (mut h, _) = smithy();
        let me = h
            .join_as(
                "Shade",
                crate::host::Kit::new("necromancer", "umbral", 1),
                [0.; 3],
                0.,
            )
            .unwrap();
        let dealer = "cassia_rook";
        h.set_quest_person(dealer, [1., 0., 0.]);
        assert!(h
            .counter(me, "odran_flint")
            .is_err_and(|why| why.contains("Cassia Rook")));
        assert!(h.counter(me, dealer).unwrap().standing.is_none());
        h.grant_coin(me, 100_000);
        let item = h.stall(dealer).unwrap().wares[0].thing.name().to_string();
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Buy {
                vendor: dealer.into(),
                ware: 0,
                count: 1,
            }),
        );
        let from = h
            .inventory(me)
            .unwrap()
            .cells()
            .into_iter()
            .find(|(_, s)| s.is_some_and(|s| s.thing.name() == item))
            .unwrap()
            .0;
        let before = coin(&h, me);
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Sell {
                vendor: dealer.into(),
                from,
                count: 1,
            }),
        );
        assert!(coin(&h, me) > before);
        assert_eq!(h.buyback(me).len(), 1);
    }

    #[test]
    fn no_trade_from_afar_and_no_coin_from_an_item_intent() {
        let (mut h, me) = smithy();
        h.put_player(me, [30.0, 0.0, 0.0], 0.0);
        let before = coin(&h, me);
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Buy {
                vendor: "odran_flint".into(),
                ware: 0,
                count: 1,
            }),
        );
        assert_eq!(coin(&h, me), before);
        assert!(h.counter(me, "odran_flint").is_err());
        // Someone who does not trade is no vendor.
        h.set_quest_person("maren_holt", [30.0, 0.0, 1.0]);
        assert!(h.counter(me, "maren_holt").is_err());
    }

    #[test]
    fn tables_bought_empty_and_buy_back_lists_come_back_from_the_saves() {
        use solvane_rules::save::{Body, Look, NewCharacter, WorldSave};
        let r = rules();
        let deity = r.deities_of("human", "warrior").unwrap()[0].clone();
        let n = NewCharacter {
            name: "Ava".into(),
            people: "human".into(),
            class: "warrior".into(),
            deity,
            look: Look {
                body: Body::F,
                height_m: 1.7,
                face_seed: 1,
                persona: Default::default(),
                face: Default::default(),
                skin_tone: 0.0,
                hair: String::new(),
                beard: String::new(),
                hair_colour: Some(engine::srgb::Srgb([0x14, 0x12, 0x12])),
                eye_colour: Some(engine::srgb::Srgb([0xe0, 0xb0, 0x20])),
                skin_colour: None,
                brows: String::new(),
                complexion: String::new(),
            },
            world: "Veridia".into(),
            seed: 5,
        };
        let c = r.new_character(&n, "test", 1).unwrap();
        let (mut h, _) = smithy();
        let day_s = r.world.clock.day_s;
        // Day 3 of the world, an hour in.
        h.set_clock(3.0 * day_s + 3600.0);
        let me = h.join_saved(&c, [0.0, 0.0, 2.0], 180.0).unwrap();
        h.grant_coin(me, 100_000);
        h.stall("odran_flint").unwrap();
        let buy = Intent::Trade(TradeOp::Buy {
            vendor: "odran_flint".into(),
            ware: 0,
            count: 1,
        });
        h.apply_intent(me, buy);
        let name = h.stall_now("odran_flint").unwrap().wares[0]
            .thing
            .name()
            .to_string();
        let at = (h.inventory(me).unwrap().cells().into_iter())
            .find(|(_, s)| s.is_some_and(|s| s.thing.name() == name))
            .map(|(l, _)| l)
            .unwrap();
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Sell {
                vendor: "odran_flint".into(),
                from: at,
                count: 1,
            }),
        );
        assert_eq!(h.buyback(me).len(), 1);
        let clock = h.clock_s();
        let world = h.world_save(WorldSave::new("Veridia", "test", 1), clock, 2, "test");
        assert_eq!(world.sold_off.len(), 1);
        let ch = h
            .character_save(me, &c, "Veridia", "m", 1.0, 2, "test")
            .unwrap();
        // Both survive the trip through their files.
        let world = WorldSave::from_json(&world.to_json(), "test").unwrap();
        let ch = solvane_rules::save::CharacterSave::from_json(&ch.to_json(), "test").unwrap();
        assert_eq!(ch.buyback.len(), 1);

        // A new session: the host starts its own count of ticks from zero.
        let (mut h2, _) = smithy();
        h2.restore_world(&world);
        let me2 = h2.join_saved(&ch, [0.0, 0.0, 2.0], 180.0).unwrap();
        assert_eq!(h2.buyback(me2), h.buyback(me), "the buy-back list is back");
        assert_eq!(
            h2.stall("odran_flint").unwrap().wares[0].left,
            Some(0),
            "what was bought stays gone that day"
        );
        // The next day the table is laid out anew.
        h2.set_clock(4.0 * day_s + 1.0);
        assert_ne!(h2.stall("odran_flint").unwrap().wares[0].left, Some(0));
        assert!(h2.sold_off().is_empty());
    }

    /// A guest who joins after something was bought finds the table as it is.
    #[test]
    fn a_late_guest_sees_what_was_bought_off_a_table() {
        let vendor = "odran_flint";
        let (mut h, me) = smithy();
        h.set_clock(3600.0);
        h.stall(vendor).unwrap();
        h.apply_intent(
            me,
            Intent::Trade(TradeOp::Buy {
                vendor: vendor.into(),
                ware: 0,
                count: 1,
            }),
        );
        let snap = crate::host::Publisher::new().snapshot(&h, h.clock_s());
        let snap = serde_json::from_str(&serde_json::to_string(&snap).unwrap()).unwrap();
        let mut copy = Host::from_snapshot(
            rules(),
            crate::host::OpenGround,
            "Downs",
            vec![],
            None,
            &snap,
            me,
        )
        .unwrap();
        copy.quest_book = h.quest_book.clone();
        copy.trading.markets = h.trading.markets.clone();
        assert_eq!(copy.stall(vendor).unwrap().wares[0].left, Some(0));
        // Told again, whole: the table laid out already follows.
        copy.mirror_sold_off(&[]);
        assert_ne!(copy.stall_now(vendor).unwrap().wares[0].left, Some(0));
        copy.mirror_sold_off(&h.sold_off());
        copy.mirror_sold_off(&h.sold_off());
        assert_eq!(copy.stall_now(vendor).unwrap().wares[0].left, Some(0));
    }
}
