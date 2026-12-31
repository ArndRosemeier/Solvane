//! `combat-sim --region ID`: the groups that live in a region of the open
//! land, judged as those of a dungeon are ([`crate::dungeon`]).
//!
//! Where each of them stands is the planner's business (the game's
//! `--region-walk`). This takes every recipe the region names, at the lowest
//! and the highest level it can have there, with as few and as many in it as
//! the recipe allows, and lets all of them fight together.

use crate::dungeon::{read, Mobs};
use serde::Deserialize;
use solvane_rules::Rules;
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Deserialize)]
struct Map {
    regions: Vec<Region>,
}

#[derive(Deserialize)]
struct Region {
    id: String,
    levels: [u32; 2],
}

/// What this needs of `data/world/veridia/regions/<id>.json`.
#[derive(Deserialize)]
struct Life {
    #[serde(default)]
    life: Vec<Line>,
    #[serde(default)]
    at_places: Vec<Line>,
}

#[derive(Deserialize)]
struct Line {
    recipe: String,
}

/// What this needs of `data/areas/camps/<recipe>.json`.
#[derive(Deserialize)]
struct Recipe {
    mobs: Vec<Kind>,
}

#[derive(Deserialize)]
struct Kind {
    creature: String,
    count: [u32; 2],
    /// Levels above or below the others.
    #[serde(default)]
    level: i32,
}

/// Every group of the region under the id of its recipe.
pub fn fights(rules: &Rules, data: &Path, id: &str) -> Result<Vec<(String, Mobs)>, String> {
    let world = data.join("world/veridia");
    let regions = read::<Map>(&world.join("map.json"))?.regions;
    let Some(region) = regions.iter().find(|r| r.id == id).or_else(|| regions.iter().find(|r| r.id.starts_with(id))) else {
        let ids: Vec<String> = regions.into_iter().map(|r| r.id).collect();
        return Err(format!("no region `{id}`. There are: {}", ids.join(", ")));
    };
    let life: Life = read(&world.join(format!("regions/{}.json", region.id)))?;
    let recipes: BTreeSet<String> = life.life.into_iter().chain(life.at_places).map(|l| l.recipe).collect();
    let mut out = vec![];
    for name in recipes {
        let recipe: Recipe = read(&data.join(format!("areas/camps/{name}.json")))?;
        for level in region.levels {
            for most in [0, 1] {
                let mut mobs = vec![];
                for k in &recipe.mobs {
                    let [lo, hi] = rules.creature(&k.creature).map_err(|e| e.to_string())?.levels;
                    let level = level.saturating_add_signed(k.level).clamp(lo, hi);
                    mobs.extend((0..k.count[most]).map(|_| (k.creature.clone(), level)));
                }
                out.push((name.clone(), mobs));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_region_with_life_has_groups_at_levels_their_creatures_have() {
        let (rules, data) = (solvane_rules::test_rules(), solvane_base::repo::data());
        for f in std::fs::read_dir(data.join("world/veridia/regions")).unwrap() {
            let id = f.unwrap().path().file_stem().unwrap().to_str().unwrap().to_string();
            for (recipe, mobs) in fights(rules, data, &id).unwrap() {
                for (creature, level) in mobs {
                    let [lo, hi] = rules.creature(&creature).unwrap().levels;
                    assert!((lo..=hi).contains(&level), "{id}: {recipe}: {creature} at level {level}");
                }
            }
        }
        assert!(!fights(rules, data, "cinderwick").unwrap().is_empty());
        assert!(fights(rules, data, "nowhere").is_err());
    }
}
