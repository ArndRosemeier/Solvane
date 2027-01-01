//! The parts of a play that are the same whoever enters: the continent
//! with the world's life, the models and pictures of the land, what stands
//! in the dungeons and camps, and the creatures. They are most of the
//! loading, so they begin while the title room shows and a character is
//! chosen, side by side, on background threads, and what is ready comes into
//! the world behind the title room (backstage.rs). An entry without the front
//! end begins them itself.
use super::backstage::{self, Backstage};
use super::{bad, creature_looks, opening_starts, prepare_land, root, setting, version, Land};
use engine::prelude::*;
use engine::error::EngineResult;
use engine::parallel::Job;
use engine::texgen::{self, FacadeLayer, MedievalLayer, NaturalLayer, RoofLayer};
use solvane_game::bodies::CreatureModels;
use solvane_game::camps::PreparedCamps;
use solvane_game::dungeon::furnish::Dungeons;
use solvane_game::land::{Gathering, LandLoader, Wares};
use solvane_game::rifts::Rifts;
use solvane_game::towns::MapTowns;
use solvane_game::front;
use solvane_game::wonders::{self, Wonders, WondersFile};
use solvane_areas::continent::Continent;
use solvane_areas::destinations::Spot;
use solvane_rules::save::{default_save_root, CharacterSave, SaveDir};
use solvane_rules::Rules;
use std::sync::Arc;

/// Mutate only via Ahead::preview_models. Borrow for the creator, then move into play.
pub(super) enum Creatures {
    Loading(Job<EngineResult<CreatureModels>>),
    Ready(CreatureModels),
}

impl Creatures {
    pub(super) fn wait(self) -> EngineResult<CreatureModels> {
        match self {
            Self::Loading(job) => job.wait().map_err(bad)?,
            Self::Ready(models) => Ok(models),
        }
    }
}

impl Ahead {
    pub(super) fn preview_models(&mut self) -> EngineResult<Option<&CreatureModels>> {
        if let Creatures::Loading(job) = &self.creatures {
            let Some(result) = job.poll() else { return Ok(None) };
            self.creatures = Creatures::Ready(result.map_err(bad)??);
        }
        Ok(match &self.creatures {
            Creatures::Ready(models) => Some(models),
            Creatures::Loading(_) => None,
        })
    }
}

/// Work for the next play, begun before anyone enters.
pub(super) struct Ahead {
    stage: Option<Job<EngineResult<Stage>>>,
    set: Option<Stage>,
    creatures: Creatures,
    /// The shader code of what first shows in the middle of play.
    materials: Job<EngineResult<()>>,
}

/// Who will probably enter, so that the world is made ready round them.
pub(super) struct Likely {
    /// The character; `None`: someone new.
    pub(super) character: Option<CharacterSave>,
    /// Into this machine's own world, not a friend's.
    pub(super) own_world: bool,
}

/// The land of a play, and what is still being made to stand on it.
struct Stage {
    script: Script,
    backstage: Backstage,
}

/// What a play is prepared from, once its land is made.
struct Script {
    land: Land,
    /// The map's towns (planned when first needed, drawn when the player
    /// comes near).
    map_towns: Arc<MapTowns>,
    wonders_file: WondersFile,
    rifts: Rifts,
}

/// All that `prepare_play` takes over.
pub(super) struct Cue {
    pub(super) land: Land,
    pub(super) map_towns: Arc<MapTowns>,
    pub(super) wonders_file: WondersFile,
    /// The rifts of the spells; the stones behind them may still be made.
    pub(super) rifts: Rifts,
    /// May still be loading.
    pub(super) creatures: Creatures,
}

impl Ahead {
    pub(super) fn start(rules: &'static Rules, likely: Likely) -> EngineResult<Self> {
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
        let wares = Wares::gather(true)?;
        Ok(Ahead {
            stage: Some(Job::start("world ahead", move || Stage::set(prepare_land(rules)?, rules, likely, wares))?),
            set: None,
            creatures: Creatures::Loading(Job::start("creatures ahead", move || load_creatures(rules))?),
            materials: Job::start("materials ahead", solvane_game::materials_ahead::check)?,
        })
    }

