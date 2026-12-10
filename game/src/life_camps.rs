//! The world's life (W4): camps the plan puts over the alpha regions.
//!
//! `solvane_areas::life` reads the regions' spawn tables and the camp
//! recipes (`data/world/<map>/regions/`, `data/areas/camps/`), lays a level
//! field over the map and plans the camps on the land; this file turns that
//! plan into the game's [`Camp`]s, checked like the hand-placed ones, with
//! the land's habitat (meadow, wood's edge, wood) from the critters' ground.
//! The host lets them sleep while no player is near (`host_sleep.rs`).

use crate::ambient::CritterLand;
use crate::encounters::{check_camp, Camp, CampMob, CampSite, CreatureLooks, Patrol};
use engine::prelude::{CritterGround, Habitat};
use solvane_areas::life::{plan_camps, Clash, LevelField, LifeData, LifeLand, PlannedCamp};
use solvane_areas::places::{KeepOut, PlacedPocket};
use solvane_areas::pockets::PocketsFile;
use solvane_rules::Rules;
use std::path::Path;

/// The seed of the world's camps (the same world for everyone).
pub const SEED: u64 = 0x1F_E5EE_D004;

impl LifeLand for CritterLand {
    fn habitat(&self, x: f32, z: f32) -> Option<&'static str> {
        match CritterGround::habitat(self, x, z) {
            Habitat::Meadow => Some("meadow"),
            Habitat::WoodEdge => Some("wood_edge"),
            Habitat::Wood => Some("wood"),
            _ => None,
        }
    }
}

/// The world's life as planned: the game's camps, the habitat pockets they
/// live in, and the level field they were planned on.
pub struct WorldLife {
    pub camps: Vec<Camp>,
    pub pockets: Vec<PlacedPocket>,
    /// Where patrols of enemy factions pass each other.
    pub clashes: Vec<Clash>,
    pub field: LevelField,
}

/// What habitat pockets keep clear of: the story pockets
/// (`data/world/<map>/pockets.json`) and 30 m round each.
pub fn story_keep_outs(data: &Path, map_id: &str) -> Result<Vec<KeepOut>, String> {
    let path = data.join("world").join(map_id).join("pockets.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file: PocketsFile =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(file
        .pockets
        .iter()
        .map(|p| KeepOut {
            id: p.id.clone(),
            at: p.at,
            radius_m: p.radius_m * p.aspect.max(1.0) + 30.0,
        })
        .collect())
}

/// The planned camps of the land's map, as the game's camps, the habitat
/// pockets, and the level field they were planned on.
pub fn camps(
    data: &Path,
    land: &CritterLand,
    rules: &Rules,
    looks: &CreatureLooks,
) -> Result<WorldLife, String> {
    let continent = &land.continent;
    let life = LifeData::load(data, &continent.map).map_err(|e| e.to_string())?;
    let field = LevelField::new(&continent.map, &life);
    let levels = |id: &str| rules.creature(id).ok().map(|c| c.levels);
    let keep = story_keep_outs(data, &continent.map.id.to_lowercase())?;
    // At war when either lists the other among its enemies.
    let enemies = |a: &str, b: &str| {
        rules
            .faction(a)
            .is_ok_and(|f| f.enemies.iter().any(|e| e == b))
    };
    let plan = plan_camps(
        continent, &life, &field, land, &levels, &enemies, &keep, SEED,
    )
    .map_err(|e| e.to_string())?;
    for c in &plan.camps {
        if let Some(f) = &c.faction {
            if rules.faction(f).is_err() {
                return Err(format!(
                    "planned camp {} ({}): no faction {f}",
                    c.id, c.recipe
                ));
            }
        }
    }
    let planned = plan.camps;
    // Only what the bestiary lets live in the region (its `where`).
    for c in &planned {
        for m in &c.mobs {
            let def = rules.creature(&m.creature).map_err(|e| e.to_string())?;
            if !def.r#where.contains(&c.region) {
                return Err(format!(
                    "planned camp {} ({}): {} does not live in {} (bestiary `where`)",
                    c.id, c.recipe, m.creature, c.region
                ));
            }
        }
    }
    let camps: Vec<Camp> = planned.into_iter().map(camp_of).collect();
    for c in &camps {
        check_camp(c, rules, looks).map_err(|e| format!("planned {e}"))?;
    }
    Ok(WorldLife {
        camps,
        pockets: plan.pockets,
        clashes: plan.clashes,
        field,
    })
}

/// A planned camp as the game keeps camps.
pub fn camp_of(p: PlannedCamp) -> Camp {
    Camp {
        id: p.id,
        name: p.name,
        at: p.at,
        site: p.site.map(|(shelters, totem, stones)| CampSite::Bivouac {
            seed: p.seed,
            shelters,
            totem,
            stones,
        }),
        y: None,
        sleeps: true,
        active: p.active,
        patrol: p.patrol.map(|(route, pause_s)| Patrol { route, pause_s }),
        mobs: p
            .mobs
            .into_iter()
            .map(|m| CampMob {
                creature: m.creature,
                level: m.level,
                at: m.at,
                yaw_deg: m.yaw_deg,
                role: m.role.unwrap_or_else(|| "folk".into()),
            })
            .collect(),
    }
}
