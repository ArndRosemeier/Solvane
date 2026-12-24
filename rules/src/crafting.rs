//! Tradeskills, recipes, gathering, salvage and reforging: `data/crafting.json`
//! (GAPS CRF-01..05). `CraftingFile::skill_up_chance` and `success_chance` are
//! the only crafting formulas.

use crate::data::Rarity;
use crate::load::{LoadError, Rules};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CraftingFile {
    pub note: String,
    pub skill: CraftSkill,
    pub skill_up: SkillUp,
    pub success: Success,
    pub stations: Vec<Station>,
    pub tradeskills: Vec<Tradeskill>,
    pub recipes: Vec<Recipe>,
    pub gathering: Gathering,
    pub salvage: Salvage,
    pub reforge: Reforge,
    pub aspect_extraction: AspectExtraction,
    pub masterwork: Masterwork,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CraftSkill {
    pub cap: f32,
    pub start: f32,
    /// Crafts a character may hold above the last-but-one tier at once.
    pub masters: u32,
    pub tiers: Vec<SkillTier>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillTier {
    pub id: String,
    pub max: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillUp {
    pub base: f32,
    pub min: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Success {
    pub base: f32,
    pub per_point: f32,
    pub min: f32,
    pub max: f32,
    pub lose_on_fail: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Station {
    pub id: String,
    #[serde(rename = "where")]
    pub place: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tradeskill {
    pub id: String,
    pub name: String,
    /// `craft` or `gathering`.
    pub kind: String,
    pub station: String,
    pub makes: String,
    /// `all`, `classes:a,b`, `race:x`, or alternatives joined by `|`
    /// (`race:goblin|faction:cinderwick_trade_cartels>=amiably`).
    pub open_to: String,
    #[serde(default)]
    pub bonus: Vec<SkillBonus>,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SkillBonus {
    #[serde(default)]
    pub race: Option<String>,
    #[serde(default)]
    pub class: Option<String>,
    /// Starting skill added (and the cap is unchanged).
    pub skill: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub id: String,
    pub skill: String,
    pub difficulty: f32,
    pub trivial: f32,
    pub inputs: BTreeMap<String, u32>,
    pub output: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Gathering {
    pub node_kinds: Vec<NodeKind>,
    pub tier_per_levels: u32,
    pub nodes_per_km2: f32,
    pub skill_for_tier: crate::data::Curve,
    pub star_ash: StarAshNodes,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NodeKind {
    pub id: String,
    pub skill: String,
    /// Seconds until a gathered node returns; 0 = never depletes or one-off.
    pub respawn_s: f32,
    #[serde(rename = "yield")]
    pub amount: [u32; 2],
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StarAshNodes {
    pub clusters_per_event: u32,
    pub lifetime_s: f32,
    pub min_level: u32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Salvage {
    pub yields: BTreeMap<Rarity, SalvageYield>,
    #[serde(rename = "where")]
    pub place: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SalvageYield {
    pub scraps: [u32; 2],
    /// Chance of one regional essence.
    pub essence: f32,
    pub star_ash_shards: u32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Reforge {
    pub rarities: Vec<Rarity>,
    pub shards: BTreeMap<Rarity, u32>,
    pub essence: u32,
    pub fee: String,
    pub locks_slot: bool,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AspectExtraction {
    pub rarities: Vec<Rarity>,
    pub signature: bool,
    pub imprint_into: Vec<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Masterwork {
    pub quality: [f32; 2],
    pub extra_tempering: String,
    pub note: String,
}

impl CraftingFile {
    /// Chance one combine raises `skill` on a recipe of `trivial` (`bonus`: racial skill-up rate).
    pub fn skill_up_chance(&self, skill: f32, trivial: f32, bonus: f32) -> f32 {
        if skill >= trivial || skill >= self.skill.cap {
            return 0.0;
        }
        (self.skill_up.base * (trivial - skill) / trivial).max(self.skill_up.min) * (1.0 + bonus)
    }

    /// Chance a combine at `skill` succeeds on a recipe of `difficulty`.
    pub fn success_chance(&self, skill: f32, difficulty: f32) -> f32 {
        let s = &self.success;
        (s.base + s.per_point * (skill - difficulty)).clamp(s.min, s.max)
    }

    /// Gathering tier of a node in a zone of `level` (1-based).
    pub fn node_tier(&self, level: u32) -> u32 {
        level.div_ceil(self.gathering.tier_per_levels).max(1)
    }
}

impl Rules {
    pub(crate) fn validate_crafting(&self) -> Result<(), LoadError> {
        let c = &self.crafting;
        let e = |m: String| Err(LoadError(format!("crafting.json: {m}")));
        if c.skill.tiers.is_empty()
            || c.skill.tiers.windows(2).any(|w| w[0].max >= w[1].max)
            || c.skill.tiers.last().map(|t| t.max) != Some(c.skill.cap)
        {
            return e("skill.tiers must rise and end at skill.cap".into());
        }
        if !(c.success.min <= c.success.base
            && c.success.base <= c.success.max
            && c.success.max <= 1.0)
        {
            return e("success needs min ≤ base ≤ max ≤ 1".into());
        }
        let stations: BTreeSet<&str> = c.stations.iter().map(|s| s.id.as_str()).collect();
        let skills: BTreeSet<&str> = c.tradeskills.iter().map(|t| t.id.as_str()).collect();
        if skills.len() != c.tradeskills.len() {
            return e("duplicate tradeskill".into());
        }
        let tiers: Vec<&str> = self.factions.tiers.iter().map(|t| t.id.as_str()).collect();
        for t in &c.tradeskills {
            if !stations.contains(t.station.as_str()) {
                return e(format!(
                    "tradeskill `{}` uses unknown station `{}`",
                    t.id, t.station
                ));
            }
            if t.kind != "craft" && t.kind != "gathering" {
                return e(format!(
                    "tradeskill `{}` kind must be craft or gathering",
                    t.id
                ));
            }
            for alt in t.open_to.split('|') {
                let ok = match alt.split_once(':') {
                    None => alt == "all",
                    Some(("classes", list)) => {
                        list.split(',').all(|c| self.classes.contains_key(c))
                    }
                    Some(("race", r)) => self.races.contains_key(r),
                    Some(("faction", rule)) => rule
                        .split_once(">=")
                        .is_some_and(|(f, tier)| self.faction(f).is_ok() && tiers.contains(&tier)),
                    _ => false,
                };
                if !ok {
                    return e(format!(
                        "tradeskill `{}` has a bad open_to part `{alt}`",
                        t.id
                    ));
                }
            }
            for b in &t.bonus {
                let ok = match (&b.race, &b.class) {
                    (Some(r), None) => self.races.contains_key(r),
                    (None, Some(cl)) => self.classes.contains_key(cl),
                    _ => false,
                };
                if !ok {
                    return e(format!(
                        "tradeskill `{}` bonus needs exactly one known race or class",
                        t.id
                    ));
                }
            }
        }
        for r in &c.recipes {
            if !skills.contains(r.skill.as_str()) {
                return e(format!(
                    "recipe `{}` uses unknown tradeskill `{}`",
                    r.id, r.skill
                ));
            }
            if !(r.difficulty < r.trivial && r.trivial <= c.skill.cap) {
                return e(format!(
                    "recipe `{}` needs difficulty < trivial ≤ cap",
                    r.id
                ));
            }
            if r.inputs.is_empty() {
                return e(format!("recipe `{}` has no inputs", r.id));
            }
        }
        for n in &c.gathering.node_kinds {
            if !skills.contains(n.skill.as_str()) {
                return e(format!("node `{}` uses unknown skill `{}`", n.id, n.skill));
            }
            if n.amount[0] == 0 || n.amount[0] > n.amount[1] {
                return e(format!(
                    "node `{}` yield must be a rising pair from 1",
                    n.id
                ));
            }
        }
        for r in [
            Rarity::Worn,
            Rarity::Common,
            Rarity::Uncommon,
            Rarity::Rare,
            Rarity::Exquisite,
            Rarity::Mythic,
        ] {
            if !c.salvage.yields.contains_key(&r) {
                return e(format!("salvage.yields needs {r:?}"));
            }
        }
        for r in &c.reforge.rarities {
            if !c.reforge.shards.contains_key(r) {
                return e(format!("reforge.shards needs {r:?}"));
            }
        }
        if !stations.contains(c.salvage.place.as_str()) {
            return e(format!(
                "salvage happens at unknown station `{}`",
                c.salvage.place
            ));
        }
        if !self.economy.prices.contains_key("reforge_fee") {
            return e(
                "reforge.fee points at economy.json prices.reforge_fee, which is missing".into(),
            );
        }
        Ok(())
    }
}
