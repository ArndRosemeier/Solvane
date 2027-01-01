//! The weapons mobs carry (`loot.json` → `arms`): what is seen in a mob's hand
//! is what lies in its loot. Most of it is worn stuff ([`Rarity::Worn`]);
//! now and then it is a proper find, rolled by its rank like any other.

use super::{int_in, pick, pick_craft, Item, ItemSpec, RARITIES};
use crate::data::{Rank, Rarity};
use crate::load::{LoadError, Rules};
use crate::rng::Rng;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Arms {
    pub note: String,
    /// Of what a kind that carries its weapons would drop, this share is the
    /// weapon in its hand.
    pub share: f32,
    /// What a kind of fighter carries.
    pub kins: BTreeMap<String, Kin>,
    /// Bestiary creature or boss → its kin, or the one weapon (item base) it
    /// is never without.
    pub creatures: BTreeMap<String, String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kin {
    /// How many of them have a weapon at all; the others fight with bare hands.
    pub armed: f32,
    /// Item bases by weight. None (and `armed` 0) for those whose tool is part of their body:
    /// it stays in their hand, whatever their trade would carry.
    pub bases: BTreeMap<String, f32>,
}

impl Rules {
    /// The item bases `creature` may carry; empty when what it holds, if
    /// anything, is part of its body.
    pub fn arms_of(&self, creature: &str) -> Vec<&str> {
        let arms = &self.loot.arms;
        match arms.creatures.get(creature) {
            None => self.trade_of(creature).and_then(|t| t.arms.as_deref()).into_iter().collect(),
            Some(id) => match arms.kins.get(id) {
                Some(kin) => kin.bases.keys().map(String::as_str).collect(),
                None => vec![id],
            },
        }
    }

    pub(super) fn carried_weapon(
        &self,
        creature: &str,
        level: u32,
        rank: Rank,
        seed: u64,
    ) -> Result<Option<Item>, LoadError> {
        let arms = &self.loot.arms;
        let of_trade = || self.trade_of(creature).and_then(|t| t.arms.as_ref());
        let Some(id) = arms.creatures.get(creature).or_else(of_trade) else {
            return Ok(None);
        };
        let mut rng = Rng::new(crate::rng::mix64(seed ^ 0x4152_4D53));
        let base = match arms.kins.get(id) {
            Some(kin) if !rng.chance(kin.armed) => return Ok(None),
            Some(kin) => {
                let bases: Vec<(&str, f32)> =
                    kin.bases.iter().map(|(b, w)| (b.as_str(), *w)).collect();
                bases[pick(&mut rng, &bases).unwrap_or(0)].0
            }
            None => id,
        };
        let ctx = self.drop_context(creature, level, false)?;
        let rl = &self.loot.ranks[&rank];
        let family = &self.loot.mob_families[&ctx.family];
        let find = self.equipment_roll(family, rl, level, false).chance * arms.share;
        // Whoever leads the others takes the good ones.
        let plain = if rank > Rank::Standard { Rarity::Common } else { Rarity::Worn };
        let found = rng.chance(find);
        let rarity = if !found {
            plain
        } else if level <= self.items.mundane.max_mob_level {
            Rarity::Common
        } else {
            let odds: Vec<(Rarity, f32)> = RARITIES.iter().map(|r| (*r, rl.rarity[r])).collect();
            odds[pick(&mut rng, &odds).unwrap_or(0)].0
        };
        let craft = found.then(|| pick_craft(&mut rng, &rl.craft));
        let spread = int_in(&mut rng, self.items.ilvl_roll[0], self.items.ilvl_roll[1]);
        let ilvl = (level as i32 + self.items.rarities[&rarity].ilvl_offset + spread)
            .clamp(1, self.items.ilvl_max as i32) as u32;
        let spec = ItemSpec {
            base: base.to_string(),
            rarity,
            ilvl,
            region: ctx.region,
            lineage: ctx.lineage,
            quality: None,
            crafted: false,
            craft,
            class: None,
        };
        self.build_item(&spec, rng.next_u64()).map(Some)
    }

    pub(crate) fn validate_arms(&self) -> Result<(), LoadError> {
        let arms = &self.loot.arms;
        let err = |m: String| Err(LoadError(format!("loot.json arms: {m}")));
        if !(0.0..=1.0).contains(&arms.share) {
            return err(format!("share {} must be 0 to 1", arms.share));
        }
        let weapon = |id: &str| self.base(id).is_ok_and(|b| b.weapon.is_some());
        for (id, kin) in &arms.kins {
            // (Nobody of a kin that is never armed needs a base: what they hold is part of them.)
            if !(0.0..=1.0).contains(&kin.armed) || kin.bases.is_empty() != (kin.armed == 0.0) || weapon(id) {
                return err(format!("kin `{id}` needs armed in 0..1, bases unless armed is 0, and a name that is no weapon's"));
            }
            for (base, w) in &kin.bases {
                if !weapon(base) || !(w.is_finite() && *w > 0.0) {
                    return err(format!("kin `{id}`: `{base}` must be a weapon with a weight above 0"));
                }
            }
        }
        for (creature, id) in &arms.creatures {
            if self.creature(creature).is_err() && self.boss(creature).is_err() {
                return err(format!("unknown creature `{creature}`"));
            }
            if !arms.kins.contains_key(id) && !weapon(id) {
                return err(format!("{creature}: `{id}` is neither a kin nor a weapon"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::data::{Rank, Rarity};
    use crate::loot::{DropShare, LootSource};
    use crate::Rules;

    fn carried(r: &Rules, creature: &str, level: u32, rank: Rank, seed: u64) -> Option<crate::Item> {
        let from = LootSource::Carried { creature, level, rank };
        let items = r.loot(&from, seed).unwrap().items;
        assert!(items.len() < 2);
        items.into_iter().next()
    }

    #[test]
    fn most_carry_worn_weapons_and_higher_levels_carry_better_ones() {
        let r = crate::test_rules();
        let many = |level| -> Vec<Option<crate::Item>> {
            (0..300).map(|s| carried(&r, "roadside_skeleton", level, Rank::Standard, s)).collect()
        };
        let (low, high) = (many(4), many(24));
        for mobs in [&low, &high] {
            let armed: Vec<_> = mobs.iter().flatten().collect();
            assert!((150..300).contains(&armed.len()), "{} of 300 armed", armed.len());
            let worn = armed.iter().filter(|i| i.rarity == Rarity::Worn).count();
            assert!(worn * 10 > armed.len() * 8 && worn < armed.len(), "{worn} of {}", armed.len());
            assert!(armed.iter().all(|i| i.rarity > Rarity::Worn || i.stats.is_empty()));
        }
        assert!(low.iter().flatten().any(|i| i.name.starts_with("Rusty ")));
        assert!(high.iter().flatten().any(|i| i.name.starts_with("Notched Steel ")));
        let dps = |v: &[Option<crate::Item>]| -> f32 {
            let d: Vec<f32> = v.iter().flatten().map(|i| i.weapon.as_ref().unwrap().dps).collect();
            d.iter().sum::<f32>() / d.len() as f32
        };
        assert!(dps(&high) > 1.5 * dps(&low), "{} {}", dps(&high), dps(&low));
        // A leader never shows up with rust, and a beast with nothing at all.
        for s in 0..60 {
            assert!(carried(&r, "roadside_skeleton", 9, Rank::Veteran, s).is_none_or(|i| i.rarity > Rarity::Worn));
            assert_eq!(carried(&r, "mill_rat", 3, Rank::Standard, s), None);
            // Nor one whose candle staff is made with its body, though its trade has a staff.
            assert_eq!(carried(&r, "pyre_mourner", 27, Rank::Standard, s), None);
        }
    }

    #[test]
    fn the_weapon_in_its_hand_always_lies_in_its_loot() {
        let r = crate::test_rules();
        let mut ctx = r.drop_context("goblin_scavenger", 6, false).unwrap();
        for seed in 0..80 {
            ctx.carried = carried(&r, "goblin_scavenger", 6, Rank::Standard, seed);
            for share in [DropShare::Both, DropShare::OrdinaryOnly] {
                ctx.share = share;
                let drop = r.loot(&LootSource::Kill(&ctx), seed ^ 99).unwrap();
                if let Some(w) = &ctx.carried {
                    assert!(drop.items.contains(w));
                }
            }
        }
    }
}
