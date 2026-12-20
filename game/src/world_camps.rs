//! Every camp the game puts in the world when play starts, and the land
//! shaped round them: authored camps (`encounters.json`), the Keep's, every
//! dungeon's, the world's life (`life_camps::fixed_camps`, Sylvaris among
//! them), the abbey's patrols and Thornwall's. One assembly for the game,
//! the server and the survey that puts each of their mobs on its floor
//! (`tests/camp_floors.rs`): a camp the survey never saw cannot stop a game.
use crate::ambient::CritterLand;
use crate::dungeon::{keep, thornwall, veyn};
use crate::encounters::{Camp, CreatureLooks, EncountersFile};
use engine::prelude::{EngineError, EngineResult};
use solvane_areas::continent::Continent;
use solvane_areas::life::{Clash, LevelField, LifeData};
use solvane_areas::places::HabitatPocketPlan;
use solvane_areas::pockets::PocketPlan;
use solvane_areas::Area;
use solvane_rules::Rules;
use std::path::Path;
use std::sync::Arc;

/// The camps and the continent they shaped (habitat pockets and camp pads).
pub struct WorldCamps {
    pub continent: Arc<Continent>,
    pub encounters: EncountersFile,
    pub camps: Vec<Camp>,
    pub pockets_plan: Arc<PocketPlan>,
    pub life_data: LifeData,
    pub life_field: LevelField,
    pub clashes: Vec<Clash>,
    pub planned_camps: usize,
    pub planned_pockets: usize,
    pub veyn_plan: veyn::Plan,
    pub thornwall_plan: thornwall::Plan,
}

impl WorldCamps {
    /// Plans every camp on `base` (the game continent `continent_id` of
    /// `area`), then shapes the land round the world's life. `mark` names
    /// each long step (the game's startup timer).
    pub fn prepare(
        data: &Path,
        area: Arc<Area>,
        base: Continent,
        continent_id: &str,
        rules: &Rules,
        looks: &CreatureLooks,
        mark: &dyn Fn(&str),
    ) -> EngineResult<Self> {
        let pockets_plan = Arc::new(PocketPlan::load(data, continent_id, &base).map_err(bad)?);
        let encounters = EncountersFile::load(&data.join("encounters.json")).map_err(bad)?;
        let mut camps = encounters.camps(&area.map.id, rules, looks).map_err(bad)?;
        if continent_id == "veridia" && base.map.places.iter().any(|p| p.id == keep::SITE) {
            camps.extend(encounters.camps(keep::SITE, rules, looks).map_err(bad)?);
        }
        // Every dungeon's camps (encounters.json maps by dungeon id).
        for w in &base.dungeons {
            camps.extend(encounters.dungeon_camps(w, rules, looks).map_err(bad)?);
        }
        // The world's life (W4): plan habitat pockets and camps on the
        // un-shaped continent first, then compile HabitatPocketPlan + camp
        // pads and attach it so Host, travel nodes, camps, LandLoader,
        // Ambient, and Wildlife all share the exact same shaped Continent.
        let unshaped = Arc::new(base.with_pockets(pockets_plan.clone()));
        let (world_life, life_data) = {
            let life_land = CritterLand { area, continent: unshaped.clone() };
            crate::life_camps::fixed_camps(data, &life_land, rules, looks).map_err(bad)?
        };
        mark("world life");
        let planned_camps = world_life.camps.len();
        let planned_pockets = world_life.pockets.len();
        camps.extend(world_life.camps);
        let camp_pads = crate::life_camps::camp_pads(&camps);
        let unshaped = Arc::try_unwrap(unshaped)
            .ok()
            .expect("sole owner of continent before attaching habitat pockets");
        let habitat_plan = Arc::new(HabitatPocketPlan::compile(
            &unshaped,
            &world_life.pockets,
            &world_life.kinds,
            &camp_pads,
        ));
        let continent = Arc::new(unshaped.with_habitat_pockets(habitat_plan));
        let veyn_plan = veyn::Plan::prepare(&continent)?;
        camps.extend(veyn_plan.rules().patrol(&encounters, rules, looks).map_err(bad)?);
        let thornwall_plan = thornwall::Plan::prepare(&continent)?;
        camps.extend(thornwall_plan.rules().camps(&encounters, rules, looks).map_err(bad)?);
        Ok(Self {
            continent,
            encounters,
            camps,
            pockets_plan,
            life_data,
            life_field: world_life.field,
            clashes: world_life.clashes,
            planned_camps,
            planned_pockets,
            veyn_plan,
            thornwall_plan,
        })
    }
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}
