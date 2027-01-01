//! Loading and validating `data/`. Every failure is a loud error naming the
//! file and what is wrong; nothing falls back to a default.

use crate::bestiary::BestiaryFile;
use crate::crafting::CraftingFile;
use crate::data::*;
use crate::endgame::{EndgameFile, UiFile};
use crate::items::{ItemsFile, LootFile, ALL_SLOTS};
use crate::society::{CharacterFile, FactionsFile};
use crate::world::WorldFile;
use crate::world_rules::{Ai, Death, Economy, PriceLevel, Quests, Session};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The shortest cooldown a player ability may have: reserves pace the
/// rotation, and only a big spell gets a lockout.
pub const LONG_COOLDOWN_S: f32 = 60.0;

#[derive(Debug)]
pub struct LoadError(pub String);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LoadError {}

pub(crate) fn err<T>(msg: impl Into<String>) -> Result<T, LoadError> {
    Err(LoadError(msg.into()))
}

/// One member of a train (`Pastime::Train`).
#[derive(Clone, Debug, PartialEq)]
struct Minion {
    model: String,
    scale: f32,
    /// Of a whole train's damage and of its health, and how its threat compares.
    share: MinionShare,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MinionShare {
    pub damage: f32,
    pub hp: f32,
    pub threat: f32,
}

/// All rules, loaded once. Read-only after `Rules::load`.
#[derive(Debug, Clone)]
pub struct Rules {
    pub progression: Progression,
    pub combat: Combat,
    pub classes: BTreeMap<String, ClassDef>,
    pub races: BTreeMap<String, RaceDef>,
    pub mobs: MobsFile,
    /// Mutate only via Rules::train_models when loading the class spell lists.
    minions: BTreeMap<String, Minion>,
    /// What enemies do for a living (`mob_trades.json`, see `crate::mob_trades`).
    pub mob_trades: crate::mob_trades::MobTradesFile,
    pub items: ItemsFile,
    pub loot: LootFile,
    pub economy: Economy,
    pub death: Death,
    pub ai: Ai,
    /// Cunning and who notices what (`perception.json`, see `crate::perception`).
    pub perception: crate::perception::Perception,
    pub quests: Quests,
    pub session: Session,
    pub factions: FactionsFile,
    pub character: CharacterFile,
    pub crafting: CraftingFile,
    pub world: WorldFile,
    pub bestiary: BestiaryFile,
    pub endgame: EndgameFile,
    pub ui: UiFile,
    /// The game master's powers (`gm.json`).
    pub gm: GmFile,
    /// Ability augments (`augments.json`, see `crate::augments`).
    pub augments: crate::augments::AugmentsFile,
    /// Town services (`services.json`, see `crate::services`).
    pub services: crate::services::ServicesFile,
    /// Veterans of the world's camps (`veterans.json`, see `crate::veterans`).
    pub veterans: crate::veterans::VeteransFile,
    /// Gentle world events (`events.json`, see `crate::happenings`).
    pub events: crate::happenings::EventsFile,
    /// Every status of the data by its id (see [`Rules::status`]).
    statuses: BTreeMap<String, Arc<StatusDef>>,
}

/// The rules in this checkout's `data/`, read once per program: for tests,
/// examples and tools. A test that changes a rule clones them first.
#[cfg(not(feature = "portable"))]
pub fn test_rules() -> &'static Rules {
    static RULES: std::sync::LazyLock<Rules> =
        std::sync::LazyLock::new(|| Rules::load(solvane_base::repo::data()).expect("data/ loads"));
    &RULES
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, LoadError> {
    solvane_base::files::read_json(path).map_err(LoadError)
}

impl Rules {
    /// Loads every rules file in `dir` (`combat`, `progression`, `races`,
    /// `mobs`, `items`, `loot`, `economy`, `death`, `ai`, `quests`, `session`
    /// and `classes/*.json`), then validates cross-references.
    pub fn load(dir: impl AsRef<Path>) -> Result<Rules, LoadError> {
        // A thin generic shell: the loading itself is compiled once, here, not again
        // in every crate and test that calls it (that cost each test binary ~30 s).
        Self::load_dir(dir.as_ref())
    }

