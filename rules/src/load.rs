//! Loading and validating `data/`. Every failure is a loud error naming the
//! file and what is wrong; nothing falls back to a default.

use crate::data::*;
use crate::items::{ItemsFile, LootFile, ALL_SLOTS};
use crate::world_rules::{Ai, Death, Economy, PriceLevel, Quests, Session};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct LoadError(pub String);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LoadError {}

fn err<T>(msg: impl Into<String>) -> Result<T, LoadError> {
    Err(LoadError(msg.into()))
}

/// All rules, loaded once. Read-only after `Rules::load`.
#[derive(Debug, Clone)]
pub struct Rules {
    pub progression: Progression,
    pub combat: Combat,
    pub classes: BTreeMap<String, ClassDef>,
    pub races: BTreeMap<String, RaceDef>,
    pub mobs: MobsFile,
    pub items: ItemsFile,
    pub loot: LootFile,
    pub economy: Economy,
    pub death: Death,
    pub ai: Ai,
    pub quests: Quests,
    pub session: Session,
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, LoadError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| LoadError(format!("{}: cannot read: {e}", path.display())))?;
    serde_json::from_str(&text).map_err(|e| LoadError(format!("{}: {e}", path.display())))
}

impl Rules {
    /// Loads every rules file in `dir` (`combat`, `progression`, `races`,
    /// `mobs`, `items`, `loot`, `economy`, `death`, `ai`, `quests`, `session`
    /// and `classes/*.json`), then validates cross-references.
    pub fn load(dir: impl AsRef<Path>) -> Result<Rules, LoadError> {
        let dir = dir.as_ref();
        let combat: Combat = read_json(&dir.join("combat.json"))?;
        let progression: Progression = read_json(&dir.join("progression.json"))?;
        let race_list: Vec<RaceDef> = read_json(&dir.join("races.json"))?;
        let mobs: MobsFile = read_json(&dir.join("mobs.json"))?;
        let items: ItemsFile = read_json(&dir.join("items.json"))?;
        let loot: LootFile = read_json(&dir.join("loot.json"))?;
        let economy: Economy = read_json(&dir.join("economy.json"))?;
        let death: Death = read_json(&dir.join("death.json"))?;
        let ai: Ai = read_json(&dir.join("ai.json"))?;
        let quests: Quests = read_json(&dir.join("quests.json"))?;
        let session: Session = read_json(&dir.join("session.json"))?;

        let class_dir = dir.join("classes");
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&class_dir)
            .map_err(|e| LoadError(format!("{}: cannot list: {e}", class_dir.display())))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        paths.sort();
        if paths.is_empty() {
            return err(format!("{}: no class files", class_dir.display()));
        }
        let mut classes = BTreeMap::new();
        for p in &paths {
            let c: ClassDef = read_json(p)?;
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            if c.id != stem {
                return err(format!(
                    "{}: class id `{}` must match the file name",
                    p.display(),
                    c.id
                ));
            }
            classes.insert(c.id.clone(), c);
        }
        let mut races = BTreeMap::new();
        for r in race_list {
            if races.insert(r.id.clone(), r.clone()).is_some() {
                return err(format!("races.json: duplicate race `{}`", r.id));
            }
        }
        let rules = Rules {
            progression,
            combat,
            classes,
            races,
            mobs,
            items,
            loot,
            economy,
            death,
            ai,
            quests,
            session,
        };
        rules.validate()?;
        rules.validate_items()?;
        rules.validate_world()?;
        Ok(rules)
    }

    fn validate(&self) -> Result<(), LoadError> {
        let c = &self.combat;
        // The level-delta table covers −8..=8 with no gaps.
        let deltas: Vec<i32> = c.level_delta.iter().map(|r| r.delta).collect();
        if deltas != (-8..=8).collect::<Vec<_>>() {
            return err(format!(
                "combat.json: level_delta must list deltas −8..=8 in order, got {deltas:?}"
            ));
        }
        for dt in ALL_DAMAGE_TYPES {
            if !c.damage_types.contains_key(&dt) {
                return err(format!("combat.json: damage_types has no entry for {dt:?}"));
            }
        }
        for w in ["cloth", "leather", "chain", "plate"] {
            let Some(m) = c.armor_weights.get(w) else {
                return err(format!("combat.json: armor_weights has no `{w}`"));
            };
            if !(0.0..0.95).contains(m) {
                return err(format!(
                    "combat.json: armor_weights.{w} = {m} must be a mitigation fraction below 0.95"
                ));
            }
        }
        for rank in [
            Rank::Minion,
            Rank::Standard,
            Rank::Veteran,
            Rank::Boss,
            Rank::Sovereign,
        ] {
            if !self.mobs.ranks.contains_key(&rank) {
                return err(format!("mobs.json: ranks has no {rank:?}"));
            }
        }
        let pr = &self.progression;
        for l in 1..pr.level_cap {
            if pr.kill_xp.at(l as f32) <= 0.0 || pr.kills_per_level.at(l as f32) <= 0.0 {
                return err(format!(
                    "progression.json: kill_xp and kills_per_level must be positive at level {l}"
                ));
            }
        }
        if !c.difficulty.contains_key("normal") {
            return err("combat.json: difficulty needs `normal`");
        }

        let pet_ids: BTreeSet<&str> = self.mobs.pets.iter().map(|p| p.id.as_str()).collect();
        let mut fam_ids = BTreeSet::new();
        for f in &self.mobs.families {
            if !fam_ids.insert(f.id.as_str()) {
                return err(format!("mobs.json: duplicate family `{}`", f.id));
            }
            check_kit(
                &format!("mobs.json family `{}`", f.id),
                &f.abilities,
                &f.rotation,
                &pet_ids,
            )?;
        }
        for p in &self.mobs.pets {
            check_kit(
                &format!("mobs.json pet `{}`", p.id),
                &p.abilities,
                &p.rotation,
                &pet_ids,
            )?;
        }
        for (id, cl) in &self.classes {
            let what = format!("classes/{id}.json");
            let wsum: f32 = cl.gear_weights.values().sum();
            if (wsum - 1.0).abs() > 0.01 {
                return err(format!("{what}: gear_weights add up to {wsum}, not 1"));
            }
            for a in ATTRS {
                if !cl.attributes.contains_key(&a) || !cl.attribute_growth.contains_key(&a) {
                    return err(format!(
                        "{what}: attributes and attribute_growth need {a:?}"
                    ));
                }
            }
            check_kit(&what, &cl.abilities, &cl.rotation, &pet_ids)?;
            let pools: BTreeSet<Resource> = cl.pools.iter().map(|p| p.resource).collect();
            for ab in &cl.abilities {
                for cost in &ab.costs {
                    if cost.resource != Resource::Hp && !pools.contains(&cost.resource) {
                        return err(format!(
                            "{what}: ability `{}` costs {:?}, which the class has no pool for",
                            ab.id, cost.resource
                        ));
                    }
                }
            }
        }
        for r in self.races.values() {
            for a in ATTRS {
                if !r.attributes.contains_key(&a) {
                    return err(format!("races.json: race `{}` needs attribute {a:?}", r.id));
                }
            }
        }
        Ok(())
    }

    fn validate_items(&self) -> Result<(), LoadError> {
        let it = &self.items;
        let lt = &self.loot;
        let rar = [
            Rarity::Common,
            Rarity::Uncommon,
            Rarity::Rare,
            Rarity::Exquisite,
            Rarity::Mythic,
        ];
        for r in rar {
            let Some(d) = it.rarities.get(&r) else {
                return err(format!("items.json: rarities has no {r:?}"));
            };
            if d.affixes.is_empty() || !(0.0..=1.0).contains(&d.implicit_share) {
                return err(format!(
                    "items.json: rarity {r:?} needs affix options and an implicit_share in 0..1"
                ));
            }
            if d.minor_share > d.implicit_share {
                return err(format!(
                    "items.json: rarity {r:?} minor_share is larger than implicit_share"
                ));
            }
            for (name, m) in [
                ("tack.speed_pct", it.tack.speed_pct.contains_key(&r)),
                ("tack.bag_slots", it.tack.bag_slots.contains_key(&r)),
            ] {
                if !m {
                    return err(format!("items.json: {name} has no {r:?}"));
                }
            }
        }
        for s in ALL_SLOTS {
            if !it.slots.contains_key(&s) {
                return err(format!("items.json: slots has no {s:?}"));
            }
        }
        let armor_sum: f32 = it.slots.values().map(|d| d.armor).sum();
        if (armor_sum - 1.0).abs() > 0.001 {
            return err(format!(
                "items.json: slot armor shares add up to {armor_sum}, not 1"
            ));
        }
        // Tiers cover 1..=ilvl_max in order.
        let mut next = 1;
        for t in &it.tiers {
            if t.ilvl[0] != next || t.ilvl[1] < t.ilvl[0] {
                return err(format!(
                    "items.json: tier {} starts at iLvl {} but must start at {next}",
                    t.tier, t.ilvl[0]
                ));
            }
            next = t.ilvl[1] + 1;
        }
        if next != it.ilvl_max + 1 {
            return err(format!(
                "items.json: tiers end at iLvl {}, not {}",
                next - 1,
                it.ilvl_max
            ));
        }
        let shares_ok = |what: &str, v: &[crate::items::StatShare]| -> Result<(), LoadError> {
            let sum: f32 = v.iter().map(|s| s.share).sum();
            if (sum - 1.0).abs() > 0.001 {
                return err(format!("{what}: stat shares add up to {sum}, not 1"));
            }
            for s in v {
                if !it.stats.contains_key(&s.stat) {
                    return err(format!(
                        "{what}: stat {:?} has no cost in items.json stats",
                        s.stat
                    ));
                }
            }
            Ok(())
        };
        let mut base_ids = BTreeSet::new();
        let mut kinds = BTreeSet::new();
        for b in &it.bases {
            let what = format!("items.json base `{}`", b.id);
            if !base_ids.insert(b.id.as_str()) {
                return err(format!("{what}: duplicate id"));
            }
            kinds.insert(b.kind.as_str());
            for opt in &b.implicit {
                shares_ok(&what, opt)?;
            }
            if let Some(w) = &b.weapon {
                if !it.hand.contains_key(&w.hand) {
                    return err(format!(
                        "{what}: hand `{}` is not in items.json hand",
                        w.hand
                    ));
                }
                if w.delay <= 0.0 {
                    return err(format!("{what}: weapon delay must be positive"));
                }
            }
            let group = it.slots[&b.slot].group;
            if group == crate::items::SlotGroup::Armor && b.armor_weight.is_none() {
                return err(format!("{what}: armour slot without armor_weight"));
            }
            for c in &b.classes {
                if !self.classes.contains_key(c) {
                    return err(format!("{what}: unknown class `{c}`"));
                }
            }
        }
        for (c, cu) in &it.class_use {
            if !self.classes.contains_key(c) {
                return err(format!("items.json: class_use names unknown class `{c}`"));
            }
            for k in &cu.weapons {
                if !kinds.contains(k.as_str()) {
                    return err(format!(
                        "items.json: class_use.{c} names weapon kind `{k}` no base has"
                    ));
                }
            }
        }
        for c in self.classes.keys() {
            if !it.class_use.contains_key(c) {
                return err(format!("items.json: class_use has no `{c}`"));
            }
        }
        // loot.json
        for rank in [
            Rank::Minion,
            Rank::Standard,
            Rank::Veteran,
            Rank::Boss,
            Rank::Sovereign,
        ] {
            let Some(rl) = lt.ranks.get(&rank) else {
                return err(format!("loot.json: ranks has no {rank:?}"));
            };
            let sum: f32 = rar
                .iter()
                .map(|r| rl.rarity.get(r).copied().unwrap_or(f32::NAN))
                .sum();
            if sum.is_nan() || (sum - 1.0).abs() >= 0.001 {
                return err(format!(
                    "loot.json: ranks.{rank:?}.rarity must list every rarity and add up to 1 (got {sum})"
                ));
            }
            if rl.items[0] > rl.items[1] {
                return err(format!("loot.json: ranks.{rank:?}.items is [min, max]"));
            }
        }
        for f in &self.mobs.families {
            if !lt.mob_families.contains_key(&f.id) {
                return err(format!("loot.json: mob_families has no `{}`", f.id));
            }
        }
        if lt.co_op != "personal" {
            return err(format!(
                "loot.json: co_op `{}` is not a known loot rule (personal)",
                lt.co_op
            ));
        }
        let fam_ids: BTreeSet<&str> = lt.affix_families.iter().map(|f| f.id.as_str()).collect();
        let mut affix_ids = BTreeSet::new();
        for a in &lt.affixes {
            let what = format!("loot.json affix `{}`", a.id);
            if !affix_ids.insert(a.id.as_str()) {
                return err(format!("{what}: duplicate id"));
            }
            if !fam_ids.contains(a.family.as_str()) {
                return err(format!("{what}: unknown family `{}`", a.family));
            }
            shares_ok(&what, &a.stats)?;
        }
        let pets: BTreeSet<&str> = self.mobs.pets.iter().map(|p| p.id.as_str()).collect();
        let mut aspect_ids = BTreeSet::new();
        let mut aspect_tags = BTreeSet::new();
        for a in &lt.aspects {
            if !aspect_ids.insert(a.id.as_str()) {
                return err(format!("loot.json: duplicate aspect `{}`", a.id));
            }
            aspect_tags.extend(a.tags.iter().map(|t| t.as_str()));
            if !a.status.toggle {
                return err(format!(
                    "loot.json: aspect `{}` status must be a toggle",
                    a.id
                ));
            }
            let fx = Effects {
                statuses: vec![a.status.clone()],
                ..Effects::default()
            };
            check_effects("loot.json aspects", &a.id, &fx, &pets)?;
        }
        for r in &lt.regions {
            if r.kind != "region" && r.kind != "lineage" {
                return err(format!(
                    "loot.json: region `{}` kind must be region or lineage",
                    r.id
                ));
            }
            for k in r.affix_mult.keys() {
                if !fam_ids.contains(k.as_str()) && !affix_ids.contains(k.as_str()) {
                    return err(format!(
                        "loot.json: region `{}` affix_mult names `{k}`, which is neither an affix family nor an affix",
                        r.id
                    ));
                }
            }
            for k in r.aspect_mult.keys() {
                if !aspect_tags.contains(k.as_str()) {
                    return err(format!(
                        "loot.json: region `{}` aspect_mult names tag `{k}`, which no aspect has",
                        r.id
                    ));
                }
            }
        }
        for sd in &lt.seeded_items {
            let what = format!("loot.json seeded item `{}`", sd.id);
            if !base_ids.contains(sd.base.as_str()) {
                return err(format!("{what}: unknown base `{}`", sd.base));
            }
            let Some(a) = lt.aspects.iter().find(|a| a.id == sd.signature) else {
                return err(format!(
                    "{what}: unknown signature aspect `{}`",
                    sd.signature
                ));
            };
            if !a.signature {
                return err(format!("{what}: aspect `{}` is not marked signature", a.id));
            }
            shares_ok(&what, &sd.locked)?;
            let normal = it.rarities[&sd.rarity].affixes[0];
            if sd.prefixes + sd.suffixes > normal[0] + normal[1] {
                return err(format!(
                    "{what}: rolls more affixes than its rarity has slots"
                ));
            }
        }
        Ok(())
    }

    fn validate_world(&self) -> Result<(), LoadError> {
        let e = &self.economy;
        if !(0.0..1.0).contains(&e.sell_ratio) {
            return err("economy.json: sell_ratio must be in 0..1");
        }
        for (name, p) in &e.prices {
            if p.hours.is_none() == p.value_share.is_none() {
                return err(format!(
                    "economy.json: price `{name}` needs hours or value_share, not both"
                ));
            }
            if let Some(PriceLevel::Of(l)) = &p.level {
                if !["ability", "player", "item"].contains(&l.as_str()) {
                    return err(format!("economy.json: price `{name}` level `{l}` is not ability, player, item or a number"));
                }
            }
            if let Some(f) = &p.faction {
                if !e.price_mods.faction.contains_key(f) {
                    return err(format!(
                        "economy.json: price `{name}` names unknown standing `{f}`"
                    ));
                }
            }
        }
        for r in self
            .races
            .keys()
            .filter(|r| e.price_mods.race.contains_key(*r))
        {
            let _ = r;
        }
        for r in e.price_mods.race.keys() {
            if !self.races.contains_key(r) {
                return err(format!(
                    "economy.json: price_mods.race names unknown race `{r}`"
                ));
            }
        }
        for (name, rec) in &self.death.recovery {
            if let Some(p) = &rec.price {
                if !e.prices.contains_key(p) {
                    return err(format!(
                        "death.json: recovery `{name}` names unknown price `{p}`"
                    ));
                }
            }
        }
        if !self
            .death
            .recovery
            .contains_key(&self.death.co_op.guest_leaves_with_gravestone)
        {
            return err("death.json: co_op.guest_leaves_with_gravestone must name a recovery");
        }
        for rank in [
            Rank::Minion,
            Rank::Standard,
            Rank::Veteran,
            Rank::Boss,
            Rank::Sovereign,
        ] {
            if !self.ai.aggro.radius.contains_key(&rank) {
                return err(format!("ai.json: aggro.radius has no {rank:?}"));
            }
        }
        for f in self.ai.flee.families.keys() {
            if self.mobs.families.iter().all(|m| &m.id != f) {
                return err(format!("ai.json: flee names unknown mob family `{f}`"));
            }
        }
        if self.quests.trainers.price != "trainer_ability"
            || !e.prices.contains_key(&self.quests.trainers.price)
        {
            return err(
                "quests.json: trainers.price must name economy.json price `trainer_ability`",
            );
        }
        for n in 1..=self.session.party.max_players {
            if !self.session.xp.group_total.contains_key(&n) {
                return err(format!(
                    "session.json: xp.group_total has no party size {n}"
                ));
            }
        }
        if self.session.loot != self.loot.co_op {
            return err("session.json loot and loot.json co_op disagree");
        }
        Ok(())
    }

    pub fn class(&self, id: &str) -> Result<&ClassDef, LoadError> {
        self.classes
            .get(id)
            .ok_or_else(|| LoadError(format!("unknown class `{id}`")))
    }
    pub fn race(&self, id: &str) -> Result<&RaceDef, LoadError> {
        self.races
            .get(id)
            .ok_or_else(|| LoadError(format!("unknown race `{id}`")))
    }
    pub fn family(&self, id: &str) -> Result<&FamilyDef, LoadError> {
        self.mobs
            .families
            .iter()
            .find(|f| f.id == id)
            .ok_or_else(|| LoadError(format!("unknown mob family `{id}`")))
    }
    pub fn pet(&self, id: &str) -> Result<&PetDef, LoadError> {
        self.mobs
            .pets
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| LoadError(format!("unknown pet `{id}`")))
    }
    pub fn delta_row(&self, delta: i32) -> &DeltaRow {
        let i = (delta.clamp(-8, 8) + 8) as usize;
        &self.combat.level_delta[i]
    }
}

