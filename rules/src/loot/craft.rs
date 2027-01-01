//! How well a thing is made ([`Craft`]), apart from any magic it holds
//! (Arnd, 2027-01-01): `items.json` → `crafts` says what a grade is worth.

use super::{pick, Item};
use crate::data::Rarity;
use crate::items::{BaseDef, Slot};
use crate::load::{LoadError, Rules};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Craft {
    /// Rusty, notched, cracked: what [`Rarity::Worn`] things are.
    Crude,
    #[default]
    Ordinary,
    Fine,
    Masterwork,
}

impl Craft {
    pub(crate) fn is_ordinary(&self) -> bool {
        *self == Craft::Ordinary
    }

    pub(super) fn better(self) -> Craft {
        match self {
            Craft::Crude => Craft::Ordinary,
            Craft::Ordinary => Craft::Fine,
            Craft::Fine | Craft::Masterwork => Craft::Masterwork,
        }
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CraftDef {
    /// Multiplies damage, armour, block, a lamp's light and a staff's spell power.
    pub mult: f32,
    /// The first word of a plain piece's name; empty for none.
    pub name: String,
    /// Multiplies a plain piece's price.
    pub value: f32,
}

/// `items.json` → `crafts`: every grade has its numbers, or the file does not load.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Crafts {
    pub note: String,
    crude: CraftDef,
    ordinary: CraftDef,
    fine: CraftDef,
    masterwork: CraftDef,
}

impl Crafts {
    pub fn of(&self, craft: Craft) -> &CraftDef {
        match craft {
            Craft::Crude => &self.crude,
            Craft::Ordinary => &self.ordinary,
            Craft::Fine => &self.fine,
            Craft::Masterwork => &self.masterwork,
        }
    }
}

/// Weights of the grades a plain piece may be made in.
pub type CraftOdds = BTreeMap<Craft, f32>;

pub(super) fn pick_craft(rng: &mut Rng, odds: &CraftOdds) -> Craft {
    let odds: Vec<(Craft, f32)> = odds.iter().map(|(c, w)| (*c, *w)).collect();
    pick(rng, &odds).map_or(Craft::Ordinary, |i| odds[i].0)
}

/// `odds` of a find that is good either way: a plain one is a masterwork.
pub(super) fn pick_good(rng: &mut Rng, odds: &BTreeMap<Rarity, f32>) -> (Rarity, Craft) {
    let odds: Vec<(Rarity, f32)> = odds.iter().map(|(r, w)| (*r, *w)).collect();
    let rarity = odds[pick(rng, &odds).unwrap_or(0)].0;
    (rarity, Craft::Masterwork)
}

impl Item {
    /// Something to be glad of: magic, or a plain masterwork.
    pub fn good(&self) -> bool {
        self.rarity > Rarity::Common || self.craft == Craft::Masterwork
    }
}

impl Rules {
    /// Does it matter how well `b` is made? A ring has neither edge nor plate to make well.
    pub(super) fn craft_counts(&self, b: &BaseDef) -> bool {
        b.weapon.is_some() || b.armor_weight.is_some() || b.shield.is_some() || b.light.is_some() || b.armor > 0.0
    }

    /// `rarity` on `b`: a plain piece has no bonus (Arnd, 2027-01-01), so a plain ring would do
    /// nothing at all, and where craft does not count a find is magic (Uncommon) instead.
    /// Tack counts by its rarity alone (`items.json` → `tack`).
    pub(super) fn plain_on(&self, b: &BaseDef, rarity: Rarity) -> Rarity {
        let empty = rarity <= Rarity::Common && !self.craft_counts(b) && b.slot != Slot::MountTack;
        if empty { Rarity::Uncommon } else { rarity }
    }

    pub fn craft_mult(&self, craft: Craft) -> f32 {
        self.items.crafts.of(craft).mult
    }

    /// The mean over `odds` of what `of` says of each grade.
    pub(crate) fn craft_mean(&self, odds: &CraftOdds, of: impl Fn(&CraftDef) -> f32) -> f32 {
        let total: f32 = odds.values().sum();
        odds.iter().map(|(c, w)| of(self.items.crafts.of(*c)) * w).sum::<f32>() / total
    }

    /// How good a piece is to wear, for telling an upgrade from the piece before:
    /// its budget, and how well it is made.
    pub fn item_worth(&self, item: &Item) -> f32 {
        item.budget * self.craft_mult(item.craft)
    }

    pub(crate) fn validate_crafts(&self) -> Result<(), LoadError> {
        let err = |m: String| Err(LoadError(m));
        for c in [Craft::Crude, Craft::Ordinary, Craft::Fine, Craft::Masterwork] {
            let d = self.items.crafts.of(c);
            if !(d.mult > 0.0 && d.value > 0.0) {
                return err(format!("items.json: craft {c:?} needs mult and value above 0"));
            }
        }
        let tables = (self.loot.ranks.iter().map(|(r, rl)| (format!("loot.json ranks.{r:?}"), &rl.craft)))
            .chain([
                ("items.json kits".to_string(), &self.items.kits.craft),
                ("economy.json vendors".to_string(), &self.economy.vendors.ware_craft),
            ]);
        for (what, odds) in tables {
            if !odds.values().all(|w| w.is_finite() && *w >= 0.0) || odds.values().sum::<f32>() <= 0.0 {
                return err(format!("{what}: the odds of the craft grades need weights of 0 or more, and one above"));
            }
        }
        for (what, odds) in [
            ("good_finds", &self.loot.good_finds.rarity),
            ("treasure.chest", &self.loot.treasure.chest),
            ("treasure.great", &self.loot.treasure.great),
        ] {
            if odds.is_empty() || odds.contains_key(&Rarity::Worn) || !odds.values().all(|w| w.is_finite() && *w > 0.0) {
                return err(format!("loot.json {what} needs positive weights at Common or better"));
            }
        }
        Ok(())
    }
}
