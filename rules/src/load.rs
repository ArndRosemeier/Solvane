//! Loading and validating `data/`. Every failure is a loud error naming the
//! file and what is wrong; nothing falls back to a default.

use crate::data::*;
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
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, LoadError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| LoadError(format!("{}: cannot read: {e}", path.display())))?;
    serde_json::from_str(&text).map_err(|e| LoadError(format!("{}: {e}", path.display())))
}

impl Rules {
    /// Loads `combat.json`, `progression.json`, `races.json`, `mobs.json` and every `classes/*.json`
    /// from `dir`, then validates cross-references.
    pub fn load(dir: impl AsRef<Path>) -> Result<Rules, LoadError> {
        let dir = dir.as_ref();
        let combat: Combat = read_json(&dir.join("combat.json"))?;
        let progression: Progression = read_json(&dir.join("progression.json"))?;
        let race_list: Vec<RaceDef> = read_json(&dir.join("races.json"))?;
        let mobs: MobsFile = read_json(&dir.join("mobs.json"))?;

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
        };
        rules.validate()?;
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
        for r in ["common", "uncommon", "rare", "exquisite", "mythic"] {
            if !c.gear.rarity.contains_key(r) || !c.gear.weapon_rarity.contains_key(r) {
                return err(format!(
                    "combat.json: gear.rarity and gear.weapon_rarity need `{r}`"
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