pub const ALL_DAMAGE_TYPES: [DamageType; 15] = [
    DamageType::Slash,
    DamageType::Pierce,
    DamageType::Blunt,
    DamageType::Fire,
    DamageType::Cold,
    DamageType::Poison,
    DamageType::Disease,
    DamageType::Arcane,
    DamageType::Shadow,
    DamageType::Radiant,
    DamageType::Nature,
    DamageType::Lightning,
    DamageType::Astral,
    DamageType::Psychic,
    DamageType::Spirit,
];

fn check_kit(
    what: &str,
    abilities: &[Ability],
    rotation: &[RotationStep],
    pets: &BTreeSet<&str>,
) -> Result<(), LoadError> {
    let mut ids = BTreeSet::new();
    for a in abilities {
        if !ids.insert(a.id.as_str()) {
            return err(format!("{what}: duplicate ability `{}`", a.id));
        }
        if a.cast < 0.0 || a.cooldown < 0.0 || a.range < 0.0 {
            return err(format!(
                "{what}: ability `{}` has a negative cast, cooldown or range",
                a.id
            ));
        }
        check_effects(what, &a.id, &a.effects, pets)?;
    }
    for a in abilities {
        for cd in &a.effects.cooldowns {
            if !ids.contains(cd.ability.as_str()) {
                return err(format!(
                    "{what}: ability `{}` changes the cooldown of unknown ability `{}`",
                    a.id, cd.ability
                ));
            }
        }
    }
    for step in rotation {
        let Some(a) = abilities.iter().find(|a| a.id == step.ability) else {
            return err(format!(
                "{what}: rotation uses unknown ability `{}`",
                step.ability
            ));
        };
        if a.sim_unsupported.is_some() {
            return err(format!(
                "{what}: rotation uses `{}`, which is marked sim_unsupported",
                step.ability
            ));
        }
    }
    Ok(())
}

