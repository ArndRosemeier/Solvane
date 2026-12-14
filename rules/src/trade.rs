//! Vendors: what a trade lays out each day, and what a thing costs.
//!
//! A vendor is a named person (`quests.json`) who names a trade of
//! `economy.json` → `trades`. Each Solvanic day (world.json `clock.day_s`) the trade lays
//! out its stock ([`Rules::vendor_stock`]): Common pieces of its kinds at item
//! levels across its region's band, Loom-Forged pieces in a capital, the
//! plain vendor bag, and now and then one augment rune. Prices are one formula ([`Rules::trade_mod`],
//! [`Rules::buy_price`], [`Rules::sell_price`]): value × (1 + m) to buy and
//! value × sell_ratio × (1 − m) to sell (never under `sell_floor` a piece), where m is the faction tier's and
//! the buyer's race's modifier, clamped; a tier with no price refuses trade.
//!
//! Everything here is a pure function of the rules and its inputs, so the
//! same vendor on the same day lays out the same things for every player.

use crate::data::Rarity;
use crate::inventory::{BagDef, Thing};
use crate::load::{LoadError, Rules};
use crate::loot::{Item, ItemSpec};
use crate::rng::Rng;
use crate::world_rules::TradeDef;
use serde::{Deserialize, Serialize};

/// A thing a player sold, and what they were paid for it: an entry of the
/// player's buy-back list (kept in the character's save).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sold {
    pub thing: Thing,
    pub count: u32,
    pub price: u64,
    pub durability: f32,
}

/// Wares taken off a vendor's table on one Solvanic day (kept in the
/// world's save, so a table bought empty stays empty until the next day).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoldOff {
    pub vendor: String,
    /// The world clock's day (`WorldFile::time_of`).
    pub day: u64,
    /// (ware index on the table, how many went).
    pub wares: Vec<(u32, u32)>,
}

/// One thing on a vendor's table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ware {
    pub thing: Thing,
    /// How many are left; `None` never runs out (the plain bag).
    pub left: Option<u32>,
    /// A Loom-Forged piece (a capital's procedural stock, dearer).
    pub loom_forged: bool,
}

/// Where a vendor trades: its region's level band, and whether the town is a capital.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Market {
    pub levels: [u32; 2],
    pub capital: bool,
}

fn seed_of(vendor: &str, day: u64) -> u64 {
    let h = vendor.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    });
    h ^ day.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

impl Rules {
    pub fn trade(&self, id: &str) -> Result<&TradeDef, LoadError> {
        self.economy
            .trades
            .get(id)
            .ok_or_else(|| LoadError(format!("unknown trade `{id}`")))
    }

    /// The plain vendor bag, priced for a buyer of `level`.
    pub fn vendor_bag(&self, level: u32) -> Result<BagDef, LoadError> {
        let inv = &self.economy.inventory;
        let slots = *inv
            .bag_sizes
            .get("vendor")
            .ok_or_else(|| LoadError("economy.json: inventory.bag_sizes has no `vendor`".into()))?;
        Ok(BagDef {
            name: self.economy.vendors.bag_name.clone(),
            slots,
            rarity: None,
            value: self.price("bag", level)?,
            weight: 1.0,
        })
    }

