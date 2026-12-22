//! Player to player trading (co-op): two players standing together each lay
//! things and coin on the table, both accept, and everything changes hands
//! at once or not at all.
//!
//! - One player asks another within [`super::TRADE_M`] ([`ExchangeOp::Ask`]);
//!   the other answers. The exchange then sits on both players' avatars
//!   ([`Avatar::exchange`], the same copy on each), so it reaches co-op
//!   guests with the rest of a player's things.
//! - Each side offers things from their bags (never what is worn, never a
//!   quest thing) and coin. Any change to either offer takes back both
//!   acceptances, so nobody accepts one deal and gets another.
//! - When both have accepted, the swap is tried on copies of both
//!   inventories; only if every step fits (things still there, room in the
//!   bags, coin in the purse) do the copies become the real ones.
//! - Walking apart, dying or cancelling ends it; nothing has moved until the
//!   swap.
//!
//! Gear keeps its wear across the table.

use super::{Avatar, Event, Host};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_rules::inventory::{ItemId, ItemOp, Loc, Thing};
use solvane_rules::quests::QUEST_KIND;

/// Things one side may lay on the table.
pub const OFFER_MAX: usize = 8;

/// What a player does about an exchange.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ExchangeOp {
    /// Ask `with` to trade.
    Ask { with: PlayerId },
    /// Answer an asking: open the table, or say no.
    Answer { accept: bool },
    /// Lay `count` of the stack at `from` on the table.
    Put { from: Loc, count: u32 },
    /// Take back offered thing `index`.
    Remove { index: u32 },
    /// Offer this much coin in all (copper).
    Coin(u64),
    /// Accept the table as it stands (or take that back).
    Accept(bool),
    /// End it; nothing changes hands.
    Cancel,
}

/// One thing laid on the table: which stack, how many, and a copy to show.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offered {
    pub id: ItemId,
    pub count: u32,
    pub thing: Thing,
    pub durability: f32,
}

/// One side of the table.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Offer {
    pub things: Vec<Offered>,
    pub coin: u64,
    pub accepted: bool,
}

/// An exchange between two players: `sides[0]` is the one who asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Exchange {
    pub players: [PlayerId; 2],
    /// The one asked has said yes.
    pub open: bool,
    pub sides: [Offer; 2],
}

impl Exchange {
    /// Which side `who` is on.
    pub fn side(&self, who: PlayerId) -> Option<usize> {
        self.players.iter().position(|p| *p == who)
    }

    /// The other player.
    pub fn other(&self, who: PlayerId) -> Option<PlayerId> {
        Some(self.players[1 - self.side(who)?])
    }
}

/// Why an exchange ended without a swap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExchangeEnd {
    Declined,
    Cancelled,
    WalkedApart,
    Died,
    Left,
}

impl ExchangeEnd {
    pub fn message(self) -> &'static str {
        match self {
            ExchangeEnd::Declined => "The trade was declined",
            ExchangeEnd::Cancelled => "The trade was called off",
            ExchangeEnd::WalkedApart => "You walked apart: the trade is off",
            ExchangeEnd::Died => "The trade is off",
            ExchangeEnd::Left => "They left: the trade is off",
        }
    }
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

impl Host {
    /// The exchange `who` is in, if any.
    pub fn exchange(&self, who: PlayerId) -> Option<&Exchange> {
        self.players.get(&who)?.exchange.as_ref()
    }

    fn exchange_refused(&mut self, who: PlayerId, why: impl Into<String>) {
        self.emit(Event::TradeRefused {
            who,
            why: why.into(),
        });
    }

    /// Writes `x` onto both its players (or clears it with `None` for `players`).
    fn set_exchange(&mut self, players: [PlayerId; 2], x: Option<Exchange>) {
        for p in players {
            if let Some(a) = self.players.get_mut(&p) {
                a.exchange = x.clone();
            }
        }
    }

    fn end_exchange(&mut self, x: &Exchange, why: ExchangeEnd) {
        self.set_exchange(x.players, None);
        self.emit(Event::ExchangeEnded {
            players: x.players,
            why,
        });
    }