fn check_effects(
    what: &str,
    id: &str,
    fx: &Effects,
    pets: &BTreeSet<&str>,
) -> Result<(), LoadError> {
    if let Some(p) = &fx.summon {
        if !pets.contains(p.as_str()) {
            return err(format!("{what}: ability `{id}` summons unknown pet `{p}`"));
        }
    }
    for s in &fx.statuses {
        if !s.toggle && s.duration <= 0.0 {
            return err(format!(
                "{what}: ability `{id}` status `{}` needs a duration or `toggle`",
                s.id
            ));
        }
        if s.max_stacks == 0 {
            return err(format!(
                "{what}: ability `{id}` status `{}` has max_stacks 0",
                s.id
            ));
        }
        let tick = match &s.periodic {
            Some(
                Periodic::Damage { tick, .. }
                | Periodic::Heal { tick, .. }
                | Periodic::Resource { tick, .. }
                | Periodic::Pulse { tick, .. },
            ) => *tick,
            None => 1.0,
        };
        if tick <= 0.0 {
            return err(format!(
                "{what}: ability `{id}` status `{}` has a tick of {tick} s",
                s.id
            ));
        }
        if let Some(Periodic::Pulse { effects, .. }) = &s.periodic {
            check_effects(what, id, effects, pets)?;
        }
        for pr in &s.procs {
            check_effects(what, id, &pr.effects, pets)?;
        }
    }
    Ok(())
}
