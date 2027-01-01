//! Discovery chests: always something good (Arnd, 2027-01-01), by odds of their own
//! (`loot.json` → `treasure`). In an enchanted find the enchantment is chosen first,
//! so that adding more sword models does not dilute boots.
use super::*;
use crate::load::err;

impl AspectDef {
    pub(super) fn regional_weight(&self, biases: &[&RegionDef]) -> f32 {
        biases
            .iter()
            .map(|bias| {
                self.tags
                    .iter()
                    .filter_map(|t| bias.aspect_mult.get(t))
                    .fold(1.0f32, |m, v| m.max(*v))
            })
            .product()
    }
}

impl Rules {
    pub(crate) fn aspect_allowed(&self, a: &AspectDef, base: &BaseDef) -> bool {
        a.slots
            .as_ref()
            .is_none_or(|groups| groups.contains(&self.items.slots[&base.slot].group))
            && a.only
                .as_ref()
                .is_none_or(|slots| slots.contains(&base.slot))
            && a.kinds
                .as_ref()
                .is_none_or(|kinds| kinds.contains(&base.kind))
    }

    pub(crate) fn validate_aspect(&self, a: &AspectDef) -> Result<(), LoadError> {
        let what = format!("loot.json aspect `{}`", a.id);
        let matches = |base: &&BaseDef| (base.drops || a.signature) && self.aspect_allowed(a, base);
        let bases: Vec<_> = self.items.bases.iter().filter(matches).collect();
        if bases.is_empty()
            || a.only
                .iter()
                .flatten()
                .any(|s| !bases.iter().any(|b| b.slot == *s))
            || a.kinds
                .iter()
                .flatten()
                .any(|k| !bases.iter().any(|b| b.kind == *k))
        {
            return err(format!("{what}: no matching base for a slot or kind"));
        }
        if !a.weight.is_finite() || a.weight <= 0. || a.description.trim().is_empty() {
            return err(format!("{what}: needs a positive weight and a description for the player"));
        }
        if a.motion.is_none()
            && a.disguise.is_none()
            && a.status.procs.is_empty()
            && a.status.periodic.is_none()
            && a.status.mods.is_empty()
            && a.status.tags.len() < 2
        {
            return err(format!("{what}: must grant a magical benefit"));
        }
        if let Some(m) = a.motion {
            if bases.iter().any(|b| b.slot != Slot::Feet)
                || ![m.run_multiplier, m.jump_multiplier]
                    .iter()
                    .all(|n| n.is_finite() && *n > 0.)
            {
                return err(format!(
                    "{what}: motion needs footwear and positive finite multipliers"
                ));
            }
        }
        if let Some(race) = &a.disguise {
            self.race(race)?;
        }
        Ok(())
    }

    /// Whatever drops can be enchanted, and a named item's own enchantment is on that item
    /// alone (Arnd, 2027-01-01).
    pub(crate) fn validate_enchantments(&self) -> Result<(), LoadError> {
        for b in self.items.bases.iter().filter(|b| b.drops) {
            if !self.loot.aspects.iter().any(|a| !a.signature && self.aspect_allowed(a, b)) {
                return err(format!("loot.json: no enchantment fits base `{}`", b.id));
            }
        }
        for a in self.loot.aspects.iter().filter(|a| a.signature) {
            let on = self.loot.seeded_items.iter().filter(|s| s.signature.as_ref() == Some(&a.id)).count();
            if on != 1 {
                return err(format!("loot.json aspect `{}`: a signature is on one named item, this one on {on}", a.id));
            }
        }
        Ok(())
    }