    pub(super) fn exchange_op(&mut self, who: PlayerId, op: ExchangeOp) {
        if self.players.get(&who).is_none() {
            return;
        }
        if let ExchangeOp::Ask { with } = op {
            return self.ask_exchange(who, with);
        }
        let Some(mut x) = self.exchange(who).cloned() else {
            return self.exchange_refused(who, "You are not trading with anyone");
        };
        let me = x.side(who).expect("on their own exchange");
        match op {
            ExchangeOp::Ask { .. } => unreachable!("handled above"),
            ExchangeOp::Answer { accept } => {
                if me != 1 || x.open {
                    return;
                }
                if !accept {
                    return self.end_exchange(&x, ExchangeEnd::Declined);
                }
                x.open = true;
                self.set_exchange(x.players, Some(x.clone()));
                self.emit(Event::ExchangeOpened { players: x.players });
            }
            ExchangeOp::Cancel => self.end_exchange(&x, ExchangeEnd::Cancelled),
            _ if !x.open => self.exchange_refused(who, "They have not answered yet"),
            ExchangeOp::Put { from, count } => {
                let inv = &self.players[&who].inventory;
                let Some(s) = inv.get(from) else {
                    return self.exchange_refused(who, "There is nothing there");
                };
                if matches!(from, Loc::Worn(_) | Loc::BagSlot(_)) {
                    return self.exchange_refused(who, "Take it off first");
                }
                if from.banked() {
                    return self.exchange_refused(who, "Take it out of the bank first");
                }
                if matches!(&s.thing, Thing::Goods(g) if g.kind == QUEST_KIND) {
                    return self.exchange_refused(who, "A quest thing cannot be traded");
                }
                if s.thing.conjured() {
                    return self.exchange_refused(who, "A conjured thing cannot be traded");
                }
                if x.sides[me].things.iter().any(|o| o.id == s.id) {
                    return;
                }
                if x.sides[me].things.len() >= OFFER_MAX {
                    return self.exchange_refused(who, "The table is full");
                }
                x.sides[me].things.push(Offered {
                    id: s.id,
                    count: count.clamp(1, s.count),
                    thing: s.thing.clone(),
                    durability: s.durability,
                });
                self.changed(x);
            }
            ExchangeOp::Remove { index } => {
                if (index as usize) < x.sides[me].things.len() {
                    x.sides[me].things.remove(index as usize);
                    self.changed(x);
                }
            }
            ExchangeOp::Coin(c) => {
                let purse = self.players[&who].inventory.coin();
                x.sides[me].coin = c.min(purse);
                self.changed(x);
            }
            ExchangeOp::Accept(on) => {
                x.sides[me].accepted = on;
                if x.sides[0].accepted && x.sides[1].accepted {
                    self.swap(x);
                } else {
                    self.set_exchange(x.players, Some(x));
                }
            }
        }
    }

    /// An offer changed: both acceptances are taken back.
    fn changed(&mut self, mut x: Exchange) {
        for s in &mut x.sides {
            s.accepted = false;
        }
        self.set_exchange(x.players, Some(x));
    }

    fn ask_exchange(&mut self, who: PlayerId, with: PlayerId) {
        if who == with {
            return;
        }
        let (Some(a), Some(b)) = (self.players.get(&who), self.players.get(&with)) else {
            return self.exchange_refused(who, "There is no one by that name here");
        };
        let why = if a.dead_since.is_some() || b.dead_since.is_some() {
            Some("The dead do not trade")
        } else if flat(a.feet, b.feet) > super::TRADE_M {
            Some("Stand closer to trade")
        } else if a.exchange.is_some() {
            Some("You are already trading")
        } else if b.exchange.is_some() {
            Some("They are trading with someone else")
        } else {
            None
        };
        if let Some(why) = why {
            return self.exchange_refused(who, why);
        }
        let x = Exchange {
            players: [who, with],
            open: false,
            sides: Default::default(),
        };
        self.set_exchange(x.players, Some(x));
        self.emit(Event::ExchangeAsked {
            from: who,
            to: with,
        });
    }