    fn load_dir(dir: &Path) -> Result<Rules, LoadError> {
        let combat: Combat = read_json(&dir.join("combat.json"))?;
        let progression: Progression = read_json(&dir.join("progression.json"))?;
        let race_list: Vec<RaceDef> = read_json(&dir.join("races.json"))?;
        let mobs: MobsFile = read_json(&dir.join("mobs.json"))?;
        let mut mob_trades: crate::mob_trades::MobTradesFile = read_json(&dir.join("mob_trades.json"))?;
        mob_trades.borrow(&mobs.families)?;
        let items: ItemsFile = read_json(&dir.join("items.json"))?;
        let loot: LootFile = read_json(&dir.join("loot.json"))?;
        let economy: Economy = read_json(&dir.join("economy.json"))?;
        let death: Death = read_json(&dir.join("death.json"))?;
        let ai: Ai = read_json(&dir.join("ai.json"))?;
        let perception = read_json(&dir.join("perception.json"))?;
        let quests: Quests = read_json(&dir.join("quests.json"))?;
        let session: Session = read_json(&dir.join("session.json"))?;
        let factions: FactionsFile = read_json(&dir.join("factions.json"))?;
        let character: CharacterFile = read_json(&dir.join("character.json"))?;
        let crafting: CraftingFile = read_json(&dir.join("crafting.json"))?;
        let world: WorldFile = read_json(&dir.join("world.json"))?;
        let bestiary = BestiaryFile::load(dir)?;
        let endgame: EndgameFile = read_json(&dir.join("endgame.json"))?;
        let ui: UiFile = read_json(&dir.join("ui.json"))?;
        let gm: GmFile = read_json(&dir.join("gm.json"))?;
        let augments: crate::augments::AugmentsFile = read_json(&dir.join("augments.json"))?;
        let services: crate::services::ServicesFile = read_json(&dir.join("services.json"))?;
        let veterans: crate::veterans::VeteransFile = read_json(&dir.join("veterans.json"))?;
        let mut events: crate::happenings::EventsFile = read_json(&dir.join("events.json"))?;
        let sky: crate::happenings::SkyFile = read_json(&dir.join("looks/light.json"))?;
        events.moon_paths = sky.moons;

        let class_dir = dir.join("classes");
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&class_dir)
            .and_then(|list| list.map(|e| Ok(e?.path())).collect::<Result<_, _>>())
            .map_err(|e| LoadError(format!("{}: cannot list: {e}", class_dir.display())))?;
        paths.retain(|p| p.extension().is_some_and(|x| x == "json"));
        paths.sort();
        if paths.is_empty() {
            return err(format!("{}: no class files", class_dir.display()));
        }
        let mut classes = BTreeMap::new();
        for p in &paths {
            let c: ClassDef = read_json(p)?;
            if let Some(t) = &c.opening_trial {
                if t.description.trim().is_empty()
                    || !(1.0..=12.0).contains(&t.gap_m)
                    || !(1..=4).contains(&t.actions.len())
                    || t.actions.iter().collect::<BTreeSet<_>>().len() != t.actions.len()
                    || match t.finish {
                        TrialFinish::Sequence => false,
                        TrialFinish::Absorb => t.actions.len() != 1,
                        TrialFinish::Withdraw => !t.step || t.actions.len() != 2,
                        _ => t.actions.len() != 2,
                    }
                    || t.actions.iter().any(|id| {
                        !c.abilities.iter().any(|a| {
                            a.id == *id
                                && a.level == 1
                                && (a.effects.damage.is_some()
                                    || c.first_lessons.iter().any(|l| l.ability == *id))
                        })
                    })
                    || t.hold.as_ref().is_some_and(|tag| {
                        !c.abilities.iter().any(|a| {
                            t.actions.contains(&a.id)
                                && a.effects.statuses.iter().any(|s| s.id == *tag)
                        })
                    })
                {
                    return err(format!("{}: invalid opening trial", p.display()));
                }
            }
            for lesson in &c.first_lessons {
                if !lesson.valid_for(&c) {
                    return err(format!("{}: invalid opening lesson for {}", p.display(), lesson.ability));
                }
            }
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            if c.id != stem {
                return err(format!(
                    "{}: class id `{}` must match the file name",
                    p.display(),
                    c.id
                ));
            }
            let mut c = c;
            c.utility_spells = crate::utility_spells::castable_spells(&c);
            classes.insert(c.id.clone(), c);
        }
        let races = Self::index_races(race_list)?;
        let mut rules = Rules {
            minions: Self::train_models(&classes, &mobs.pet_rules)?,
            progression,
            combat,
            classes,
            races,
            mobs,
            mob_trades,
            items,
            loot,
            economy,
            death,
            ai,
            perception,
            quests,
            session,
            factions,
            character,
            crafting,
            world,
            bestiary,
            endgame,
            ui,
            gm,
            augments,
            services,
            veterans,
            events,
            statuses: BTreeMap::new(),
        };
        rules.bind_base_pools()?;
        let mut statuses = BTreeMap::new();
        for s in rules.status_sources().into_iter().flat_map(|(_, list)| list) {
            statuses.entry(s.id.clone()).or_insert_with(|| Arc::new(s.clone()));
        }
        rules.statuses = statuses;
        rules.validate()?;
        rules.validate_items()?;
        rules.validate_dungeonometer()?;
        rules.validate_world()?;
        rules.check_perception()?;
        rules.events.validate(&rules.world, |id| rules.creature(id).is_ok())?;
        rules.validate_pass3()?;
        rules.validate_services()?;
        rules.validate_society()?;
        rules.validate_crafting()?;
        rules.validate_world_file()?;
        rules.validate_mob_trades()?;
        rules.validate_paces()?;
        rules.validate_bestiary()?;
        rules.validate_endgame_ui()?;
        rules.validate_training_dummy()?;
        rules.validate_augments()?;
        rules.validate_veterans()?;
        rules.check_trades()?;
        Ok(rules)
    }

    /// Every status in the data, by where it is written: classes, augments,
    /// perks, mobs, pets, bosses, aspects, the world's own.
    fn status_sources(&self) -> Vec<(String, Vec<&StatusDef>)> {
        let mut sources: Vec<(String, Vec<&StatusDef>)> = Vec::new();
        fn kit(what: String, abs: &[Ability]) -> (String, Vec<&StatusDef>) {
            let mut v = Vec::new();
            for a in abs {
                walk_statuses(&a.effects, &mut v);
            }
            (what, v)
        }
        for (id, cl) in &self.classes {
            sources.push(kit(format!("classes/{id}.json"), &cl.abilities));
            sources.push(kit(format!("classes/{id}.json utility spells"), &cl.utility_spells));
            let mut v = Vec::new();
            for p in &cl.passives {
                walk_status(&p.status, &mut v);
            }
            sources.push((format!("classes/{id}.json passives"), v));
            let mut v = Vec::new();
            for m in &cl.masteries {
                for t in &m.tiers {
                    for p in &t.passives {
                        walk_status(p, &mut v);
                    }
                    for a in &t.augments {
                        if let Some(fx) = &a.effects {
                            walk_statuses(fx, &mut v);
                        }
                    }
                }
            }
            sources.push((format!("classes/{id}.json masteries"), v));
            let mut v = Vec::new();
            for ut in &cl.utilities {
                if let Some(st) = &ut.status {
                    walk_status(st, &mut v);
                }
            }
            sources.push((format!("classes/{id}.json utilities"), v));
        }
        let families = self
            .mobs
            .families
            .iter()
            .map(|f| ("family", &f.id, &f.abilities, &f.passives));
        let pets = self
            .mobs
            .pets
            .iter()
            .map(|p| ("pet", &p.id, &p.abilities, &p.passives));
        for (kind, id, abilities, passives) in families.chain(pets) {
            let (what, mut v) = kit(format!("mobs.json {kind} `{id}`"), abilities);
            for p in passives {
                walk_status(p, &mut v);
            }
            sources.push((what, v));
        }
        for t in &self.mob_trades.trades {
            sources.push(kit(format!("mob_trades.json `{}`", t.id), &t.abilities));
        }
        for b in &self.bestiary.bosses {
            let (what, mut v) = kit(format!("bestiary.json boss `{}`", b.id), &b.abilities);
            for p in &b.passives {
                walk_status(p, &mut v);
            }
            sources.push((what, v));
        }
        let mut v = Vec::new();
        for smoke in self.mobs.sources.kinds.values().filter_map(|s| s.smoke.as_ref()) {
            walk_status(&smoke.stronger, &mut v);
            walk_statuses(&smoke.spills.inside, &mut v);
        }
        sources.push(("mobs.json sources".into(), v));
        let mut v = Vec::new();
        for r in self.races.values() {
            for p in &r.perks {
                if let Some(a) = &p.ability {
                    walk_statuses(&a.effects, &mut v);
                }
            }
        }
        sources.push(("races.json perks".into(), v));
        let mut v = Vec::new();
        for a in &self.loot.aspects {
            walk_status(&a.status, &mut v);
        }
        sources.push(("loot.json aspects".into(), v));
        let mut v = Vec::new();
        for a in &self.augments.augments {
            walk_statuses(&a.effects, &mut v);
        }
        sources.push(("augments.json".into(), v));
        sources.push(kit("gm.json".into(), &self.gm.abilities));
        let mut v = Vec::new();
        walk_status(&self.services.meal.status, &mut v);
        for s in self.world.statuses.values() {
            walk_status(s, &mut v);
        }
        sources.push(("services.json meal and world.json statuses".into(), v));
        sources
    }

