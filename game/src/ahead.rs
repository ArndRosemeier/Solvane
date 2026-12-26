//! The parts of a play that are the same whoever enters: the continent
//! with the world's life, the models and pictures of the land, what stands
//! in the dungeons and camps, and the creatures. They are most of the
//! loading, so they begin while the title room shows and a character is
//! chosen, side by side, on background threads. An entry without the front
//! end begins them itself.
use super::{bad, creature_looks, prepare_land, root, BuiltSites, Land};
use engine::error::EngineResult;
use engine::parallel::Job;
use engine::texgen::{self, FacadeLayer, MedievalLayer, NaturalLayer, RoofLayer};
use solvane_game::bodies::CreatureModels;
use solvane_game::camps::PreparedCamps;
use solvane_game::dungeon::{DressingBatch, DungeonProps};
use solvane_game::land::LandLoader;
use solvane_game::towns::MapTowns;
use solvane_game::wonders::{self, PreparedWonders, WondersFile};
use solvane_rules::Rules;
use std::sync::Arc;
use std::thread::JoinHandle;

/// Work for the next play, begun before anyone enters.
pub(super) struct Ahead {
    stage: Job<EngineResult<Stage>>,
    creatures: Job<EngineResult<CreatureModels>>,
    /// The shader code of what first shows in the middle of play.
    materials: Job<EngineResult<()>>,
}

/// The land of a play, and what is still being made to stand on it.
pub(super) struct Stage {
    pub(super) land: Land,
    /// The map's towns (planned when first needed, drawn when the player
    /// comes near).
    pub(super) map_towns: Arc<MapTowns>,
    /// Reads the land's pictures and models from here on. It registers them
    /// with the world in `step()`, after the title room has been released.
    pub(super) loader: LandLoader,
    pub(super) dungeon_props: Vec<DungeonProps>,
    pub(super) wonders_file: WondersFile,
    /// The wonders (data/wonders.json): jellies, veins, wisps, glow-worms,
    /// handed over behind the loading screen with the dungeons.
    pub(super) wonders_job: Option<JoinHandle<Result<PreparedWonders, String>>>,
    /// The camps and the dungeons' dressing, in stable map order.
    pub(super) dressing_job: Job<EngineResult<(PreparedCamps, DressingBatch)>>,
}

impl Ahead {
    pub(super) fn start(rules: &'static Rules) -> EngineResult<Self> {
        // The generated stone, wood and plaster of the built sites, the
        // towns and the rocks. One that is missing here is made where it
        // is first asked for, by one thread while the others wait.
        texgen::prepare_in_background(&[
            FacadeLayer::Limestone.into(),
            FacadeLayer::Plaster.into(),
            MedievalLayer::Blockwork.into(),
            MedievalLayer::Flagstone.into(),
            MedievalLayer::Hide.into(),
            MedievalLayer::Iron.into(),
            MedievalLayer::Leaded.into(),
            MedievalLayer::Limewash.into(),
            MedievalLayer::Oak.into(),
            MedievalLayer::Rubble.into(),
            MedievalLayer::Shingle.into(),
            MedievalLayer::Thatch.into(),
            NaturalLayer::CliffStrata.into(),
            NaturalLayer::RockFace.into(),
            RoofLayer::Slate.into(),
        ]);
        Ok(Ahead {
            stage: Job::start("world ahead", move || Stage::set(prepare_land(rules)?))?,
            creatures: Job::start("creatures ahead", move || load_creatures(rules))?,
            materials: Job::start("materials ahead", solvane_game::materials_ahead::check)?,
        })
    }

    /// The stage of what was begun, or of what begins now; the creature
    /// models may still be loading.
    pub(super) fn or_start(
        begun: Option<Self>,
        rules: &'static Rules,
    ) -> EngineResult<(Stage, Job<EngineResult<CreatureModels>>)> {
        solvane_game::loading::tell(solvane_game::loading::Phase::World);
        let ahead = begun.map_or_else(|| Self::start(rules), Ok)?;
        ahead.materials.wait().map_err(bad)??;
        Ok((ahead.stage.wait().map_err(bad)??, ahead.creatures))
    }
}

impl Stage {
    fn set(land: Land) -> EngineResult<Self> {
        let continent = &land.continent;
        let map_towns = Arc::new(MapTowns::new(continent.clone()));
        let loader = LandLoader::new(
            land.area.clone(),
            Some(continent.clone()),
            Some(map_towns.clone()),
            true,
        );
        let wonders_file = WondersFile::load(&root().join("../data")).map_err(bad)?;
        let props_dir = root().join("assets/props");
        let wonders_job = {
            let file = wonders_file.clone();
            let built = land.built.keep_plan.rules();
            let estate = land.thornwall_rules.clone();
            let warrens = continent.dungeons.clone();
            let props_dir = props_dir.clone();
            engine::parallel::spawn_background("wonders", move || {
                wonders::prepare_with_props(&file, &warrens, Some(&props_dir))?
                    .with_built_sites(&file, &[&built, &estate])
            })
            .map_err(|e| bad(format!("wonders thread: {e}")))?
        };
        let dressing_job = dress(&land, &wonders_file)?;
        let dungeon_props = DungeonProps::load_all(&land.built.dungeon_looks, &props_dir)?;
        Ok(Stage {
            map_towns,
            loader,
            dungeon_props,
            wonders_file,
            wonders_job: Some(wonders_job),
            dressing_job,
            land,
        })
    }
}

/// Floor probes, geometry and packing of the camps and the dungeons' floors.
/// The renderer receives only the completed plans.
fn dress(
    land: &Land,
    wonders: &WondersFile,
) -> EngineResult<Job<EngineResult<(PreparedCamps, DressingBatch)>>> {
    let map = land.continent.clone();
    let BuiltSites { dungeon_looks, camp_plans, .. } = &land.built;
    let (looks, camps) = (dungeon_looks.clone(), camp_plans.clone());
    let wonders = wonders.clone();
    Job::start("entry dressing", move || {
        let height = |x: f64, z: f64| map.height(x as f32, z as f32) as f64;
        let camps = solvane_game::camps::prepare(&camps, &height, &map)?;
        let mut caves = DressingBatch::default();
        for (w, look) in map.dungeons.iter().zip(&looks) {
            caves.prepare(
                w,
                look,
                // As the voxels draw it: a stone set on the calculated height
                // hung 0.4 m over the rim of the Root Maw's mouth.
                &|x, z| map.drawn_height(x, z),
                &wonders.suppressed_chambers_for(w.id()),
            )?;
        }
        Ok((camps, caves))
    })
    .map_err(bad)
}

fn load_creatures(rules: &Rules) -> EngineResult<CreatureModels> {
    // The party can change classes by joining. Share existing creature rigs
    // and prepare them during loading, never on a summon frame.
    let mut visible_creatures = Vec::new();
    visible_creatures.extend(rules.mobs.pets.iter().map(|p| p.id.clone()));
    // The training dummy (ability sweep, cheat spawns) is always at hand.
    visible_creatures.push(solvane_rules::sheet::TRAINING_DUMMY.to_string());
    // Bodies a status can turn its holder into (a druid's bear form).
    visible_creatures.extend(solvane_game::forms::creatures(rules));
    CreatureModels::load(
        &root().join("assets/creatures"),
        &root().join("../assets"),
        creature_looks()?.0,
        &visible_creatures,
    )
}
