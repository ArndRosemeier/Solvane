//! Fixed caches use the ordinary exploration treasure pass. No part of a
//! quest, including the hand lock, depends on the chest still being full.
use super::ID;
use crate::dungeon::delves::treasure::Cache;
use solvane_areas::{continent::Continent, dungeon::Warren, noise::hash3};
use solvane_rules::{inventory::Thing, LootSource, Rules};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    id: String,
    at: [f32; 3],
    yaw: f32,
    level: u32,
}

fn sites() -> Result<Vec<Site>, String> {
    let path = crate::game_root().join("../data/world/veridia/underways_treasure.json");
    solvane_base::files::read_json(&path)
}

impl Site {
    fn floor(&self, w: &Warren) -> Result<[f32; 3], String> {
        let [x, y, z] = self.at;
        let floor = w
            .dry_floor_below([x, y + 1.5, z], 2.)
            .filter(|h| (y - h).abs() < 0.35)
            .ok_or_else(|| format!("Underways cache {} needs a dry landing", self.id))?;
        Ok([x, floor, z])
    }
}

pub(in crate::dungeon) fn treasure(land: &Continent, rules: &Rules) -> Result<Vec<Cache>, String> {
    let Some(w) = land.dungeons.iter().find(|w| w.id() == ID) else {
        return Ok(Vec::new());
    };
    let mut caches = Vec::new();
    for site in sites()? {
        let at = site.floor(w)?;
        let region = &land.map.regions[land.region_index(at[0], at[2])];
        let seed = hash3(land.map.seed ^ 0x554e4452, at[0] as i64, at[2] as i64);
        let item = rules
            .loot(
                &LootSource::Treasure {
                    level: site.level,
                    region: land.map.region_continent(region),
                },
                seed,
            )
            .and_then(|roll| roll.one())
            .map_err(|e| format!("{}: {e}", site.id))?;
        caches.push(Cache {
            id: format!("underways/{}", site.id),
            at,
            yaw_deg: site.yaw,
            reward: Thing::Gear(Box::new(item)),
        });
    }
    Ok(caches)
}

#[test]
#[ignore = "slow: load the carved floors, including the two raised survey shelves"]
fn every_cache_has_a_dry_approach_and_the_shelves_need_a_jump() {
    let w = Warren::load(&crate::game_root().join("../data/dungeons"), ID).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for site in sites().unwrap() {
        assert!(seen.insert(site.id.clone()));
        let [x, y, z] = site.floor(&w).unwrap();
        let (s, c) = site.yaw.to_radians().sin_cos();
        let f = w
            .dry_floor_below([x + 1.5 * s, y + 1.5, z + 1.5 * c], 2.)
            .unwrap();
        assert!((f - y).abs() < 0.42, "{}", site.id);
        if matches!(site.id.as_str(), "intake" | "top_gauge") {
            assert!(w.on_raised_deck([x, y, z]));
            let ground = w.dry_floor_below([x + 7.5, y + 0.5, z], 4.).unwrap();
            assert!((1.3..2.11).contains(&(y - ground)));
        }
    }
}
