//! The bestiary: where every creature lives, at what level and rank, whom
//! killing it angers, and the named bosses with their own abilities and
//! phases (GAPS CMB-22, AI-08, AI-11, AI-12). A dungeon, its bosses and the
//! creatures that live nowhere else stand in `data/bestiary/<dungeon>.json`;
//! everybody else in `data/bestiary.json`.
//!
//! A creature is a family (`mobs.json`) at a level and rank; a boss adds its
//! own abilities, rotation and phase passives on top of its family (or its trade).
//! `Rules::boss_sheet` is the only place a boss's numbers are made, and
//! `Rules::drop_context` the only place a bestiary kill becomes a loot roll.

use crate::data::{Ability, Rank, RotationStep, StatusDef};
use crate::load::{LoadError, Rules};
use crate::loot::{BaseWeights, DropContext};
use crate::sheet::Sheet;
use serde::Deserialize;
use solvane_base::files::{read_folder, read_json};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

fn one() -> f32 {
    1.0
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ZoneDef {
    pub id: String,
    pub name: String,
    /// `world.json` partition continent.
    pub continent: String,
    pub levels: [u32; 2],
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WingDef {
    pub name: String,
    pub levels: [u32; 2],
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DungeonDef {
    pub id: String,
    pub name: String,
    pub levels: [u32; 2],
    /// The zone its entrance is in.
    pub zone: String,
    /// `loot.json` region (kind `region`).
    pub region: String,
    /// `loot.json` lineage (kind `lineage`) every drop inside carries, if any.
    #[serde(default)]
    pub lineage: Option<String>,
    /// A realm beyond the Veil: one gets there by a key, never by a picture
    /// of the Athenaeum or a road.
    #[serde(default)]
    pub realm: bool,
    /// A small place, a starter's den or a gallery of a town: no picture of
    /// it hangs in the Athenaeum, whose 32 bays are full.
    #[serde(default)]
    pub small: bool,
    pub wings: Vec<WingDef>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreatureDef {
    pub id: String,
    pub name: String,
    /// `mobs.json` family.
    pub family: String,
    /// How it runs, if not as its family does (`mobs.json` `paces`).
    #[serde(default)]
    pub pace: Option<String>,
    /// How it fights, if not as its family does (`mob_trades.json`).
    #[serde(default)]
    pub trade: Option<String>,
    pub levels: [u32; 2],
    pub rank: Rank,
    /// Zone or dungeon ids.
    pub r#where: Vec<String>,
    /// `factions.json` faction a kill counts against.
    #[serde(default)]
    pub faction: Option<String>,
    /// Spawns only between dusk and dawn (`ai.json` day_night).
    #[serde(default)]
    pub night_only: bool,
    /// Walks the bottom of flooded terrain instead of floating at the surface.
    #[serde(default)]
    pub seabed: bool,
    /// Chance a kill also leaves one plain piece of armour the looter can wear
    /// (the start towns' undead and outlaws: early gear comes from hunting).
    #[serde(default)]
    pub gear_chance: f32,
    /// Somebody else's prisoner: it fights nobody and nobody can hurt it (`captives` in an
    /// encounters file, docs/dungeons/captives.md).
    #[serde(default)]
    pub captive: bool,
    /// Fallback for ordinary chamber guardians, including repeat kills.
    #[serde(default)]
    pub guarantee_gear: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BossDef {
    pub id: String,
    pub name: String,
    /// The dungeon it lives in; overland world-bosses give `zone` instead.
    #[serde(default)]
    pub dungeon: Option<String>,
    #[serde(default)]
    pub zone: Option<String>,
    pub place: String,
    /// A named bottom dweller keeps its depth when it replaces its host.
    #[serde(default)]
    pub seabed: bool,
    /// Same fallback when a named guardian replaces a regular one.
    #[serde(default)]
    pub guarantee_gear: bool,
    pub level: u32,
    pub rank: Rank,
    pub family: String,
    /// How it runs, if not as its family does (`mobs.json` `paces`).
    #[serde(default)]
    pub pace: Option<String>,
    /// Its trade's abilities come in place of the family's (`mob_trades.json`).
    #[serde(default)]
    pub trade: Option<String>,
    /// Health and damage on top of family and rank (tuning a named mob).
    #[serde(default = "one")]
    pub hp: f32,
    #[serde(default = "one")]
    pub damage: f32,
    #[serde(default)]
    pub faction: Option<String>,
    pub region: String,
    #[serde(default)]
    pub lineage: Option<String>,
    /// Seeded Relic Templates the bible names for it. Those already built
    /// are in `loot.json` seeded_items with this boss as `source`.
    #[serde(default)]
    pub relic_templates: Vec<String>,
    /// Relative odds for eligible ordinary loot bases.
    #[serde(default)]
    base_weights: BaseWeights,
    /// Added to the family's abilities.
    pub abilities: Vec<Ability>,
    /// Replaces the family's rotation; may name family abilities.
    pub rotation: Vec<RotationStep>,
    /// Phases: toggles whose `on_low_hp` procs fire once per fight.
    #[serde(default)]
    pub passives: Vec<StatusDef>,
    #[serde(default)]
    pub unsupported: Vec<String>,
    #[serde(default)]
    pub note: String,
}

/// The whole bestiary: `bestiary.json` and every dungeon's own file.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BestiaryFile {
    pub note: String,
    pub zones: Vec<ZoneDef>,
    /// From the dungeons' own files, in the order of their ids.
    #[serde(skip)]
    pub dungeons: Vec<DungeonDef>,
    pub creatures: Vec<CreatureDef>,
    pub bosses: Vec<BossDef>,
}

/// `bestiary/<dungeon>.json`: a dungeon and who lives there and nowhere else.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DungeonFile {
    dungeon: DungeonDef,
    creatures: Vec<CreatureDef>,
    bosses: Vec<BossDef>,
}

impl BestiaryFile {
    /// Reads `bestiary.json` and the folder `bestiary` out of `data`.
    pub(crate) fn load(data: &Path) -> Result<Self, LoadError> {
        let mut all: Self = read_json(&data.join("bestiary.json")).map_err(LoadError)?;
        let places = read_folder::<DungeonFile>(&data.join("bestiary")).map_err(LoadError)?;
        for (id, place) in places {
            let e = |m: String| Err(LoadError(format!("bestiary/{id}.json: {m}")));
            if place.dungeon.id != id {
                return e(format!("holds the dungeon `{}`", place.dungeon.id));
            }
            if let Some(c) = place.creatures.iter().find(|c| !c.r#where.contains(&id)) {
                return e(format!("`{}` does not live there", c.id));
            }
            if let Some(b) = place.bosses.iter().find(|b| b.dungeon.as_ref() != Some(&id)) {
                return e(format!("`{}` does not live there", b.id));
            }
            all.dungeons.push(place.dungeon);
            all.creatures.extend(place.creatures);
            all.bosses.extend(place.bosses);
        }
        Ok(all)
    }
}

impl Rules {
    pub fn boss(&self, id: &str) -> Result<&BossDef, LoadError> {
        self.bestiary
            .bosses
            .iter()
            .find(|b| b.id == id)
            .ok_or_else(|| LoadError(format!("unknown boss `{id}`")))
    }

    pub fn creature(&self, id: &str) -> Result<&CreatureDef, LoadError> {
        self.bestiary
            .creatures
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(|| LoadError(format!("unknown creature `{id}`")))
    }

    /// A named boss: its family at its rank and level, plus its own abilities,
    /// rotation and phases.
    pub fn boss_sheet(&self, id: &str, difficulty: &str) -> Result<Sheet, LoadError> {
        let b = self.boss(id)?;
        let mut s = self.trade_sheet(&b.family, b.trade.as_deref(), b.rank, b.level, difficulty)?;
        s.name = format!("{} ({:?}) L{}", b.name, b.rank, b.level);
        s.max_hp *= b.hp;
        s.weapon_dps *= b.damage;
        s.spell_scale *= b.damage;
        s.tags.push("named".into());
        s.tags.push(format!("boss_{}", b.id));
        self.own_pace(&mut s, b.pace.as_deref())?;
        s.abilities.extend(
            b.abilities
                .iter()
                .filter(|a| a.level <= b.level)
                .cloned()
                .map(Arc::new),
        );
        s.abilities.sort_by_key(|a| a.level);
        s.rotation = b.rotation.clone();
        s.passives.extend(b.passives.iter().cloned());
        Ok(s)
    }

    /// The actual encounter determines the dungeon bonus. A creature's
    /// habitats supply the regional bias, never whether it was underground.
    pub fn drop_context(
        &self,
        id: &str,
        level: u32,
        dungeon: bool,
    ) -> Result<DropContext, LoadError> {
        if let Ok(b) = self.boss(id) {
            let mut ctx = DropContext::new(b.level, b.rank, &b.family);
            ctx.base_weights = b.base_weights;
            ctx.armed_kind = !self.arms_of(id).is_empty();
            ctx.guarantee_gear = b.guarantee_gear;
            ctx.region = Some(b.region.clone());
            ctx.lineage = b.lineage.clone();
            ctx.dungeon = dungeon;
            ctx.seeded_pool = self
                .loot
                .seeded_items
                .iter()
                .filter(|s| s.source == b.id)
                .map(|s| s.id.clone())
                .collect();
            return Ok(ctx);
        }
        let c = self.creature(id)?;
        // Encounter placement checks the species band. A scaled creature
        // already in play must still pay at its actual combat level.
        if !(1..=self.progression.level_cap).contains(&level) {
            return Err(LoadError(format!("invalid loot level {level} for `{id}`")));
        }
        let mut ctx = DropContext::new(level, c.rank, &c.family);
        ctx.armed_kind = !self.arms_of(id).is_empty();
        ctx.dungeon = dungeon;
        ctx.gear_chance = c.gear_chance;
        ctx.guarantee_gear = c.guarantee_gear;
        if dungeon {
            if let Some(d) = c
                .r#where
                .iter()
                .find_map(|place| self.bestiary.dungeons.iter().find(|d| &d.id == place))
            {
                ctx.region = Some(d.region.clone());
                ctx.lineage = d.lineage.clone();
            }
        } else if let Some(z) = c
            .r#where
            .iter()
            .find_map(|place| self.bestiary.zones.iter().find(|z| &z.id == place))
        {
            ctx.region = Some(z.continent.clone());
        }
        Ok(ctx)
    }

    pub(crate) fn validate_bestiary(&self) -> Result<(), LoadError> {
        let bs = &self.bestiary;
        let e = |m: String| Err(LoadError(format!("bestiary.json: {m}")));
        let regions = |kind: &str| -> BTreeSet<&str> {
            self.loot
                .regions
                .iter()
                .filter(|r| r.kind == kind)
                .map(|r| r.id.as_str())
                .collect()
        };
        let (reg, lin) = (regions("region"), regions("lineage"));
        let continents: BTreeSet<&str> = self
            .world
            .partition
            .continents
            .iter()
            .map(|s| s.as_str())
            .collect();
        let factions: BTreeSet<&str> = self
            .factions
            .factions
            .iter()
            .map(|f| f.id.as_str())
            .collect();
        let band = |what: &str, l: [u32; 2]| -> Result<(), LoadError> {
            if l[0] == 0 || l[0] > l[1] || l[1] > self.progression.level_cap {
                return e(format!("{what}: bad level band {l:?}"));
            }
            Ok(())
        };
        let mut zones = BTreeSet::new();
        for z in &bs.zones {
            if !zones.insert(z.id.as_str()) {
                return e(format!("duplicate zone `{}`", z.id));
            }
            if !continents.contains(z.continent.as_str()) {
                return e(format!(
                    "zone `{}`: unknown continent `{}`",
                    z.id, z.continent
                ));
            }
            if !reg.contains(z.continent.as_str()) {
                return e(format!(
                    "zone `{}`: loot.json has no region `{}`",
                    z.id, z.continent
                ));
            }
            band(&format!("zone `{}`", z.id), z.levels)?;
        }
        let mut dungeons = BTreeSet::new();
        for d in &bs.dungeons {
            if !dungeons.insert(d.id.as_str()) || zones.contains(d.id.as_str()) {
                return e(format!("duplicate place id `{}`", d.id));
            }
            band(&format!("dungeon `{}`", d.id), d.levels)?;
            if !zones.contains(d.zone.as_str()) {
                return e(format!("dungeon `{}`: unknown zone `{}`", d.id, d.zone));
            }
            if !reg.contains(d.region.as_str()) {
                return e(format!("dungeon `{}`: unknown region `{}`", d.id, d.region));
            }
            if let Some(l) = &d.lineage {
                if !lin.contains(l.as_str()) {
                    return e(format!("dungeon `{}`: unknown lineage `{l}`", d.id));
                }
            }
            for w in &d.wings {
                band(&format!("dungeon `{}` wing `{}`", d.id, w.name), w.levels)?;
                if w.levels[0] < d.levels[0] || w.levels[1] > d.levels[1] {
                    return e(format!(
                        "dungeon `{}`: wing `{}` is outside the band",
                        d.id, w.name
                    ));
                }
            }
        }
        let mut ids = BTreeSet::new();
        for c in &bs.creatures {
            let what = format!("creature `{}`", c.id);
            if !ids.insert(c.id.as_str()) {
                return e(format!("duplicate {what}"));
            }
            self.family(&c.family)
                .map_err(|x| LoadError(format!("bestiary.json: {what}: {}", x.0)))?;
            band(&what, c.levels)?;
            if c.r#where.is_empty() {
                return e(format!("{what} lives nowhere"));
            }
            for w in &c.r#where {
                if !zones.contains(w.as_str()) && !dungeons.contains(w.as_str()) {
                    return e(format!("{what}: unknown zone or dungeon `{w}`"));
                }
            }
            if let Some(f) = &c.faction {
                if !factions.contains(f.as_str()) {
                    return e(format!("{what}: unknown faction `{f}`"));
                }
            }
            if matches!(c.rank, Rank::Boss | Rank::Sovereign) {
                return e(format!("{what}: bosses go in `bosses`"));
            }
            if !(0.0..=1.0).contains(&c.gear_chance) {
                return e(format!("{what}: gear_chance is a chance 0..1"));
            }
        }
        let pets: BTreeSet<&str> = self.mobs.pets.iter().map(|p| p.id.as_str()).collect();
        for b in &bs.bosses {
            let what = format!("boss `{}`", b.id);
            if !ids.insert(b.id.as_str()) {
                return e(format!("duplicate id {what}"));
            }
            let fam = self
                .family(&b.family)
                .map_err(|x| LoadError(format!("bestiary.json: {what}: {}", x.0)))?;
            match (&b.dungeon, &b.zone) {
                (Some(d), None) => {
                    let dd = bs.dungeons.iter().find(|x| &x.id == d);
                    let Some(dd) = dd else {
                        return e(format!("{what}: unknown dungeon `{d}`"));
                    };
                    if b.level < dd.levels[0] || b.level > dd.levels[1] {
                        return e(format!(
                            "{what}: level {} is outside {d} {:?}",
                            b.level, dd.levels
                        ));
                    }
                    if b.region != dd.region || b.lineage != dd.lineage {
                        return e(format!("{what}: region and lineage must be its dungeon's"));
                    }
                }
                (None, Some(z)) if zones.contains(z.as_str()) => {}
                _ => return e(format!("{what}: needs one known `dungeon` or `zone`")),
            }
            if !reg.contains(b.region.as_str()) {
                return e(format!("{what}: unknown region `{}`", b.region));
            }
            if matches!(b.rank, Rank::Minion | Rank::Standard) {
                return e(format!("{what}: a boss is Veteran, Boss or Sovereign"));
            }
            if !b.base_weights.valid() {
                return e(format!("{what}: base weights must be positive and finite"));
            }
            if !(0.3..=3.0).contains(&b.hp) || !(0.3..=3.0).contains(&b.damage) {
                return e(format!("{what}: hp and damage multipliers must be 0.3..=3"));
            }
            if b.level == 0 || b.level > self.progression.level_cap {
                return e(format!("{what}: bad level {}", b.level));
            }
            if let Some(f) = &b.faction {
                if !factions.contains(f.as_str()) {
                    return e(format!("{what}: unknown faction `{f}`"));
                }
            }
            let mut kit = self.own_kit(fam, b.trade.as_deref())?;
            kit.extend(b.abilities.iter().cloned());
            crate::load::check_kit(&format!("bestiary.json {what}"), &kit, &b.rotation, &pets)?;
            for p in &b.passives {
                if !p.toggle {
                    return e(format!("{what}: passive `{}` must be a toggle", p.id));
                }
            }
        }
        self.validate_relic_lines(&zones, &dungeons)?;
        for s in &self.loot.seeded_items {
            if let Ok(b) = self.boss(&s.source) {
                if !b.relic_templates.contains(&s.name) {
                    return e(format!(
                        "boss `{}` does not list loot.json seeded item `{}` in relic_templates",
                        b.id, s.name
                    ));
                }
            }
        }
        Ok(())
    }

    fn validate_relic_lines(
        &self,
        zones: &BTreeSet<&str>,
        dungeons: &BTreeSet<&str>,
    ) -> Result<(), LoadError> {
        let e = |m: String| Err(LoadError(format!("quests.json relics: {m}")));
        let stages: Vec<u32> = self.quests.relics.stages.iter().map(|s| s.level).collect();
        let mut seen = BTreeSet::new();
        for l in &self.quests.relics.lines {
            if !self.classes.contains_key(&l.class) || !seen.insert(l.class.as_str()) {
                return e(format!("unknown or repeated class `{}`", l.class));
            }
            for st in &stages {
                if !l.steps.iter().any(|s| s.stage == *st) {
                    return e(format!("{}: no step for stage {st}", l.class));
                }
            }
            for s in &l.steps {
                let what = format!("{} step `{}` {}", l.class, s.kind, s.target);
                if !stages.contains(&s.stage) {
                    return e(format!("{what}: stage {} is not a relic stage", s.stage));
                }
                let ok = match s.kind.as_str() {
                    "explore" => {
                        zones.contains(s.target.as_str()) || dungeons.contains(s.target.as_str())
                    }
                    "faction" => {
                        self.faction(&s.target).is_ok()
                            && s.tier
                                .as_ref()
                                .is_some_and(|t| self.factions.tiers.iter().any(|x| &x.id == t))
                    }
                    "kill" | "trial" => self.boss(&s.target).is_ok(),
                    "craft" => {
                        self.crafting.tradeskills.iter().any(|t| t.id == s.target)
                            && s.skill.is_some_and(|k| k as f32 <= self.crafting.skill.cap)
                    }
                    "collect" => {
                        zones.contains(s.target.as_str())
                            && s.count.is_some_and(|c| c > 0)
                            && s.node.as_ref().is_some_and(|n| {
                                self.crafting
                                    .gathering
                                    .node_kinds
                                    .iter()
                                    .any(|k| &k.id == n)
                            })
                    }
                    _ => false,
                };
                if !ok {
                    return e(format!(
                        "{what}: unknown kind or target, or a missing tier/skill/node/count"
                    ));
                }
                if s.kind == "trial" {
                    let b = self.boss(&s.target)?;
                    if b.level + 5 < s.stage {
                        return e(format!("{what}: the trial boss is too far below the stage"));
                    }
                }
            }
        }
        if seen.len() != self.classes.len() {
            return e(format!(
                "{} classes have no relic line",
                self.classes.len() - seen.len()
            ));
        }
        Ok(())
    }
}