    /// What `vendor` (a person id) of `trade` lays out on Solvanic `day` in
    /// `market`. The bag is priced for a buyer of the band's top level; ask
    /// [`Rules::ware_value`] for a buyer's own price.
    pub fn vendor_stock(
        &self,
        trade: &str,
        vendor: &str,
        market: Market,
        day: u64,
    ) -> Result<Vec<Ware>, LoadError> {
        let t = self.trade(trade)?;
        let mut rng = Rng::new(seed_of(vendor, day));
        let bases: Vec<&str> = (self.items.bases.iter())
            .filter(|b| t.wares.contains(&b.kind))
            .map(|b| b.id.as_str())
            .collect();
        if bases.is_empty() {
            return Err(LoadError(format!(
                "trade `{trade}`: no item base of its wares"
            )));
        }
        let [lo, hi] = market.levels;
        let (lo, hi) = (lo.max(1), hi.max(lo.max(1)));
        let mut out: Vec<Ware> = vec![];
        let piece = |rng: &mut Rng, rarity: Rarity, ilvl: u32, region: Option<&str>| {
            let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
            self.build_item(
                &ItemSpec {
                    base: base.to_string(),
                    rarity,
                    ilvl,
                    region: region.map(str::to_string),
                    lineage: None,
                    quality: None,
                    crafted: false,
                    class: None,
                },
                rng.next_u64(),
            )
        };
        let mut gear: Vec<Item> = vec![];
        for i in 0..t.count {
            // Spread over the band, low to high, so every level finds something.
            let f = if t.count > 1 {
                i as f32 / (t.count - 1) as f32
            } else {
                1.0
            };
            let ilvl = lo + ((hi - lo) as f32 * f).round() as u32;
            gear.push(piece(&mut rng, Rarity::Common, ilvl, None)?);
        }
        // A table of things, not a heap: no two alike, cheapest first.
        gear.sort_by(|a, b| a.value.cmp(&b.value).then(a.name.cmp(&b.name)));
        gear.dedup_by(|a, b| a.base == b.base && a.ilvl == b.ilvl);
        out.extend(gear.into_iter().map(|i| Ware {
            thing: Thing::Gear(Box::new(i)),
            left: Some(1),
            loom_forged: false,
        }));
        if market.capital && t.loom_forged {
            let v = &self.economy.vendors;
            let odds: Vec<(Rarity, f32)> =
                v.procedural_rarity.iter().map(|(r, w)| (*r, *w)).collect();
            let total: f32 = odds.iter().map(|o| o.1).sum();
            for _ in 0..v.procedural_stock {
                let mut x = (rng.next_u64() % 1_000_000) as f32 / 1_000_000.0 * total;
                let mut rarity = odds[0].0;
                for (r, w) in &odds {
                    rarity = *r;
                    x -= w;
                    if x < 0.0 {
                        break;
                    }
                }
                let ilvl = lo + (rng.next_u64() % (hi - lo + 1) as u64) as u32;
                let item = piece(&mut rng, rarity, ilvl, Some("veridia"))?;
                out.push(Ware {
                    thing: Thing::Gear(Box::new(item)),
                    left: Some(1),
                    loom_forged: true,
                });
            }
        }
        if t.bags {
            out.push(Ware {
                thing: Thing::Bag(self.vendor_bag(hi)?),
                left: None,
                loom_forged: false,
            });
        }
        // Now and then a single augment rune (Arnd, 2026-12-12), last so the
        // saved indices of the other wares never move.
        if let Some(rune) = self.vendor_rune(hi, seed_of(vendor, day))? {
            out.push(Ware {
                thing: Thing::Goods(rune),
                left: Some(1),
                loom_forged: false,
            });
        }
        Ok(out)
    }

    /// What one of `ware` costs a buyer of `level` before standing.
    pub fn ware_value(&self, ware: &Ware, level: u32) -> Result<u64, LoadError> {
        Ok(match &ware.thing {
            Thing::Bag(_) => self.vendor_bag(level)?.value,
            t if ware.loom_forged => (t.value() as f64
                * self.economy.vendors.procedural_price_mult as f64)
                .round() as u64,
            t => t.value(),
        })
    }

    /// The price modifier for a buyer of `race` whose standing with the
    /// vendor's faction is `standing` (`None`: the vendor has no faction,
    /// and deals as with the Indifferent): `None` when the vendor refuses
    /// to trade (`economy.json` → `price_mods`).
    pub fn trade_mod(&self, standing: Option<f32>, race: &str) -> Option<f32> {
        let tier = match standing {
            Some(s) => self.tier_of(s).id.clone(),
            None => "indifferently".to_string(),
        };
        self.price_mod(&tier, race).ok().flatten()
    }

    /// Copper for `count` of a thing worth `value`, bought at modifier `m`.
    pub fn buy_price(&self, value: u64, count: u32, m: f32) -> u64 {
        ((value as f64 * count as f64 * (1.0 + m as f64)).ceil() as u64).max(1)
    }

    /// Copper a vendor pays for `count` of a thing worth `value` at modifier
    /// `m` (better standing, better price). Nothing a vendor takes is
    /// worthless: each piece fetches at least `economy.sell_floor` copper
    /// (Arnd, 2026-12-12: eight trophies had sold for 2 copper), so a stack
    /// never pays less than its count times the floor.
    pub fn sell_price(&self, value: u64, count: u32, m: f32) -> u64 {
        let each = value as f64 * self.economy.sell_ratio as f64 * (1.0 - m as f64);
        let paid = (each * count as f64).floor() as u64;
        paid.max(self.economy.sell_floor * count as u64)
    }

    /// Checks `economy.json` → `trades` against the items.
    pub(crate) fn check_trades(&self) -> Result<(), LoadError> {
        for (id, t) in &self.economy.trades {
            for k in &t.wares {
                if !self.items.bases.iter().any(|b| &b.kind == k) {
                    return Err(LoadError(format!(
                        "economy.json: trade `{id}` sells `{k}`, which no item base is"
                    )));
                }
            }
            if t.count == 0 && !t.bags {
                return Err(LoadError(format!(
                    "economy.json: trade `{id}` sells nothing"
                )));
            }
        }
        if !self.economy.inventory.bag_sizes.contains_key("vendor") {
            return Err(LoadError(
                "economy.json: inventory.bag_sizes needs `vendor`".into(),
            ));
        }
        Ok(())
    }
}