    /// The caller supplies the site's stable seed and local level. `great`: the chest at
    /// a dungeon's end. An unknown region gets neutral weights.
    pub(super) fn treasure_gear(&self, level: u32, seed: u64, region: &str, great: bool) -> Result<Item, LoadError> {
        let region = (self.loot.regions.iter()).find(|r| r.id == region && r.kind == "region");
        let mut rng = Rng::new(seed);
        let odds = if great { &self.loot.treasure.great } else { &self.loot.treasure.chest };
        let (rarity, craft) = pick_good(&mut rng, odds);
        let aspect = match self.items.rarities[&rarity].enchanted {
            true => Some(self.treasure_aspect(region, &mut rng)?),
            false => None,
        };
        let bases: Vec<_> = (self.items.bases.iter())
            .filter(|b| b.drops && aspect.is_none_or(|a| self.aspect_allowed(a, b)))
            .collect();
        let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
        let spec = ItemSpec {
            base: base.id.clone(),
            rarity: self.plain_on(base, rarity),
            ilvl: level.clamp(1, self.items.ilvl_max),
            region: region.map(|r| r.id.clone()),
            lineage: None,
            quality: None,
            crafted: false,
            craft: Some(craft),
            class: None,
        };
        // Made like any other item; only the chosen enchantment replaces the usual one.
        let mut item = self.build_item(&spec, rng.next_u64())?;
        if let Some(a) = aspect {
            item.aspect = Some(a.id.clone());
        }
        Ok(item)
    }

    fn treasure_aspect(&self, region: Option<&RegionDef>, rng: &mut Rng) -> Result<&AspectDef, LoadError> {
        let aspects: Vec<_> = (self.loot.aspects.iter())
            .filter(|a| !a.signature)
            .map(|a| (a, a.weight * a.regional_weight(region.as_slice())))
            .collect();
        let i = pick(rng, &aspects).ok_or_else(|| LoadError("no treasure aspect can drop".into()))?;
        Ok(aspects[i].0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn a_great_chest_is_enchanted_at_level_one_and_respects_each_exact_slot() {
        let r = crate::test_rules();
        let mut found = BTreeSet::new();
        for seed in 0..96 {
            let item = r.treasure_gear(1, seed, "veridia", true).unwrap();
            assert_eq!(item, r.treasure_gear(1, seed, "veridia", true).unwrap());
            assert!(item.rarity >= Rarity::Exquisite);
            assert_eq!(item.required_level, 1);
            let a = r.item_aspect(&item).unwrap();
            assert!(!a.signature);
            found.insert(a.id.as_str());
            match a.id.as_str() {
                "springheel" | "emberstride" => assert_eq!(item.slot, Slot::Feet),
                "halfling_disguise" => assert_eq!(item.slot, Slot::Ring),
                "cinderward" => assert!(r.base(&item.base).unwrap().shield.is_some()),
                "treasure_seeker" => assert!(item.weapon.is_some()),
                _ => {}
            }
        }
        assert!(found.contains("springheel") && found.contains("emberstride"));
        assert!(found.contains("halfling_disguise") && found.contains("treasure_seeker"));
        // Any other chest: always something good, enchanted about one time in five.
        let chests: Vec<Item> = (0..300).map(|s| r.treasure_gear(9, s, "veridia", false).unwrap()).collect();
        assert!(chests.iter().all(|i| i.good()));
        let enchanted = chests.iter().filter(|i| r.item_aspect(i).is_some()).count();
        assert!((40..80).contains(&enchanted), "{enchanted} of 300");
        let mut illegal = r.treasure_gear(50, 42, "unmapped-region", true).unwrap();
        illegal.slot = Slot::OffHand;
        illegal.base = "hand_torch".into();
        illegal.aspect = Some("cinderward".into());
        assert!(r.item_aspect(&illegal).is_none());
    }

    #[test]
    fn malformed_treasure_or_empty_effect_chains_are_rejected() {
        let r = crate::test_rules();
        let mut a = r
            .loot
            .aspects
            .iter()
            .find(|a| a.id == "springheel")
            .unwrap()
            .clone();
        a.only = Some(vec![Slot::Feet, Slot::Head]);
        assert!(r.validate_aspect(&a).is_err());
        a.only = Some(vec![Slot::Feet]);
        a.motion = None;
        assert!(r.validate_aspect(&a).is_err());
        assert!(
            serde_json::from_str::<crate::data::Proc>(r#"{"trigger":"on_hit","effects":[]}"#)
                .is_err()
        );
    }
}