    /// Both accepted: everything changes hands at once, or nothing does.
    fn swap(&mut self, x: Exchange) {
        let rules = self.rules;
        let [pa, pb] = x.players;
        let (Some(a), Some(b)) = (self.players.get(&pa), self.players.get(&pb)) else {
            return;
        };
        let mut inv = [a.inventory.clone(), b.inventory.clone()];
        let names = [a.name.clone(), b.name.clone()];
        let mut fail: Option<String> = None;
        // Each side hands over its things and coin...
        'out: for (s, side) in x.sides.iter().enumerate() {
            for o in &side.things {
                // What was laid on the table, as it was laid: not since put
                // in the bank, enchanted or worn down.
                let at = inv[s].find(o.id).filter(|at| {
                    !at.banked()
                        && inv[s].get(*at).is_some_and(|st| {
                            st.count >= o.count
                                && st.thing == o.thing
                                && st.durability == o.durability
                        })
                });
                let Some(at) = at else {
                    fail = Some(format!("{} no longer has {}", names[s], o.thing.name()));
                    break 'out;
                };
                if let Err(e) = inv[s].apply(
                    rules,
                    ItemOp::Give {
                        from: at,
                        count: o.count,
                    },
                ) {
                    fail = Some(e.message());
                    break 'out;
                }
            }
            if side.coin > 0 {
                if let Err(e) = inv[s].apply(rules, ItemOp::Pay(side.coin)) {
                    fail = Some(format!("{}: {}", names[s], e.message()));
                    break 'out;
                }
            }
        }
        // ...and takes the other's.
        if fail.is_none() {
            'take: for (s, side) in x.sides.iter().enumerate() {
                let to = 1 - s;
                for o in &side.things {
                    match inv[to].apply(
                        rules,
                        ItemOp::Take {
                            thing: o.thing.clone(),
                            count: o.count,
                        },
                    ) {
                        Ok(d) => {
                            if let Some(at) = d.added.and_then(|id| inv[to].find(id)) {
                                inv[to].set_durability(at, o.durability);
                            }
                        }
                        Err(_) => {
                            fail = Some(format!("{}'s bags are full", names[to]));
                            break 'take;
                        }
                    }
                }
                if side.coin > 0 {
                    if let Err(e) = inv[to].apply(rules, ItemOp::Coin(side.coin)) {
                        fail = Some(format!("{}: {}", names[to], e.message()));
                        break 'take;
                    }
                }
            }
        }
        if let Some(why) = fail {
            // Nothing moved; the table stays, unaccepted.
            for p in x.players {
                self.exchange_refused(p, why.clone());
            }
            return self.changed(x);
        }
        let [ia, ib] = inv;
        for (p, i) in [(pa, ia), (pb, ib)] {
            if let Some(a) = self.players.get_mut(&p) {
                a.inventory = i;
                a.exchange = None;
            }
            self.quest_items(p);
        }
        self.emit(Event::Exchanged {
            players: x.players,
            gave: [summary(&x.sides[0]), summary(&x.sides[1])],
        });
    }

    /// Every tick: an exchange ends when its players walk apart, die or leave.
    pub(super) fn exchange_watch(&mut self) {
        let open: Vec<Exchange> = (self.players.values())
            .filter_map(|p: &Avatar| p.exchange.clone())
            .collect();
        let mut seen = vec![];
        for x in open {
            // Each exchange sits on two avatars: see it once.
            if seen.contains(&x.players) {
                continue;
            }
            seen.push(x.players);
            let (a, b) = (
                self.players.get(&x.players[0]),
                self.players.get(&x.players[1]),
            );
            let why = match (a, b) {
                (Some(a), Some(b)) if a.dead_since.is_some() || b.dead_since.is_some() => {
                    Some(ExchangeEnd::Died)
                }
                (Some(a), Some(b)) if flat(a.feet, b.feet) > super::TRADE_M + 2.0 => {
                    Some(ExchangeEnd::WalkedApart)
                }
                (Some(_), Some(_)) => None,
                _ => Some(ExchangeEnd::Left),
            };
            if let Some(why) = why {
                self.end_exchange(&x, why);
            }
        }
    }
}

