//! Discovery chests reserve an enchanted item independently of kill tables.
//! Select the aspect first so adding more sword models does not dilute boots.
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
        if let Some(weight) = a.treasure_weight {
            if a.signature || !weight.is_finite() || weight <= 0. {
                return err(format!(
                    "{what}: treasure needs positive weight and no signature"
                ));
            }
            if a.motion.is_none()
                && a.disguise.is_none()
                && a.status.procs.is_empty()
                && a.status.periodic.is_none()
                && a.status.mods.is_empty()
            {
                return err(format!("{what}: treasure must grant a magical benefit"));
            }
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

    pub(crate) fn validate_treasure(&self) -> Result<(), LoadError> {
        let rarities = &self.loot.treasure_rarity;
        if rarities.is_empty()
            || rarities.contains_key(&Rarity::Common)
            || !rarities.values().all(|w| w.is_finite() && *w > 0.)
        {
            return err("loot.json treasure_rarity needs positive weights at Uncommon or better");
        }
        if !self
            .loot
            .aspects
            .iter()
            .any(|a| a.treasure_weight.is_some())
        {
            return err("loot.json needs at least one treasure aspect");
        }
        Ok(())
    }

    /// The caller supplies the site's stable seed and local level. An unknown
    /// region gets neutral weights. The validated pool always has a legal base.
    pub(super) fn treasure_gear(
        &self,
        level: u32,
        seed: u64,
        region: &str,
    ) -> Result<Item, LoadError> {
        let region = self
            .loot
            .regions
            .iter()
            .find(|r| r.id == region && r.kind == "region");
        let mut rng = Rng::new(seed);
        let aspects: Vec<_> = self
            .loot
            .aspects
            .iter()
            .filter_map(|a| {
                let weight = a.treasure_weight?;
                Some((a, weight * a.regional_weight(region.as_slice())))
            })
            .collect();
        let ai = pick(&mut rng, &aspects)
            .ok_or_else(|| LoadError("no treasure aspect can drop".into()))?;
        let aspect = aspects[ai].0;
        let bases: Vec<_> = self
            .items
            .bases
            .iter()
            .filter(|b| b.drops && self.aspect_allowed(aspect, b))
            .collect();
        let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
        let rarity: Vec<_> = self
            .loot
            .treasure_rarity
            .iter()
            .map(|(&r, &w)| (r, w))
            .collect();
        let ri = pick(&mut rng, &rarity)
            .ok_or_else(|| LoadError("no treasure rarity can drop".into()))?;
        let spec = ItemSpec {
            base: base.id.clone(),
            rarity: rarity[ri].0,
            ilvl: level.clamp(1, self.items.ilvl_max),
            region: region.map(|r| r.id.clone()),
            lineage: None,
            quality: None,
            crafted: false,
            class: None,
        };
        // Same budget, materials, Magic/Silver threshold and affixes as any
        // other item. Only the reserved enchantment replaces the usual roll.
        let mut item = self.build_item(&spec, rng.next_u64())?;
        item.aspect = Some(aspect.id.clone());
        Ok(item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn treasure_is_enchanted_at_level_one_and_respects_each_exact_slot() {
        let r = Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../data")).unwrap();
        let mut found = BTreeSet::new();
        for seed in 0..96 {
            let item = r.treasure_gear(1, seed, "veridia").unwrap();
            assert_eq!(item, r.treasure_gear(1, seed, "veridia").unwrap());
            assert_ne!(item.rarity, Rarity::Common);
            assert_eq!(item.required_level, 1);
            let a = r.item_aspect(&item).unwrap();
            assert!(a.treasure_weight.is_some());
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
        let mut illegal = r.treasure_gear(50, 42, "unmapped-region").unwrap();
        illegal.slot = Slot::OffHand;
        illegal.base = "hand_torch".into();
        illegal.aspect = Some("cinderward".into());
        assert!(r.item_aspect(&illegal).is_none());
    }

    #[test]
    fn malformed_treasure_or_empty_effect_chains_are_rejected() {
        let r = Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../data")).unwrap();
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