    /// The status `id` as the data has it, whoever gives it.
    pub fn status(&self, id: &str) -> Option<&Arc<StatusDef>> {
        self.statuses.get(id)
    }

    fn validate(&self) -> Result<(), LoadError> {
        let c = &self.combat;
        if c.starter_mana_end <= 1 {
            return err("combat.json: starter_mana_end must be above level one");
        }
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
        if c.difficulty.len() != Challenge::ALL.len() {
            return err("combat.json: unexpected difficulty count");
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
        let mut previous = (0., 0., f32::INFINITY);
        for mode in Challenge::ALL {
            let Some(d) = self.combat.difficulty.get(mode.key()) else {
                return err(format!("combat.json: missing difficulty {}", mode.key()));
            };
            let next = (d.mob.hp, d.mob.damage, d.recovery);
            if !(next.0 > previous.0 && next.1 > previous.1 && next.2 > 0. && next.2 < previous.2)
                || (mode.is_normal() && next != (1., 1., 1.))
                || d.player != Power::default()
            {
                return err(format!("combat.json: invalid difficulty {}", mode.key()));
            }
            previous = next;
        }
        let flow = &self.combat.flow;
        if !(0. < flow.floor && flow.floor < 1.)
            || flow.instant_s < self.combat.tick
            || flow.meditation_mult < 1.
            || flow.combat_cap <= 0.
        {
            return err("combat.json: invalid resource flow");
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
            if !self
                .combat
                .attributes
                .profiles
                .contains_key(&cl.attribute_profile)
            {
                return err(format!(
                    "{what}: attribute_profile `{}` is not in combat.json attributes.profiles",
                    cl.attribute_profile
                ));
            }
            let skills = &self.progression.skills.list;
            for (k, v) in &cl.skills {
                if !skills.iter().any(|s| &s.id == k) {
                    return err(format!("{what}: unknown skill `{k}`"));
                }
                if !(0.0..=1.0).contains(v) {
                    return err(format!("{what}: skill `{k}` = {v} must be within 0..1"));
                }
            }
            for s in skills {
                if !cl.skills.contains_key(&s.id) {
                    return err(format!(
                        "{what}: skills needs `{}` (0 if the class lacks it)",
                        s.id
                    ));
                }
            }
            check_weapon(&what, cl)?;
            let casts = cl.abilities.iter().any(|a| a.spell);
            if casts && cl.skills["spellcraft"] <= 0.0 {
                return err(format!("{what}: casts spells but has no spellcraft"));
            }
            if let Some(cu) = self.items.class_use.get(id) {
                for kind in cu.weapons.iter().filter(|k| *k != "shield") {
                    let sk = self.progression.skills.weapon_skill(Some(kind));
                    if sk.and_then(|k| cl.skills.get(k)).copied().unwrap_or(0.0) <= 0.0 {
                        return err(format!(
                            "{what}: may use `{kind}` (items.json class_use) but has no skill for it"
                        ));
                    }
                }
            }
            check_kit(&what, &cl.abilities, &cl.rotation, &pet_ids)?;
            let pools: BTreeSet<Resource> = cl.pools.iter().map(|p| p.resource).collect();
            if !cl.pools.first().is_some_and(|p| p.starts_full)
                || cl.pools.iter().any(|p| {
                    [
                        p.regen_combat,
                        p.regen_combat_pct,
                        p.regen_rest,
                        p.regen_rest_pct,
                        p.decay_rest,
                    ]
                    .iter()
                    .any(|n| !n.is_finite() || *n < 0.)
                        || (p.starts_full
                            && (p.decay_rest != 0.
                                || p.regen_combat + p.regen_combat_pct <= 0.
                                || p.regen_rest + p.regen_rest_pct <= 0.))
                        // Charges are kept until spent (Arnd, 2026-12-16).
                        || (p.decay_rest != 0. && p.regen_combat + p.regen_combat_pct <= 0.)
                })
            {
                return err(format!("{what}: invalid resource recovery"));
            }
            // Reserves pace the rotation, so no short cooldowns. A long lockout
            // on a big comeback spell is fine (Harvest of the Ley: 2 minutes,
            // Arnd 2026-12-16).
            if cl.abilities.iter().any(|a| {
                (a.cooldown != 0. && a.cooldown < LONG_COOLDOWN_S) || !a.effects.cooldowns.is_empty()
            }) {
                return err(format!(
                    "{what}: player abilities use reserves instead of cooldowns \
                     (only lockouts of {LONG_COOLDOWN_S} s or more)"
                ));
            }
            for ab in &cl.abilities {
                for cost in &ab.costs {
                    if let Some(first) = cost.starter_amount {
                        if ab.level != 1
                            || cost.resource != Resource::Mana
                            || first <= 0.0
                            || first > cost.amount
                        {
                            return err(format!("{what}: invalid starter mana cost for {}", ab.id));
                        }
                    }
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
        if !it.rarities.contains_key(&Rarity::Worn) {
            return err("items.json: rarities has no Worn");
        }
        if it.kits.magic.len() != it.rarities.len() || it.kits.magic.values().any(|m| !(0.0..=1.0).contains(m)) {
            return err("items.json: kits.magic needs a share in 0..1 for every rarity");
        }
        self.validate_crafts()?;
        for r in crate::loot::RARITIES {
            let Some(d) = it.rarities.get(&r) else {
                return err(format!("items.json: rarities has no {r:?}"));
            };
            if d.affixes.is_empty() {
                return err(format!("items.json: rarity {r:?} needs affix options"));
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
        if !(0.0..=1.0).contains(&it.lean_share) {
            return err("items.json: lean_share is a share, 0 to 1".to_string());
        }
        let mut base_ids = BTreeSet::new();
        let mut kinds = BTreeSet::new();
        for b in &it.bases {
            let what = format!("items.json base `{}`", b.id);
            if !base_ids.insert(b.id.as_str()) {
                return err(format!("{what}: duplicate id"));
            }
            kinds.insert(b.kind.as_str());
            for stat in &b.leans {
                let group = it.slots[&b.slot].group;
                let raises = |a: &crate::items::AffixDef| {
                    let family = self.loot.affix_families.iter().find(|f| f.id == a.family);
                    a.stat == *stat
                        && a.slots.as_ref().or(family.map(|f| &f.slots)).is_some_and(|s| s.contains(&group))
                        && a.only.as_ref().is_none_or(|o| o.contains(&b.slot))
                };
                if !self.loot.affixes.iter().any(raises) {
                    return err(format!("{what}: leans to {stat:?}, which no affix of its slot raises"));
                }
            }
            if !(b.armor >= 0.0 && (b.armor == 0.0 || b.armor_weight.is_none() && b.shield.is_none())) {
                return err(format!("{what}: `armor` is for a thing without armour weight or shield"));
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
                if !(0.0..=1.0).contains(&w.spell_power) {
                    return err(format!("{what}: spell_power is a share of its budget, 0 to 1"));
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
        self.validate_enchantments()?;
        self.validate_arms()?;
        self.validate_drop_tables()?;
        self.validate_affixes(&base_ids)
    }

    /// An item may only carry stats that have a price and do something.
    fn validate_stats(&self, what: &str, stats: impl Iterator<Item = crate::items::ItemStat>) -> Result<(), LoadError> {
        for stat in stats {
            if !self.items.stats.contains_key(&stat) {
                return err(format!("{what}: stat {stat:?} has no cost in items.json stats"));
            }
            if stat.takes_effect() == crate::items::StatUse::Unread {
                return err(format!(
                    "{what}: stat {stat:?} does nothing yet (ItemStat::takes_effect), so no item may carry it"
                ));
            }
        }
        Ok(())
    }

    fn validate_drop_tables(&self) -> Result<(), LoadError> {
        let lt = &self.loot;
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
            let sum: f32 = crate::loot::RARITIES
                .iter()
                .map(|r| rl.rarity.get(r).copied().unwrap_or(f32::NAN))
                .sum();
            if sum.is_nan() || (sum - 1.0).abs() >= 0.001 {
                return err(format!(
                    "loot.json: ranks.{rank:?}.rarity must list every rarity and add up to 1 (got {sum})"
                ));
            }
            if rl.rarity.contains_key(&Rarity::Worn) {
                return err(format!("loot.json: ranks.{rank:?}: Worn is carried, never rolled"));
            }
            if rl.purse_share <= 0.0 {
                return err(format!(
                    "loot.json: ranks.{rank:?}.purse_share must be positive"
                ));
            }
            if rl.items[0] > rl.items[1] {
                return err(format!("loot.json: ranks.{rank:?}.items is [min, max]"));
            }
            let odds = lt.bags.rarity.get(&rank).map_or(0.0, |o| o.values().sum::<f32>());
            match lt.bags.drop_chance.get(&rank) {
                Some(p) if (0.0..=1.0).contains(p) && odds > 0.0 => {}
                _ => {
                    return err(format!(
                        "loot.json: bags needs {rank:?} in drop_chance (0..1) and in rarity"
                    ))
                }
            }
        }
        for r in crate::loot::RARITIES {
            if lt.bags.names.get(&r).is_none_or(|n| n.is_empty()) {
                return err(format!("loot.json: bags.names has no {r:?}"));
            }
            if lt.bags.value_mult.get(&r).is_none_or(|m| *m <= 0.0) {
                return err(format!("loot.json: bags.value_mult needs {r:?} above 0"));
            }
            if !self
                .economy
                .inventory
                .bag_sizes
                .contains_key(crate::loot::bag_size_key(r))
            {
                return err(format!(
                    "economy.json: inventory.bag_sizes has no `{}` (loot bags)",
                    crate::loot::bag_size_key(r)
                ));
            }
        }
        if !(0.0..=1.0).contains(&lt.keepsake_chance) {
            return err("loot.json: keepsake_chance must be in 0..1");
        }
        for f in &self.mobs.families {
            let Some(family) = lt.mob_families.get(&f.id) else {
                return err(format!("loot.json: mob_families has no `{}`", f.id));
            };
            if !family.coin && f.tags.iter().any(|t| t == "humanoid" || t == "undead") {
                return err(format!("loot.json: `{}` must carry coin", f.id));
            }
            if !(0.0..=1.0).contains(&family.trophy_chance) {
                return err(format!("loot.json: `{}` needs trophy_chance in 0..1", f.id));
            }
        }
        if lt.co_op != "personal" {
            return err(format!(
                "loot.json: co_op `{}` is not a known loot rule (personal)",
                lt.co_op
            ));
        }
        if !(0.0..=1.0).contains(&lt.class_affix_floor) {
            return err(format!(
                "loot.json: class_affix_floor {} must be 0 to 1",
                lt.class_affix_floor
            ));
        }
        Ok(())
    }

    fn validate_affixes(&self, base_ids: &BTreeSet<&str>) -> Result<(), LoadError> {
        let it = &self.items;
        let lt = &self.loot;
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
            self.validate_stats(&what, [a.stat].into_iter())?;
            // `only` narrows the slot groups: each slot must be in one of them.
            let fam_slots = lt
                .affix_families
                .iter()
                .find(|f| f.id == a.family)
                .map(|f| &f.slots);
            let groups = a.slots.as_ref().or(fam_slots);
            for s in a.only.iter().flatten() {
                let ok = it
                    .slots
                    .get(s)
                    .is_some_and(|d| groups.is_some_and(|g| g.contains(&d.group)));
                if !ok {
                    return err(format!("{what}: only names {s:?}, outside its slot groups"));
                }
            }
        }
        let pets: BTreeSet<&str> = self.mobs.pets.iter().map(|p| p.id.as_str()).collect();
        let mut aspect_ids = BTreeSet::new();
        let mut aspect_tags = BTreeSet::new();
        for a in &lt.aspects {
            if !aspect_ids.insert(a.id.as_str()) {
                return err(format!("loot.json: duplicate aspect `{}`", a.id));
            }
            self.validate_aspect(a)?;
            aspect_tags.extend(a.tags.iter().map(|t| t.as_str()));
            if !a.status.is_enchantment() {
                return err(format!(
                    "loot.json: aspect `{}` status must be a toggle tagged aspect",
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
            if let Some(id) = &sd.signature {
                let Some(a) = lt.aspects.iter().find(|a| a.id == *id) else {
                    return err(format!("{what}: unknown signature aspect `{id}`"));
                };
                if !a.signature {
                    return err(format!("{what}: aspect `{id}` is not marked signature"));
                }
                if !self.aspect_allowed(a, self.base(&sd.base)?) {
                    return err(format!("{what}: aspect `{id}` does not fit its base"));
                }
            } else if it.rarities[&sd.rarity].enchanted {
                return err(format!("{what}: a {:?} item needs an enchantment of its own", sd.rarity));
            }
            self.validate_stats(&what, sd.raises.iter().copied())?;
            let [pre, suf] = it.rarities[&sd.rarity].affixes[0];
            if sd.raises.is_empty() || sd.raises.len() > (pre + suf) as usize {
                return err(format!("{what}: a {:?} raises 1 to {} stats", sd.rarity, pre + suf));
            }
            let slot = self.base(&sd.base)?.slot;
            let points = self.item_budget(sd.ilvl, sd.rarity, it.slots[&slot].budget) / sd.raises.len() as f32;
            if let Some(s) = sd.raises.iter().find(|s| !self.line_fits(**s, points)) {
                return err(format!("{what}: {s:?} would be too small to feel, or go over its cap"));
            }
        }
        Ok(())
    }

    fn validate_dungeonometer(&self) -> Result<(), LoadError> {
        let meter = &self.world.dungeonometer;
        if !(meter.step_m > 0.0 && meter.step_m.is_finite()) {
            return err("world.json dungeonometer needs step_m > 0");
        }
        Ok(())
    }

    fn validate_world(&self) -> Result<(), LoadError> {
        self.ai.validate()?;
        let stone = &self.world.bind.home_stone;
        if !(stone.open_s > 0.0 && stone.rest_s >= stone.open_s && stone.here_m >= 0.0)
            || ![stone.open_s, stone.rest_s, stone.here_m]
                .iter()
                .all(|v| v.is_finite())
        {
            return err(
                "world.json bind.home_stone needs open_s > 0, rest_s >= open_s and here_m >= 0",
            );
        }
        // Portal spells: cast on the user, the network's channel long, and
        // the doorway open a while.
        let class_kits = self
            .classes
            .values()
            .map(|cl| (format!("classes/{}.json", cl.id), &cl.abilities));
        let gm_kit = std::iter::once(("gm.json".to_string(), &self.gm.abilities));
        for (what, abilities) in class_kits.chain(gm_kit) {
            for a in abilities {
                let Some(p) = &a.effects.portal else { continue };
                // The GM gate has no channel of the world's: its cast is its own.
                let channel_s = match p.network {
                    crate::data::TravelNetwork::WaySpires => {
                        Some(self.world.travel.way_spires.channel_s)
                    }
                    crate::data::TravelNetwork::StarCircles => {
                        Some(self.world.travel.star_circles.channel_s)
                    }
                    crate::data::TravelNetwork::Destinations => None,
                };
                if channel_s.is_none() && what != "gm.json" {
                    return err(format!(
                        "{what}: portal ability `{}` is on the GM gate's network (only gm.json may be)",
                        a.id
                    ));
                }
                if a.target != crate::data::TargetKind::Caster {
                    return err(format!(
                        "{what}: portal ability `{}` must target self",
                        a.id
                    ));
                }
                if let Some(channel_s) = channel_s {
                    if (a.cast - channel_s).abs() > 1e-3 {
                        return err(format!(
                            "{what}: portal ability `{}` casts {} s but world.json travel channel_s is {} s",
                            a.id, a.cast, channel_s
                        ));
                    }
                }
                if p.open_s <= 0.0 {
                    return err(format!(
                        "{what}: portal ability `{}` needs open_s > 0",
                        a.id
                    ));
                }
            }
        }
        // The GM pool: abilities like any other, free, and none named like
        // a class's (a GM has both on one bar).
        let pet_ids: BTreeSet<&str> = self.mobs.pets.iter().map(|p| p.id.as_str()).collect();
        check_kit("gm.json", &self.gm.abilities, &[], &pet_ids)?;
        for a in &self.gm.abilities {
            if !a.id.starts_with("gm_") {
                return err(format!(
                    "gm.json: ability `{}` must be named gm_... (its icon and its place on the bar go by that)",
                    a.id
                ));
            }
            if !a.costs.is_empty() {
                return err(format!(
                    "gm.json: ability `{}` has a cost (a GM power is free: every class must be able to use it)",
                    a.id
                ));
            }
            if let Some(cl) = self
                .classes
                .values()
                .find(|cl| cl.abilities.iter().any(|b| b.id == a.id))
            {
                return err(format!(
                    "gm.json: ability `{}` is also a {} ability",
                    a.id, cl.id
                ));
            }
        }
        let e = &self.economy;
        if !(0.0..1.0).contains(&e.sell_ratio) {
            return err("economy.json: sell_ratio must be in 0..1");
        }
        // The cheapest thing costs 1 copper, so a higher floor would let a
        // player buy and sell back at a profit.
        if e.sell_floor > 1 {
            return err("economy.json: sell_floor must be 0 or 1 (nothing costs less than 1)");
        }
        for (name, p) in &e.prices {
            p.check_basis(name)?;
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
            || !matches!(
                e.prices
                    .get(&self.quests.trainers.price)
                    .filter(|p| p.value_share.is_none())
                    .and_then(|p| p.level.as_ref()),
                Some(PriceLevel::Of(level)) if level == "ability"
            )
        {
            return err(
                "quests.json: trainers.price must name economy.json price `trainer_ability` at the ability level",
            );
        }
        if !(1..self.progression.level_cap).contains(&self.session.party.companion_level_gap) {
            return err("session.json: companion_level_gap must be positive and below level_cap");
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
    fn index_races(race_list: Vec<RaceDef>) -> Result<BTreeMap<String, RaceDef>, LoadError> {
        let mut races = BTreeMap::new();
        for r in race_list {
            if races.insert(r.id.clone(), r.clone()).is_some() {
                return err(format!("races.json: duplicate race `{}`", r.id));
            }
        }
        Ok(races)
    }

    fn train_models(
        classes: &BTreeMap<String, ClassDef>,
        pets: &PetRules,
    ) -> Result<BTreeMap<String, Minion>, LoadError> {
        if !(1..=100).contains(&pets.minion_level_pct)
            || pets.minion.power <= 0.
            || pets.minion.damage <= 0.
        {
            return err("invalid minion strength in pet_rules");
        }
        let mut models = BTreeMap::new();
        for class in classes.values() {
            for spell in class.abilities.iter().chain(&class.utility_spells) {
                for s in &spell.effects.statuses {
                    let Some(Pastime::Train { creature, scale, count, strength, health, threat }) = s.pastime.as_deref() else {
                        continue;
                    };
                    let model = Minion {
                        model: creature.clone(),
                        scale: *scale,
                        share: MinionShare {
                            damage: strength / f32::from(*count),
                            hp: strength * health / f32::from(*count),
                            threat: *threat,
                        },
                    };
                    let ends = s.toggle || s.duration > 0.;
                    if !ends || s.on != Who::Caster || s.toggle != spell.effects.switch
                        || models.insert(Self::minion_kind(&s.id), model.clone()).is_some_and(|old| old != model)
                    {
                        return err(format!("invalid or conflicting train status {}", s.id));
                    }
                }
            }
        }
        Ok(models)
    }

    pub(crate) fn minion_kind(status: &str) -> String {
        format!("{}{status}", Self::MINION_PREFIX)
    }

    const MINION_PREFIX: &'static str = "minion:";

    pub(crate) fn train_status(kind: &str) -> Option<&str> {
        kind.strip_prefix(Self::MINION_PREFIX)
    }

    /// The model and size of a summoned train member, from its own spell.
    pub fn minion(&self, kind: &str) -> Option<(&str, f32)> {
        self.minions.get(kind).map(|m| (m.model.as_str(), m.scale))
    }

    /// What one member of a train has of `pet_rules.minion`, which is a whole train's.
    pub(crate) fn minion_share(&self, kind: &str) -> MinionShare {
        self.minions.get(kind).map_or(MinionShare { damage: 1., hp: 1., threat: 1. }, |m| m.share)
    }

    pub fn pet(&self, id: &str) -> Result<&PetDef, LoadError> {
        if self.minion(id).is_some() {
            return Ok(&self.mobs.pet_rules.minion);
        }
        self.mobs
            .pets
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| LoadError(format!("unknown pet `{id}`")))
    }
    /// Combat rules added in systems pass 3 (GAPS CMB-11..21, PRG-07, STA-10,
    /// CLS-07, CLS-09): stacking groups, roots, masteries, perks, songs, forms.
    fn validate_pass3(&self) -> Result<(), LoadError> {
        let c = &self.combat;
        let cc = &c.cc;
        if cc.dr_window <= 0.0 || cc.control_check <= 0.0 {
            return err("combat.json: cc.dr_window and cc.control_check must be positive");
        }
        check_cc_fractions(cc)?;
        if !(0.0..=1.0).contains(&c.land_level_share) {
            return err("combat.json: land_level_share must be a fraction in [0, 1]");
        }
        if !(0.0..=1.0).contains(&c.dot_miss_share) {
            return err("combat.json: dot_miss_share must be a fraction");
        }
        if !(0.0..=30.0).contains(&cc.interrupt_lockout) {
            return err("combat.json: cc.interrupt_lockout must be 0 to 30 seconds");
        }
        for (k, v) in [
            ("duration_cap", cc.duration_cap),
            ("resist_cap", cc.resist_cap),
            ("root_break_standard", cc.root_break_standard),
        ] {
            if !(0.0..=1.0).contains(&v) {
                return err(format!("combat.json: cc.{k} = {v} must be a fraction"));
            }
        }
        if c.songs.max_songs == 0 || c.songs.range <= 0.0 {
            return err("combat.json: songs.max_songs and songs.range must be above 0");
        }
        if c.over_power.ramp_levels < 1.0 || c.over_power.cap < 0.0 {
            return err("combat.json: over_power.ramp_levels must be ≥ 1 and cap ≥ 0");
        }
        let all_ids: BTreeSet<&str> = self
            .classes
            .values()
            .flat_map(|cl| cl.abilities.iter().map(|a| a.id.as_str()))
            .collect();
        for id in &c.forms.spells_allowed {
            if !all_ids.contains(id.as_str()) {
                return err(format!(
                    "combat.json: forms.spells_allowed names unknown ability `{id}`"
                ));
            }
        }

        let families = (self.mobs.families.iter()).map(|f| ("family", &f.id, &f.passives));
        let pets = (self.mobs.pets.iter()).map(|p| ("pet", &p.id, &p.passives));
        for (kind, id, passives) in families.chain(pets) {
            if let Some(p) = passives.iter().find(|p| !p.toggle) {
                return err(format!("mobs.json {kind} `{id}`: passive `{}` must be a toggle", p.id));
            }
        }
        let sources = self.status_sources();
        for (what, list) in &sources {
            for s in list {
                if let Some(g) = &s.group {
                    let Some(group) = c.stacking.get(g) else {
                        return err(format!(
                            "{what}: status `{}` is in unknown stacking group `{g}` (combat.json stacking)",
                            s.id
                        ));
                    };
                    if let Some(stat) = group.stat {
                        if !s.mods.iter().any(|m| m.stat == stat) {
                            return err(format!(
                                "{what}: status `{}` is in stacking group `{g}` but has no {stat:?} modifier to compare",
                                s.id
                            ));
                        }
                    }
                }
                if s.cc == Some(Cc::Root)
                    && s.break_chance_on_hit <= 0.0
                    && !s.tags.iter().any(|t| t == "unbreakable")
                {
                    return err(format!(
                        "{what}: root `{}` needs break_chance_on_hit (standard {}) or the tag `unbreakable`",
                        s.id, cc.root_break_standard
                    ));
                }
            }
        }

        self.validate_masteries()?;

        // Racial perks: named numbers only from the known list.
        let keys: BTreeSet<&str> = PERK_VALUES.iter().map(|(k, _)| *k).collect();
        for r in self.races.values() {
            for p in &r.perks {
                for k in p.values.keys() {
                    if !keys.contains(k.as_str()) {
                        return err(format!(
                            "races.json: race `{}` perk `{}` has unknown value `{k}` (data::PERK_VALUES)",
                            r.id, p.id
                        ));
                    }
                }
                if let Some(a) = &p.ability {
                    check_kit(
                        &format!("races.json race `{}`", r.id),
                        std::slice::from_ref(a),
                        &[],
                        &BTreeSet::new(),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn validate_masteries(&self) -> Result<(), LoadError> {
        let paths = &self.progression.masteries;
        if paths.active != 1 || paths.swap_at != "meditation" || paths.swap_cost_hours != 0.0 {
            return err("progression.json: masteries require one active path and free changes during meditation");
        }
        let levels = &paths.tier_levels;
        if levels.is_empty()
            || levels[0] == 0
            || levels.windows(2).any(|p| p[0] >= p[1])
            || levels.last().is_some_and(|l| *l > self.progression.level_cap)
        {
            return err("progression.json: mastery tiers need increasing levels within the level cap");
        }
        // Masteries: three per class, tiers at the progression levels, real abilities.
        let tiers = &self.progression.masteries.tier_levels;
        for (id, cl) in &self.classes {
            let what = format!("classes/{id}.json");
            if cl.masteries.len() != 3 {
                return err(format!(
                    "{what}: needs exactly 3 masteries, has {}",
                    cl.masteries.len()
                ));
            }
            let kit_ids: BTreeSet<&str> = cl.abilities.iter().map(|a| a.id.as_str()).collect();
            let pets: BTreeSet<&str> = self.mobs.pets.iter().map(|p| p.id.as_str()).collect();
            let mut seen = BTreeSet::new();
            for m in &cl.masteries {
                if !seen.insert(m.id.as_str()) {
                    return err(format!("{what}: duplicate mastery `{}`", m.id));
                }
                let levels: Vec<u32> = m.tiers.iter().map(|t| t.level).collect();
                if &levels != tiers {
                    return err(format!(
                        "{what}: mastery `{}` has tiers at {levels:?}, progression.json says {tiers:?}",
                        m.id
                    ));
                }
                for t in &m.tiers {
                    if t.passives.is_empty() && t.augments.is_empty() {
                        return err(format!(
                            "{what}: mastery `{}` tier {} has no playable effects",
                            m.id, t.level
                        ));
                    }
                    for p in &t.passives {
                        if !p.toggle {
                            return err(format!(
                                "{what}: mastery `{}` passive `{}` must be a toggle",
                                m.id, p.id
                            ));
                        }
                        let fx = Effects {
                            statuses: vec![p.clone()],
                            ..Default::default()
                        };
                        check_effects(&what, &m.id, &fx, &pets)?;
                    }
                    for a in &t.augments {
                        if !kit_ids.contains(a.ability.as_str()) {
                            return err(format!(
                                "{what}: mastery `{}` augments unknown ability `{}`",
                                m.id, a.ability
                            ));
                        }
                        if a.cooldown_mult <= 0.0 || a.cost_mult < 0.0 || a.cast_mult <= 0.0
                            || a.duration_mult <= 0.0 || a.range_add_m < 0.0
                            || !(0.0 < a.charm_break_mult && a.charm_break_mult <= 1.0) {
                            return err(format!(
                                "{what}: mastery `{}` augment on `{}` has an invalid multiplier",
                                m.id, a.ability
                            ));
                        }
                        if let Some(fx) = &a.effects {
                            check_effects(&what, &m.id, fx, &pets)?;
                            for cd in &fx.cooldowns {
                                if !kit_ids.contains(cd.ability.as_str()) {
                                    return err(format!(
                                        "{what}: mastery `{}` changes the cooldown of unknown ability `{}`",
                                        m.id, cd.ability
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    pub fn delta_row(&self, delta: i32) -> &DeltaRow {
        let i = (delta.clamp(-8, 8) + 8) as usize;
        &self.combat.level_delta[i]
    }

    /// A level-delta column at a fractional delta (Heroic Over-Power makes
    /// deltas fractional), interpolated between the table's rows.
    pub fn delta_lerp(&self, delta: f32, col: impl Fn(&DeltaRow) -> f32) -> f32 {
        let d = delta.clamp(-8.0, 8.0);
        let lo = d.floor();
        let t = d - lo;
        let a = col(self.delta_row(lo as i32));
        if t <= 0.0 {
            return a;
        }
        a + (col(self.delta_row(lo as i32 + 1)) - a) * t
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

/// A class's weapon: a skill the class has, and close arms only on a bow
/// class, in a hand style, with a skill it has.
fn check_weapon(what: &str, cl: &ClassDef) -> Result<(), LoadError> {
    let has = |skill: &str| cl.skills.get(skill).copied().unwrap_or(0.0) > 0.0;
    if !has(&cl.weapon.skill) {
        return err(format!(
            "{what}: weapon.skill `{}` must be a skill the class has",
            cl.weapon.skill
        ));
    }
    if let Some(close) = &cl.weapon.close {
        if cl.weapon.style != WeaponStyle::Ranged
            || close.style == WeaponStyle::Ranged
            || !(close.within > 0.0 && close.delay > 0.0)
            || !has(&close.skill)
        {
            return err(format!(
                "{what}: weapon.close is for a bow class: a hand style, a skill it has, a positive delay and within"
            ));
        }
    }
    Ok(())
}

pub(crate) fn check_kit(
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
        if a.min_range < 0.0 || (a.min_range > 0.0 && (a.target != TargetKind::Enemy || a.range <= a.min_range)) {
            return err(format!(
                "{what}: ability `{}`: min_range needs an enemy target and a range beyond it",
                a.id
            ));
        }
        check_effects(what, &a.id, &a.effects, pets)?;
        if (a.costs.iter()).any(|c| c.pct_of_base != 0.0 && c.base_pool.is_none()) {
            return err(format!(
                "{what}: ability `{}` has a pct_of_base cost, which only a class ability with that pool may have",
                a.id
            ));
        }
        if let Some(area) = a.caster_pulse() {
            if a.target != TargetKind::Enemy || !a.dodgeable || a.cast <= 0.0 || area.radius <= 0.0
            {
                return err(format!(
                    "{what}: pulse `{}` needs a dodgeable enemy cast and a positive radius",
                    a.id
                ));
            }
        }
        // A toggle on the user can always be turned off again: using it again does.
        let fx = &a.effects;
        if fx.persistent_cooldown && (!a.cooldown.is_finite() || a.cooldown <= 0.) {
            return err(format!("{what}: ability `{}` needs a positive persistent cooldown", a.id));
        }
        if fx.preserve_stealth && a.target != TargetKind::Caster {
            return err(format!("{what}: only self-targeted actions may preserve stealth (`{}`)", a.id));
        }
        if !fx.switch && fx.statuses.iter().any(|s| s.toggle && s.on == Who::Caster) {
            return err(format!(
                "{what}: ability `{}` puts a toggle on its user, so it must be a switch (`\"switch\": true`)",
                a.id
            ));
        }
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
    for a in abilities {
        if a.pet_first && a.target != TargetKind::Ally {
            return err(format!("{what}: `{}`: pet_first is for spells on a friend", a.id));
        }
    }
    for step in rotation {
        let Some(a) = abilities.iter().find(|a| a.id == step.ability) else {
            return err(format!(
                "{what}: rotation uses unknown ability `{}`",
                step.ability
            ));
        };
        if step.aim != Aim::Foe && a.target != TargetKind::Ally {
            return err(format!("{what}: rotation aims `{}` at a friend, but it is not for friends", step.ability));
        }
        // Else the step's condition stays true and it is cast without end.
        let for_pet = |c: &Condition| matches!(c, Condition::PetLacks { .. } | Condition::PetHpBelow { .. });
        if step.when.iter().any(for_pet) && a.target == TargetKind::Ally && !a.pet_first {
            return err(format!(
                "{what}: rotation casts `{}` for the pet, so it needs `pet_first`",
                step.ability
            ));
        }
        if a.sim_unsupported.is_some() {
            return err(format!(
                "{what}: rotation uses `{}`, which is marked sim_unsupported",
                step.ability
            ));
        }
    }
    Ok(())
}

/// Every status inside `fx`, including those in pulses and procs.
/// Binds every `pct_of_base` cost and upkeep of a class to its reference
/// pool of that resource, so it can be priced at any level.
pub(crate) fn bind_class_pools(
    c: &mut ClassDef,
    pools: &BTreeMap<Resource, BasePool>,
) -> Result<(), LoadError> {
    type Bind<'a> = dyn Fn(&mut Cost) -> Result<(), LoadError> + 'a;
    fn statuses(fx: &mut Effects, bind: &Bind) -> Result<(), LoadError> {
        for s in &mut fx.statuses {
            status(s, bind)?;
        }
        Ok(())
    }
    fn status(s: &mut StatusDef, bind: &Bind) -> Result<(), LoadError> {
        if let Some(u) = &mut s.upkeep {
            bind(u)?;
        }
        if let Some(Periodic::Pulse { effects, .. }) = &mut s.periodic {
            statuses(effects, bind)?;
        }
        for pr in &mut s.procs {
            for record in &mut pr.effects {
                statuses(record, bind)?;
            }
        }
        Ok(())
    }
    let class = c.id.clone();
    let bind = |cost: &mut Cost| -> Result<(), LoadError> {
        if cost.pct_of_base == 0.0 {
            return Ok(());
        }
        let Some(p) = pools.get(&cost.resource) else {
            return err(format!(
                "classes/{class}.json: a pct_of_base cost of {:?}, a pool the class does not have",
                cost.resource
            ));
        };
        cost.base_pool = Some(p.clone());
        Ok(())
    };
    for a in c.abilities.iter_mut().chain(&mut c.utility_spells) {
        for cost in &mut a.costs {
            bind(cost)?;
        }
        statuses(&mut a.effects, &bind)?;
    }
    for t in c.masteries.iter_mut().flat_map(|m| &mut m.tiers) {
        for p in &mut t.passives {
            status(p, &bind)?;
        }
        for fx in t.augments.iter_mut().filter_map(|a| a.effects.as_mut()) {
            statuses(fx, &bind)?;
        }
    }
    for st in c.utilities.iter_mut().filter_map(|u| u.status.as_mut()) {
        status(st, &bind)?;
    }
    for p in &mut c.passives {
        status(&mut p.status, &bind)?;
    }
    Ok(())
}

fn walk_statuses<'a>(fx: &'a Effects, out: &mut Vec<&'a StatusDef>) {
    let mut ground = fx.ground.as_deref();
    while let Some(g) = ground {
        walk_statuses(&g.inside, out);
        ground = g.lit.as_deref();
    }
    for s in &fx.statuses {
        walk_status(s, out);
    }
}

fn walk_status<'a>(s: &'a StatusDef, out: &mut Vec<&'a StatusDef>) {
    out.push(s);
    if let Some(Periodic::Pulse { effects, .. }) = &s.periodic {
        walk_statuses(effects, out);
    }
    for pr in &s.procs {
        for record in &pr.effects {
            walk_statuses(record, out);
        }
    }
}

pub(crate) fn check_effects(
    what: &str,
    id: &str,
    fx: &Effects,
    pets: &BTreeSet<&str>,
) -> Result<(), LoadError> {
    let mut ground = fx.ground.as_deref();
    while let Some(g) = ground {
        if g.radius <= 0.0 || g.duration <= 0.0 || g.delay < 0.0 || g.lit.is_some() != g.lit_by.is_some() {
            return err(format!("{what}: `{id}` ground `{}`: needs a radius, a duration, and `lit` with `lit_by`", g.kind));
        }
        if g.inside.ground.is_some() {
            return err(format!("{what}: `{id}` ground `{}`: ground lays no ground", g.kind));
        }
        check_effects(what, id, &g.inside, pets)?;
        ground = g.lit.as_deref();
    }
    if fx.raise_fallen.is_some_and(|r| r.range <= 0.0 || !(0.0..=1.0).contains(&r.health)) {
        return err(format!("{what}: `{id}` raise_fallen: needs a range and a share of health"));
    }
    if let Some(p) = &fx.summon {
        if !pets.contains(p.as_str()) {
            return err(format!("{what}: ability `{id}` summons unknown pet `{p}`"));
        }
    }
    if fx.switch && !fx.statuses.iter().any(|s| s.toggle && s.on == Who::Caster) {
        return err(format!(
            "{what}: ability `{id}` is a switch but puts no toggle status on its user"
        ));
    }
    for s in &fx.statuses {
        if s.cc == Some(Cc::Charm) {
            if s.toggle || s.duration != 0.0 || s.break_chance_on_hit != 0.0 {
                return err(format!("{what}: charm {} takes its timing from combat.json", s.id));
            }
        } else if !s.toggle && s.duration <= 0.0 {
            return err(format!(
                "{what}: ability `{id}` status `{}` needs a duration or `toggle`",
                s.id
            ));
        }
        for p in &s.procs {
            if p.around < 0.0 || (p.school.is_some() && !matches!(p.trigger, Trigger::OnHit | Trigger::OnCrit)) {
                return err(format!("{what}: `{id}` status `{}`: a proc's `school` needs on_hit or on_crit, its `around` metres", s.id));
            }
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
        if (s.upkeep.as_ref()).is_some_and(|u| u.pct_of_base != 0.0 && u.base_pool.is_none()) {
            return err(format!(
                "{what}: ability `{id}` status `{}` has a pct_of_base upkeep, which only a class's own status with that pool may have",
                s.id
            ));
        }
        if s.upkeep.is_some() && !s.toggle {
            return err(format!(
                "{what}: ability `{id}` status `{}` has an upkeep but is no toggle",
                s.id
            ));
        }
        if let Some(Periodic::Pulse { effects, .. }) = &s.periodic {
            check_effects(what, id, effects, pets)?;
        }
        for pr in &s.procs {
            for record in &pr.effects {
                check_effects(what, id, record, pets)?;
            }
        }
    }
    Ok(())
}

/// `cc.dr_steps` are fractions in (0, 1]; each `cc.miss_share` is the share
/// of misses a kind keeps, a fraction.
fn check_cc_fractions(cc: &crate::data::CcRules) -> Result<(), LoadError> {
    if !cc.valid_control_bands() || cc.duration_kinds.contains(&Cc::Charm) {
        return err("combat.json: control_bands must span zero without gaps, with non-increasing timers and non-decreasing break chances below 100%, and permanent_charm_pct must lie between 1 and 99");
    }
    if !cc.charm_threat_hits.is_finite() || cc.charm_threat_hits <= 0.0 {
        return err("combat.json: charm_threat_hits must be positive");
    }
    if cc.dr_steps.is_empty() || cc.dr_steps.iter().any(|f| !(*f > 0.0 && *f <= 1.0)) {
        return err("combat.json: cc.dr_steps must be fractions in (0, 1]");
    }
    match cc.miss_share.iter().find(|(_, v)| !(0.0..=1.0).contains(*v)) {
        Some((k, v)) => err(format!("combat.json: cc.miss_share {k:?} = {v} must be a fraction")),
        None => Ok(()),
    }
}