/// "Iron Dagger, 3 Wolf Pelt, 2 silver" for the log.
fn summary(o: &Offer) -> String {
    let mut parts: Vec<String> = (o.things.iter())
        .map(|t| {
            if t.count > 1 {
                format!("{} {}", t.count, t.thing.name())
            } else {
                t.thing.name().to_string()
            }
        })
        .collect();
    if o.coin > 0 {
        parts.push(solvane_rules::inventory::coin_text(o.coin));
    }
    if parts.is_empty() {
        "nothing".into()
    } else {
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    fn two() -> (Host, PlayerId, PlayerId) {
        let mut h = Host::new(rules(), crate::host::OpenGround, "Downs", vec![]);
        let a = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let b = h.join("Bo", [0.0, 0.0, 2.0], 180.0);
        h.grant_coin(a, 5_000);
        (h, a, b)
    }

    fn x(h: &mut Host, who: PlayerId, op: ExchangeOp) {
        h.apply_intent(who, Intent::Exchange(op));
    }

    /// Ava takes off her chest piece so she has something in her bags.
    fn chest_in_bags(h: &mut Host, a: PlayerId) -> (Loc, String) {
        let chest = solvane_rules::inventory::paperdoll_index(solvane_rules::items::Slot::Chest);
        h.apply_intent(a, Intent::Item(ItemOp::Unequip { slot: chest }));
        let (at, s) = (h.inventory(a).unwrap().cells().into_iter())
            .find_map(|(l, s)| s.map(|s| (l, s.thing.name().to_string())))
            .expect("the chest is in the bags");
        (at, s)
    }

    #[test]
    fn both_accept_and_things_and_coin_change_hands_at_once() {
        let (mut h, a, b) = two();
        let (at, name) = chest_in_bags(&mut h, a);
        x(&mut h, a, ExchangeOp::Ask { with: b });
        x(&mut h, a, ExchangeOp::Put { from: at, count: 1 });
        assert!(
            h.exchange(a).unwrap().sides[0].things.is_empty(),
            "not before Bo says yes"
        );
        x(&mut h, b, ExchangeOp::Answer { accept: true });
        x(&mut h, a, ExchangeOp::Put { from: at, count: 1 });
        x(&mut h, a, ExchangeOp::Coin(1_234));
        x(&mut h, a, ExchangeOp::Accept(true));
        assert_eq!(h.exchange(b), h.exchange(a), "both see one table");
        // Bo accepting swaps it.
        x(&mut h, b, ExchangeOp::Accept(true));
        assert!(h.exchange(a).is_none() && h.exchange(b).is_none());
        let has = |h: &Host, p| {
            h.inventory(p)
                .unwrap()
                .cells()
                .iter()
                .any(|(_, s)| s.is_some_and(|s| s.thing.name() == name))
        };
        assert!(!has(&h, a) && has(&h, b));
        assert_eq!(h.inventory(a).unwrap().coin(), 5_000 - 1_234);
        assert_eq!(h.inventory(b).unwrap().coin(), 1_234);
        let ev: Vec<Event> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(ev.iter().any(|e| matches!(e, Event::Exchanged { .. })));
    }

    /// A thing laid on the table and then changed (worn down here) is not the
    /// one the other player accepted.
    #[test]
    fn a_thing_that_changed_on_the_table_is_not_swapped() {
        let (mut h, a, b) = two();
        let (at, _) = chest_in_bags(&mut h, a);
        x(&mut h, a, ExchangeOp::Ask { with: b });
        x(&mut h, b, ExchangeOp::Answer { accept: true });
        x(&mut h, a, ExchangeOp::Put { from: at, count: 1 });
        h.players.get_mut(&a).unwrap().inventory.set_durability(at, 0.5);
        x(&mut h, a, ExchangeOp::Accept(true));
        x(&mut h, b, ExchangeOp::Accept(true));
        assert!(h.inventory(a).unwrap().get(at).is_some());
        assert!(!h.exchange(a).unwrap().sides[0].accepted);
    }

    #[test]
    fn a_change_takes_back_acceptance_and_walking_apart_ends_it() {
        let (mut h, a, b) = two();
        let (at, _) = chest_in_bags(&mut h, a);
        x(&mut h, a, ExchangeOp::Ask { with: b });
        x(&mut h, b, ExchangeOp::Answer { accept: true });
        x(&mut h, b, ExchangeOp::Accept(true));
        x(&mut h, a, ExchangeOp::Put { from: at, count: 1 });
        assert!(
            !h.exchange(b).unwrap().sides[1].accepted,
            "Bo must look again"
        );
        h.put_player(b, [20.0, 0.0, 0.0], 0.0);
        h.tick();
        assert!(h.exchange(a).is_none());
        assert_eq!(h.inventory(b).unwrap().coin(), 0);
    }
}
