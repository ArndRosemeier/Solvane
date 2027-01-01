//! The one assembler: every item's numbers are made here and nowhere else.
//! What the thing is (its base), how well it is made ([`Craft`]) and what its
//! magic does are three separate things (Arnd, 2027-01-01): a plain piece has
//! damage or armour, a magic one raises ONE thing a bonus, and an enchantment
//! is there from Exquisite up, always.

use super::*;
use crate::load::err;

/// One bonus of an item: the affix (or `named`) it comes from, and the one stat it raises.
type Bonus = (String, ItemStat);

/// A bonus whose line would pass the stat's cap by more than this is not offered.
const OVER_CAP: f32 = 1.25;

impl Rules {
    /// A named item (boss reward or relic stage): everything but its enchantment's luck is fixed.
    pub(super) fn roll_seeded(&self, id: &str, seed: u64) -> Result<Item, LoadError> {
        let sd = self
            .loot
            .seeded_items
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| LoadError(format!("unknown seeded item `{id}`")))?;
        let spec = ItemSpec {
            base: sd.base.clone(),
            rarity: sd.rarity,
            ilvl: sd.ilvl,
            region: None,
            lineage: None,
            quality: Some(1.0),
            crafted: false,
            craft: None,
            class: None,
        };
        self.assemble(&spec, seed, Some(sd))
    }

    /// Builds the item `spec` describes. The only place item numbers are made;
    /// private to the loot module, so every item comes through [`Rules::loot`].
    pub(super) fn build_item(&self, spec: &ItemSpec, seed: u64) -> Result<Item, LoadError> {
        self.assemble(spec, seed, None)
    }

    fn assemble(&self, spec: &ItemSpec, seed: u64, named: Option<&SeededDef>) -> Result<Item, LoadError> {
        let rng = &mut Rng::new(seed);
        let b = self.base(&spec.base)?;
        if named.is_none() && self.plain_on(b, spec.rarity) != spec.rarity {
            return err(format!("a plain {} would do nothing: it is always magic (Rules::plain_on)", b.id));
        }
        let r = &self.items.rarities[&spec.rarity];
        let tier = self.tier_for(spec.ilvl);
        let region = self.region(&spec.region)?;
        let lineage = self.region(&spec.lineage)?;
        let biases: Vec<&RegionDef> = region.into_iter().chain(lineage).collect();
        let q = &self.items.quality;
        let quality = match spec.quality {
            Some(v) => v,
            None if spec.crafted => uniform(rng, q.crafted),
            None => uniform(rng, q.drop),
        };
        // Only a plain piece is made this way or that; a magic one as its rarity says.
        let craft = spec.craft.filter(|_| spec.rarity == Rarity::Common).unwrap_or(r.craft);
        let budget = self.item_budget(spec.ilvl, spec.rarity, self.items.slots[&b.slot].budget) * quality;
        let material = match named {
            Some(s) => s.material.clone(),
            None => material_of(b.material, tier, spec.rarity, &biases, rng),
        };
        let bonuses: Vec<Bonus> = match named {
            Some(s) => s.raises.iter().map(|stat| ("named".into(), *stat)).collect(),
            None if budget > 0.0 => self.roll_affixes(spec, b, budget, &biases, rng)?,
            None => vec![],
        };
        let lines = self.bonus_lines(&bonuses, budget, tier, rng);
        let aspect = match named {
            Some(s) => s.signature.clone(),
            None if r.enchanted => self.pick_aspect(b, &biases, rng),
            None => None,
        };
        let name = match named {
            Some(s) => s.name.clone(),
            None => self.item_name(b, craft, &material, &bonuses),
        };
        let mult = self.craft_mult(craft);
        let (armor, block) = self.base_armor(b, spec.ilvl, tier);
        let stats = line_stats(&lines);
        let light = b.light.as_ref().map_or(0.0, |l| (l.radius * mult * 10.0).round() / 10.0);
        let value = self.item_value(spec.ilvl, spec.rarity) as f64;
        let plain_value = if spec.rarity == Rarity::Common { self.items.crafts.of(craft).value } else { 1.0 };
        Ok(Item {
            seed,
            name,
            base: b.id.clone(),
            slot: b.slot,
            rarity: spec.rarity,
            craft,
            ilvl: spec.ilvl,
            required_level: self.required_level(spec.ilvl),
            material,
            // (A well made plain blade is silvered too.)
            magic: tier.magic || (spec.ilvl >= 15 && (spec.rarity > Rarity::Common || craft >= Craft::Fine)),
            quality: (quality * 1000.0).round() / 1000.0,
            budget,
            armor: (armor * mult).round(),
            block: block * mult,
            light_radius: light + stats.get(&ItemStat::LightRadiusM).copied().unwrap_or(0.0),
            weapon: self.weapon_stats(b, spec.ilvl, tier, mult * quality)?,
            stats,
            affixes: (bonuses.iter().filter(|_| named.is_none())).map(|(id, _)| id.clone()).collect(),
            lines,
            aspect,
            socket: r.socket,
            tempering: r.tempering + if spec.crafted { q.crafted_extra_tempering } else { 0 },
            weight: b.weight,
            value: (value * f64::from(plain_value)).round().max(1.0) as u64,
            seeded: named.map(|s| s.id.clone()),
            conjured: false,
        })
    }

    /// Armour and block of an ordinary piece of `b`.
    fn base_armor(&self, b: &BaseDef, ilvl: u32, tier: &TierDef) -> (f32, f32) {
        let of = |weight: &str, share: f32| {
            self.armor_for(self.combat.armor_weights[weight], ilvl as f32) * share * (1.0 + tier.bonus.armor_pct)
        };
        match (&b.shield, b.armor_weight) {
            (Some(sh), _) => (of("plate", sh.armor), sh.block),
            (None, Some(w)) => (of(w.key(), self.items.slots[&b.slot].armor), 0.0),
            (None, None) if b.armor > 0.0 => (of("plate", b.armor), 0.0),
            (None, None) => (0.0, 0.0),
        }
    }

    fn weapon_stats(&self, b: &BaseDef, ilvl: u32, tier: &TierDef, mult: f32) -> Result<Option<WeaponStats>, LoadError> {
        let Some(w) = &b.weapon else { return Ok(None) };
        let hand = (self.items.hand.get(&w.hand))
            .ok_or_else(|| LoadError(format!("items.json: hand has no `{}`", w.hand)))?;
        let dps = self.items.weapon_dps.at(ilvl as f32) * hand * (1.0 + tier.bonus.weapon_pct) * mult;
        let avg = dps * w.delay;
        let s = self.items.hit_spread;
        Ok(Some(WeaponStats {
            dps: (dps * 10.0).round() / 10.0,
            delay: w.delay,
            min: (avg * (1.0 - s)).round(),
            max: (avg * (1.0 + s)).round(),
            damage_type: w.damage_type,
        }))
    }

    /// The lines of `bonuses`, which share the budget about evenly: one stat each, rounded and capped.
    fn bonus_lines(&self, bonuses: &[Bonus], budget: f32, tier: &TierDef, rng: &mut Rng) -> Vec<Line> {
        let weights: Vec<f32> = match bonuses.len() {
            1 => vec![1.0],
            n => (0..n).map(|_| 0.85 + 0.3 * rng.f32()).collect(),
        };
        let total: f32 = weights.iter().sum();
        let line = |((source, stat), w): (&Bonus, &f32)| {
            let points = budget * w / total;
            let def = &self.items.stats[stat];
            let mut v = points / def.cost;
            if stat.is_resist() {
                v *= 1.0 + tier.bonus.resist_pct;
            }
            if matches!(stat, ItemStat::CritPct | ItemStat::SpellCritPct) {
                v *= 1.0 + tier.bonus.crit_pct;
            }
            if def.cap > 0.0 {
                v = v.min(def.cap);
            }
            let m = 10f32.powi(def.decimals as i32);
            // At least the smallest step it shows: a bonus never reads 0.
            let v = ((v * m).round() / m).max(1.0 / m);
            Line { source: source.clone(), points, stats: [(*stat, v)].into() }
        };
        bonuses.iter().zip(&weights).map(line).collect()
    }

    /// Would `points` of budget make a line of `stat` worth having (`least`) and not waste
    /// them over its cap?
    pub(crate) fn line_fits(&self, stat: ItemStat, points: f32) -> bool {
        let def = &self.items.stats[&stat];
        let v = points / def.cost;
        v >= def.least && (def.cap <= 0.0 || v <= def.cap * OVER_CAP)
    }

    pub fn affix(&self, id: &str) -> Result<&AffixDef, LoadError> {
        self.loot
            .affixes
            .iter()
            .find(|a| a.id == id)
            .ok_or_else(|| LoadError(format!("unknown affix `{id}`")))
    }

    fn affix_family(&self, a: &AffixDef) -> &AffixFamily {
        self.loot
            .affix_families
            .iter()
            .find(|f| f.id == a.family)
            // Load validation: every affix names a known family.
            .unwrap_or_else(|| panic!("affix `{}` has unknown family", a.id))
    }

    fn affix_allowed(&self, a: &AffixDef, slot: Slot, ilvl: u32) -> bool {
        let slots = a.slots.as_ref().unwrap_or_else(|| &self.affix_family(a).slots);
        a.min_ilvl <= ilvl
            && slots.contains(&self.items.slots[&slot].group)
            && a.only.as_ref().is_none_or(|o| o.contains(&slot))
    }

    /// Weight factor of affix `a` on an item rolled for `class`: from `class_affix_floor`
    /// (no use to the class) to 1 (its stat is the class's own).
    pub(super) fn class_lean(&self, class: Option<&str>, a: &AffixDef) -> f32 {
        let Some(class) = class else { return 1.0 };
        let floor = self.loot.class_affix_floor;
        floor + (1.0 - floor) * self.stat_use(class, a.stat).unwrap_or(0.5)
    }

    /// The affixes of an item of `spec`'s rarity: as many prefixes and suffixes as it has, each of
    /// its own stat, none that its share of `budget` would make too small to feel or waste over a cap.
    /// `lean_share` of them begin with one its base `leans` to.
    fn roll_affixes(
        &self,
        spec: &ItemSpec,
        base: &BaseDef,
        budget: f32,
        biases: &[&RegionDef],
        rng: &mut Rng,
    ) -> Result<Vec<Bonus>, LoadError> {
        let options = &self.items.rarities[&spec.rarity].affixes;
        let [pre, suf] = options[(rng.next_u64() % options.len() as u64) as usize];
        let points = budget / (pre + suf).max(1) as f32;
        let weight = |a: &AffixDef| {
            let by = |bias: &&RegionDef| {
                [&a.family, &a.id].into_iter().filter_map(|k| bias.affix_mult.get(k)).product::<f32>()
            };
            a.weight * self.class_lean(spec.class.as_deref(), a) * biases.iter().map(by).product::<f32>()
        };
        let offered = |wanted: &dyn Fn(&AffixDef) -> bool| -> Vec<(&AffixDef, f32)> {
            let fits = |a: &&AffixDef| {
                wanted(a) && self.affix_allowed(a, base.slot, spec.ilvl) && self.line_fits(a.stat, points)
            };
            self.loot.affixes.iter().filter(fits).map(|a| (a, weight(a))).collect()
        };
        let mut kinds: Vec<AffixKind> = vec![AffixKind::Prefix; pre as usize];
        kinds.extend(vec![AffixKind::Suffix; suf as usize]);
        let mut out: Vec<Bonus> = vec![];
        if !kinds.is_empty() && !base.leans.is_empty() && rng.chance(self.items.lean_share) {
            let opts = offered(&|a| base.leans.contains(&a.stat));
            if let Some(i) = pick(rng, &opts) {
                let first = opts[i].0;
                // It takes the place of its own kind, or the only one there is.
                let kind = self.affix_family(first).kind;
                kinds.remove(kinds.iter().position(|k| *k == kind).unwrap_or(0));
                out.push((first.id.clone(), first.stat));
            }
        }
        for kind in kinds {
            let opts = offered(&|a| self.affix_family(a).kind == kind && out.iter().all(|(_, s)| *s != a.stat));
            let Some(i) = pick(rng, &opts) else {
                return err(format!("loot.json: no {kind:?} fits a {:?} {} of item level {}", spec.rarity, base.id, spec.ilvl));
            };
            out.push((opts[i].0.id.clone(), opts[i].0.stat));
        }
        Ok(out)
    }

    fn pick_aspect(&self, base: &BaseDef, biases: &[&RegionDef], rng: &mut Rng) -> Option<String> {
        let opts: Vec<(&AspectDef, f32)> = self
            .loot
            .aspects
            .iter()
            .filter(|a| !a.signature && self.aspect_allowed(a, base))
            .map(|a| (a, a.weight * a.regional_weight(biases)))
            .collect();
        pick(rng, &opts).map(|i| opts[i].0.id.clone())
    }

    /// 06 §3.6 grammar (as settled in systems/LOOT.md): `[Prefix] [Material] [Base] [of Suffix]`,
    /// plain ones `[Craft] [Material] [Base]`. An enchantment shows as a badge, not in the name.
    fn item_name(&self, b: &BaseDef, craft: Craft, material: &str, bonuses: &[Bonus]) -> String {
        let named = |kind: AffixKind| {
            bonuses
                .iter()
                .filter_map(|(id, _)| self.affix(id).ok())
                .find(|a| self.affix_family(a).kind == kind)
                .map_or("", |a| a.name.as_str())
        };
        let first = if bonuses.is_empty() { self.items.crafts.of(craft).name.as_str() } else { named(AffixKind::Prefix) };
        let parts = [first, material, &b.name, named(AffixKind::Suffix)];
        parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
    }
}

/// What all lines give together (no two of an item raise the same stat).
fn line_stats(lines: &[Line]) -> BTreeMap<ItemStat, f32> {
    lines.iter().flat_map(|l| l.stats.iter().map(|(s, v)| (*s, *v))).collect()
}