    /// A frame of the front end: whether the land is made. From then on the
    /// world comes in behind the title room, a little each frame, once the
    /// title has come up (`shown`): until then every frame is the title's.
    pub(super) fn step(&mut self, world: &mut World, shown: bool) -> EngineResult<bool> {
        if let Some(result) = self.stage.as_ref().and_then(Job::poll) {
            self.stage = None;
            self.set = Some(result.map_err(bad)??);
        }
        match self.set.as_mut() {
            Some(set) if shown => set.backstage.step_behind_title(world).map(|()| true),
            Some(_) => Ok(true),
            None => Ok(false),
        }
    }

    /// For the play, waiting for the land if it is not made yet.
    pub(super) fn split(mut self) -> EngineResult<(Cue, Backstage)> {
        solvane_game::loading::tell(solvane_game::loading::Phase::World);
        let set = match (self.set.take(), self.stage.take()) {
            (Some(set), _) => set,
            (None, Some(stage)) => stage.wait().map_err(bad)??,
            (None, None) => return Err(bad("the world ahead was lost")),
        };
        self.materials.wait().map_err(bad)??;
        let Script { land, map_towns, wonders_file, rifts } = set.script;
        Ok((Cue { land, map_towns, wonders_file, rifts, creatures: self.creatures }, set.backstage))
    }
}

impl Stage {
    fn set(land: Land, rules: &'static Rules, likely: Likely, wares: Gathering) -> EngineResult<Self> {
        let continent = &land.continent;
        if likely.own_world {
            lay_craters(continent, rules)?;
        }
        let map_towns = Arc::new(MapTowns::new(continent.clone()));
        let loader = LandLoader::new(
            land.area.clone(),
            Some(continent.clone()),
            Some(map_towns.clone()),
            true,
            wares,
        )
        .with_camps(Arc::new(solvane_game::camps::CampGrounds::new(&land.built.camp_plans).with_vents(land.overland_guidelines.life(), &continent.map)));
        // While a spell is cast, a rift at the caster shows its plane.
        let mut rifts = Rifts::load(&root().join("../data/planes.json")).map_err(bad)?;
        rifts.make_pieces()?;
        let whereabouts = Whereabouts::of(&land, &map_towns, &likely)?;
        let mut towns = backstage::near_towns(&map_towns, continent)?;
        // The town there is built from now on, a new character's exact
        // spot (its plan says) worked out meanwhile.
        if let Some(feet) = whereabouts.rough() {
            towns.prepare_start(feet)?;
        }
        let rough = whereabouts.rough();
        let whereabouts = whereabouts.work_out()?;
        let wonders_file = WondersFile::load(&root().join("../data")).map_err(bad)?;
        let props_dir = root().join("assets/props");
        let wonders_job = {
            let file = wonders_file.clone();
            let built = land.built.keep_plan.rules();
            let estate = land.thornwall_rules.clone();
            let warrens = continent.dungeons.clone();
            let props_dir = props_dir.clone();
            engine::parallel::spawn_background("wonders", move || {
                let _timed = solvane_game::loading::timeline::span("wonders");
                let made = solvane_game::shelf::fetch("wonders", engine_shelf::Print::default(), || {
                    wonders::prepare_with_props(&file, &warrens, Some(&props_dir))?
                        .with_built_sites(&file, &[&built, &estate])
                })?;
                Ok(Wonders::pieces(made, warrens))
            })
            .map_err(|e| bad(format!("wonders thread: {e}")))?
        };
        let mut dungeons = {
            let unlit = continent.dungeons.iter().map(|w| wonders_file.suppressed_chambers_for(w.id()));
            Dungeons::new(continent.clone(), land.built.dungeon_looks.clone(), unlit.collect(), land.built.cave_ways.clone())?
        };
        if let Some(feet) = rough {
            dungeons.prepare_start(feet)?;
        }
        let camps_job = pitch_camps(&land)?;
        let backstage = Backstage::new(backstage::Props {
            continent: continent.clone(),
            pockets_plan: land.pockets_plan.clone(),
            towns,
            loader,
            dungeons,
            camps_job,
            wonders_job,
            whereabouts,
        })?;
        Ok(Stage { script: Script { land, map_towns, wonders_file, rifts }, backstage })
    }
}

/// Where stars came down is part of the land before any of it is made. (A
/// save that cannot be read is told when its character enters.)
fn lay_craters(continent: &Continent, rules: &Rules) -> EngineResult<()> {
    let saves = SaveDir::new(default_save_root(), rules);
    match saves.load_world(front::WORLD, version()) {
        Ok(Some(world)) => {
            for crater in world.events.craters {
                continent.craters().add(crater).map_err(bad)?;
            }
            solvane_game::dungeon::delves::rock::lay(&continent.dungeons, &world.opened_fixtures, None);
        }
        Ok(None) => {}
        Err(e) => solvane_game::glog!("solvane: the world's save, read ahead: {e}"),
    }
    Ok(())
}

/// Where the player will probably stand: the same rules as `place_start`.
enum Whereabouts {
    /// Where they left off.
    Left([f32; 3], Arc<MapTowns>),
    /// At a new character's start.
    New { rough: Vec3, spot: Spot, land: solvane_game::gate::Land },
    /// Nobody can say (a friend's world; a development start).
    Unknown,
}

impl Whereabouts {
    fn of(land: &Land, towns: &Arc<MapTowns>, likely: &Likely) -> EngineResult<Self> {
        if !likely.own_world || ["SOLVANE_START", "SOLVANE_WILD"].iter().any(|s| setting(s).is_some()) {
            return Ok(Self::Unknown);
        }
        let who = likely.character.as_ref();
        if let Some(p) = who.and_then(|c| c.place.as_ref()).filter(|p| p.map == land.map_id) {
            return Ok(Self::Left(p.feet, towns.clone()));
        }
        let c = &land.continent;
        let spot = opening_starts(&c.map.id)?
            .of(who.map_or(NEWCOMER, |c| &c.people))
            .map_err(bad)?
            .clone();
        let at = spot.place.as_ref().and_then(|id| c.map.places.iter().find(|p| p.id == *id)).map(|p| p.at);
        Ok(match at {
            Some([x, z]) => Self::New {
                rough: Vec3::new(x, c.height(x, z), z),
                spot,
                land: solvane_game::gate::Land::new(c.clone(), towns.clone(), &land.encounters),
            },
            None => Self::Unknown,
        })
    }

    fn rough(&self) -> Option<Vec3> {
        match self {
            Self::Left(feet, _) => Some(Vec3::from_array(*feet)),
            Self::New { rough, .. } => Some(*rough),
            Self::Unknown => None,
        }
    }

    /// To the step, on a thread: the town's plan is waited for.
    fn work_out(self) -> EngineResult<Option<Job<Result<Vec3, String>>>> {
        let work: Box<dyn FnOnce() -> Result<Vec3, String> + Send> = match self {
            Self::Unknown => return Ok(None),
            Self::Left([x, y, z], towns) => Box::new(move || {
                let floor = towns.restore_floor([x, y, z]) + 0.05;
                Ok(Vec3::from_array(towns.safe_arrival([x, floor, z])))
            }),
            Self::New { spot, land, .. } => Box::new(move || {
                let end = land.start(&spot)?;
                Ok(Vec3::from_array(land.towns.safe_arrival(end.at)))
            }),
        };
        Ok(Some(Job::start("start ahead", work)?))
    }
}

/// Whom a new character is taken for (all peoples share one start).
const NEWCOMER: &str = "human";

/// Floor probes and geometry of the camps never run in a frame.
fn pitch_camps(land: &Land) -> EngineResult<Job<EngineResult<PreparedCamps>>> {
    let (map, camps) = (land.continent.clone(), land.built.camp_plans.clone());
    Job::start("camps ahead", move || {
        let _timed = solvane_game::loading::timeline::span("camps");
        let height = |x: f64, z: f64| map.height(x as f32, z as f32) as f64;
        solvane_game::camps::prepare(&camps, &height, &map)
    })
    .map_err(bad)
}

fn load_creatures(rules: &Rules) -> EngineResult<CreatureModels> {
    let _timed = solvane_game::loading::timeline::span("creatures");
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
