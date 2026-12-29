//! The land in Engine: an [`Area`] (planned by the `areas` crate from
//! `data/areas`) drawn on Engine's streamed world. The terrain, ground cover
//! and scattered trees and rocks stream in tiles; the built pieces (POIs,
//! hand spots, landmarks, field walls) and the roads are spawned once.
//!
//! The game and the `calibration/patch` scene draw land through here, so
//! what the calibration shots judge is what the game shows.

use engine::glam::{Mat3, Vec2};
use engine::ground_paint::{GroundLayerMask, ScatterRule as GpuScatterRule, MAX_SCATTER_RULES};
use engine::prelude::*;
use engine::solids::hull::SolidHull;
use engine::stream::{StreamSettings, Tile, WorldGenerator, WorldStream};
use engine_shelf::Print;
use solvane_areas::bridges::DECK_OVERRUN_M;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Warren;
use solvane_areas::height_memo::{self, Remembered};
use solvane_areas::places::{HabitatPaint, HabitatPocketPlan};
use solvane_areas::pockets::{PocketPaint, PocketPlan};
use solvane_areas::recipes::{self, Landform, LandformSample, Palette, RegionRecipes, MesaSpec};
use solvane_areas::world::WorldMap;
use solvane_base::flat::{self, Turn};

use crate::habitat_pockets::HabitatModels;
use crate::pieces::{Pieces, Share};
use crate::prop_bodies::CampProps;
use crate::towns::MapTowns;
use solvane_areas::{
    data::{GpuScatterKind, GpuScatterSpec, PartDef, PartShape, ScatterRule},
    noise, Area, Piece,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod body;
mod chalk;
mod hill_figure;
mod cut;
pub use chalk::ChalkWindow;
#[cfg(test)]
pub(crate) mod columns;
#[cfg(test)]
mod faults;
mod fallen_log;
mod foliage;
pub(crate) mod fracture;
mod giants;
mod gnollcrag;
mod gorge;
mod old_roads;
pub mod outcrops;
mod ledge_slabs;
pub(crate) mod seabed;
pub mod strand;
mod streams;
mod scarps;
mod lagoon_shore;
mod sea_stacks;
mod stems;
pub(crate) mod tunnel_floor;
pub mod tunnel_mouths;
mod understory;
mod wall_rock;
pub(crate) mod wet_rock;

/// Solvane's own texture sets (made from generated photographs; see the
/// README there).
pub fn textures_dir() -> PathBuf {
    crate::game_root().join("../calibration/assets/textures")
}

/// `data/areas`.
pub fn areas_dir() -> PathBuf {
    crate::game_root().join("../data/areas")
}

/// What [`spawn_land`] made.
pub struct LandStats {
    /// Merged piece meshes (one per material per group).
    pub piece_meshes: usize,
}

/// Draw `area`: the pieces and roads once, then the streamed ground with
/// its grass, barley and scattered models. With `solid`, the pieces get
/// fixed bodies of their exact triangles, so characters walk into walls
/// instead of through them, and the trees and rocks (placed and scattered)
/// get Engine solids: trunks and rocks stop the player, mobs and animals.
///
/// With a `continent`, the area is its authored patch: the ground, water and
/// scatter outside the patch come from the continent (world plan W1), with
/// its bridges streamed in by tile.
///
/// `towns` paints the map's towns into the ground: their streets, yards,
/// fields and meadows (and keeps wild trees off their farmland).
///
/// All at once; [`LandLoader`] does the same a little per frame.
pub fn spawn_land(
    world: &mut World,
    area: &Arc<Area>,
    continent: Option<&Arc<Continent>>,
    towns: Option<Arc<MapTowns>>,
    solid: bool,
) -> EngineResult<LandStats> {
    let mut loader = LandLoader::new(area.clone(), continent.cloned(), towns, solid, Wares::gather(continent.is_some())?);
    loop {
        if let Some(stats) = loader.step(world, std::time::Duration::from_secs(3600))? {
            return Ok(stats);
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

pub(crate) use body::reaching_down;

/// What of a tree or rock model stops a walker, at the model's own size
/// (Engine's cheap solids: a shape per placed model, no body).
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub enum Footing {
    /// Walked through on purpose: a shrub, weed, a soft coral, shells.
    None,
    /// Solid, by a body that whoever lays it gives it. Forgotten, the finder
    /// of walk-through things (`land/faults.rs`) names it.
    Placed,
    /// Boxes read off the model itself ([`body`]).
    Body(std::sync::Arc<[engine::solids::fit::FittedBox]>),
    /// A fallen log, stepped over: from its middle line to its bark, and
    /// from its middle to its ends (m).
    Log { radius: f32, half: f32 },
    /// A tree: its trunk's radius, and how high the trunk counts (m).
    Trunk { radius: f32, height: f32 },
    /// A rock: how far it reaches from its middle near the ground, its top
    /// (m), and its true shape. It lies half in the ground, so a post round
    /// it is a step in the air beside what shows of it.
    Rock { foot: f32, height: f32, hull: SolidHull },
    /// A hedgerow section: its length along x, height (bank included) and
    /// thickness at scale 1 (m).
    Hedge {
        length: f32,
        height: f32,
        width: f32,
    },
}

impl Footing {
    /// The body of a model where it stands at `place`, for a tile of the land.
    pub(crate) fn stand(&self, tile: &mut Tile, place: &Place) {
        for solid in self.solids(place) {
            match self {
                Footing::Rock { hull, .. } => tile.add_hull(solid, hull, *place),
                _ => tile.add_solid(solid),
            }
        }
    }

    /// What of a model stops a walker where it stands at `place`. A rock in
    /// the ground has a truer body: [`Self::stand`].
    pub(crate) fn solids(&self, place: &Place) -> Vec<Solid> {
        match self {
            Footing::Body(boxes) => body::solids(boxes, place).collect(),
            _ => self.solid(place).into_iter().collect(),
        }
    }

    fn solid(&self, place: &Place) -> Option<Solid> {
        match *self {
            Footing::None | Footing::Placed | Footing::Body(_) | Footing::Log { .. } => None,
            Footing::Trunk { radius, height } => Some(Solid::trunk(place, radius, height)),
            Footing::Rock { foot, height, .. } => {
                let tall = height * place.scale * place.stretch.y.abs() * 0.8;
                (tall >= LOW_ROCK_M).then(|| engine::rocks::rock_solid(foot, height, place))
            }
            Footing::Hedge {
                length,
                height,
                width,
            } => {
                let s = place.stretch * place.scale;
                let half = Vec3::new(length * 0.5 * s.x, height * 0.5 * s.y, width * 0.42 * s.z);
                Some(Solid::cuboid(
                    place.position + Vec3::Y * half.y,
                    half,
                    place.yaw_degrees,
                ))
            }
        }
    }
}

/// Two would leave a corner of a tilted block one walks through.
const ROCK_LAYERS: usize = 3;

/// The body of a broken rock, as it lies: read off its `mesh`.
pub(crate) fn rock_body(mesh: &Mesh) -> Footing {
    body::grown(mesh, ROCK_LAYERS)
}

/// The body of a made thing with ways into it. See [`body::made`].
pub(crate) fn made_body(mesh: &engine::mesh::BuiltMesh, cell: f32) -> Footing {
    Footing::Body(engine::solids::fit::fit(mesh, cell).into())
}

/// Rocks whose solid would stand lower than this are stepped over (m).
const LOW_ROCK_M: f32 = 0.6;

/// Tree and rock models as made: (kind, tree or rock, each variant's LOD
/// levels and what of it is solid).
type ModelSets<L = LodLevel> = Vec<(String, bool, Vec<(Vec<L>, Footing)>)>;
/// Models on their way into the world: kind, tree or rock, levels, footing.
type Incoming = Box<dyn Iterator<Item = (String, bool, Vec<(PreparedMesh, f32)>, Footing)> + Send>;
/// Vertices of new models in one frame that someone sees.
const SEEN_VERTICES: usize = 60_000;
/// What the land keeps from the loading thread until the stream is made.
type Kept = (
    Arc<Looks>,
    Vec<BridgeParts>,
    Vec<crate::monuments::BuiltMonument>,
    hill_figure::Sheets,
    Option<GroundLayers>,
);

/// What lies on any land, whatever its map: the looks of stone and wood, the
/// trees and rocks, the props. None of it waits for the continent, so it is
/// made beside it ([`Wares::gather`]).
pub struct Wares {
    looks: Arc<Looks>,
    models: PreparedModels,
    /// (Of a continent's places only.)
    props: Option<(crate::pockets::PocketAssets, crate::habitat_pockets::PreparedHabitatModels)>,
}

/// [`Wares`] on their way.
pub type Gathering = engine::parallel::Job<EngineResult<Wares>>;

impl Wares {
    /// Begin to make them, side by side on background threads; `props`: also
    /// what stands in a continent's pockets and natural places.
    pub fn gather(props: bool) -> EngineResult<Gathering> {
        Self::beside("land wares", move || {
            let models = Self::beside("land models", || {
                crate::shelf::fetch("trees and rocks", Print::default(), prepare_models)
            })?;
            let looks = crate::shelf::fetch("looks of stone", Print::default(), || Looks::load(&textures_dir()).map(Arc::new))?;
            let props = props
                .then(|| crate::shelf::fetch("props of the land", Print::default(), || {
                    let _timed = crate::loading::timeline::span("props of the land");
                    let dir = crate::pockets::props_dir();
                    let pockets = crate::pockets::PocketAssets::prepare_with_looks(&looks, &textures_dir(), &dir)?;
                    let habitats = crate::habitat_pockets::PreparedHabitatModels::prepare(&looks, &dir, Some(&pockets))?;
                    EngineResult::Ok((pockets, habitats))
                }))
                .transpose()?;
            Ok(Wares { looks, models: Self::made(models)?, props })
        })
    }

    fn beside<T: Send + 'static>(
        name: &str,
        work: impl FnOnce() -> EngineResult<T> + Send + 'static,
    ) -> EngineResult<engine::parallel::Job<EngineResult<T>>> {
        engine::parallel::Job::start(name, work).map_err(|e| EngineError::InvalidValue(e.to_string()))
    }

    fn made<T: Send + 'static>(job: engine::parallel::Job<EngineResult<T>>) -> EngineResult<T> {
        job.wait().map_err(EngineError::InvalidValue)?
    }
}

/// What the loading thread makes: everything that needs no `World`.
struct Prepared {
    looks: Arc<Looks>,
    models: PreparedModels,
    bridges: Vec<BridgeParts>,
    monuments: Vec<crate::monuments::BuiltMonument>,
    figures: hill_figure::Sheets,
    ground_layers: Option<GroundLayers>,
    pocket_assets: Option<crate::pockets::PocketAssets>,
    habitat_models: Option<crate::habitat_pockets::PreparedHabitatModels>,
}

fn prepare(area: Arc<Area>, continent: Option<Arc<Continent>>, wares: Gathering) -> EngineResult<Prepared> {
    // Independent of the wares, the bridges and the monuments. Only this
    // worker waits for them, never the game's loading callback.
    let ground_layers = {
        let (area, continent) = (area.clone(), continent.clone());
        Wares::beside("ground layers", move || {
            let _timed = crate::loading::timeline::span("ground pictures");
            let none = RegionRecipes::default();
            let recipes = continent.as_deref().map_or(&none, |c| &c.recipes);
            crate::shelf::fetch("ground pictures", Print::default(), || {
                palette(&area, continent.as_deref())?
                    .map(|p| ground_layers(&p, recipes, &area))
                    .transpose()
            })
        })?
    };
    let figures = {
        let continent = continent.clone();
        Wares::beside("hill figures", move || continent.as_deref().map_or_else(|| Ok(vec![]), hill_figure::prepare))?
    };
    let signposts = {
        let continent = continent.clone();
        Wares::beside("signposts", move || {
            let plan = continent.as_ref().and_then(|c| c.pockets.as_ref());
            plan.map_or(Ok(vec![]), |plan| {
                crate::signs::prepare(&plan.wayfinding.signposts, &crate::game_root().join("../data"))
            })
        })?
    };
    let mut step = crate::loading::timeline::span("land pieces: wait for the wares");
    let Wares { looks, models, props } = Wares::made(wares)?;
    step.next("land pieces: bridges");
    let bridges = match &continent {
        Some(c) => bridges(c, &looks)?,
        None => vec![],
    };
    // The map's built landmarks (data/world/<continent>/monuments.json).
    step.next("land pieces: monuments");
    let monuments = match &continent {
        Some(c) => crate::shelf::fetch("monuments", Print::default(), || {
            let plan = solvane_areas::monuments::MonumentPlan::load(
                &crate::game_root().join("../data"),
                &c.map.id,
                c,
            )
            .map_err(|e| EngineError::InvalidValue(e.0))?;
            let carved = |p: Vec3| {
                let open = c.dungeons.iter().map(|w| w.open(p.to_array()));
                open.fold(f32::NEG_INFINITY, f32::max)
            };
            crate::monuments::build(&plan, &looks, &carved)
        })?,
        None => vec![],
    };
    step.next("land pieces: figures, signposts, ground pictures");
    let signposts = Wares::made(signposts)?;
    let (pocket_assets, habitat_models) = props.unzip();
    Ok(Prepared {
        looks,
        models,
        bridges,
        monuments,
        figures: Wares::made(figures)?,
        ground_layers: Wares::made(ground_layers)?,
        pocket_assets: pocket_assets.map(|a| a.with_signposts(signposts)),
        habitat_models,
    })
}

/// Puts the land into the world a step at a time, so a loading view can
/// draw between steps: textures, tree and rock models and bridges are made
/// on a thread, then the pieces go in group by group within a time budget,
/// then the ground stream is set up (see [`spawn_land`]).
pub struct LandLoader {
    window: Option<ChalkWindow>,
    area: Arc<Area>,
    continent: Option<Arc<Continent>>,
    towns: Option<Arc<MapTowns>>,
    camps: Option<Arc<crate::camps::CampGrounds>>,
    pockets: Option<Arc<PocketPlan>>,
    habitat_pockets: Option<Arc<HabitatPocketPlan>>,
    content_distance: Option<f32>,
    solid: bool,
    thread: Option<std::thread::JoinHandle<EngineResult<Prepared>>>,
    prepared: Option<Kept>,
    pocket_assets: Option<crate::pockets::PocketAssets>,
    habitat_models: Option<Pieces<HabitatModels>>,
    camp_props: Option<CampProps>,
    models: Option<Models>,
    /// The trees' and rocks' models that are not in the world yet.
    incoming: Option<Incoming>,
    pieces: Option<PieceSpawner>,
}

impl LandLoader {
    pub fn new(
        area: Arc<Area>,
        continent: Option<Arc<Continent>>,
        towns: Option<Arc<MapTowns>>,
        solid: bool,
        wares: Gathering,
    ) -> LandLoader {
        let pockets = continent.as_ref().and_then(|c| c.pockets.clone());
        let habitat_pockets = continent.as_ref().and_then(|c| c.habitat_pockets.clone());
        let (a, c) = (area.clone(), continent.clone());
        LandLoader {
            window: None,
            area,
            continent,
            towns,
            camps: None,
            pockets,
            habitat_pockets,
            content_distance: None,
            solid,
            thread: Some(
                engine::parallel::spawn_background("land prepare", move || prepare(a, c, wares))
                    .expect("start the land prepare thread"),
            ),
            prepared: None,
            pocket_assets: None,
            habitat_models: None,
            camp_props: None,
            models: None,
            incoming: None,
            pieces: None,
        }
    }

    /// The ground layers with the layer that rock standing over the land is
    /// drawn in: the chalk window's limestone, or a district's own cliff.
    fn rock_layers(
        &self,
        ground_layers: Option<GroundLayers>,
        pal: Option<&Palette>,
    ) -> EngineResult<Option<GroundLayers>> {
        Ok(match (ground_layers, &self.window, &self.continent, pal) {
            (Some(layers), Some(window), Some(c), Some(p)) => {
                let centre = window.centre();
                let cliff = p
                    .sets
                    .iter()
                    .position(|s| s.set == "bedded_limestone")
                    .or_else(|| {
                        p.roles
                            .get(c.region_index(centre.x, centre.z))?
                            .map(|r| r[recipes::CLIFF])
                    });
                Some(match cliff {
                    Some(index) => {
                        let beds = [
                            rgb(195, 188, 171),
                            rgb(190, 179, 167),
                            rgb(175, 169, 159),
                            rgb(207, 198, 180),
                        ];
                        layers
                            .with_strata(index, Strata::new(beds, 2.3))?
                            .with_exposed_rock(index)?
                    }
                    None => layers,
                })
            }
            (Some(layers), None, Some(c), Some(p)) => {
                let boxes: Vec<(usize, [f32; 4])> =
                    c.districts.iter().map(|d| (d.region, d.bbox)).collect();
                Some(district_rocks(&boxes, &p.roles).into_iter().try_fold(
                    layers,
                    |layers, (layer, turf, [x0, z0, x1, z1])| {
                        // A tunnel through a district's rock shows that rock
                        // inside, and what stands out of the land or over
                        // it there is that rock too. Only there: a cave
                        // under another land keeps its own cave rock (Arnd,
                        // 2026-12-19: the gnolls' warren and the delves had
                        // turned to chalk).
                        let layers = layers
                            .with_rock_of_the_land(layer)?
                            .with_exposed_rock_within(layer, Vec2::new(x0, z0), Vec2::new(x1, z1))?;
                        // Where that rock lies level under the open sky (a
                        // tunnel's roof across a plateau, a ledge) it grows
                        // the turf of the district's land, not a bare strip.
                        if turf == layer {
                            return Ok(layers);
                        }
                        layers.with_rock_cap(layer, turf)
                    },
                )?)
            }
            (layers, ..) => layers,
        })
    }

    /// Place a chalk headland in the streamed density field for calibration.
    pub fn with_chalk_window(mut self, window: ChalkWindow) -> Self {
        self.window = Some(window);
        self
    }

    /// Take the background-prepared pocket assets once the loading thread has
    /// finished (`LandLoader::step` returned `Some`).
    pub fn take_pocket_assets(&mut self) -> Option<crate::pockets::PocketAssets> {
        self.pocket_assets.take()
    }

    /// Take the background-prepared camp stage `.glb` props once the loading
    /// thread has finished (`LandLoader::step` returned `Some`).
    pub fn take_camp_props(&mut self) -> Option<CampProps> {
        self.camp_props.take()
    }

    /// The mob camps' ground: worn bare where it is trodden, no wild trees
    /// or rocks on it.
    pub fn with_camps(mut self, camps: Arc<crate::camps::CampGrounds>) -> LandLoader {
        self.camps = Some(camps);
        self
    }

    /// Micro-recipe pockets and wayfinding fixtures: ragged ground paint,
    /// foliage/cliff suppression, and tree/rock clearing.
    pub fn with_pockets(mut self, pockets: Arc<PocketPlan>) -> LandLoader {
        self.pockets = Some(pockets);
        self
    }

    /// Compiled open-land habitat pockets (streamed terrain features & props).
    pub fn with_habitat_pockets(mut self, habitat_pockets: Arc<HabitatPocketPlan>) -> LandLoader {
        self.habitat_pockets = Some(habitat_pockets);
        self
    }

    /// Optional streamed content tile distance override (m); defaults to
    /// `StreamSettings::default().content_distance` (`1200.0`).
    pub fn with_content_distance(mut self, metres: f32) -> LandLoader {
        self.content_distance = Some(metres);
        self
    }

    /// How far along it is, 0 to 1.
    pub fn progress(&self) -> f32 {
        match (&self.prepared, &self.pieces) {
            (Some(_), Some(p)) => 0.3 + 0.7 * p.progress(),
            (Some(_), None) => 0.3,
            _ => 0.0,
        }
    }

    /// What the loading view says of it.
    pub fn phase(&self) -> crate::loading::Phase {
        match self.prepared {
            None => crate::loading::Phase::Ground,
            Some(_) => crate::loading::Phase::Stonework,
        }
    }

    /// Does work until `budget` is spent; `Some` once the land is in.
    pub fn step(&mut self, world: &mut World, budget: std::time::Duration) -> EngineResult<Option<LandStats>> {
        if !self.step_ahead(world, Share { time: budget, ..Share::SEEN })? {
            return Ok(None);
        }
        self.land_in(world).map(Some)
    }

    /// Brings in what the land is laid out with (trees, rocks, masonry),
    /// `share` of it: whether all of it is in. The land itself comes with
    /// [`Self::step`]: its first frames are heavy, and from then on it costs
    /// time in every frame, seen or not.
    pub fn step_ahead(&mut self, world: &mut World, share: Share) -> EngineResult<bool> {
        let (start, budget) = (std::time::Instant::now(), share.time);
        if self.prepared.is_none() {
            if !self.thread.as_ref().is_some_and(|t| t.is_finished()) {
                return Ok(false);
            }
            let p = self
                .thread
                .take()
                .expect("the loading thread")
                .join()
                .map_err(|_| {
                    EngineError::InvalidValue("the land loading thread panicked".into())
                })??;
            self.models = Some(Models { crowns: p.models.crowns, low: p.models.low, ..Models::default() });
            let one_by_one = p.models.sets.into_iter().flat_map(|(name, tree, set)| {
                set.into_iter().map(move |(levels, footing)| (name.clone(), tree, levels, footing))
            });
            self.incoming = Some(Box::new(one_by_one));
            self.pieces = Some(PieceSpawner::new(&self.area));
            self.pocket_assets = p.pocket_assets;
            if let Some(prep_hab) = p.habitat_models {
                self.camp_props = Some(prep_hab.clone_props());
                self.habitat_models = Some(HabitatModels::pieces(prep_hab)?);
            }
            self.prepared = Some((p.looks, p.bridges, p.monuments, p.figures, p.ground_layers));
            if start.elapsed() >= budget {
                return Ok(false);
            }
        }
        let covered = world.loading_shown();
        if let Some(habitat) = self.habitat_models.as_mut().filter(|h| !h.is_empty()) {
            let share = if covered { Share::covered(budget) } else { share };
            if !habitat.some(world, &mut (), share)? || !covered {
                return Ok(false);
            }
        }
        if !self.register_models(world, start, budget)? {
            return Ok(false);
        }
        let (looks, ..) = self.prepared.as_ref().expect("prepared");
        let models = self.models.as_ref().expect("models");
        let pieces = self.pieces.as_mut().expect("pieces");
        while !pieces.done() {
            pieces.step(world, &self.area, models, looks, self.solid)?;
            if start.elapsed() >= budget {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The land, once all it is laid out with is there.
    fn land_in(&mut self, world: &mut World) -> EngineResult<LandStats> {
        let (looks, ..) = self.prepared.as_ref().expect("prepared");
        let pieces = self.pieces.as_mut().expect("pieces");
        let field_walls = match self.continent.as_ref() {
            Some(c)
                if c.recipes
                    .recipes
                    .iter()
                    .flatten()
                    .any(|r| r.farmland.is_some()) =>
            {
                pieces.wall_set(world, &self.area, looks, "drystone_wall")?
            }
            _ => None,
        };
        let piece_meshes = pieces.finish(world)?;
        let (looks, bridges, monuments, figures, ground_layers) = self.prepared.take().expect("prepared");
        if ground_layers.is_none() {
            spawn_road(world, &self.area, &looks)?;
        }
        let area = &self.area;
        let dry = area.dry_ground_rgb();
        let chalk = area.rock_rgb();
        let flowers = area.biome.ground.flowers;
        let pal = palette(area, self.continent.as_deref())?;
        let ground_layers = self.rock_layers(ground_layers, pal.as_ref())?;
        let pocket_layers = pal.as_ref().map(PocketLayers::from_palette).transpose()?;
        let habitat_layers = pal.as_ref().map(HabitatLayers::from_palette);
        let quarries = pal.as_ref().map_or_else(Vec::new, |p| quarries(p, area, self.continent.as_deref()));
        let land = Land {
            window: self.window.take(),
            area: area.clone(),
            continent: self.continent.clone(),
            heights: self.continent.clone().map(Remembered::new),
            towns: self.towns.clone(),
            camps: self.camps.clone(),
            pockets: self.pockets.clone(),
            pocket_layers,
            habitat_pockets: self.habitat_pockets.clone(),
            habitat_layers,
            quarries,
            habitat_models: self.habitat_models.take().map(|h| h.made),
            giants: Default::default(),
            models: self.models.take().expect("models"),
            bridges,
            monuments,
            figures: hill_figure::register(world, figures)?,
            solid: self.solid,
            rock_layers: ground_layers.as_ref().map_or_else(Vec::new, wall_rock::WallRock::of),
            wall_rock: ground_layers
                .as_ref()
                .and_then(|g| g.layers().get(g.under_land()?.walls).cloned()),
            cut_rock: pal.as_ref().map(|p| cut::CutRock::of(p, ground_layers.as_ref())).unwrap_or_default(),
            roles: pal.map_or(vec![], |p| p.roles),
            field_walls,
            looks,
        };
        let mut stream_settings = StreamSettings {
            voxel_size: solvane_areas::dungeon::VOXEL_M,
            ..StreamSettings::default()
        };
        if let Some(cd) = self.content_distance {
            stream_settings.content_distance = cd;
        }
        crate::look_sweep::near_land(&mut stream_settings)?;
        let stream = WorldStream::new(land, stream_settings).with_terrain(move |t| {
            // Steep banks break through to the chalk underneath.
            t.with_color(rgb(chalk[0], chalk[1], chalk[2]))
                .with_dry_ground(rgb(dry[0], dry[1], dry[2]))
                .with_flowers(flowers)
                .with_grass(Some(GRASS))
                .with_ground_layers(ground_layers.clone())
        });
        world.set_stream(Some(stream))?;
        Ok(LandStats { piece_meshes })
    }

    /// The trees' and rocks' models into the world, one after the other
    /// until `budget` is spent: whether all are in. In a frame someone sees,
    /// no more than the card takes without a hitch.
    fn register_models(&mut self, world: &mut World, start: std::time::Instant, budget: std::time::Duration) -> EngineResult<bool> {
        let Some(incoming) = self.incoming.as_mut() else { return Ok(true) };
        let models = self.models.as_mut().expect("models");
        let most = if world.loading_shown() { usize::MAX } else { SEEN_VERTICES };
        let mut vertices = 0;
        for (name, tree, levels, footing) in incoming {
            vertices += levels.iter().map(|(mesh, _)| mesh.vertex_count()).sum::<usize>();
            let id = world.spawn_lod_prepared(levels)?;
            seabed::spare_shadows(world, &name, id)?;
            understory::spare_shadows(world, &name, id)?;
            let ids = if tree { &mut models.trees } else { &mut models.rocks }.entry(name.clone()).or_default();
            // (So the finders say what it is they found.)
            for level in world.lod_levels(id)? {
                world.set_name(level, format!("{name} {}", ids.len()));
                world.set_passable(level, footing == Footing::None)?;
            }
            ids.push(id);
            models.footing.insert(id, footing);
            if vertices >= most || start.elapsed() >= budget || world.picture_budget_spent() {
                return Ok(false);
            }
        }
        self.incoming = None;
        Ok(true)
    }
}

/// The grass on the streamed ground; past its distance a crop shows as its colour.
const GRASS: Grass = Grass {
    height: 0.24,
    density: 2.6,
    distance: 60.0,
};

/// The ground's texture sets: the authored map's paint roles (turf, verge,
/// soil, field, road, bank), the towns' trodden earth and mud, then the
/// sets the continent's region recipes name ([`Palette`]). `None` when the
/// map paints nothing (then the road is a ribbon of flags instead).
pub fn palette(area: &Area, continent: Option<&Continent>) -> EngineResult<Option<Palette>> {
    let Some(p) = &area.biome.ground.paint else {
        return Ok(None);
    };
    let none = RegionRecipes::default();
    let recipes = continent.map_or(&none, |c| &c.recipes);
    let dungeons = continent.map(|c| c.dungeons.as_slice()).unwrap_or_default();
    Palette::from_paint(p, recipes)
        .and_then(|pal| pal.with_linings(p, dungeons))
        .map(Some)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))
}

/// The palette's sets as Engine ground layers, in its order, with data-driven
/// GPU biome scatter rules compiled from `area` and `recipes`.
pub fn ground_layers(
    palette: &Palette,
    recipes: &RegionRecipes,
    area: &Area,
) -> EngineResult<GroundLayers> {
    let dir = textures_dir();
    // (Reading and shrinking the pictures is most of the land's preparation.)
    let sets = engine::parallel::on_background_threads(|| {
        build_all(&palette.sets, |s| {
            crate::material_assets::layer(dir.join(&s.set), s.tile_m)
        })
    })?;
    let mut layers = GroundLayers::new(sets)?;
    let laying = GroundTiling::load()?;
    for (i, s) in palette.sets.iter().enumerate() {
        let tiling = laying.of(&s.set);
        if tiling != Tiling::Hex {
            layers = layers.with_tiling(i, tiling)?;
        }
        if let Some([r, g, b]) = s.crop {
            layers = layers.with_crop(i, rgb(r, g, b), GRASS.distance)?;
        }
        if s.joints > 0.0 {
            layers = layers.with_joints(i, s.joints.min(1.0))?;
        }
        if let Some(st) = s.strata.as_ref().or_else(|| laying.strata.get(&s.set)) {
            let mut strata = Strata::new(st.beds.map(Color::from), st.bed_m);
            strata.strength = st.strength;
            strata.on_slopes = st.on_slopes;
            layers = layers.with_strata(i, strata)?;
        }
        if let Some(st) = &s.stones {
            // One set lies in several regions: its stones take the ground's colour.
            let stones = Stones::new(st.amount, st.size, st.color.into()).like_ground(0.8);
            layers = layers.with_stones(i, stones)?;
        }
        if let Some(g) = &s.glow {
            layers = layers.with_glow(i, glow_of(g)?)?;
        }
    }
    // Where a cold land's cliffs run out onto gentle ground their rock wears
    // snow too: bare, it drew a dark rim round every patch of it.
    for roles in palette.roles.iter().flatten() {
        layers = layers.with_snowed_over(roles[recipes::CLIFF])?;
    }
    for i in palette.level_only() {
        layers = layers.with_level_only(i)?;
    }
    if let Some([walls, floors]) = palette.under_land {
        layers = layers.with_under_land(UnderLand { walls, floors })?;
        if palette.under_land_damp > 0.0 {
            layers = layers.with_damp_under_land(palette.under_land_damp)?;
        }
    }
    for site in &palette.linings {
        layers = layers.with_tinted_under_land_within(
            UnderLand {
                walls: site.walls,
                floors: site.floors,
            },
            engine::ground_paint::UnderTint {
                walls: Vec3::from_array(site.tint.walls),
                floors: Vec3::from_array(site.tint.floors),
                damp: site.damp,
            },
            Vec3::from_array(site.min),
            Vec3::from_array(site.max),
        )?;
    }
    let rules = compile_gpu_scatter(palette, recipes, area)?;
    if !rules.is_empty() {
        layers = layers.with_scatter_rules(rules)?;
    }
    Ok(layers)
}

/// Engine's lava glow with what a recipe's `glow` changes.
fn glow_of(g: &solvane_areas::data::GlowSpec) -> EngineResult<engine::ground_paint::Glow> {
    let lava = engine::ground_paint::Glow::lava();
    Ok(engine::ground_paint::Glow {
        color: g.color.map_or(lava.color, Color::from),
        strength: g.strength.unwrap_or(lava.strength),
        spacing_m: g.spacing_m.unwrap_or(lava.spacing_m),
        cover: g.cover.unwrap_or(lava.cover),
        crawl: g.crawl.unwrap_or(lava.crawl),
        pulse_hz: g.pulse_hz.unwrap_or(lava.pulse_hz),
    })
}

/// How the ground's texture sets are laid (`data/looks/ground_tiling.json`):
/// hex cells unless named upright (a direction to keep), bedded (dark rock with
/// a few pale beds) or plain (paving).
#[derive(serde::Deserialize)]
struct GroundTiling {
    upright: Vec<String>,
    /// Upright, and most of its pale beds left out of a cliff.
    bedded: Vec<String>,
    plain: Vec<String>,
    /// The palette deduplicates texture sets across biomes. Keep shared
    /// stone defaults here, with explicit recipe strata taking precedence.
    #[serde(default)]
    strata: BTreeMap<String, solvane_areas::data::StrataSpec>,
}

impl GroundTiling {
    fn load() -> EngineResult<Self> {
        let path = crate::game_root().join("../data/looks/ground_tiling.json");
        solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)
    }

    fn of(&self, set: &str) -> Tiling {
        if self.plain.iter().any(|s| s == set) {
            Tiling::Plain
        } else if self.upright.iter().any(|s| s == set) {
            Tiling::Upright
        } else if self.bedded.iter().any(|s| s == set) {
            Tiling::Bedded
        } else {
            Tiling::Hex
        }
    }
}

/// Compile data-driven `gpu_scatter` specs from `area` (Suncoast roles `0..6`)
/// and continent `recipes` (resolved via `palette.roles`) into Engine GPU
/// [`GpuScatterRule`]s.
///
/// Rules with identical visual and placement parameters are coalesced by OR-ing
/// their `layer_mask` so the full continent fits cleanly within Engine's
/// [`MAX_SCATTER_RULES`] (16) budget.
pub fn compile_gpu_scatter(
    palette: &Palette,
    recipes: &RegionRecipes,
    area: &Area,
) -> EngineResult<Vec<GpuScatterRule>> {
    let mut out: Vec<GpuScatterRule> = Vec::new();
    let layer_count = palette.sets.len();

    let push_spec = |out: &mut Vec<GpuScatterRule>,
                     biome_id: &str,
                     spec: &GpuScatterSpec,
                     home: Option<[[f32; 2]; 2]>,
                     resolve: &dyn Fn(&str) -> Option<usize>|
     -> EngineResult<()> {
        if spec.roles.is_empty() {
            return Err(EngineError::InvalidValue(format!(
                "gpu_scatter in biome '{biome_id}': roles list must not be empty"
            )));
        }
        let mut mask: GroundLayerMask = 0;
        for role in &spec.roles {
            let idx = resolve(role).ok_or_else(|| {
                EngineError::InvalidValue(format!(
                    "gpu_scatter in biome '{biome_id}': unknown ground role '{role}'"
                ))
            })?;
            if idx >= layer_count || idx >= engine::ground_paint::MAX_GROUND_LAYERS {
                return Err(EngineError::InvalidValue(format!(
                    "gpu_scatter in biome '{biome_id}': role '{role}' resolved to layer {idx} of {layer_count}"
                )));
            }
            mask |= 1 << idx;
        }
        let mut candidate = build_gpu_scatter_rule(spec, mask)?;
        if spec.only_here {
            let [min, max] = home.ok_or_else(|| {
                EngineError::InvalidValue(format!(
                    "gpu_scatter in biome '{biome_id}': only_here needs a region of the map"
                ))
            })?;
            candidate = candidate.within(min, max);
        }
        if let Some(existing) = out
            .iter_mut()
            .find(|r| r.layer_mask(0) == candidate.layer_mask(0))
        {
            existing.layer_mask |= candidate.layer_mask;
        } else {
            out.push(candidate);
        }
        Ok(())
    };

    // Suncoast / fallback authored-area biome roles (indices 0..6 in Palette::sets).
    for spec in &area.biome.gpu_scatter {
        push_spec(&mut out, &area.biome.id, spec, None, &suncoast_role_layer)?;
    }

    // Continent region recipes, mapped through palette.roles.
    for (ri, recipe) in recipes.recipes.iter().enumerate() {
        let Some(rc) = recipe else {
            continue;
        };
        if rc.gpu_scatter.is_empty() {
            continue;
        }
        let role_indices = palette.roles.get(ri).and_then(|r| *r).ok_or_else(|| {
            EngineError::InvalidValue(format!(
                "gpu_scatter in biome '{}': region {ri} missing from palette.roles",
                rc.id
            ))
        })?;
        let resolve = |role: &str| recipes::region_role_slot(role).map(|slot| role_indices[slot]);
        for spec in &rc.gpu_scatter {
            let home = recipes.homes.get(ri).copied();
            push_spec(&mut out, &rc.id, spec, home, &resolve)?;
        }
    }

    // Pocket ground GPU scatter bonus: reuse existing coalesced rules verbatim
    // by OR-ing the pocket layer bits into their `layer_mask` (zero new rules).
    // Note: `alkali_crust` is intentionally excluded from pale Pebble scatter so
    // the Star-Glass Thicket salt pan never gets dotted with pale yellow pebbles.
    let or_into = |out: &mut Vec<GpuScatterRule>, kind: ScatterKind, sets: &[&str]| {
        let mut extra: GroundLayerMask = 0;
        for name in sets {
            if let Some(idx) = palette.index_of(name) {
                if idx < layer_count && idx < engine::ground_paint::MAX_GROUND_LAYERS {
                    extra |= 1 << idx;
                }
            }
        }
        if extra != 0 {
            if let Some(rule) = out.iter_mut().find(|r| r.kind == kind) {
                rule.layer_mask |= extra;
            }
        }
    };
    or_into(&mut out, ScatterKind::Mushroom, &["moss_hollow"]);
    or_into(
        &mut out,
        ScatterKind::Twig,
        &["moss_hollow", "wildfire_ash", "pocket_ash_soft"],
    );

    if out.len() > MAX_SCATTER_RULES {
        return Err(EngineError::InvalidValue(format!(
            "gpu_scatter compiled to {} coalesced rules; Engine supports at most {MAX_SCATTER_RULES}",
            out.len()
        )));
    }
    Ok(out)
}

fn suncoast_role_layer(role: &str) -> Option<usize> {
    match role {
        "turf" => Some(0),
        "verge" => Some(1),
        "soil" => Some(2),
        "field" | "stubble" => Some(3),
        "road" => Some(4),
        "bank" => Some(5),
        _ => None,
    }
}

fn build_gpu_scatter_rule(
    spec: &GpuScatterSpec,
    mask: GroundLayerMask,
) -> EngineResult<GpuScatterRule> {
    let kind = match spec.kind {
        GpuScatterKind::Pebble => ScatterKind::Pebble,
        GpuScatterKind::Twig => ScatterKind::Twig,
        GpuScatterKind::Leaf => ScatterKind::Leaf,
        GpuScatterKind::Mushroom => ScatterKind::Mushroom,
        GpuScatterKind::Fern => ScatterKind::Fern,
        GpuScatterKind::Reed => ScatterKind::Reed,
        GpuScatterKind::Tussock => ScatterKind::Tussock,
        GpuScatterKind::Shard => ScatterKind::Shard,
    };
    let mut rule = GpuScatterRule::new(kind).layer_mask(mask);
    if let Some(v) = spec.min_layer_weight {
        rule = rule.min_layer_weight(v);
    }
    if let Some(v) = spec.density {
        rule = rule.density(v);
    }
    if let Some(v) = spec.spacing_m {
        rule = rule.spacing(v);
    }
    if let Some([min, max]) = spec.scale {
        rule = rule.scale(min, max);
    }
    if let Some(v) = spec.reach_m {
        rule = rule.reach(v);
    }
    if let Some(v) = spec.max_slope {
        rule = rule.max_slope(v);
    }
    if let Some([min_y, max_y]) = spec.altitude {
        rule = rule.altitude(min_y, max_y);
    }
    if spec.clump_m.is_some() || spec.clump_strength.is_some() {
        rule = rule.clump(
            spec.clump_m.unwrap_or(rule.clump_scale),
            spec.clump_strength.unwrap_or(rule.clump_strength),
        );
    }
    if let Some([a, b]) = spec.colors {
        rule = rule.color(a.into(), b.into());
    }
    if let Some(v) = spec.roughness {
        rule = rule.roughness(v);
    }
    if let Some(v) = spec.wind {
        rule = rule.wind(v);
    }
    if let Some(v) = spec.like_ground {
        rule = rule.like_ground(v);
    }
    if let Some(v) = spec.seed {
        rule = rule.seed(v);
    }
    Ok(rule)
}

/// Every region's recipe for a continent (`data/world/<continent>/biomes/`),
/// with Engine's mesas as the landforms of those that have them.
pub fn region_recipes(data: &Path, continent: &str, map: &WorldMap) -> EngineResult<RegionRecipes> {
    RegionRecipes::load(data, continent, map, mesas_of).map_err(|e| EngineError::InvalidValue(e.to_string()))
}

/// Engine's mesas for a recipe that has them.
pub fn mesas_of(m: &MesaSpec) -> Arc<dyn Landform> {
    Arc::new(MesaLandform(
        Mesas::new(m.seed)
            .scale(m.scale_m)
            .cover(m.cover)
            .height(m.height_m)
            .tiers(m.tiers)
            .cliff(m.cliff, m.cliff_m)
            .talus(m.talus_m)
            .ragged(m.ragged),
    ))
}

/// A continent with its region recipes: the land the game walks on.
pub fn continent(
    data: &Path,
    name: &str,
    patch: Option<Arc<Area>>,
    cell_m: f32,
) -> EngineResult<Continent> {
    let map = WorldMap::load(data, name).map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    let recipes = region_recipes(data, name, &map)?;
    Ok(Continent::with_recipes(map, patch, cell_m, recipes))
}

/// The authored patch the game starts in (the Suncoast patch).
pub fn game_area() -> EngineResult<Arc<Area>> {
    Area::load(&areas_dir(), "suncoast_patch")
        .map(Arc::new)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))
}

/// Keep the spelling used by saves. The directory uses its lower-case form.
pub fn patch_continent(area: &Area) -> EngineResult<&str> {
    area.map.continent.as_deref().ok_or_else(|| {
        EngineError::InvalidValue(format!("{}: missing continent", area.map.id))
    })
}

/// The land the game plays on, built the one way the game builds it: the
/// patch ([`game_area`]) set into its continent (with its region recipes)
/// at `cell_m`, and the dungeons carved into it. Tests that place things on
/// the real ground (towns on mesas, posts in them) start from here.
pub fn game_continent(data: &Path, area: Arc<Area>, cell_m: f32) -> EngineResult<Continent> {
    // The map names it for the HUD ("Veridia"); its folder is lower case
    // (Linux file names are case-sensitive).
    let id = patch_continent(&area)?.to_lowercase();
    let land = continent(data, &id, Some(area), cell_m)?;
    let mut warrens = Warren::for_continent(data, &land)
        .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
    if id == "veridia" {
        if let Some(site) = crate::dungeon::keep::Site::find(&land) {
            warrens.push(site.crypt()?);
        }
    }
    let sites = checked_dungeons(&id, warrens, |place| {
        land.map.places.iter().any(|p| p.id == place)
    })?;
    for w in &sites {
        if let Some(r) = w.realm().filter(|r| !land.map.regions.iter().any(|b| b.biome == r.ground)) {
            return Err(EngineError::InvalidValue(format!(
                "{id}: the realm '{}' has the unknown ground '{}'", w.id(), r.ground
            )));
        }
    }
    Ok(land.with_dungeons(sites))
}

// A dungeon ID also keys encounters and saved state. Check all sources
// together, including built sites, before publishing any carved terrain.
fn checked_dungeons(
    id: &str,
    warrens: Vec<Warren>,
    has_place: impl Fn(&str) -> bool,
) -> EngineResult<Vec<Arc<Warren>>> {
    let mut ids = std::collections::BTreeSet::new();
    for w in &warrens {
        if w.id().is_empty() || !ids.insert(w.id()) {
            return Err(EngineError::InvalidValue(format!(
                "{id}: empty or duplicate dungeon id '{}'", w.id()
            )));
        }
        for (i, entry) in w.discovery_pins().enumerate() {
            if i == 0 && entry.id == w.id() {
                continue;
            }
            if entry.id.is_empty() || has_place(entry.id) || !ids.insert(entry.id) {
                return Err(EngineError::InvalidValue(format!(
                    "{id}: empty or duplicate entrance id '{}'", entry.id
                )));
            }
        }
        let place = &w.file().place;
        if !has_place(place) {
            return Err(EngineError::InvalidValue(format!(
                "{id}: dungeon '{}' refers to unknown place '{place}'", w.id()
            )));
        }
    }
    // dungeon_at chooses a single site for the whole column. A town's
    // floor openings must always lead into their own carve.
    for site in warrens.iter().filter(|w| !w.town_entries().is_empty()) {
        let (min, max) = site.bounds();
        for other in warrens.iter().filter(|w| w.id() != site.id()) {
            let (lo, hi) = other.bounds();
            if [0, 2].into_iter().all(|i| min[i] <= hi[i] && max[i] >= lo[i]) {
                return Err(EngineError::InvalidValue(format!(
                    "{} overlaps the footprint of {}", site.id(), other.id()
                )));
            }
        }
    }
    Ok(warrens.into_iter().map(Arc::new).collect())
}

/// Engine's mesas as a region's landform.
struct MesaLandform(Mesas);

impl Landform for MesaLandform {
    fn sample(&self, x: f32, z: f32, bias: &dyn Fn(f32, f32) -> f32) -> LandformSample {
        let s = self.0.sample_biased(x, z, bias);
        LandformSample {
            rise: s.rise,
            cliff: s.cliff,
            talus: s.talus,
            top: s.top,
            edge_m: s.edge_m,
        }
    }
}

// ------------------------------------------------------------------ meshes

/// Adds a flat quad facing `want` (the winding is fixed to match).
pub fn quad(mesh: &mut Mesh, m: &Mat4, p: [Vec3; 4], want: Vec3, color: Color) -> EngineResult<()> {
    let w: Vec<Vec3> = p.iter().map(|v| m.transform_point3(*v)).collect();
    let n = m.transform_vector3(want).normalize_or_zero();
    let face = (w[1] - w[0]).cross(w[2] - w[0]);
    let order: [usize; 4] = if face.dot(n) >= 0.0 {
        [0, 1, 2, 3]
    } else {
        // The same diagonal from behind: a folded sheet drawn from both
        // sides has one shape.
        [0, 3, 2, 1]
    };
    let mut ids = Vec::with_capacity(4);
    for &i in &order {
        let id = mesh.add_point(w[i])?;
        mesh.set_point_normal(id, n)?;
        mesh.set_point_color(id, color)?;
        ids.push(id);
    }
    mesh.add_face(&ids)
}

/// A box from y 0 to `s.y`, centred in x and z.
pub fn add_box(mesh: &mut Mesh, m: &Mat4, s: Vec3, color: Color) -> EngineResult<()> {
    add_box_on_wall(mesh, m, s, color)?;
    let (x, z) = (s.x * 0.5, -s.z * 0.5);
    let c = |a: f32, b: f32| Vec3::new(a, b, z);
    quad(mesh, m, [c(-x, 0.), c(x, 0.), c(x, s.y), c(-x, s.y)], -Vec3::Z, color)
}

/// [`add_box`] set into a wall behind it, on its -z side: without the face
/// nobody sees there, which would share a plane with every other piece set in
/// as deep.
pub fn add_box_on_wall(mesh: &mut Mesh, m: &Mat4, s: Vec3, color: Color) -> EngineResult<()> {
    let (x, z) = (s.x * 0.5, s.z * 0.5);
    let c = |a: f32, b: f32, cc: f32| Vec3::new(a, b, cc);
    let y = s.y;
    #[cfg(test)]
    crate::flicker::note_box(m, c(-x, 0., -z), c(x, y, z));
    quad(
        mesh,
        m,
        [c(-x, y, -z), c(x, y, -z), c(x, y, z), c(-x, y, z)],
        Vec3::Y,
        color,
    )?;
    quad(
        mesh,
        m,
        [c(-x, 0.0, -z), c(x, 0.0, -z), c(x, 0.0, z), c(-x, 0.0, z)],
        -Vec3::Y,
        color,
    )?;
    quad(
        mesh,
        m,
        [c(-x, 0.0, z), c(x, 0.0, z), c(x, y, z), c(-x, y, z)],
        Vec3::Z,
        color,
    )?;
    quad(
        mesh,
        m,
        [c(x, 0.0, -z), c(x, 0.0, z), c(x, y, z), c(x, y, -z)],
        Vec3::X,
        color,
    )?;
    quad(
        mesh,
        m,
        [c(-x, 0.0, -z), c(-x, 0.0, z), c(-x, y, z), c(-x, y, -z)],
        -Vec3::X,
        color,
    )
}

/// A cylinder along y from 0 to `s.y`, diameters `s.x` and `s.z`.
pub fn add_cylinder(mesh: &mut Mesh, m: &Mat4, s: Vec3, color: Color) -> EngineResult<()> {
    let sides = 18;
    let (rx, rz, h) = (s.x * 0.5, s.z * 0.5, s.y);
    let at = |i: u32| {
        let a = i as f32 / sides as f32 * std::f32::consts::TAU;
        (a.cos() * rx, a.sin() * rz, Vec3::new(a.cos(), 0.0, a.sin()))
    };
    let nm = Mat3::from_mat4(*m).inverse().transpose();
    for i in 0..sides {
        let (x0, z0, n0) = at(i);
        let (x1, z1, n1) = at(i + 1);
        let p = [
            Vec3::new(x0, 0.0, z0),
            Vec3::new(x1, 0.0, z1),
            Vec3::new(x1, h, z1),
            Vec3::new(x0, h, z0),
        ];
        let w: Vec<Vec3> = p.iter().map(|v| m.transform_point3(*v)).collect();
        let n = [nm * n0, nm * n1, nm * n1, nm * n0].map(|v| v.normalize_or_zero());
        let face = (w[1] - w[0]).cross(w[2] - w[0]);
        let order: [usize; 4] = if face.dot(n[0] + n[1]) >= 0.0 {
            [0, 1, 2, 3]
        } else {
            [3, 2, 1, 0]
        };
        let mut ids = Vec::with_capacity(4);
        for &j in &order {
            let id = mesh.add_point(w[j])?;
            mesh.set_point_normal(id, n[j])?;
            mesh.set_point_color(id, color)?;
            ids.push(id);
        }
        mesh.add_face(&ids)?;
        for (y, want) in [(h, Vec3::Y), (0.0, -Vec3::Y)] {
            let tri = [
                Vec3::new(0.0, y, 0.0),
                Vec3::new(x0, y, z0),
                Vec3::new(x1, y, z1),
            ];
            let w: Vec<Vec3> = tri.iter().map(|v| m.transform_point3(*v)).collect();
            let n = m.transform_vector3(want).normalize_or_zero();
            let ids: Vec<PointId> = if (w[1] - w[0]).cross(w[2] - w[0]).dot(n) >= 0.0 {
                vec![0, 1, 2]
            } else {
                vec![2, 1, 0]
            }
            .into_iter()
            .map(|j| {
                let id = mesh.add_point(w[j])?;
                mesh.set_point_normal(id, n)?;
                mesh.set_point_color(id, color)?;
                Ok(id)
            })
            .collect::<EngineResult<_>>()?;
            mesh.add_face(&ids)?;
        }
    }
    Ok(())
}

/// An arch block `s.x` wide (the clear span), `s.y` tall, `s.z` deep, with
/// a half-round opening springing from its foot.
pub fn add_arch(mesh: &mut Mesh, m: &Mat4, s: Vec3, color: Color) -> EngineResult<()> {
    let (hw, h, hd) = (s.x * 0.5, s.y, s.z * 0.5);
    let r = hw;
    #[cfg(test)]
    crate::flicker::note_box(m, Vec3::new(-hw, 0., -hd), Vec3::new(hw, h, hd));
    // Angles from the left springing (pi) to the right (0), with the
    // corners of the block so its outline stays square.
    let mut angles: Vec<f32> = (0..=24)
        .map(|i| std::f32::consts::PI * (1.0 - i as f32 / 24.0))
        .collect();
    angles.push(h.atan2(-hw));
    angles.push(h.atan2(hw));
    angles.sort_by(|a, b| b.total_cmp(a));
    let outer = |a: f32| {
        let (sn, cs) = a.sin_cos();
        let mut t = f32::MAX;
        if cs.abs() > 1e-5 {
            t = t.min(hw / cs.abs());
        }
        if sn > 1e-5 {
            t = t.min(h / sn);
        }
        Vec3::new(cs * t, sn * t, 0.0)
    };
    for w in angles.windows(2) {
        let (a0, a1) = (w[0], w[1]);
        let p0 = Vec3::new(a0.cos() * r, a0.sin() * r, 0.0);
        let p1 = Vec3::new(a1.cos() * r, a1.sin() * r, 0.0);
        let (q0, q1) = (outer(a0), outer(a1));
        for (z, want) in [(hd, Vec3::Z), (-hd, -Vec3::Z)] {
            let zz = Vec3::new(0.0, 0.0, z);
            quad(mesh, m, [p0 + zz, p1 + zz, q1 + zz, q0 + zz], want, color)?;
        }
        // The underside of the arch, facing in.
        let mid = -(Vec3::new(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin(), 0.0));
        quad(
            mesh,
            m,
            [
                p0 + Vec3::Z * hd,
                p1 + Vec3::Z * hd,
                p1 - Vec3::Z * hd,
                p0 - Vec3::Z * hd,
            ],
            mid,
            color,
        )?;
    }
    let c = Vec3::new;
    quad(
        mesh,
        m,
        [c(-hw, h, -hd), c(hw, h, -hd), c(hw, h, hd), c(-hw, h, hd)],
        Vec3::Y,
        color,
    )?;
    quad(
        mesh,
        m,
        [c(hw, 0.0, -hd), c(hw, 0.0, hd), c(hw, h, hd), c(hw, h, -hd)],
        Vec3::X,
        color,
    )?;
    quad(
        mesh,
        m,
        [
            c(-hw, 0.0, -hd),
            c(-hw, 0.0, hd),
            c(-hw, h, hd),
            c(-hw, h, -hd),
        ],
        -Vec3::X,
        color,
    )
}

/// The transform of a piece: foot at its place, turned, leaning, scaled.
/// Pieces that lie down are turned about their middle and rest on the
/// ground with their thickness.
pub fn piece_matrix(p: &Piece, size: Vec3, origin: Vec3) -> (Mat4, Vec3) {
    let s = Vec3::from(p.scale) * size;
    let rot = Mat4::from_rotation_y(p.yaw_deg.to_radians())
        * Mat4::from_rotation_x(p.pitch_deg.to_radians())
        * Mat4::from_rotation_z(p.roll_deg.to_radians());
    let foot = Vec3::from(p.pos) - origin;
    if p.roll_deg.abs() > 45.0 {
        let lift = Vec3::Y * (s.x * 0.5);
        let m = Mat4::from_translation(foot + lift)
            * rot
            * Mat4::from_translation(-Vec3::Y * s.y * 0.5);
        (m, s)
    } else {
        (Mat4::from_translation(foot) * rot, s)
    }
}

// ----------------------------------------------------------------- textures

#[derive(engine_shelf::Keep)]
pub struct Looks {
    layers: BTreeMap<String, (TextureLayer, f32, f32)>,
}

impl Looks {
    pub fn load(dir: &Path) -> EngineResult<Self> {
        // name: (folder, tile metres, roughness)
        const LOOKS: [(&str, &str, f32, f32); 17] = [
            ("limestone", "limestone", 2.0, 0.85),
            ("ashlar", "ashlar", 4.0, 0.85),
            ("concord_ashlar", "concord_ashlar", 4.5, 0.85),
            ("rubble", "rubble", 3.0, 0.9),
            ("flagstone", "flagstone", 3.0, 0.85),
            ("bark", "bark", 2.0, 0.9),
            // Field walls: single stones, so a plain stone surface at a stone's scale.
            ("fieldstone", "limestone", 1.1, 0.88),
            // Cut blocks of Concord work: the plain stone, the joints are the masonry's own.
            ("concord_block", "concord_face", 1.4, 0.85),
            // Jointed rock surfaces for habitat tors, outcrops, boulder fields, springs, and barrows.
            ("granite", "granite", 2.4, 0.88),
            ("bedded_limestone", "bedded_limestone", 2.2, 0.86),
            ("red_sandstone", "red_sandstone", 2.4, 0.88),
            ("chalk_cliff", "chalk_cliff", 3.0, 0.9),
            ("basalt_marble", "basalt_marble", 3.0, 0.8),
            ("sandstone_boulder", "sandstone_boulder", 1.35, 0.88),
            // Faces of the map's monuments' blocks (monuments.json), at a block's scale.
            ("basalt_block", "basalt_face", 1.6, 0.8),
            ("marble_block", "marble_face", 1.8, 0.55),
            ("fieldstone_block", "fieldstone_face", 1.3, 0.9),
        ];
        let layers = engine::parallel::on_background_threads(|| {
            build_all(&LOOKS, |&(name, folder, tile, rough)| {
                let layer = crate::material_assets::layer(dir.join(folder), tile)?;
                Ok((name.to_string(), (layer, tile, rough)))
            })
        })?;
        let layers = layers.into_iter().collect();
        Ok(Self { layers })
    }

    /// Whether a look of this name is loaded.
    pub fn has(&self, name: &str) -> bool {
        self.layers.contains_key(name)
    }

    pub fn finish(&self, mut mesh: Mesh, material: &str) -> EngineResult<Mesh> {
        if let Some((layer, tile, rough)) = self.layers.get(material) {
            layer.apply_scaled(&mut mesh, *tile)?;
            mesh.set_surface_material(SurfaceMaterial {
                roughness: *rough,
                ..SurfaceMaterial::DEFAULT
            });
        }
        Ok(mesh)
    }
}

// ------------------------------------------------------------------- world

/// The LOD models scattered and placed: trees and rocks.
#[derive(Clone, Default)]
pub struct Models {
    crowns: foliage::CrownMap,
    low: foliage::LowMap,
    trees: BTreeMap<String, Vec<LodId>>,
    rocks: BTreeMap<String, Vec<LodId>>,
    footing: BTreeMap<LodId, Footing>,
}

impl Models {
    /// How thick a fallen log is, from its middle line to the bark (m, at
    /// scale 1); `None` for anything else.
    pub fn log_radius(&self, model: LodId) -> Option<f32> {
        match self.footing.get(&model)? {
            Footing::Log { radius, .. } => Some(*radius),
            _ => None,
        }
    }

    /// `p` with the log `model` lying along the ground there; `None` where
    /// the ground has no room for it. Anything but a log stays as it is.
    fn laid_down(&self, model: LodId, p: Place, ground: impl Fn(f32, f32) -> f32) -> Option<Place> {
        match self.footing.get(&model) {
            Some(&Footing::Log { radius, half }) => fallen_log::lay(p, half, radius, ground),
            _ => Some(p),
        }
    }

    /// What stops a walker where `model` stands at `place`: a tree's trunk,
    /// a rock (low ones are stepped over), a coral's boxes; nothing for shrubs.
    pub fn solids(&self, model: LodId, place: &Place) -> Vec<Solid> {
        match self.footing.get(&model) {
            Some(footing) => footing.solids(place),
            None => vec![],
        }
    }

    /// How far a rock reaches from its middle at scale 1, metres (0 for
    /// anything else).
    fn reach(&self, model: LodId) -> f32 {
        match self.footing.get(&model) {
            Some(Footing::Rock { foot, .. }) => *foot,
            _ => 0.0,
        }
    }

    /// A rock's size where `rule` lays it: on the floor of a way through
    /// the rock no larger than its kind may reach ([`tunnel_floor::Lies`]),
    /// so that the middle stays clear.
    fn fitted(&self, model: LodId, rule: &OpenRule, size: f32) -> f32 {
        let reach = tunnel_floor::Lies::of(rule.salt).map(|l| l.reach()).filter(|r| *r > 0.0);
        match (reach, self.reach(model)) {
            (Some(reach), foot) if foot > 0.0 => size.min(reach / foot),
            _ => size,
        }
    }

    /// A hedgerow section's length, height and thickness at scale 1.
    pub fn hedge_size(&self, model: LodId) -> Option<Vec3> {
        match *self.footing.get(&model)? {
            Footing::Hedge {
                length,
                height,
                width,
            } => Some(Vec3::new(length, height, width)),
            _ => None,
        }
    }

    pub fn pick(&self, area: &Area, part: &str, k: u64) -> Option<LodId> {
        let def = area.parts.parts.get(part)?;
        let set = match def.shape {
            PartShape::Tree => self.trees.get(def.tree.as_deref()?)?,
            PartShape::Rock => self.rocks.get(def.rock.as_deref()?)?,
            _ => return None,
        };
        (!set.is_empty()).then(|| set[(k % set.len() as u64) as usize])
    }

    /// [`Self::by_kind`] for what lies on the open land at a point: loose
    /// stone in the rock of the walls round it ([`fracture::under_walls`]).
    fn fallen_at(&self, c: &Continent, kind: &str, x: f32, z: f32, k: u64) -> Option<LodId> {
        let recipe = c.recipes.recipes.get(c.stone_region(x, z)).and_then(|r| r.as_ref());
        let set = recipe.map_or("", |r| r.ground.cliff.set.as_str());
        self.by_kind(&fracture::under_walls(kind, set), k)
    }

    /// A tree or a rock model by its kind (`oak`, `pine`, `boulder` ...).
    pub fn by_kind(&self, kind: &str, k: u64) -> Option<LodId> {
        let set = self.trees.get(kind).or_else(|| self.rocks.get(kind))?;
        (!set.is_empty()).then(|| set[(k % set.len() as u64) as usize])
    }
}

/// How wide a mob's body counts when it walks round solids (m).
pub const BODY_RADIUS_M: f32 = 0.4;

/// The height a body the game moves itself (a mob, an animal) stands at:
/// on the ground `ground_y`, or afloat where the water (`level`) is deeper
/// than most of its `height_m`, swimming with its head and back out (as
/// Engine floats a swimming character: feet 0.75 of the height under).
pub fn afloat_y(level: Option<f32>, ground_y: f32, height_m: f32) -> f32 {
    match level {
        Some(l) => ground_y.max(l - height_m * crate::bodies::swims::FEET_UNDER),
        None => ground_y,
    }
}

/// Where a body the game moves itself (a mob, a fighting animal) gets to in
/// `dt` seconds at `velocity`: round the trunks, rocks, fences and walls in
/// its way (Engine's solids). The height is left as it was: put it on the
/// ground. Also says whether something held it back.
///
/// Stopped dead (a trunk straight ahead, the corner of a fence), it tries a
/// step to the side, so it walks round the thing instead of leaning on it.
pub fn walk_body(
    world: &World,
    feet: Vec3,
    velocity: [f32; 3],
    dt: f32,
    radius: f32,
) -> (Vec3, bool) {
    let step = Vec3::new(velocity[0] * dt, 0.0, velocity[2] * dt);
    let len = step.length();
    let want = feet + step;
    if len < 1e-6 {
        return (want, false);
    }
    let got = world.slide(feet, want, radius);
    if got == want {
        return (got, false);
    }
    // Got less than a third of the way: to the side (the same side first,
    // so it does not dither before a trunk; the other only when that one is
    // shut too, by a wall beside a pillar).
    if (got - feet).length() < len * 0.3 {
        let mut best = got;
        for deg in [70f32, -70.0] {
            let [x, z] = Turn::deg(deg).to_world(step);
            let aside = Vec3::new(x, 0.0, z);
            let round = world.slide(feet, feet + aside, radius);
            if (round - feet).length() > (best - feet).length() {
                best = round;
            }
            if (best - feet).length() >= len * 0.3 {
                break;
            }
        }
        return (best, true);
    }
    (got, true)
}

/// How far apart a slip looks for free ground, m.
const SLIP_LOOK_M: f32 = 0.4;

/// One step of a body that was stuck and slips through what is solid towards `to`
/// ([`crate::host::MobOrder::slip`]), at the speed of `velocity`: only if it comes out on free
/// ground before `to` that a walker could have reached (`floor`: the ground under a place), else it
/// stays where it is. Also says whether something solid is (still) in its way.
fn slip_body(world: &World, feet: Vec3, velocity: [f32; 3], dt: f32, radius: f32, to: [f32; 3], floor: impl Fn(Vec3) -> f32) -> (Vec3, bool) {
    let way = Vec3::new(to[0] - feet.x, 0.0, to[2] - feet.z);
    let len = way.length();
    let step = (velocity[0].hypot(velocity[2]) * dt).min(len);
    if step < 1e-6 {
        return (feet, world.solid_blocks(feet, radius));
    }
    let next = feet + way / len * step;
    let mut inside = world.solid_blocks(feet, radius);
    if !inside && world.slide(feet, next, radius) == next {
        return (next, false);
    }
    for k in 1..=(len / SLIP_LOOK_M).ceil() as usize {
        let far = (k as f32 * SLIP_LOOK_M).min(len);
        let mut p = feet + way / len * far;
        p.y = floor(p);
        let blocked = world.solid_blocks(p, radius);
        if inside && !blocked && (p.y - feet.y).abs() <= 1.5 + far {
            return (next, true);
        }
        inside |= blocked;
    }
    (feet, true)
}

/// One step of a mob's body as its order says: round what is solid, or through it when it was
/// stuck ([`slip_body`]). Its `teleport` is for whoever calls this.
pub fn ordered_step(world: &World, feet: Vec3, o: &crate::host::MobOrder, dt: f32, floor: impl Fn(Vec3) -> f32) -> (Vec3, bool) {
    match o.slip {
        Some(to) => slip_body(world, feet, o.velocity, dt, BODY_RADIUS_M, to, floor),
        None => walk_body(world, feet, o.velocity, dt, BODY_RADIUS_M),
    }
}

/// The land's solids round a body held at `feet` as a walk map, for the
/// host to route it round them ([`crate::host::Host::wants_land_map`]).
/// `floor`: the ground under (x, z).
pub fn land_walk_map(
    world: &World,
    feet: Vec3,
    floor: impl Fn(f32, f32) -> f32,
) -> crate::nav::WalkMap {
    let half = crate::nav::LAND_MAP_HALF_M;
    let solids = world.solids_near(feet, half * std::f32::consts::SQRT_2);
    crate::nav::WalkMap::land(&solids, [feet.x, feet.z], half, floor)
}

/// Where ground cover (ferns, reeds, the low sprigs) stops being drawn, m.
/// Small and dense: scattered every metre or two through the woods and over
/// the open ground, they are millions of instances out to a tree's range
/// (Engine's `TreeModel::lod_levels` ends every plant under 7.5 m at 450 m),
/// and their shadows and culling cost the frame most of its time (Solvane
/// 0.161 to 0.164: about 116 fps down to 25 at Oakhaven). Grass covers the
/// ground beyond.
pub const GROUND_COVER_M: [f32; 3] = [14.0, 40.0, 90.0];

/// Reeds stand taller (1 to 2 m) and line the water, so they show farther.
pub const REED_M: [f32; 3] = [20.0, 60.0, 150.0];

/// The ponderosa pine (Pineward, 0.163) is three times the pine's
/// triangles (28k near, 14k mid) and, at 22 to 28 m, got 1.5 times its
/// ranges from Engine (mid to 180 m, far to 1350 m): about seven times the
/// pine forest's triangles, mostly in the shadow pass. At these ranges a
/// ponderosa wood costs about what the pine wood did.
pub const PONDEROSA_M: [f32; 3] = [30.0, 90.0, 900.0];

/// Hedgerow sections: leaves near, half the leaves to the middle distance,
/// the plain shape beyond (they run for kilometres along the fields).
pub const HEDGE_M: [f32; 3] = [40.0, 110.0, 600.0];

/// The LOD levels a scattered model kind draws with: ground cover near,
/// the heavy ponderosa closer, everything else at Engine's distances for
/// its height.
fn lod_levels(name: &str, t: &TreeModel) -> Vec<LodLevel> {
    match lod_range(name) {
        Some([near, mid, far]) => t.lod_levels_at(near, mid, far),
        None => t.lod_levels(),
    }
}

/// A kind's own LOD distances (`None`: Engine's for its height).
pub fn lod_range(name: &str) -> Option<[f32; 3]> {
    match name {
        "fern" => Some(GROUND_COVER_M),
        "reed" => Some(REED_M),
        "ponderosa" => Some(PONDEROSA_M),
        n if n.starts_with("sprig_") => Some(GROUND_COVER_M),
        n => understory::range(n),
    }
}

/// Small stones reuse the boulder meshes and footing. Their own batches keep
/// a handful of pebbles from extending distant boulder shadow bounds.
pub(crate) const PEBBLE: &str = "pebble";
pub(crate) const PEBBLE_SCALE: f32 = 0.31;

/// The model kind of the low sprigs where the region's shrub is `shrub`.
pub fn sprig_kind(shrub: &str) -> &'static str {
    match shrub {
        "heath_shrub" => "sprig_heath_shrub",
        "char_shrub" => "sprig_char_shrub",
        "dry_shrub" => "sprig_dry_shrub",
        "rust_shrub" => "sprig_rust_shrub",
        _ => "sprig_shrub",
    }
}

/// The tree and rock models (name, tree or rock, the LOD levels of each
/// variant), made on every core; no `World` needed.
fn generate_models(crowns: &mut foliage::CrownMap, low: &mut foliage::LowMap) -> EngineResult<ModelSets> {
    let mut out = vec![];
    for (name, variants) in plant_variants()? {
        if let Some(crown) = variants.iter().find_map(TreeModel::far_foliage) {
            crowns.insert(name, crown);
        }
        if is_shrub(name) || name == "fern" {
            foliage::add_low(low, name, &variants);
        }
        add_plant_models(&mut out, name, &variants);
    }
    for (name, variants) in understory::models()? {
        foliage::add_low(low, name, &variants);
        add_plant_models(&mut out, name, &variants);
    }
    out.push(giants::models(crowns)?);
    wet_rock::prepare(&mut out)?;
    seabed::prepare(&mut out)?;
    strand::prepare(&mut out)?;
    sea_stacks::prepare(&mut out)?;
    add_hedges(&mut out)?;
    add_rocks(&mut out)?;
    Ok(out)
}

fn plant_variants() -> EngineResult<Vec<(&'static str, Vec<TreeModel>)>> {
    let cyp = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Cypress, k))?;
    let oak = build_all(&[0u32, 1], |&k| tree_model(TreeSpecies::Oak, k))?;
    let shrub = build_all(&[0u32, 1, 2], |&k| shrub_model(k))?;
    let pine = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Pine, k))?;
    let ponderosa = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Ponderosa, k))?;
    let juniper = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Juniper, k))?;
    let acacia = build_all(&[0u32, 1], |&k| tree_model(TreeSpecies::Acacia, k))?;
    // Weeping willows on river banks (recipe `bank_trees`).
    let willow = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Willow, k))?;
    // Bog willows hung with grey-green moss (Duskhollow Fen): the willow's
    // hanging branchlets in a dull moss colour, moss beards and lichen.
    let fen_willow = build_all(&[0u32, 1, 2], |&k| {
        let decay = Decay {
            sparse: 0.25,
            bloom: Some(Bloom::new(rgb(46, 55, 30), 0.75)),
            ..Decay::fen()
        };
        tree_model_decayed(TreeSpecies::Willow, k + 7, &decay)
    })?;
    // Half-dead oaks of the fen: hung with long moss, lichen-crusted, thin
    // sickly crowns (Arnd: "the opposite of pristine").
    let fen_oak = build_all(&[0u32, 1, 2], |&k| {
        tree_model_decayed(TreeSpecies::Oak, k + 9, &Decay::fen())
    })?;
    // Dead trees standing in the fen: bare lichen-crusted oaks (snags), a
    // few moss beards left. (A dead spruce read as a radio mast: not used.)
    let fen_snag = build_all(&[0u32, 1, 2], |&k| {
        tree_model_decayed(TreeSpecies::Oak, k + 20, &Decay::dead())
    })?;
    // Mossy stumps and logs under the fen's oaks.
    let mossy_oak_stump = build_all(&[0u32, 1], |&k| {
        deadwood_model_mossy(TreeSpecies::Oak, k, false, 1.0)
    })?;
    let mossy_oak_log = build_all(&[0u32, 1], |&k| {
        deadwood_model_mossy(TreeSpecies::Oak, k, true, 1.0)
    })?;
    // Lombardy poplars lining roads (recipe `avenues`): the cypress's
    // column in a fresh, lighter green.
    let poplar = build_all(&[0u32, 1, 2], |&k| {
        tree_model_in_bloom(
            TreeSpecies::Cypress,
            k + 5,
            Bloom::new(rgb(78, 114, 22), 1.0),
        )
    })?;
    // Olive trees (Valenport's groves and orchards): short, thick, twisted
    // grey trunks under loose silver-green crowns.
    let olive = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Olive, k + 11))?;
    // Umbrella (stone) pines of the limestone coast: a tall bare reddish
    // stem under one wide, flat crown of dark needle tufts.
    let stone_pine = build_all(&[0u32, 1, 2], |&k| {
        tree_model(TreeSpecies::StonePine, k + 4)
    })?;
    // Saltbush and sage: dusty grey-green and straw (dry regions' recipes).
    let dry_shrub = build_all(&[0u32, 1, 2], |&k| {
        shrub_model_in_bloom(k + 3, Bloom::new(rgb(186, 190, 141), 1.0))
    })?;
    // Rust-red steppe brush (the Bloodsteppe). All of it: the share is dealt
    // out by whole tufts, and a tenth left green stood out as neon blotches.
    let rust_shrub = build_all(&[0u32, 1, 2], |&k| {
        shrub_model_in_bloom(k + 6, Bloom::new(rgb(126, 74, 42), 1.0))
    })?;
    // The Ashen Marches' blighted birches: white trunks under thin, sickly
    // yellowing crowns, lichen-flecked; dead birch snags; birch deadwood.
    let ash_birch = build_all(&[0u32, 1, 2], |&k| {
        let decay = Decay {
            moss: 0.0,
            lichen: 0.35,
            sparse: 0.6,
            // Olive-yellow, not rust: `sickly` reddens, so little of it.
            sickly: 0.1,
            bloom: Some(Bloom::new(rgb(90, 85, 17), 0.55)),
            // A fire swept through: charred black at the foot, unevenly.
            char_m: [1.3, 2.0, 0.7][k as usize],
        };
        tree_model_decayed(TreeSpecies::Birch, k + 3, &decay)
    })?;
    let birch_snag = build_all(&[0u32, 1, 2], |&k| {
        let decay = Decay {
            moss: 0.0,
            lichen: 0.3,
            char_m: [2.6, 1.4, 3.5][k as usize],
            ..Decay::dead()
        };
        tree_model_decayed(TreeSpecies::Birch, k + 13, &decay)
    })?;
    let birch_stump = build_all(&[0u32, 1], |&k| {
        deadwood_model_charred(TreeSpecies::Birch, k, false, 1.0, 0.0)
    })?;
    let birch_log = build_all(&[0u32, 1, 2], |&k| {
        deadwood_model_charred(
            TreeSpecies::Birch,
            k,
            true,
            [0.6, 1.5, 0.0][k as usize],
            0.2,
        )
    })?;
    let more = more_trees()?;
    // Deadwood: stumps and fallen logs in the bark of the trees round them.
    let pine_stump = build_all(&[0u32, 1, 2], |&k| stump_model(TreeSpecies::Pine, k))?;
    let pine_log = build_all(&[0u32, 1, 2], |&k| log_model(TreeSpecies::Pine, k))?;
    let oak_stump = build_all(&[0u32, 1], |&k| stump_model(TreeSpecies::Oak, k))?;
    let oak_log = build_all(&[0u32, 1], |&k| log_model(TreeSpecies::Oak, k))?;
    // Bracken on the forest floor.
    let fern = build_all(&[0u32, 1, 2], |&k| fern_model(k))?;
    // Reeds in the shallows of lakes and slow rivers.
    let reed = build_all(&[0u32, 1, 2], |&k| reed_model(k))?;
    Ok(vec![
        ("cypress", cyp),
        ("oak", oak),
        ("shrub", shrub),
        ("pine", pine),
        ("ponderosa", ponderosa),
        ("juniper", juniper),
        ("acacia", acacia),
        ("willow", willow),
        ("fen_willow", fen_willow),
        ("fen_oak", fen_oak),
        ("fen_snag", fen_snag),
        ("mossy_oak_stump", mossy_oak_stump),
        ("mossy_oak_log", mossy_oak_log),
        ("poplar", poplar),
        ("olive", olive),
        ("stone_pine", stone_pine),
        ("dry_shrub", dry_shrub),
        ("rust_shrub", rust_shrub),
        ("pine_stump", pine_stump),
        ("pine_log", pine_log),
        ("ash_birch", ash_birch),
        ("birch_snag", birch_snag),
        ("birch_stump", birch_stump),
        ("birch_log", birch_log),
        ("oak_stump", oak_stump),
        ("oak_log", oak_log),
        ("fern", fern),
        ("reed", reed),
    ]
    .into_iter()
    .chain(more)
    .collect())
}

/// The trees of the lands beyond Veridia's home regions, named by their
/// recipes' `tree_mix`.
fn more_trees() -> EngineResult<Vec<(&'static str, Vec<TreeModel>)>> {
    // The north and the high passes: dark spires and tiered firs.
    let spruce = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Spruce, k))?;
    let fir = build_all(&[1u32, 4], |&k| tree_model(TreeSpecies::Fir, k))?;
    // White stems under light green, in the elves' groves.
    let silver_birch = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Birch, k + 7))?;
    let linden = build_all(&[0u32, 1], |&k| tree_model(TreeSpecies::Linden, k))?;
    // Vael-Root's canopy, golden all year.
    let gold_maple = build_all(&[0u32, 1, 2], |&k| {
        let gold = [rgb(226, 164, 48), rgb(212, 140, 40), rgb(232, 186, 74)][k as usize];
        tree_model_in_bloom(TreeSpecies::Maple, k + 2, Bloom::new(gold, 0.92))
    })?;
    // Broad old crowns hung with moss: jungle, chasm and deep wood.
    let moss_chestnut = build_all(&[0u32, 1, 2], |&k| {
        let decay = Decay {
            moss: 0.7,
            lichen: 0.9,
            sparse: 0.08,
            sickly: 0.0,
            bloom: None,
            char_m: 0.0,
        };
        tree_model_decayed(TreeSpecies::Chestnut, k + 5, &decay)
    })?;
    // Heather in bloom over the high moors.
    let heath_shrub = build_all(&[0u32, 1, 2], |&k| {
        shrub_model_in_bloom(k + 9, Bloom::new(rgb(122, 78, 116), 0.55))
    })?;
    // Scorched brush that keeps a few brown leaves.
    let char_shrub = build_all(&[0u32, 1, 2], |&k| {
        let decay = Decay {
            moss: 0.0,
            lichen: 0.2,
            sparse: 0.62,
            sickly: 0.4,
            bloom: Some(Bloom::new(rgb(84, 58, 42), 1.0)),
            char_m: 0.8,
        };
        shrub_model_decayed(k + 3, &decay)
    })?;
    let palm = build_all(&[0u32, 1, 2], |&k| tree_model(TreeSpecies::Palm, k))?;
    // Dead pines burnt black to the top (the caldera's ash fields).
    let burnt_pine = build_all(&[0u32, 1, 2], |&k| {
        let decay = Decay {
            moss: 0.0,
            lichen: 0.0,
            char_m: [7.0, 11.0, 9.0][k as usize],
            ..Decay::dead()
        };
        tree_model_decayed(TreeSpecies::Pine, k + 8, &decay)
    })?;
    Ok(vec![
        ("spruce", spruce),
        ("fir", fir),
        ("silver_birch", silver_birch),
        ("linden", linden),
        ("gold_maple", gold_maple),
        ("moss_chestnut", moss_chestnut),
        ("heath_shrub", heath_shrub),
        ("char_shrub", char_shrub),
        ("palm", palm),
        ("burnt_pine", burnt_pine),
    ])
}

/// The kinds a region's `shrub` can be.
fn is_shrub(name: &str) -> bool {
    matches!(name, "shrub" | "dry_shrub" | "rust_shrub" | "heath_shrub" | "char_shrub")
}

fn add_plant_models(out: &mut ModelSets, name: &str, set: &[TreeModel]) {
    let footing = |t: &TreeModel| understory::footing(name, t).unwrap_or_else(|| match name {
        // One steps over a log (and the trunk solid is upright).
        "pine_log" | "oak_log" | "mossy_oak_log" | "birch_log" => Footing::Log {
            radius: t.trunk_radius,
            half: t.near.bounds().map_or(0.0, |(min, max)| 0.5 * (max.x - min.x)),
        },
        "shrub" | "dry_shrub" | "rust_shrub" | "heath_shrub" | "char_shrub" | "fern" | "reed" => {
            Footing::None
        }
        "pine_stump" | "oak_stump" | "mossy_oak_stump" | "birch_stump" => Footing::Trunk {
            radius: t.trunk_radius,
            height: t.height,
        },
        // A cypress is green to the ground: most of its column is solid.
        "cypress" | "poplar" => Footing::Trunk {
            radius: t.trunk_radius.max(t.crown_radius * 0.6),
            height: t.height * 0.8,
        },
        // The trunk up to the crown: one walks under the branches.
        _ => Footing::Trunk {
            radius: t.trunk_radius,
            height: t.height * 0.6,
        },
    });
    out.push((
        name.to_string(),
        true,
        set.iter()
            .map(|t| (lod_levels(name, t), footing(t)))
            .collect(),
    ));
    // The low sprigs over the open ground (recipe `sprigs`) are the
    // region's shrubs, shrunk: ground cover, drawn only near.
    if is_shrub(name) {
        let sprig = format!("sprig_{name}");
        out.push((
            sprig.clone(),
            true,
            set.iter()
                .map(|t| (lod_levels(&sprig, t), Footing::None))
                .collect(),
        ));
    }
}

fn add_hedges(out: &mut ModelSets) -> EngineResult<()> {
    // Hedgerow sections for field edges (recipe farmland `bounds.hedge`).
    let blossom = Bloom::new(rgb(235, 226, 198), 0.3);
    for (name, hedge) in [
        ("hedge_trimmed", Hedge::trimmed()),
        ("hedge_wild", Hedge::wild()),
        ("hedge_bank", Hedge::wild().height(1.8).bank(0.6)),
        ("hedge_bloom", Hedge::wild().bloom(blossom)),
    ] {
        let set = build_all(&[0u32, 1, 2], |&k| hedge_model(&hedge, k))?;
        out.push((
            name.to_string(),
            true,
            set.iter()
                .map(|h| {
                    (
                        h.lod_levels_at(HEDGE_M[0], HEDGE_M[1], HEDGE_M[2]),
                        Footing::Hedge {
                            length: h.length,
                            height: h.height,
                            width: h.width,
                        },
                    )
                })
                .collect(),
        ));
    }
    Ok(())
}

fn add_rocks(out: &mut ModelSets) -> EngineResult<()> {
    // Broken Concord marble (AssetGenerator props, shared with the pockets):
    // a column's drum and its base with a stump on it.
    let props = crate::pockets::props_dir();
    for (name, rel, foot) in [
        ("marble_drum", "pockets/prop_concord_column_drum.glb", 0.37),
        ("marble_base", "pockets/prop_concord_column_base.glb", 0.56),
    ] {
        let mesh = crate::material_assets::mesh(props.join(rel), &props)?;
        let height = mesh.bounds().map_or(2.0, |b| b.1.y);
        let hull = SolidHull::new(&mesh.build())?;
        out.push((
            name.to_string(),
            false,
            vec![(
                vec![LodLevel::new(mesh, 320.0)],
                Footing::Rock { foot, height, hull },
            )],
        ));
    }
    let walls = fracture::WALLS
        .iter()
        .map(|&(set, tile_m)| crate::material_assets::layer(textures_dir().join(set), tile_m))
        .collect::<EngineResult<Vec<_>>>()?;
    for (name, shape) in [
        ("boulder", RockShape::Boulder),
        ("block", RockShape::Block),
        ("slab", RockShape::Slab),
        ("spire", RockShape::Spire),
    ] {
        let footings = |rocks: &[RockModel]| -> EngineResult<Vec<Footing>> {
            let of = |r: &RockModel| Ok(Footing::Rock { foot: r.foot, height: r.height, hull: r.hull()? });
            rocks.iter().map(of).collect()
        };
        // All of a granite region's stone, whatever its shape: left to its
        // shape, a slab came in red banded beds among grey blocks.
        let granite = Some(NaturalLayer::RockFace);
        let bare = build_all(&[0u32, 1, 2], |&k| rock_model_with(shape, k + 11, granite))?;
        let bodies = footings(&bare)?;
        // The same shapes in the rock of every kind of wall they fall from.
        for ((wall, _), rock) in fracture::WALLS.iter().zip(&walls) {
            let mut set = bare.clone();
            for mesh in set.iter_mut().flat_map(|r| [&mut r.near, &mut r.mid, &mut r.far]) {
                rock.apply_triplanar(mesh)?;
            }
            let mut add = |kind: &str, scale: f32| {
                let models = set.iter().zip(&bodies).map(|(r, body)| (r.lod_levels_scaled(scale), body.clone())).collect();
                out.push((fracture::under_walls(kind, wall).into_owned(), false, models));
            };
            add(name, 1.0);
            if let Some(small) = streams::cobble_of(name) {
                add(small, streams::COBBLE);
            }
            if name == "boulder" {
                add(PEBBLE, PEBBLE_SCALE);
            }
        }
        // The water-worn exception in warm banded sandstone (recipe
        // `stone`); what breaks from a sandstone wall is in `add_fallen`.
        if name == "boulder" {
            let set = build_all(&[0u32, 1, 2], |&k| {
                rock_model_with(shape, k + 11, Some(NaturalLayer::CliffStrata))
            })?;
            out.push((
                format!("sand_{name}"),
                false,
                set.iter().zip(footings(&set)?).map(|(r, body)| (r.lod_levels(), body)).collect(),
            ));
        }
    }
    add_fallen(out)
}

/// Bedded rock breaks along its beds and joints into flat-faced blocks and
/// slabs and never wears round (recipe `stone` "chalk" and "sandstone"):
/// the blocks of the scarps, fallen. Each stone's models are named after
/// it and made in the set of its walls (the `cliff` ground of the regions
/// that lie in it), so what falls from a wall is of the same rock. Not at
/// the walls' scale: one meets a block of two metres at arm's length, where
/// a third of a picture nine metres wide is a blur.
const FALLEN_SETS: [(&str, &str, f32); 2] = [("chalk", "chalk_cliff", 3.0), ("sand", "red_sandstone", 3.2)];

/// The rock of every kind of wall but granite, at the scale of a loose stone:
/// its texture set and how many metres that covers.
pub(crate) fn wall_stones() -> impl Iterator<Item = (&'static str, f32)> {
    let fallen = FALLEN_SETS.iter().map(|&(_, set, tile_m)| (set, tile_m));
    fracture::WALLS[1..].iter().copied().chain(fallen)
}

/// Fallen pieces of each kind: enough that a slope of them is not one
/// block over and over.
const FALLEN_KINDS: u64 = 6;

/// Every fallen piece of `stone` ("sand", "chalk") on a level square, a row
/// for each kind, for a scene.
pub fn fallen_rows(world: &mut World, stone: &str) -> EngineResult<()> {
    let mut sets = vec![];
    add_fallen(&mut sets)?;
    let rows = sets.into_iter().filter(|(name, ..)| name.starts_with(stone));
    for (row, (_, _, models)) in rows.enumerate() {
        for (k, (levels, _)) in models.into_iter().enumerate() {
            let at = Place::new(k as f32 * 4.5 - 11.0, 0.0, row as f32 * -5.0).with_yaw_deg(k as f32 * 70.0);
            world.spawn_lod_at(levels, &[at])?;
        }
    }
    Ok(())
}

fn add_fallen(out: &mut ModelSets) -> EngineResult<()> {
    use scarps::Fallen;
    for (stone, set, tile_m) in FALLEN_SETS {
        let rock = crate::material_assets::layer(textures_dir().join(set), tile_m)?;
        for (name, kind, seen_m) in
            [("block", Fallen::Block, 320.0), ("slab", Fallen::Slab, 320.0), ("rubble", Fallen::Rubble, 110.0)]
        {
            let mut models = vec![];
            for k in 0..FALLEN_KINDS {
                let (mut mesh, foot, height) = scarps::fallen(kind, k + 11)?;
                rock.apply_triplanar(&mut mesh)?;
                mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(163.));
                let hull = SolidHull::new(&mesh.build())?;
                models.push((vec![LodLevel::new(mesh, seen_m)], Footing::Rock { foot, height, hull }));
            }
            out.push((format!("{stone}_{name}"), false, models));
        }
    }
    Ok(())
}

#[derive(engine_shelf::Keep)]
struct PreparedModels {
    sets: ModelSets<(PreparedMesh, f32)>,
    crowns: foliage::CrownMap,
    low: foliage::LowMap,
}

fn prepare_models() -> EngineResult<PreparedModels> {
    let _timed = crate::loading::timeline::span("trees and rocks");
    let (mut crowns, mut low) = (foliage::CrownMap::new(), foliage::LowMap::new());
    let mut models = Vec::new();
    for (name, tree, variants) in generate_models(&mut crowns, &mut low)? {
        let mut prepared = Vec::with_capacity(variants.len());
        for (levels, footing) in variants {
            let meshes = levels
                .into_iter()
                .map(|level| (level.mesh.prepare(), level.max_distance))
                .collect();
            prepared.push((meshes, footing));
        }
        models.push((name, tree, prepared));
    }
    Ok(PreparedModels { sets: models, crowns, low })
}

/// Engine place of a model piece (a tree or a rock).
pub fn model_place(p: &Piece, size: Vec3) -> Place {
    Place::new(p.pos[0], p.pos[1], p.pos[2])
        .with_yaw_deg(p.yaw_deg)
        .with_pitch_deg(p.pitch_deg)
        .with_roll_deg(p.roll_deg)
        .with_stretch(Vec3::from(p.scale) * size)
}

/// The streamed world: the authored area (the Suncoast patch), set into
/// its continent when there is one.
pub struct Land {
    window: Option<ChalkWindow>,
    pub area: Arc<Area>,
    pub continent: Option<Arc<Continent>>,
    /// The continent's heights as the stream's workers ask for them.
    heights: Option<Remembered>,
    /// The map's towns, painted into the ground.
    pub towns: Option<Arc<MapTowns>>,
    /// The mob camps' ground (trodden earth, kept clear of scatter).
    pub camps: Option<Arc<crate::camps::CampGrounds>>,
    /// Data-driven micro-recipe pockets and wayfinding fixtures.
    pub pockets: Option<Arc<PocketPlan>>,
    /// Palette layer indices for pocket ground surfaces, resolved by name.
    pocket_layers: Option<PocketLayers>,
    /// Compiled open-land habitat pockets (terrain, ground paint, streamed props).
    pub habitat_pockets: Option<Arc<HabitatPocketPlan>>,
    /// Palette layer indices for habitat pocket ground patinas, resolved by name.
    habitat_layers: Option<HabitatLayers>,
    /// Open pits, painted in the stone they are cut into.
    quarries: Vec<Quarry>,
    /// Registered LOD models for streamed habitat pocket placement.
    habitat_models: Option<crate::habitat_pockets::HabitatModels>,
    /// The giant trees whose ground was asked about ([`giants`]).
    giants: giants::Asked,
    pub models: Models,
    /// Bridges, spawned whole by the tile that holds their middle.
    bridges: Vec<BridgeParts>,
    /// The map's built landmarks, spawned whole by the tile that holds
    /// their middle, with their solids.
    monuments: Vec<crate::monuments::BuiltMonument>,
    /// The far sheets of the figures cut into hillsides.
    figures: Vec<(LodId, Place)>,
    /// Scattered trees and rocks stop walkers (Engine solids on each tile).
    solid: bool,
    /// Shared references to the terrain palette, never decoded per tile.
    rock_layers: Vec<wall_rock::WallRock>,
    /// Share the cut wall's maps with its high relief.
    wall_rock: Option<Arc<TextureLayer>>,
    /// The stone looks of what the land builds on its tiles (tunnel portals).
    looks: Arc<Looks>,
    /// What the ground is painted with where a dungeon cut it away.
    cut_rock: cut::CutRock,
    /// Per region with a recipe: its ground roles' places in the palette.
    roles: Vec<Option<[usize; recipes::ROLES]>>,
    /// The dry-stone wall sections the continent's field walls are built
    /// of (the patch's own `drystone_wall`).
    field_walls: Option<(WallSet, Vec3)>,
}

/// How far outside the patch its ground paint fades into the continent's.
const PAINT_EASE_M: f32 = 60.0;

/// The continent's placeholder scatter (W1, until each region has its biome
/// recipe): what, how close, and how much of it a region's look asks for.
struct OpenRule {
    salt: u32,
    spacing: f32,
    density: f32,
    scale: [f32; 2],
    max_slope: f32,
    /// Metres kept clear of roads and rivers.
    clear: f32,
    /// Sunk into the ground by this share of its height (rocks).
    sink: f32,
}

/// Woods thin out over this range of rockiness ([`Continent::bedrock_at`]),
/// in 4 m clumps, and keep off rock past its top.
const BARE_ROCK: [f32; 2] = [0.4, 0.9];

/// The least share of plants at a wall's foot, where nothing treads.
const CROWDED: f32 = 0.55;
/// How far beside a passage's floor its own rules for loose things hold (m).
const PASSAGE_MARGIN_M: f32 = 3.0;

struct PlantingSite {
    foot: f32,
    brush_ground: Option<(f32, f32)>,
}

const FOREST: OpenRule = OpenRule {
    salt: 1,
    spacing: 6.5,
    density: 0.9,
    scale: [0.8, 1.3],
    max_slope: 0.6,
    clear: 4.0,
    sink: 0.0,
};
const GROVE: OpenRule = OpenRule {
    salt: 2,
    spacing: 14.0,
    density: 0.6,
    scale: [0.8, 1.2],
    max_slope: 0.5,
    clear: 4.0,
    sink: 0.0,
};
const LONE: OpenRule = OpenRule {
    salt: 3,
    spacing: 55.0,
    density: 0.55,
    scale: [0.9, 1.3],
    max_slope: 0.4,
    clear: 6.0,
    sink: 0.0,
};
const SHRUB: OpenRule = OpenRule {
    salt: 4,
    spacing: 10.0,
    density: 0.4,
    scale: [0.7, 1.3],
    max_slope: 0.6,
    clear: 2.0,
    sink: 0.0,
};
const ROCK: OpenRule = OpenRule {
    salt: 5,
    spacing: 16.0,
    density: 0.5,
    scale: [0.5, 2.2],
    // Steeper ground is drawn smoother than its height (voxel walls): a rock there hangs in the air.
    max_slope: 1.4,
    clear: 2.0,
    sink: 0.25,
};
/// Close-set shrubs in a region's scrub patches (recipe `brush`).
const BRUSH: OpenRule = OpenRule {
    salt: 7,
    spacing: 4.5,
    density: 0.6,
    scale: [0.35, 0.85],
    max_slope: 1.1, // Continent::brush_at admits only planted ledges past 0.6
    clear: 2.5,
    sink: 0.0,
};
/// The rules that lay loose stone: theirs is the stone of the land it broke
/// from (`Continent::stone_region`), not one dealt out between regions.
const STONE_RULES: [u32; 6] = [ROCK.salt, TALUS.salt, FOOT.salt, RUBBLE.salt, FALLEN.salt, REEF.salt];

/// Standing stones: tall weathered monoliths in loose groups (recipe `monoliths`).
const MONOLITH: OpenRule = OpenRule {
    salt: 8,
    spacing: 28.0,
    density: 0.5,
    scale: [1.6, 3.0],
    max_slope: 0.3,
    clear: 6.0,
    sink: 0.3,
};
/// Broken Concord marble in the turf (recipe `ruins`).
const RUIN: OpenRule = OpenRule {
    salt: 18,
    spacing: 10.0,
    density: 0.6,
    scale: [0.9, 1.5],
    max_slope: 0.35,
    clear: 3.0,
    sink: 0.0,
};
/// Low shrubs over all the open ground (recipe `sprigs`).
const SPRIG: OpenRule = OpenRule {
    salt: 11,
    spacing: 2.8,
    density: 0.65,
    scale: [0.18, 0.42],
    max_slope: 0.7,
    clear: 1.5,
    sink: 0.0,
};
/// Ferns on the floor of the woods (recipe `ferns`).
const FERN: OpenRule = OpenRule {
    salt: 12,
    spacing: 1.5,
    density: 0.8,
    scale: [0.6, 1.3],
    max_slope: 0.8,
    clear: 1.5,
    sink: 0.0,
};
/// Reeds where still water is shallow, 0 to 0.5 m deep, and on the wet edge just above it.
const REED: OpenRule = OpenRule {
    salt: 13,
    spacing: 1.6,
    density: 0.85,
    scale: [0.75, 1.2],
    max_slope: 0.5,
    clear: 1.0,
    sink: 0.0,
};
/// Trees on river and lake banks (recipe `bank_trees`, willows).
const BANK: OpenRule = OpenRule {
    salt: 15,
    spacing: 9.0,
    density: 0.75,
    scale: [0.8, 1.2],
    max_slope: 0.5,
    clear: 3.0,
    sink: 0.0,
};
/// Dead trees standing in loose groups (recipe `snags`).
const SNAG: OpenRule = OpenRule {
    salt: 16,
    spacing: 22.0,
    density: 0.6,
    scale: [0.8, 1.3],
    max_slope: 0.5,
    clear: 4.0,
    sink: 0.0,
};
/// How far from the water's edge bank trees stand, m.
const BANK_TREE_M: [f32; 2] = [1.5, 13.0];
/// Spacing of the reed clumps in a bog camp's beds, m.
const CAMP_REED_M: f32 = 0.9;
/// How far above the water reeds still stand (the wet edge), and how deep in it, m.
const REED_BANK_M: f32 = 0.15;
const REED_DEPTH_M: f32 = 0.5;
/// Stumps among the trees (recipe `deadwood`).
const STUMP: OpenRule = OpenRule {
    salt: 9,
    spacing: 7.0,
    density: 0.55,
    scale: [0.8, 1.25],
    max_slope: 0.6,
    clear: 3.0,
    sink: 0.0,
};
/// Fallen logs among the trees (recipe `deadwood`); only on gentle ground, so both ends rest on it.
const LOG: OpenRule = OpenRule {
    salt: 10,
    spacing: 10.0,
    density: 0.5,
    scale: [0.85, 1.15],
    max_slope: 0.3,
    clear: 3.0,
    sink: 0.0,
};
/// Fallen stones at the foot of a dungeon site's walls: angular, small,
/// close together.
const FOOT: OpenRule = OpenRule {
    salt: 14,
    spacing: 1.8,
    density: 0.9,
    scale: [0.45, 1.5],
    max_slope: 0.6,
    clear: 1.0,
    sink: 0.35,
};
/// Small broken stone on the floor of a way through the rock
/// ([`tunnel_floor`]: along the walls, off the trodden middle).
const RUBBLE: OpenRule = OpenRule {
    salt: 19,
    spacing: 0.9,
    density: 0.9,
    scale: [0.5, 1.1],
    max_slope: f32::MAX,
    clear: 1.0,
    sink: 0.08,
};
/// Blocks fallen from a tunnel's roof and walls, where its floor has room.
const FALLEN: OpenRule = OpenRule {
    salt: 20,
    spacing: 2.8,
    density: 0.85,
    scale: [0.5, 1.3],
    max_slope: f32::MAX,
    clear: 2.0,
    sink: 0.1,
};
/// Broken blocks on a rock in the surf ([`Continent::on_reef`]): the ground's
/// own shape is a metre coarse, and without them it lies there like a whale.
const REEF: OpenRule = OpenRule {
    salt: 21,
    spacing: 2.3,
    density: 0.9,
    scale: [0.8, 2.6],
    max_slope: f32::MAX,
    clear: 2.0,
    sink: 0.4,
};
/// Fallen blocks on the talus under cliffs (regions with landforms).
const TALUS: OpenRule = OpenRule {
    salt: 6,
    spacing: 6.0,
    density: 0.85,
    scale: [0.7, 3.2],
    max_slope: 1.4,
    clear: 3.0,
    sink: 0.3,
};

/// Would a rock that `rule` lays beside a way through the blocks (a tunnel's
/// mouth, its gully) lie across it? One that reaches `reach` metres from
/// its middle may not touch the way's floor: the scatter keeps its middles
/// 3 m off, but a talus block is larger than that. (What a tunnel's own
/// rules lay on its floor keeps to its walls: [`tunnel_floor`].)
fn bars_a_way(c: &Continent, rule: &OpenRule, x: f32, z: f32, reach: f32) -> bool {
    tunnel_floor::Lies::of(rule.salt).is_none()
        && (c.on_passage(x, z, reach) || c.old_track(x, z).is_some_and(|(off, _)| off < 2.5 + reach))
}

/// Would a rock with its foot at `at` lie across a summit or a ridge like a
/// board, both its ends out in the air? One that reaches out over a slope on
/// one side only is held by the hill on the other. Rocks that reach less than
/// a metre are let lie.
fn lies_over_a_ridge(at: Vec3, reach: f32, ground: impl Fn(f32, f32) -> f32) -> bool {
    const ACROSS: [[f32; 2]; 4] = [[1., 0.], [0., 1.], [0.71, 0.71], [0.71, -0.71]];
    let end = 0.75 * reach;
    let in_the_air = |x: f32, z: f32| ground(at.x + x * end, at.z + z * end) < at.y - 0.1;
    reach >= 1.0 && ACROSS.iter().any(|&[x, z]| in_the_air(x, z) && in_the_air(-x, -z))
}

/// Whether a rule may plant here for what runs or stands near: bank trees
/// near the water's edge, reeds in it, everything else clear of it.
fn beside_water(c: &Continent, rule: &OpenRule, x: f32, z: f32) -> bool {
    let river = c.river_at(x, z);
    if rule.salt == BANK.salt {
        // On the bank: near a river's edge or a lake's shore.
        let by_river = river.is_some_and(|r| {
            !r.in_lake && (BANK_TREE_M[0]..BANK_TREE_M[1]).contains(&r.from_edge())
        });
        let by_lake =
            || (BANK_TREE_M[0]..BANK_TREE_M[1] + 4.0).contains(&c.lake_distance(x, z));
        return (by_river || by_lake()) && !c.ford_or_bridge_near(x, z);
    }
    if [REED.salt, understory::SHORE.salt].contains(&rule.salt) {
        // Rushes fringe a brook, they don't fill it.
        return !river.is_some_and(|r| r.brook && r.from_edge() < -0.25);
    }
    !river.is_some_and(|r| {
        // Growth closes over a brook, down to its very edge.
        let clear = if r.brook { 0.3 + 0.4 * rule.clear } else { rule.clear + 2.0 };
        r.from_edge() < clear
    })
}

impl Land {
    /// Keep a streamed model and its scaled footing on the same tile.
    fn stand(&self, tile: &mut Tile, model: LodId, place: Place) {
        tile.place(model, place);
        if self.solid {
            if let Some(footing) = self.models.footing.get(&model) {
                footing.stand(tile, &place);
            }
        }
    }

    fn patch_site(&self, rule: &ScatterRule, x: f32, z: f32) -> bool {
        foliage::patch_margin(&self.area, rule, x, z) > 0.
            && self.area.allows(rule, x, z)
            && !self.building_clear(x, z)
    }

    /// The patch holds the point (always, without a continent).
    fn in_patch(&self, x: f32, z: f32) -> bool {
        self.continent
            .as_ref()
            .is_none_or(|c| c.patch_at(x, z).is_some())
    }

    /// The patch's own scatter rules, on its own ground.
    fn populate_patch(&self, tile: &mut Tile) -> EngineResult<()> {
        let (min, max) = (tile.min(), tile.max());
        let area = &self.area;
        for (ri, rule) in area.biome.scatter.iter().enumerate() {
            let def = &area.parts.parts[&rule.part];
            let size = Vec3::from(def.size);
            let places = Scatter::new(tile.seed() ^ (ri as u32 + 1).wrapping_mul(0x9E37_79B9))
                .rect(min.x, min.y, max.x, max.y)
                .spacing(rule.spacing_m)
                .density(rule.density)
                .scale_range(rule.scale[0], rule.scale[1])
                .on_ground(|x, z| self.drawn_height(x, z) - 0.15)
                .only_where(|x, z| self.in_patch(x, z) && self.patch_site(rule, x, z))
                .places()?;
            for (i, p) in places.into_iter().enumerate() {
                let Some(model) = self
                    .models
                    .pick(area, &rule.part, i as u64 ^ tile.seed() as u64)
                else {
                    continue;
                };
                let place = if def.shape == PartShape::Rock {
                    // Rocks are sized by their part and sunk a quarter.
                    let s = p.scale;
                    let at = p.position - Vec3::Y * size.y * s * 0.25;
                    Place::new(at.x, at.y, at.z)
                        .with_yaw_deg(p.yaw_degrees)
                        .with_stretch(size * s)
                } else {
                    p
                };
                self.stand(tile, model, place);
            }
        }
        Ok(())
    }

    /// The continent's placeholder scatter outside the patch, by region look.
    fn populate_open(&self, c: &Continent, tile: &mut Tile) -> EngineResult<()> {
        let (min, max) = (tile.min(), tile.max());
        let seed = c.map.seed;
        // A rule's share at a point for the region that holds it there.
        let share = |rule: &OpenRule, x: f32, z: f32, ground: Option<(f32, f32)>| {
            self.open_share(c, rule, x, z, ground)
        };
        // The colour a region lays on its rocks.
        let tint = |x: f32, z: f32| -> Option<Color> {
            let region = c.stone_region(x, z);
            let tint = c
                .recipes
                .recipes
                .get(region)?
                .as_ref()?
                .scatter
                .as_ref()?
                .rock_tint?;
            Some(Color::from(tint))
        };
        let giants = self.giants_round(c, tile);
        self.stand_giants(c, &giants, tile);
        let allowed = |rule: &OpenRule, x: f32, z: f32| {
            giants.room(rule, x, z) && self.open_allowed(c, seed, &share, rule, x, z)
        };
        let mut stems = stems::Stems::default();
        for rule in [
            // (Trees before deadwood, which keeps off their trunks.)
            &FOREST, &GROVE, &LONE, &BANK, &SNAG, &SHRUB, &BRUSH, &ROCK, &TALUS, &MONOLITH, &STUMP,
            &LOG, &understory::SMALL_TREES, &SPRIG, &FERN, &understory::UNDERSTORY, &understory::SHORE, &REED, &FOOT, &RUIN, &RUBBLE, &FALLEN, &REEF,
        ] {
            let places = Scatter::new(tile.seed() ^ rule.salt.wrapping_mul(0x2F6B_3A1D))
                .rect(min.x, min.y, max.x, max.y)
                .spacing(rule.spacing)
                .density(rule.density)
                .scale_range(rule.scale[0], rule.scale[1])
                .on_ground(|x, z| c.drawn_height(x, z) - 0.15)
                .only_where(|x, z| allowed(rule, x, z))
                .places()?;
            for (i, p) in places.into_iter().enumerate() {
                let Some((_, kind)) = share(rule, p.position.x, p.position.z, None) else {
                    continue;
                };
                let key = i as u64 ^ tile.seed() as u64;
                let Some(model) = self.models.fallen_at(c, kind, p.position.x, p.position.z, key) else {
                    continue;
                };
                // Fallen drums lie on their side: no upright solid.
                let mut lying = false;
                let place = if rule.salt == RUIN.salt {
                    let s = p.scale;
                    let h = noise::unit(noise::hash3(
                        seed ^ 0x2B1,
                        p.position.x as i64,
                        p.position.z as i64,
                    ));
                    let wet = p.position.y < 0.9;
                    if wet || (kind == "marble_drum" && h < 0.75) {
                        // On its side (the drum's foot at the place, along -x),
                        // a little sunk, a shorter broken length.
                        lying = true;
                        let at = p.position + Vec3::Y * 0.22 * s;
                        Place::new(at.x, at.y, at.z)
                            .with_yaw_deg(p.yaw_degrees)
                            .with_roll_deg(90.0)
                            .with_stretch(Vec3::new(s, s * (0.35 + 0.5 * h / 0.75), s))
                    } else {
                        // Standing, half sunk in the turf, leaning a little.
                        let at = p.position - Vec3::Y * s * (0.6 + 0.6 * h);
                        let lean = (p.yaw_degrees * 5.1).sin() * 5.0;
                        Place::new(at.x, at.y, at.z)
                            .with_yaw_deg(p.yaw_degrees)
                            .with_roll_deg(lean)
                            .with_scale(s)
                    }
                } else if rule.salt == MONOLITH.salt {
                    // Stood on end, grey (no region tint), leaning a little.
                    let s = p.scale;
                    let at = p.position - Vec3::Y * s * rule.sink;
                    let lean = (p.yaw_degrees * 7.3).sin() * 4.0;
                    Place::new(at.x, at.y, at.z)
                        .with_yaw_deg(p.yaw_degrees)
                        .with_roll_deg(lean)
                        .with_stretch(Vec3::new(s * 0.75, s * 3.6, s * 0.65))
                } else if rule.sink > 0.0 {
                    let size = (p.scale * 1.4).min(fracture::largest(kind));
                    let s = self.models.fitted(model, rule, size);
                    let reach = self.models.reach(model) * s;
                    let at = p.position - Vec3::Y * s * rule.sink;
                    if bars_a_way(c, rule, at.x, at.z, reach)
                        || lies_over_a_ridge(at, reach, |x, z| c.drawn_height(x, z))
                    {
                        continue;
                    }
                    let place = Place::new(at.x, at.y, at.z)
                        .with_yaw_deg(p.yaw_degrees)
                        .with_stretch(Vec3::new(s, s * 0.7, s));
                    // (A piece of the region's own wall has the wall's colour.)
                    match tint(at.x, at.z).filter(|_| !fracture::of_the_wall(kind)) {
                        Some(t) => place.with_tint(t),
                        None => place,
                    }
                } else {
                    let ground = |x: f32, z: f32| c.drawn_height(x, z);
                    match understory::set_down(kind, p, ground)
                        .and_then(|p| self.models.laid_down(model, p, ground))
                    {
                        Some(place) => place,
                        None => continue,
                    }
                };
                let footing = self.models.footing.get(&model);
                if [STUMP.salt, LOG.salt, understory::SMALL_TREES.salt].contains(&rule.salt) && !stems.room(footing, &place) {
                    continue;
                }
                stems.note(footing, &place);
                if lying {
                    tile.place(model, place);
                } else {
                    self.stand(tile, model, place);
                }
            }
        }
        lagoon_shore::grow(self, c, tile)?;
        self.populate_fields(c, tile)?;
        self.populate_avenues(c, tile)?;
        self.populate_pineward(tile);
        self.populate_millbank(c, tile);
        self.populate_gnollcrag(c, tile)?;
        self.populate_open_sites(c, tile, min, max)?;
        Ok(())
    }

    /// The open tile's towns, habitat pockets, bridges and monuments.
    fn populate_open_sites(
        &self,
        c: &Continent,
        tile: &mut Tile,
        min: Vec2,
        max: Vec2,
    ) -> EngineResult<()> {
        if let Some(towns) = &self.towns {
            crate::towns::landmarks::shore::plant(
                towns,
                c,
                tile.min(),
                tile.max(),
                |kind, key, mut p| {
                    if tile.contains(p.position.x, p.position.z) {
                        if let Some(model) = self.models.by_kind(kind, key) {
                            p.position.y = self.drawn_height(p.position.x, p.position.z) - 0.08;
                            self.stand(tile, model, p);
                        }
                    }
                },
            );
        }
        if let (Some(hp), Some(hm)) = (&self.habitat_pockets, &self.habitat_models) {
            crate::habitat_pockets::populate_tile(
                hp,
                c,
                &self.models,
                hm,
                self.field_walls.as_ref(),
                self.camps.as_deref(),
                self.solid,
                tile,
            )?;
        }
        // The bridges whose middle lies in this tile.
        for (middle, parts) in &self.bridges {
            if middle[0] >= min.x && middle[0] < max.x && middle[1] >= min.y && middle[1] < max.y {
                for (mesh, place) in parts {
                    tile.spawn_solid(mesh.clone(), *place);
                }
            }
        }
        for (model, place) in &self.figures {
            let p = place.position;
            if p.x >= min.x && p.x < max.x && p.z >= min.y && p.z < max.y {
                tile.place(*model, *place);
            }
        }
        for m in &self.monuments {
            let [x, z] = m.middle;
            if x >= min.x && x < max.x && z >= min.y && z < max.y {
                for (mesh, place) in &m.meshes {
                    tile.spawn(mesh.clone(), *place);
                }
                for s in &m.solids {
                    tile.add_solid(s.clone());
                }
                for l in &m.lamps {
                    tile.add_lamp(l.clone());
                }
                for (at, size) in &m.fires {
                    tile.add_fire(*at, *size);
                }
            }
        }
        Ok(())
    }

    /// A rule's share at a point for the region that holds it there (`populate_open`).
    fn open_share<'c>(
        &self,
        c: &'c Continent,
        rule: &OpenRule,
        x: f32,
        z: f32,
        ground: Option<(f32, f32)>,
    ) -> Option<(f32, &'c str)> {
        if rule.salt == REEF.salt && !c.on_reef(x, z) {
            return None;
        }
        let region = match rule.salt {
            1..=3 => tree_region(c, x, z),
            // Stone is of the land it broke from.
            salt if STONE_RULES.contains(&salt) => c.stone_region(x, z),
            _ => c.growing_region(x, z),
        };
        self.regional_share(c, region, rule, x, z, ground)
    }

    fn regional_share<'c>(
        &self,
        c: &'c Continent,
        region: usize,
        rule: &OpenRule,
        x: f32,
        z: f32,
        ground: Option<(f32, f32)>,
    ) -> Option<(f32, &'c str)> {
        let seed = c.map.seed;
        // Where the woods stand: the forest's own clumps, thinner among groves.
        let woods = |x: f32, z: f32, trees: f32| {
            foliage::forest(seed, x, z, trees).max((trees * 0.15).min(0.3))
        };
        let recipe = c
            .recipes
            .recipes
            .get(region)
            .and_then(|r| r.as_ref())
            .and_then(|r| r.scatter.as_ref());
        let look = &c.map.regions[region].look;
        let trees = c.wooded_look(region).trees;
        let main_tree = recipe
            .and_then(|r| r.tree.as_deref())
            .unwrap_or(look.tree.as_str());
        let mix = recipe.map_or(&[][..], |r| &r.tree_mix);
        let tree = match rule.salt {
            1..=3 => mixed_tree(seed, mix, x, z).unwrap_or(main_tree),
            _ => main_tree,
        };
        let shrub = recipe.and_then(|r| r.shrub.as_deref()).unwrap_or("shrub");
        let clump = |scale, cover| foliage::clump(seed, rule, x, z, scale, cover);
        let stone = recipe.map(|r| r.stone).unwrap_or_default();
        let rock = || {
            // Reserve water-worn boulders for an occasional exception.
            // Hash position rather than cycling silhouettes in rows.
            let roll = noise::hash3(seed, (x * 4.).floor() as i64, (z * 4.).floor() as i64);
            fracture::loose_stone(roll, stone)
        };
        let (amount, kind) = match rule.salt {
            1 => {
                let wood = foliage::forest(seed, x, z, trees);
                match recipe.and_then(|r| hanger(c, r, x, z, tree, &clump)) {
                    Some(lee) if lee.0 > wood => lee,
                    _ => (wood, tree),
                }
            }
            2 => (foliage::grove(seed, x, z, trees), tree),
            3 => (
                (trees * 0.8).min(1.0),
                if recipe.and_then(|r| r.tree.as_deref()).is_some() {
                    tree
                } else if look.tree == "pine" {
                    "pine"
                } else {
                    "oak"
                },
            ),
            4 => (
                (0.25 + 0.35 * trees.min(1.0) * (1.0 - look.dry))
                    * (0.15 + 1.35 * clump(28.0, 0.5)),
                shrub,
            ),
            6 => {
                let talus = c
                    .landform_at(region, x, z)
                    .map_or(0.0, |l| l.talus)
                    .max(c.cut_talus(x, z))
                    .max(c.sea_cliff_foot(x, z));
                let outcrop = recipe.map_or(0.0, |r| r.outcrop_rocks);
                let outcrop = if outcrop > 0.0 {
                    outcrop * c.outcrop_at(region, x, z)
                } else {
                    0.0
                };
                (
                    (recipe.map_or(0.0, |r| r.talus_rocks) * smoothstep(0.05, 0.6, talus))
                        .max(outcrop),
                    rock(),
                )
            }
            7 => {
                let (h, slope) = ground.unwrap_or_else(|| (c.height(x, z), c.slope(x, z)));
                (c.brush_at(region, x, z, h, slope), shrub)
            }
            11 => (
                // In thickets with open ground between: evenly spread they
                // are polka dots on every far hill.
                recipe.map_or(0.0, |r| r.sprigs) * (0.06 + 0.94 * clump(17.0, 0.42)),
                sprig_kind(shrub),
            ),
            18 => (
                recipe.map_or(0.0, |r| r.ruins) * (0.15 + 0.85 * clump(120.0, 0.35)),
                ["marble_drum", "marble_drum", "marble_base"]
                    [((x * 7.0 + z * 13.0).abs() as usize) % 3],
            ),
            8 => (
                recipe.map_or(0.0, |r| r.monoliths) * (0.35 + 0.65 * clump(180.0, 0.5)),
                rock(),
            ),
            16 => (
                {
                    // Thicker by the water: drowned trees stand round pools.
                    let snags = recipe.map_or(0.0, |r| r.snags);
                    let wet = snags > 0.0 && [(6.0, 0.0), (-6.0, 0.0), (0.0, 6.0), (0.0, -6.0)]
                        .iter()
                        .any(|&(dx, dz)| c.water_level(x + dx, z + dz).is_some());
                    snags
                        * (0.25 + 0.75 * clump(90.0, 0.5)).max(if wet { 0.8 } else { 0.0 })
                },
                recipe.and_then(|r| r.snag.as_deref()).unwrap_or("fen_snag"),
            ),
            15 => (
                recipe.map_or(0.0, |r| r.bank_trees) * (0.35 + 0.65 * clump(70.0, 0.55)),
                recipe
                    .and_then(|r| r.bank_tree.as_deref())
                    .unwrap_or("willow"),
            ),
            13 => (
                // Wherever the land is not dry, in beds along the shore.
                (1.0 - look.dry).clamp(0.0, 1.0) * (0.3 + 0.7 * clump(30.0, 0.6)),
                "reed",
            ),
            12 => (fern_share(c, recipe, x, z, woods(x, z, trees), clump(25.0, 0.55)), "fern"),
            22 => understory::share(recipe, seed, [x, z], woods(x, z, trees), clump(15.0, 0.45))?,
            23 => understory::trees(recipe, seed, [x, z], clump(70.0, 0.45))?,
            24 => understory::shore(recipe, seed, [x, z], clump(12.0, 0.5))?,
            14 => (
                0.85 * self.wall_foot(x, z),
                fracture::foot_stone((x * 5.0 + z * 11.0).abs() as usize, stone),
            ),
            // On a tunnel's floor: how much, `planting_site` says.
            19 => (1.0, fracture::rubble_stone((x * 5.0 + z * 11.0).abs() as usize, stone)),
            20 | 21 => (1.0, fracture::foot_stone((x * 5.0 + z * 11.0).abs() as usize, stone)),
            9 | 10 => {
                let woods = woods(x, z, trees);
                let kind = deadwood_kind(rule.salt, tree);
                (recipe.map_or(0.0, |r| r.deadwood) * woods, kind)
            }
            _ => ((look.rocks * 0.45 + c.slope(x, z) * 0.8).min(1.0), rock()),
        };
        let amount = match rule.salt {
            1..=3 => amount * giants::small_trees(recipe),
            _ => amount,
        };
        (amount > 0.0).then_some((amount, kind))
    }

    /// Whether `rule` may place a thing at a point (`populate_open`).
    fn open_allowed<'c>(
        &self,
        c: &'c Continent,
        seed: u64,
        share: &dyn Fn(&OpenRule, f32, f32, Option<(f32, f32)>) -> Option<(f32, &'c str)>,
        rule: &OpenRule,
        x: f32,
        z: f32,
    ) -> bool {
        // Asking about the site costs half a dozen heights of the land, the
        // rule's share a noise or two: most points fall by the share.
        let throw = noise::unit(noise::hash3(
            seed ^ rule.salt as u64,
            (x * 4.0) as i64,
            (z * 4.0) as i64,
        ));
        let known = match rule.salt {
            // (Its share needs the slope: what it could be at most.)
            7 if c.brush_most(c.growing_region(x, z), x, z) <= throw && !self.crowds(c, x, z) => {
                return false;
            }
            7 | 5 => None,
            _ => match share(rule, x, z, None) {
                Some((amount, _)) if amount > throw || self.crowds(c, x, z) => Some(amount),
                _ => return false,
            },
        };
        let Some(PlantingSite { foot, brush_ground }) = self.planting_site(c, rule, x, z, None) else {
            return false;
        };
        let Some(amount) = known.or_else(|| share(rule, x, z, brush_ground).map(|s| s.0)) else {
            return false;
        };
        // Plants crowd a wall's foot, where nothing treads.
        let amount = if foot < 1.0 || self.site_floor(x, z) > 0.05 {
            amount.max(CROWDED)
        } else {
            amount
        };
        throw < amount * foot
    }

    /// Whether plants may crowd a point past their rule's share: only on a
    /// dungeon's floor and the ways through a district's blocks can
    /// [`Self::planting_site`] give a `foot` under 1.
    fn crowds(&self, c: &Continent, x: f32, z: f32) -> bool {
        self.site_floor(x, z) > 0.05 || c.on_passage(x, z, PASSAGE_MARGIN_M)
    }

    /// What a fallen star has left of the turf, 0..1 ([`Continent::craters`]).
    fn unburnt(&self, x: f32, z: f32) -> f32 {
        (self.continent.as_ref()).map_or(1., |c| 1. - c.craters().scorch(x, z))
    }

    /// Shared by individual plants and continuous distant stands. The
    /// far grid already knows the height. Only brush needs the slope back.
    fn planting_site(
        &self,
        c: &Continent,
        rule: &OpenRule,
        x: f32,
        z: f32,
        height: Option<f32>,
    ) -> Option<PlantingSite> {
        if c.holds.iter().any(|h| h.contains(x, z)) || c.groves.iter().any(|g| {
            g.path(x, z) || (crate::towns::canopy::court_bank(g, x, z)
                && [FOREST.salt, GROVE.salt, LONE.salt, BANK.salt, SNAG.salt].contains(&rule.salt))
        }) {
            return None;
        }
        if self.in_patch(x, z)
            || quarried(c, x, z)
            || c.figure_lawn(x, z)
            || ashen(c, rule, x, z)
            || (tunnel_floor::Lies::of(rule.salt).is_none()
                && c.old_track(x, z).is_some_and(|(off, _)| off < 3.5))
        {
            return None;
        }
        // No tree where the sun never reaches a gorge's floor, only what
        // lives in shade. (The woods of the lee keep out by their own rule;
        // the open land's lone trees and groves came up there, crowding
        // the walls' feet like everything else.)
        if [FOREST.salt, GROVE.salt, LONE.salt].contains(&rule.salt) && c.gorge_shade(x, z) > 0.5 {
            return None;
        }
        if [FOREST.salt, GROVE.salt].contains(&rule.salt) && on_bare_rock(c, x, z) {
            return None;
        }
        // Nothing roots where a star came down or in the sand the sea keeps moving.
        let reef = rule.salt == REEF.salt;
        if self.unburnt(x, z) < 0.55
            || (!reef && c.beach(x, z, height.unwrap_or_else(|| c.height(x, z)), 0.) > 0.35)
        {
            return None;
        }
        let reed = [REED.salt, understory::SHORE.salt].contains(&rule.salt);
        // What lies on a tunnel's floor lies nowhere else.
        let lies = tunnel_floor::Lies::of(rule.salt);
        let on_passage = c.on_passage(x, z, PASSAGE_MARGIN_M);
        if !on_passage && lies.is_some_and(|l| l != tunnel_floor::Lies::Ferns) {
            return None;
        }
        if c.road_at(x, z)
            .is_some_and(|r| r.distance < r.width_m * 0.5 + rule.clear)
        {
            return None;
        }
        if !beside_water(c, rule, x, z) {
            return None;
        }
        if c.map.places.iter().any(|p| {
            p.kind == "settlement"
                && (p.at[0] - x).hypot(p.at[1] - z) < p.footprint_m.unwrap_or(0.0)
        }) {
            return None;
        }
        if self.towns.as_ref().is_some_and(|t| t.farmed(x, z) || t.on_span(x, z, rule.clear))
            || self.building_clear(x, z)
            || self.pocket_clear(x, z)
            || self.habitat_clear(x, z)
        {
            return None;
        }
        // Nothing in the fields; ground cover on the strips round them.
        let field = c.field_at(x, z);
        if field > 0.05 && !(rule.salt == SPRIG.salt && field < 0.5) {
            return None;
        }
        // (The land's height and slope come last: they cost more than all
        // of the rest together.)
        let h = height.unwrap_or_else(|| c.height(x, z));
        let brush_slope = (rule.salt == BRUSH.salt).then(|| c.slope(x, z));
        if reed {
            // Only in the shallows and on the wet edge of fresh water (no sea).
            let shallow = c
                .water_level(x, z)
                .is_some_and(|l| l >= 1.0 && (-REED_BANK_M..=REED_DEPTH_M).contains(&(l - h)));
            if !shallow || c.slope(x, z) > rule.max_slope {
                return None;
            }
        } else if rule.salt == TALUS.salt && h < 1.0 {
            // Fallen blocks lie in the shallows under sea-cliffs too.
            if !(-2.5..1.0).contains(&h) || c.sea_cliff_foot(x, z) < 0.2 {
                return None;
            }
        } else if reef {
            // Where the rock comes up to the waves and out of them.
            if h < -1.5 {
                return None;
            }
        } else if rule.salt == RUIN.salt && h < 1.0 {
            // Fallen columns also lie in the sea's shallows at the cliff foot.
            if !(-2.5..1.0).contains(&h) || !(-45.0..0.0).contains(&c.coast_distance(x, z)) {
                return None;
            }
        } else if h < 1.0
            || c.water_level(x, z).is_some_and(|l| l > h - 0.3)
            || brush_slope.unwrap_or_else(|| c.slope(x, z)) > rule.max_slope
        {
            return None;
        }
        // A dungeon's yard and gorge floor stay open, and nothing
        // stands where a dungeon cut the ground away (it would float).
        // Only at the foot of its walls: fallen blocks, sprigs and ferns.
        let foot = if self.site_floor(x, z) > 0.05 {
            let f = match rule.salt {
                11 | 12 | 14 => self.wall_foot(x, z),
                _ => 0.0,
            };
            if f <= 0.0 {
                return None;
            }
            f
        } else {
            1.0
        };
        if self.excavated(x, z) || self.under_deck(x, z) {
            return None;
        }
        // Nothing under hanging rock. On a way through the blocks only what
        // fell from its walls and what the sky lets grow, off its middle.
        let roofed = c.rock_at(x, z).is_some();
        let foot = if on_passage {
            let floor = c.passage_floor(x, z)?;
            let heaps = foliage::clump(c.map.seed, rule, x, z, 7.0, 0.55);
            let share = tunnel_floor::share(&floor, lies?, roofed, heaps);
            if share <= 0.0 {
                return None;
            }
            foot * share
        } else if roofed {
            return None;
        } else {
            foot
        };
        Some(PlantingSite { foot, brush_ground: brush_slope.map(|s| (h, s)) })
    }

    /// Reeds in a bog camp's beds ([`crate::camps::CampGrounds::bed`]), off
    /// the roads, thicker where the bed is thick.
    fn populate_camp_beds(&self, c: &Continent, tile: &mut Tile) {
        let Some(camps) = &self.camps else { return };
        let (min, max) = (tile.min(), tile.max());
        let step = CAMP_REED_M;
        let mut z = (min.y / step).floor() * step;
        while z < max.y {
            let mut x = (min.x / step).floor() * step;
            while x < max.x {
                let key = noise::hash3(0xBEDD, (x / step) as i64, (z / step) as i64);
                let u = |k: u64| noise::unit(noise::hash3(key, k as i64, 3));
                let (px, pz) = (x + (u(1) - 0.5) * step, z + (u(2) - 0.5) * step);
                x += step;
                if px < min.x || px >= max.x || pz < min.y || pz >= max.y {
                    continue;
                }
                // Reeds stand in tight stands with sodden gaps between.
                let stand = 0.5 + 0.5 * noise::fbm2(0x5EE1, px * 0.33, pz * 0.33, 2);
                let bed = camps.bed(px, pz) * smoothstep(0.42, 0.62, stand);
                if bed <= 0.05 || u(3) > bed || c.slope(px, pz) > 0.45 {
                    continue;
                }
                if c.road_at(px, pz).is_some_and(|r| r.distance < r.width_m * 0.5 + 2.0) {
                    continue;
                }
                let Some(model) = self.models.by_kind("reed", key) else { return };
                let place = Place::new(px, c.drawn_height(px, pz) - 0.06, pz)
                    .with_yaw_deg(u(4) * 360.0)
                    .with_scale(0.85 + 0.6 * u(5) * bed.max(0.5));
                tile.place(model, place);
            }
            z += step;
        }
    }
}

/// Where a hillside breaks into crags and ledges the trees keep to its
/// soil, so the rock shows (woods that grew on the ledges' treads hid a
/// whole broken mountainside from afar).
fn on_bare_rock(c: &Continent, x: f32, z: f32) -> bool {
    c.bedrock_at(x, z).is_some_and(|(rock, _)| {
        let bare = ((rock - BARE_ROCK[0]) / (BARE_ROCK[1] - BARE_ROCK[0])).clamp(0.0, 1.0);
        noise::unit(noise::hash3(0xBA2E_0C4, (x * 0.25) as i64, (z * 0.25) as i64)) < bare
    })
}

/// The stump or log for an open-land deadwood rule (`salt` 9 stumps, 10 logs) under `tree`.
pub fn deadwood_kind(salt: u32, tree: &str) -> &'static str {
    let mossy_wood = ["silver_birch", "moss_chestnut"].contains(&tree);
    let oak = mossy_wood
        || tree.ends_with("oak")
        || ["olive", "linden", "gold_maple"].contains(&tree);
    // The fen's deadwood is mossed over, and what lies in damp shade.
    let mossy = tree.starts_with("fen_") || mossy_wood;
    // Charred: the fire that killed the Ashen Marches' birches.
    let birch = ["ash_birch", "birch_snag", "burnt_pine"].contains(&tree);
    match (salt, oak, mossy) {
        (9, _, _) if birch => "birch_stump",
        (_, _, _) if birch => "birch_log",
        (9, true, true) => "mossy_oak_stump",
        (9, true, false) => "oak_stump",
        (9, false, _) => "pine_stump",
        (_, true, true) => "mossy_oak_log",
        (_, true, false) => "oak_log",
        _ => "pine_log",
    }
}

/// How long a stretch of road is lined or left open as a whole, m.
const AVENUE_STRETCH_M: f32 = 260.0;
/// How far an avenue's trees stand off the road's edge, m.
const AVENUE_OFF_M: f32 = 4.5;

impl Land {
    /// Keep a belt of river trees where cultivated fields normally exclude
    /// all wild scatter. Stream the usual models, LODs and trunk colliders.
    fn populate_millbank(&self, c: &Continent, tile: &mut Tile) {
        use crate::towns::landmarks::clears;
        if self.towns.is_none()
            || tile.max().x < 770.
            || tile.min().x > 890.
            || tile.max().y < -1480.
            || tile.min().y > -1380.
        {
            return;
        }
        // Leave the opposite bank open in front of the wheel.
        for (i, (kind, x, z, size)) in [
            ("willow", 843., -1410., 1.12),
            ("willow", 825., -1447., 0.83),
            ("willow", 810., -1456., 0.9),
            ("willow", 861., -1418., 0.66),
            ("willow", 843., -1455., 0.68),
            ("willow", 878., -1414., 0.89),
            ("oak", 832., -1410., 1.03),
            ("oak", 814., -1419., 0.92),
            ("oak", 798., -1443., 1.21),
            ("oak", 791., -1428., 1.32),
            ("oak", 833., -1396., 1.18),
            ("poplar", 805., -1449., 1.27),
            ("poplar", 807., -1445., 0.95),
            ("poplar", 810., -1442., 1.14),
            ("poplar", 829., -1414., 1.02),
            ("poplar", 825., -1412., 0.92),
        ]
        .into_iter()
        .enumerate()
        {
            for j in 0..7 {
                let key = noise::hash3(0x318, i as i64, j);
                let angle = noise::unit(key) * std::f32::consts::TAU;
                let (dx, dz) = angle.sin_cos();
                let off = if j == 0 { 0. } else { 1.4 + j as f32 * 0.42 };
                let (x, z) = (x + off * dx, z + off * dz);
                if !tile.contains(x, z)
                    || clears(x, z)
                    || c.water_level(x, z).is_some_and(|w| w >= c.height(x, z))
                    || c.road_at(x, z)
                        .is_some_and(|r| r.distance < r.width_m * 0.5 + 2.)
                {
                    continue;
                }
                let (kind, scale) = match j {
                    0 => (kind, size),
                    1..=3 => ("shrub", 0.47 + 0.24 * dx),
                    _ => ("fern", 0.85 + 0.25 * dz),
                };
                if let Some(model) = self.models.by_kind(kind, key) {
                    let p = Place::new(x, self.drawn_height(x, z) - 0.08, z)
                        .with_yaw_deg(angle.to_degrees())
                        .with_scale(scale);
                    self.stand(tile, model, p);
                }
            }
        }
    }

    /// Oakhaven's farm belt normally excludes wild scatter. Here two trees
    /// carry homes, with groups of younger pines framing the path to the
    /// gate. Only the tiles touching the grove visit its planting sites.
    fn populate_pineward(&self, tile: &mut Tile) {
        let Some(towns) = &self.towns else { return };
        if !towns.near_pineward(tile.min(), tile.max()) {
            return;
        }
        let Some(grove) = towns.pineward() else {
            return;
        };
        let origin = grove.at(0.0, 0.0);
        let centre = Vec2::new(origin.x, origin.z);
        if centre.distance_squared(centre.clamp(tile.min(), tile.max()))
            > Self::WOOD_EDGE * Self::WOOD_EDGE
        {
            return;
        }
        let Some(town) = towns.plan_of(crate::pineward::TOWN) else {
            return;
        };
        // The foliage streams with the forest. The bark below it belongs
        // to the walkable structure and follows the height of its landing.
        for (i, place) in grove.crowns().enumerate() {
            if tile.contains(place.position.x, place.position.z) {
                if let Some(model) = self.models.by_kind("ponderosa", i as u64) {
                    self.stand(tile, model, place);
                }
            }
        }
        let seed = town.plan.seed as u64;
        enum Bed {
            Support,
            FieldEdge,
            Wild,
        }
        let mut place_plant =
            |kind: &str, x: f32, z: f32, wide: f32, tall: f32, sink: f32, key: u64, bed: Bed| {
                let p = grove.at(x, z);
                if !tile.contains(p.x, p.z) {
                    return;
                }
                if !matches!(bed, Bed::Support) {
                    use engine::settlement::geom2::point_in_poly;
                    use engine::settlement::town::dist_to_poly;
                    let (u, v) = (p.x as f64, p.z as f64);
                    if matches!(bed, Bed::Wild)
                        && (town.ground.paint(u, v).green < 0.8
                            || town.ground.field(u, v).is_some_and(|f| f.inside > 0.6))
                    {
                        return;
                    }
                    if matches!(kind, "pine" | "ponderosa")
                        && (town.plan.wall.as_ref().is_some_and(|w| {
                            point_in_poly(&w.ring, u, v)
                                || dist_to_poly(&w.ring, u, v) < 3.6 * wide as f64
                        }) || self.continent.as_ref().is_some_and(|c| {
                            c.road_at(p.x, p.z)
                                .is_some_and(|r| r.distance < r.width_m * 0.5 + 1.4)
                        }) || self.site_floor(p.x, p.z) > 0.1
                            || self.camp_worn(p.x, p.z) > 0.1)
                    {
                        return;
                    }
                }
                let Some(model) = self.models.by_kind(kind, key) else {
                    return;
                };
                let place = Place::new(p.x, self.drawn_height(p.x, p.z) - sink, p.z)
                    .with_yaw_deg(noise::unit(key) * 360.0)
                    .with_stretch(Vec3::new(wide, tall, wide));
                self.stand(tile, model, place);
            };
        Self::pineward_plants(seed, |kind, x, z, w, h, sink, key| {
            let bed = if kind == "ponderosa" {
                Bed::Support
            } else {
                Bed::Wild
            };
            place_plant(kind, x, z, w, h, sink, key, bed);
        });
        // The field-edge pines are planned with the grove. Their sites
        // already avoid town streets and houses. Allow cultivated ground
        // while keeping the terrain's road, wall, site and camp exclusions.
        grove.field_edge(|at, wide, tall, key| {
            place_plant("pine", at.x, at.z, wide, tall, 0.21, key, Bed::FieldEdge);
        });
        Self::pineward_margin(seed, |kind, x, z, w, h, sink, key| {
            place_plant(kind, x, z, w, h, sink, key, Bed::Wild);
        });
    }

    // A dense margin above the cut fields, seen at eye level from the
    // high crossing. Jitter each cell from the town seed, never a tile id.
    const WOOD_EDGE: f32 = 65.0;

    fn pineward_margin(seed: u64, mut plant: impl FnMut(&str, f32, f32, f32, f32, f32, u64)) {
        for ix in -11_i64..=11 {
            for iz in -11_i64..=4 {
                let key = noise::hash3(seed ^ 0x5ca1e, ix, iz);
                let random = |s| noise::unit(noise::hash3(key, s, 9));
                let x = 5.25 * ix as f32 + 3.8 * (random(1) - 0.5);
                let z = 5.25 * iz as f32 + 3.8 * (random(2) - 0.5);
                let radius = x.hypot(z);
                if x.abs() < 5.8
                    || z > 18.
                    || radius > Self::WOOD_EDGE - 3.
                    || (x.abs() < 30. && z > -21.)
                    || random(3) < 0.13 + ((radius - 38.) / 30.).max(0.)
                {
                    continue;
                }
                // Vary the skyline. Some old giants reach over the high
                // walk, while smaller conifers fill the space below them.
                let height = 0.94 + 0.83 * random(4);
                let width = 1.03 + 0.58 * random(5);
                let kind = if random(6) < 0.56 {
                    "ponderosa"
                } else {
                    "pine"
                };
                plant(kind, x, z, width, height, 0.19, key);
                if random(7) < 0.26 {
                    plant(
                        "pine",
                        x + 1.8 * x.signum(),
                        z - 1.4,
                        0.66,
                        0.5 + 0.42 * random(8),
                        0.14,
                        key / 4 * 3 + 1,
                    );
                }
            }
        }
    }

    fn pineward_plants(seed: u64, mut plant: impl FnMut(&str, f32, f32, f32, f32, f32, u64)) {
        // A 40 cm ponderosa trunk widened to 70 cm. Raise its first
        // branches above the gable, keeping the lower limbs off the bridge.
        for side in [-1.0, 1.0] {
            let key = noise::hash3(0x51D, side as i64, 0);
            plant("ponderosa", side * 6.5, 12.3, 1.75, 1.36, 0.2, key);
        }

        // Pine variants 0 and 2 fork high. Only 1 bears needles near the
        // ground. Stagger its boughs across the two outer edges of the
        // approach, with more depth downhill (+x). Keep clear trunks next
        // to the player and just behind the decks.
        // (x, z, crown scale, height scale, variant)
        let pines = [
            (-6.6, -4.7, 1.55, 1.22, 0),
            (6.8, -4.9, 1.46, 1.16, 2),
            (-12.2, 0.7, 1.12, 1.38, 1),
            (12.6, 1.8, 1.18, 1.53, 1),
            (-13.9, 15.8, 1.08, 1.22, 0),
            (14.3, 17.6, 1.21, 1.3, 2),
            (-10.9, 14., 1.04, 1.04, 0),
            (11.6, 13.8, 1.12, 1.12, 2),
            (-12.3, -15.9, 1.42, 1.45, 2),
            (12.8, -16.8, 1.22, 1.46, 1),
            (-12.6, -1.3, 0.95, 1.1, 1),
            (12.8, -1.4, 1.02, 1.25, 0),
            (-27., 8.9, 1.08, 1.57, 2),
            (27.2, 9.2, 0.92, 1.44, 1),
            (-27.4, -3.4, 1.14, 1.27, 2),
            (26.8, -4.5, 1.32, 1.65, 1),
            (-10.5, 4., 0.53, 0.44, 1),
            (11.2, 4.7, 0.55, 0.59, 1),
            (18.2, -19.2, 1.7, 1.83, 0),
            (-18.7, -18.4, 1.58, 1.3, 1),
            (25.1, -14., 1.28, 1.67, 2),
            (-26.4, -10., 1.16, 1.31, 0),
            (-6.6, -17.9, 1.4, 1.15, 2),
            (7.8, -18.8, 1.28, 1.12, 0),
            (15.8, -0.9, 0.88, 1.4, 2),
            (-16.4, -2.6, 0.85, 1.52, 0),
            (-13.5, -12.1, 0.6, 0.62, 1),
            (13.7, -13.6, 0.66, 0.57, 1),
            (27.3, 3.9, 1.25, 1.77, 0),
            (-25.9, 2.8, 0.94, 1.03, 1),
        ];
        let verges = [
            (-5.0, -5.7),
            (5.4, -5.1),
            (-9.8, 4.1),
            (9.4, 5.3),
            (-5.4, 8.5),
            (5.0, 9.3),
            (-6.6, 12.3),
            (6.4, 12.3),
        ];
        for (i, (x, z, wide, tall, variant)) in pines.into_iter().enumerate() {
            // Models::by_kind indexes the three registered pines by key % 3.
            let key = noise::hash3(seed, i as i64, 0x51D) / 4 * 3 + variant;
            plant("pine", x, z, wide, tall, 0.15, key);
        }
        let sites = pines.into_iter().map(|(x, z, ..)| (x, z)).chain(verges);
        for (i, (x, z)) in sites.enumerate() {
            // Key the entire tuft to its site, never the tile: a fern can
            // lie on the opposite side of the seam from its tree.
            let key = noise::hash3(seed, i as i64, 0x51D);
            let phase = noise::unit(key) * std::f32::consts::TAU;
            for j in 0..7 {
                let k = noise::hash3(key, j, 1);
                let f = noise::unit(noise::hash3(key, j, 2));
                let (dx, dz) = (j as f32 * 2.4 + phase).sin_cos();
                let r = 0.9 + noise::unit(k) * 1.5;
                let (x, z) = (x + dx * r, z + dz * r);
                if x.abs() < 4.0 || (x.abs() < 8.6 && (-4.0..7.0).contains(&z)) {
                    continue;
                }
                let (kind, width, height, sink) = match j {
                    0 => ("boulder", 0.85 + f, 0.55 + f * 0.62, 0.24),
                    1 => ("sprig_shrub", 0.7 + f * 0.5, 0.5 + f * 0.45, 0.08),
                    _ => ("fern", 1.05 + f * 0.65, 0.86 + f * 0.55, 0.04),
                };
                plant(kind, x, z, width, height, sink, k);
            }
        }
        // A narrow seam of shorter ferns between each stair and the road.
        for side in [-1, 1] {
            for i in 0..6 {
                let key = noise::hash3(seed, side, i);
                let z = 0.9 + i as f32 + noise::unit(key) * 0.35;
                plant("fern", 4.3 * side as f32, z, 0.68, 0.6, 0.03, key);
            }
        }
    }

    /// Rows of trees along the roads where the region lines them (recipe
    /// `avenues`): one tree each side every `avenue_m`, in long stretches.
    fn populate_avenues(&self, c: &Continent, tile: &mut Tile) -> EngineResult<()> {
        let (min, max) = (tile.min(), tile.max());
        let pad = 20.0;
        for (ri, road) in c.roads.iter().enumerate() {
            if !road.line.iter().any(|p| {
                p[0] > min.x - 400.0
                    && p[0] < max.x + 400.0
                    && p[1] > min.y - 400.0
                    && p[1] < max.y + 400.0
            }) {
                continue;
            }
            let mut walked = 0.0f32;
            let mut next = 0.0f32;
            for w in road.line.windows(2) {
                let (a, b) = (w[0], w[1]);
                let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                let len = dx.hypot(dz);
                if len < 1e-3 {
                    continue;
                }
                let (ux, uz) = (dx / len, dz / len);
                let far = a[0].min(b[0]) > max.x + pad
                    || a[0].max(b[0]) < min.x - pad
                    || a[1].min(b[1]) > max.y + pad
                    || a[1].max(b[1]) < min.y - pad;
                while next <= walked + len {
                    let t = next - walked;
                    let s = next;
                    let p = [a[0] + ux * t, a[1] + uz * t];
                    // The stretch's own spacing comes from the region where the stretch starts.
                    let region = c.scatter_region(p[0], p[1]);
                    let recipe = c
                        .recipes
                        .recipes
                        .get(region)
                        .and_then(|r| r.as_ref())
                        .and_then(|r| r.scatter.as_ref());
                    let spacing = recipe.and_then(|r| r.avenue_m).unwrap_or(12.0).max(4.0);
                    next += spacing;
                    if far {
                        continue;
                    }
                    let Some(recipe) = recipe.filter(|r| r.avenues > 0.0) else {
                        continue;
                    };
                    let stretch = (s / AVENUE_STRETCH_M).floor() as i64;
                    let key = noise::hash3(c.map.seed ^ 0xA7E, ri as i64, stretch);
                    if noise::unit(key) >= recipe.avenues {
                        continue;
                    }
                    let kind = recipe.avenue_tree.as_deref().unwrap_or("poplar");
                    for side in [-1.0f32, 1.0] {
                        let off = road.width_m * 0.5 + AVENUE_OFF_M;
                        let k = noise::hash3(key, (s * 10.0) as i64, side as i64);
                        let j = (noise::unit(k) - 0.5) * 0.8;
                        let q = [
                            p[0] - uz * side * off + ux * j,
                            p[1] + ux * side * off + uz * j,
                        ];
                        if q[0] < min.x || q[0] >= max.x || q[1] < min.y || q[1] >= max.y {
                            continue;
                        }
                        if !self.avenue_spot(c, q) {
                            continue;
                        }
                        // Only where the tree itself stands in a region of
                        // avenues: near a border the road's centre may lie in
                        // one and the verge in another (no poplars in the fen).
                        let here = c.scatter_region(q[0], q[1]);
                        let lined = c
                            .recipes
                            .recipes
                            .get(here)
                            .and_then(|r| r.as_ref())
                            .and_then(|r| r.scatter.as_ref())
                            .is_some_and(|r| r.avenues > 0.0);
                        if !lined {
                            continue;
                        }
                        let Some(model) = self.models.by_kind(kind, k) else {
                            continue;
                        };
                        let scale = 0.9 + 0.25 * noise::unit(noise::hash3(k, 1, 0xA7));
                        let place = Place::new(q[0], c.drawn_height(q[0], q[1]) - 0.1, q[1])
                            .with_yaw_deg(noise::unit(noise::hash3(k, 2, 0xA7)) * 360.0)
                            .with_scale(scale);
                        self.stand(tile, model, place);
                    }
                }
                walked += len;
            }
        }
        Ok(())
    }

    /// May an avenue tree stand at q (dry, gentle, off other roads, out of
    /// towns, camps, fields and dungeons)?
    fn avenue_spot(&self, c: &Continent, q: [f32; 2]) -> bool {
        let (x, z) = (q[0], q[1]);
        if self.in_patch(x, z) || c.slope(x, z) > 0.45 {
            return false;
        }
        let h = c.height(x, z);
        if h < 1.0 || c.water_level(x, z).is_some_and(|l| l > h - 0.3) {
            return false;
        }
        if c.road_at(x, z)
            .is_some_and(|r| r.distance < r.width_m * 0.5 + 2.0)
            || c.river_at(x, z)
                .is_some_and(|r| r.distance < r.width_m * 0.5 + 6.0)
            || c.ford_or_bridge_near(x, z)
            || c.field_at(x, z) > 0.5
        {
            return false;
        }
        if c.map.places.iter().any(|p| {
            p.kind == "settlement"
                && (p.at[0] - x).hypot(p.at[1] - z) < p.footprint_m.unwrap_or(0.0) + 30.0
        }) {
            return false;
        }
        if self.towns.as_ref().is_some_and(|t| t.farmed(x, z) || t.on_span(x, z, 6.))
            || self.building_clear(x, z)
            || self.pocket_clear(x, z)
        {
            return false;
        }
        if self.site_floor(x, z) > 0.0 || c.dungeon_at(x, z).is_some() {
            return false;
        }
        true
    }

    /// The walls and hedgerows round the continent's fields in this tile.
    fn populate_fields(&self, c: &Continent, tile: &mut Tile) -> EngineResult<()> {
        let (min, max) = (tile.min(), tile.max());
        // The orchards' fruit trees, in rows.
        for (p, key) in c.orchard_trees([min.x, min.y], [max.x, max.y]) {
            if self.towns.as_ref().is_some_and(|t| t.farmed(p[0], p[1]))
                || self.building_clear(p[0], p[1])
                || self.pocket_clear(p[0], p[1])
            {
                continue;
            }
            let Some(f) = c
                .recipes
                .recipes
                .get(c.region_index(p[0], p[1]))
                .and_then(|r| r.as_ref())
                .and_then(|r| r.farmland.as_ref())
            else {
                continue;
            };
            let Some(model) = self.models.by_kind(&f.orchard_tree, key) else {
                continue;
            };
            let u = noise::unit(noise::hash3(key, 1, 0x0C));
            let k = f.orchard_scale[0] + (f.orchard_scale[1] - f.orchard_scale[0]) * u;
            let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.05, p[1])
                .with_yaw_deg(noise::unit(noise::hash3(key, 2, 0x0C)) * 360.0)
                .with_scale(k);
            self.stand(tile, model, place);
        }
        let bounds = c.farm_bounds([min.x, min.y], [max.x, max.y]);
        for b in bounds {
            let mid = [(b.from[0] + b.to[0]) * 0.5, (b.from[1] + b.to[1]) * 0.5];
            if self
                .towns
                .as_ref()
                .is_some_and(|t| t.farmed(mid[0], mid[1]))
                || self.building_clear(mid[0], mid[1])
                || self.pocket_clear(mid[0], mid[1])
            {
                continue;
            }
            let spec = c
                .recipes
                .recipes
                .get(b.region)
                .and_then(|r| r.as_ref())
                .and_then(|r| r.farmland.as_ref())
                .and_then(|f| f.bounds.as_ref());
            let Some(spec) = spec else { continue };
            let unit = |k: u32| noise::unit(noise::hash3(b.key, k as i64, 0x77));
            if b.wall {
                let Some((walls, size)) = &self.field_walls else {
                    continue;
                };
                let (h0, h1) = (c.height(b.from[0], b.from[1]), c.height(b.to[0], b.to[1]));
                let (dx, dz) = (b.to[0] - b.from[0], b.to[1] - b.from[1]);
                let len = dx.hypot(dz).max(1e-3);
                let tall = spec.wall_height_m[0]
                    + (spec.wall_height_m[1] - spec.wall_height_m[0]) * unit(1);
                let piece = Piece {
                    part: "drystone_wall".into(),
                    pos: [mid[0], h0.min(h1) - 0.15, mid[1]],
                    yaw_deg: flat::yaw_along_x([dx / len, dz / len]),
                    pitch_deg: 0.0,
                    roll_deg: 0.0,
                    scale: [
                        (len + 0.15) / size.x,
                        (tall + (h0 - h1).abs() + 0.15) / size.y,
                        0.9 + 0.2 * unit(2),
                    ],
                };
                let (model, place) = walls.place(&piece, *size, b.key);
                tile.place(model, place);
                if self.solid {
                    let s = Vec3::from(piece.scale) * *size;
                    let centre = Vec3::new(mid[0], piece.pos[1] + s.y * 0.5, mid[1]);
                    tile.add_solid(Solid::cuboid(
                        centre,
                        s * Vec3::new(0.5, 0.5, 0.42),
                        piece.yaw_deg,
                    ));
                }
            } else if let Some(hedge) = spec.hedge.as_ref().filter(|h| !h.kinds.is_empty()) {
                // A hedgerow section from end to end of the piece, on the
                // ground at both ends, as tall as the recipe says.
                let kind = &hedge.kinds[((b.edge >> 9) % hedge.kinds.len() as u64) as usize];
                let Some(model) = self.models.by_kind(kind, b.key >> 3) else {
                    continue;
                };
                let Some(size) = self.models.hedge_size(model) else {
                    continue;
                };
                let end = |p: [f32; 2]| Vec3::new(p[0], c.drawn_height(p[0], p[1]) - 0.05, p[1]);
                let along = noise::unit(noise::hash3(b.edge, 8, 0x77));
                let tall = hedge.height_m[0] + (hedge.height_m[1] - hedge.height_m[0]) * along;
                let mut place = HedgeModel::place_along(end(b.from), end(b.to), size.x);
                place.stretch.y = (tall / size.y.max(0.1)).max(0.4);
                place.stretch.z = 0.9 + 0.2 * unit(9);
                self.stand(tile, model, place);
            } else {
                let Some(model) = self.models.by_kind("shrub", b.key) else {
                    continue;
                };
                let j = [
                    mid[0] + (unit(3) - 0.5) * 0.8,
                    mid[1] + (unit(4) - 0.5) * 0.8,
                ];
                let k = spec.hedge_scale[0] + (spec.hedge_scale[1] - spec.hedge_scale[0]) * unit(5);
                let place = Place::new(j[0], c.drawn_height(j[0], j[1]) - 0.1, j[1])
                    .with_yaw_deg(unit(6) * 360.0)
                    .with_stretch(Vec3::new(k, k * (0.8 + 0.3 * unit(7)), k));
                tile.place(model, place);
            }
        }
        Ok(())
    }

    /// What a town lays at (x, z), if a town reaches there.
    fn town_paint(&self, x: f32, z: f32) -> Option<engine::settlement::ground::TownPaint> {
        self.towns.as_ref()?.paint(x, z)
    }

    /// How bare a mob camp has worn the ground at (x, z): 0 .. 1.
    fn camp_worn(&self, x: f32, z: f32) -> f32 {
        self.camps.as_ref().map_or(0.0, |c| c.worn(x, z))
    }

    /// How bare a mob camp has worn the ground at (x, z), and how much of
    /// it is mud.
    fn camp_wear(&self, x: f32, z: f32) -> (f32, f32) {
        self.camps.as_ref().map_or((0.0, 0.0), |c| c.wear(x, z))
    }

    fn abbey_paving(&self, x: f32, z: f32) -> f32 {
        self.continent.as_ref().and_then(|c| c.cloister()).map_or(0., |site| site.paving(x, z))
    }

    fn estate_paving(&self, x: f32, z: f32) -> f32 {
        self.continent.as_ref().and_then(|c| c.estate()).map_or(0., |site| site.paving(x, z))
    }

    /// Thornwall's buildings and walls: no wild trees or rocks inside its wall.
    fn estate_clear(&self, x: f32, z: f32) -> bool {
        self.continent.as_ref().and_then(|c| c.estate()).is_some_and(|site| site.inside(x, z))
    }

    /// Inside one of Thornwall's roofed buildings: nothing grows through the floor.
    fn estate_roofed(&self, x: f32, z: f32) -> bool {
        self.continent
            .as_ref()
            .and_then(|c| c.estate())
            .is_some_and(|site| crate::dungeon::thornwall::under_roof(site.local(x, z)))
    }

    fn built_paving(&self, x: f32, z: f32) -> f32 {
        if self.towns.as_ref().is_some_and(|t| t.paved(x, z))
            || self.continent.as_ref().is_some_and(|c| c.embassy_clearance(x, z, -2.))
        {
            return 1.;
        }
        self.towns
            .as_ref()
            .and_then(|t| t.keep)
            .map_or(0., |site| site.paving(x, z))
            .max(self.abbey_paving(x, z))
            .max(self.estate_paving(x, z))
    }

    /// Keep plants and stones out of camp structures and the working mill.
    fn building_clear(&self, x: f32, z: f32) -> bool {
        self.abbey_paving(x, z) > 0.
            || self.continent.as_ref().is_some_and(|c| c.embassy_clearance(x, z, 1.))
            || self.estate_clear(x, z)
            || self.camps.as_ref().is_some_and(|c| c.clear(x, z))
            || self.towns.as_ref().is_some_and(|towns| {
                crate::towns::landmarks::clears(x, z)
                    || towns.galley_clear(x, z)
                    || towns.keep.is_some_and(|site| site.clear(x, z))
            })
    }

    /// The ground at (x, z) as feet have left it, in its region's own layers.
    fn trodden(&self, roles: Option<[usize; recipes::ROLES]>, x: f32, z: f32) -> Trodden {
        let snow = self.continent.as_ref().and_then(|c| c.snow_role(c.region_index(x, z)));
        Trodden::of(roles, snow)
    }

    /// What a small place lays on the ground at (x, z), and how thickly. Grit
    /// and trodden earth lie on level ground: a steep wall keeps its rock.
    fn pocket_paint(&self, x: f32, z: f32) -> Option<(PocketPaint, f32)> {
        let (kind, strength) = self.pockets.as_ref()?.paint_at(x, z)?;
        if !matches!(kind, PocketPaint::Gravel | PocketPaint::Trodden) {
            return Some((kind, strength));
        }
        let level = 1.0 - smoothstep(0.7, 1.4, self.slope(x, z));
        (level > 0.0).then_some((kind, strength * level))
    }

    /// Whether (x, z) is cleared of wild trees/rocks by a micro-recipe pocket or wayfinding post.
    fn pocket_clear(&self, x: f32, z: f32) -> bool {
        self.pockets.as_ref().is_some_and(|p| p.clear_trees(x, z))
    }

    /// Whether (x, z) is cleared of wild trees/scatter by an open-land habitat pocket.
    fn habitat_clear(&self, x: f32, z: f32) -> bool {
        self.habitat_pockets
            .as_ref()
            .is_some_and(|hp| hp.clear_trees(x, z))
    }
}

/// What many feet leave of a piece of ground: the layer of its dry earth, the
/// one of its mud, and how much of the usual mud there is.
#[derive(Clone, Copy, Debug)]
struct Trodden {
    dry: usize,
    wet: usize,
    wetness: f32,
    /// What lies over the dry earth in patches: the dust of the region's
    /// roads, where it has an earth of its own.
    dust: Option<usize>,
}

impl Trodden {
    /// The region's own earth where it has one, not grey soil in a red
    /// desert. Where snow lies (`snow`: the role of its layer), the feet have
    /// trodden snow, down to the rock.
    fn of(roles: Option<[usize; recipes::ROLES]>, snow: Option<usize>) -> Trodden {
        let own = TownSets::of(roles);
        match snow.zip(roles) {
            Some((role, roles)) => {
                Trodden { dry: roles[role], wet: roles[recipes::TALUS], wetness: 0.3, dust: None }
            }
            None => {
                let dust = roles.map(|r| r[recipes::ROAD]);
                let dust = dust.filter(|d| own.earth != recipes::EARTH && *d != own.earth);
                Trodden { dry: own.earth, wet: own.mud, wetness: 1.0, dust }
            }
        }
    }

    /// Lays it over the paint at `at` (x, z): `worn` of the ground, `mud` of
    /// that wet. Never one even sheet: where the region has dust of its own,
    /// it lies on the earth in drifts, and the ground that was there before
    /// shows through where fewer feet go, most of all towards the edge.
    fn lay(
        self,
        w: &mut [f32; engine::ground_paint::MAX_GROUND_LAYERS],
        at: [f32; 2],
        worn: f32,
        mud: f32,
    ) {
        let [x, z] = at;
        let Some(dust) = self.dust else {
            return self.lay_even(w, worn, mud);
        };
        let spared = noise::fbm2(0x51D3, x * 0.2, z * 0.2, 5);
        let worn = worn * (1.0 - 0.8 * smoothstep(0.14, 0.6, spared + 0.4 * (1.0 - worn)));
        let drift = noise::fbm2(0x2E8B, x * 0.11, z * 0.11, 4);
        let share = 0.8 * smoothstep(-0.2, 0.3, drift);
        self.lay_even(w, worn, mud * (1.0 - share));
        let from = w[self.dry] * share * worn;
        w[self.dry] -= from;
        w[dust] += from;
    }

    fn lay_even(
        self,
        w: &mut [f32; engine::ground_paint::MAX_GROUND_LAYERS],
        worn: f32,
        mud: f32,
    ) {
        let mud = worn * mud * self.wetness;
        for v in w.iter_mut() {
            *v *= 1.0 - worn;
        }
        w[self.dry] += worn - mud;
        w[self.wet] += mud;
    }
}

/// Palette layer indices for Veridia pocket ground surfaces, resolved by set
/// name from [`Palette::index_of`] (never hardcoded indices).
#[derive(Clone, Copy, Debug)]
struct PocketLayers {
    scorched: usize,
    ash: usize,
    travertine: usize,
    moss_hollow: usize,
    alkali: usize,
    gravel: usize,
    trodden: usize,
    mud: usize,
    turf: Option<usize>,
    litter: Option<usize>,
    red_earth: Option<usize>,
    talus: Option<usize>,
    /// The region's own loose stone, laid where a place says gravel.
    loose: Option<usize>,
    /// The ground as feet leave it there.
    feet: Trodden,
}

impl PocketLayers {
    /// The layers as a region lays them: the gravel set is the pale grit of a
    /// swept court, and a ravine in a pine wood covered in it was a beach.
    /// A camp's grey soil in the red desert was a grey disc.
    fn in_region(self, roles: Option<[usize; recipes::ROLES]>, feet: Trodden) -> Self {
        Self { loose: roles.map(|r| r[recipes::TALUS]), feet, ..self }
    }

    fn from_palette(pal: &Palette) -> EngineResult<Self> {
        let find = |name: &str| {
            pal.index_of(name).ok_or_else(|| {
                EngineError::InvalidValue(format!(
                    "pocket ground texture set '{name}' missing from Palette"
                ))
            })
        };
        Ok(Self {
            scorched: find("scorched_earth")?,
            ash: find("pocket_ash_soft")?,
            travertine: find("travertine")?,
            moss_hollow: find("moss_hollow")?,
            alkali: find("alkali_crust")?,
            gravel: find("gravel")?,
            trodden: find("trodden_earth")?,
            mud: find("mud")?,
            turf: pal.index_of("turf"),
            litter: pal.index_of("pine_litter"),
            red_earth: pal.index_of("red_earth"),
            talus: pal.index_of("red_talus"),
            loose: None,
            feet: Trodden::of(None, None),
        })
    }
}

/// Lays a micro-recipe pocket's ragged ground surface over the paint palette.
fn lay_pocket(
    w: &mut [f32; engine::ground_paint::MAX_GROUND_LAYERS],
    layers: PocketLayers,
    kind: PocketPaint,
    strength: f32,
    x: f32,
    z: f32,
) {
    let k = strength.clamp(0.0, 1.0);
    if kind == PocketPaint::Trodden {
        return layers.feet.lay(w, [x, z], k, 0.0);
    }
    for v in w.iter_mut() {
        *v *= 1.0 - k;
    }
    match kind {
        PocketPaint::Trodden => {}
        PocketPaint::Ash => {
            // Soft powdery grey-black wood ash (`pocket_ash_soft`, pocket-only — zero
            // cobble/gravel stones!), bare scorched earth (`trodden_earth`) peeking through,
            // and returning pioneer green (`moss_hollow`/`turf`) along the outer burn margins.
            let n1 = (0.5 + 0.5 * noise::fbm2(61206, x * 0.085, z * 0.085, 3)).clamp(0.0, 1.0);
            let n2 =
                (0.5 + 0.5 * noise::fbm2(61219, x * 0.16 + 7.3, z * 0.16 - 4.1, 3)).clamp(0.0, 1.0);
            let earth_share = (0.14 + 0.26 * (1.0 - n1)).clamp(0.10, 0.40);
            let edge_green = ((0.82 - k) / 0.45).clamp(0.0, 1.0) * (0.28 + 0.52 * n2);
            let ash_share = (1.0 - earth_share - edge_green).max(0.28);
            let norm = ash_share + earth_share + edge_green;
            w[layers.ash] += k * (ash_share / norm);
            w[layers.trodden] += k * (earth_share / norm);
            let green_idx = if n2 > 0.52 {
                layers.turf.unwrap_or(layers.moss_hollow)
            } else {
                layers.moss_hollow
            };
            w[green_idx] += k * (edge_green / norm);
        }
        PocketPaint::Alkali => {
            // Multi-scale irregular alkali crust broken up by windblown dust (`trodden_earth`),
            // dark damp mud patches (`mud`), and sparse mineral grit (`gravel`).
            let n1 = (0.5 + 0.5 * noise::fbm2(61205, x * 0.09, z * 0.09, 3)).clamp(0.0, 1.0);
            let n2 =
                (0.5 + 0.5 * noise::fbm2(61233, x * 0.20 - 3.1, z * 0.20 + 5.7, 3)).clamp(0.0, 1.0);
            let mud_share = ((n2 - 0.58) * 1.15).clamp(0.0, 0.34);
            let dust_share = ((0.44 - n1) * 0.85).clamp(0.0, 0.28);
            let grit_share = ((n1 - 0.68) * 0.55).clamp(0.0, 0.14);
            let crust_share = (1.0 - mud_share - dust_share - grit_share).max(0.36);
            let norm = crust_share + mud_share + dust_share + grit_share;
            w[layers.alkali] += k * (crust_share / norm);
            w[layers.mud] += k * (mud_share / norm);
            w[layers.trodden] += k * (dust_share / norm);
            w[layers.gravel] += k * (grit_share / norm);
        }
        PocketPaint::Scorched => {
            // Raw broken crater walls: fractured earth (`trodden_earth`), damp crater-wall
            // `mud`, and rocky `gravel` talus streaked with scorched charcoal (never flat black!).
            let n1 = (0.5 + 0.5 * noise::fbm2(61201, x * 0.11, z * 0.11, 3)).clamp(0.0, 1.0);
            let n2 =
                (0.5 + 0.5 * noise::fbm2(61277, x * 0.22 + 4.2, z * 0.22 - 2.9, 3)).clamp(0.0, 1.0);
            // Darker and browner than before: trodden earth and gravel alone read
            // as pale beach sand in the crater; moss and needle litter break it up.
            // (Granite scree here scattered white chips like confetti: gone.)
            let earth_share = 0.16 + 0.16 * n1;
            let gravel_share = 0.06 + 0.10 * n2;
            let moss_share = 0.10 + 0.20 * n2;
            let mud_share = 0.20 + 0.16 * (1.0 - n2);
            let scorch_share = 0.16 + 0.14 * (1.0 - n1);
            let litter_share = ((0.82 - k) / 0.5).clamp(0.0, 1.0) * (0.10 + 0.25 * n1);
            let norm =
                earth_share + gravel_share + moss_share + mud_share + scorch_share + litter_share;
            w[layers.trodden] += k * (earth_share / norm);
            w[layers.gravel] += k * (gravel_share / norm);
            w[layers.moss_hollow] += k * (moss_share / norm);
            w[layers.mud] += k * (mud_share / norm);
            w[layers.scorched] += k * (scorch_share / norm);
            w[layers.litter.unwrap_or(layers.mud)] += k * (litter_share / norm);
        }
        PocketPaint::MossHollow => {
            // Wet muddy peat margin & damp humus patches breaking up the pool edge.
            let n1 = (0.5 + 0.5 * noise::fbm2(61203, x * 0.14, z * 0.14, 3)).clamp(0.0, 1.0);
            // Leaf and needle litter in drifts over the moss, thickest up the slopes.
            let n2 =
                (0.5 + 0.5 * noise::fbm2(61293, x * 0.23 + 2.1, z * 0.23 - 0.7, 3)).clamp(0.0, 1.0);
            let mud_share = (0.20 + 0.42 * (k * k) * (0.45 + 0.55 * n1)).clamp(0.15, 0.62);
            let litter_share = ((n2 - 0.35) * 0.9).clamp(0.0, 0.4) * (1.1 - k).clamp(0.3, 1.0);
            let moss_share = (1.0 - mud_share - litter_share).max(0.3);
            let norm = mud_share + moss_share + litter_share;
            w[layers.moss_hollow] += k * (moss_share / norm);
            w[layers.mud] += k * (mud_share / norm);
            w[layers.litter.unwrap_or(layers.moss_hollow)] += k * (litter_share / norm);
        }
        PocketPaint::Gravel => {
            // Overgrown stone court & gravel: patchy moss & turf creeping through joints.
            let n1 = (0.5 + 0.5 * noise::fbm2(61204, x * 0.18, z * 0.18, 3)).clamp(0.0, 1.0);
            let moss_share = ((n1 - 0.38) * 0.85).clamp(0.0, 0.44);
            let turf_share = ((0.35 - n1) * 0.65).clamp(0.0, 0.24);
            let gravel_share = (1.0 - moss_share - turf_share).max(0.42);
            let norm = gravel_share + moss_share + turf_share;
            let grit = if layers.loose.is_some() { 0.15 } else { 1.0 };
            w[layers.gravel] += k * grit * (gravel_share / norm);
            w[layers.loose.unwrap_or(layers.gravel)] += k * (1.0 - grit) * (gravel_share / norm);
            w[layers.moss_hollow] += k * (moss_share / norm);
            w[layers.turf.unwrap_or(layers.moss_hollow)] += k * (turf_share / norm);
        }
        PocketPaint::Travertine => {
            // Crusted travertine round the pools, giving way to stony red earth and
            // talus between the terraces and towards the rim (never one smooth sheet).
            let n1 = (0.5 + 0.5 * noise::fbm2(61202, x * 0.12, z * 0.12, 3)).clamp(0.0, 1.0);
            let n2 =
                (0.5 + 0.5 * noise::fbm2(61291, x * 0.27 - 1.7, z * 0.27 + 3.3, 3)).clamp(0.0, 1.0);
            let rim = ((0.9 - k) / 0.6).clamp(0.0, 1.0);
            let soil_share = (0.12 + 0.40 * rim) * (0.55 + 0.45 * n1);
            let talus_share = (0.06 + 0.22 * rim) * (0.4 + 0.6 * n2);
            let crust_share = (1.0 - soil_share - talus_share).max(0.3);
            let norm = crust_share + soil_share + talus_share;
            w[layers.travertine] += k * (crust_share / norm);
            w[layers.red_earth.unwrap_or(layers.trodden)] += k * (soil_share / norm);
            w[layers.talus.unwrap_or(layers.gravel)] += k * (talus_share / norm);
        }
    }
}

/// Palette layer indices for open-land habitat pocket patinas, resolved
/// strictly by set name (`Palette::index_of`) with region-role fallbacks —
/// zero new Palette texture sets and zero hardcoded indices.
#[derive(Clone, Copy, Debug)]
struct HabitatLayers {
    moss_hollow: Option<usize>,
    mud: Option<usize>,
    trodden: Option<usize>,
    river_stones: Option<usize>,
    gravel: Option<usize>,
    pine_litter: Option<usize>,
    clover_meadow: Option<usize>,
    turf: Option<usize>,
    red_earth: Option<usize>,
    red_sand: Option<usize>,
    reef_rock: Option<usize>,
}

impl HabitatLayers {
    fn from_palette(pal: &Palette) -> Self {
        Self {
            moss_hollow: pal.index_of("moss_hollow"),
            mud: pal.index_of("mud"),
            trodden: pal.index_of("trodden_earth"),
            river_stones: pal.index_of("river_stones"),
            gravel: pal.index_of("gravel"),
            pine_litter: pal.index_of("pine_litter"),
            clover_meadow: pal.index_of("clover_meadow"),
            turf: pal.index_of("turf"),
            red_earth: pal.index_of("red_earth"),
            red_sand: pal.index_of("red_sand"),
            reef_rock: pal.index_of("reef_rock"),
        }
    }
}

/// An open pit of a dungeon and the ground layers of its stone.
struct Quarry {
    warren: Arc<solvane_areas::dungeon::Warren>,
    walls: usize,
    floors: usize,
}

fn quarries(pal: &Palette, area: &Area, continent: Option<&Continent>) -> Vec<Quarry> {
    let linings = area.biome.ground.paint.as_ref().map(|p| &p.linings);
    let of = |w: &Arc<solvane_areas::dungeon::Warren>| {
        w.file().pit.as_ref()?;
        let stone = linings?.get(w.file().lining.as_deref()?)?;
        Some(Quarry {
            warren: w.clone(),
            walls: pal.index_of(&stone.walls.set)?,
            floors: pal.index_of(&stone.floors.set)?,
        })
    };
    continent.map_or_else(Vec::new, |c| c.dungeons.iter().filter_map(of).collect())
}

/// Nothing lies where lava has burnt the ground, and hardly anything green
/// grows under the ash of a volcano, less and less the higher up. Its stones
/// and dead trees stand there. Nor does anything root on a rock in the surf.
fn ashen(c: &Continent, rule: &OpenRule, x: f32, z: f32) -> bool {
    if c.lava_burnt(x, z) > 0.3 {
        return true;
    }
    let bare = STONE_RULES.contains(&rule.salt) || rule.salt == SNAG.salt;
    !bare && {
        let ash = c.cone_ash(x, z);
        c.on_reef(x, z) || ash > 0.0 && (ash > 0.1 + 0.2 * noise::fbm2(0xA5E5, x * 0.03, z * 0.03, 2).abs() || c.lava_near([x, z], 12.0))
    }
}

/// Inside a dungeon's open pit: its faces and what lies about on its floors
/// are the pit's own, never the region's rock and brush.
fn quarried(c: &Continent, x: f32, z: f32) -> bool {
    let pits = c.dungeons.iter().filter_map(|d| d.file().pit.as_ref());
    pits.into_iter().any(|p| p.covers(x, z, 1.) || p.lane(x, z))
}

impl Quarry {
    /// Bare stone wherever the pit was cut, and a dusting of it past the rim.
    fn lay(&self, w: &mut [f32; recipes::MAX_SETS], x: f32, z: f32, slope: f32) {
        let Some(pit) = &self.warren.file().pit else {
            return;
        };
        let bare = if pit.covers(x, z, 0.5) || pit.lane(x, z) {
            1.
        } else if pit.covers(x, z, 5.) {
            smoothstep(0.35, 0.65, noise::fbm2(0x51, x * 0.21, z * 0.21, 2) * 0.5 + 0.5)
        } else {
            return;
        };
        let steep = smoothstep(0.5, 1.1, slope);
        for v in w.iter_mut() {
            *v *= 1. - bare;
        }
        w[self.walls] += bare * steep;
        w[self.floors] += bare * (1. - steep);
    }
}

/// Currents sort the sea's bed: long ribbons of shingle over the rippled
/// sand, and from a few metres down low pavements of overgrown reef rock.
fn sea_sediment(
    paint: &mut [f32; recipes::MAX_SETS],
    beach: usize,
    layers: [usize; 2],
    depth: f32,
    x: f32,
    z: f32,
) {
    let bed = paint[beach] * smoothstep(0.9, 2.4, depth);
    if bed <= 0. {
        return;
    }
    let drift = noise::noise2(0x5EAB, x * 0.054, z * 0.054);
    let ribbons = noise::fbm2(0xCA1C, x * 0.098, z * 0.32 + drift * 1.65, 2);
    let shingle = 0.7 * smoothstep(0.12, 0.5, ribbons + 0.4 * drift);
    let pavement = noise::fbm2(0x4EEF, x * 0.071, z * 0.071, 3);
    let reef = 0.85 * smoothstep(0.1, 0.24, pavement) * smoothstep(2.5, 5., depth);
    let [gravel, rock] = layers;
    paint[beach] -= bed * (1. - (1. - shingle) * (1. - reef));
    paint[gravel] += bed * shingle * (1. - reef);
    paint[rock] += bed * reef;
}

/// Under a forest of kelp or behind a gate of rock (by its share here and
/// the share of its sandy way): overgrown rock beside the way, sand down its
/// middle and broken stone where the two meet.
fn broken_floor(
    paint: &mut [f32; recipes::MAX_SETS],
    [beach, gravel, rock]: [usize; 3],
    [share, aisle]: [f32; 2],
    x: f32,
    z: f32,
) {
    let bed: f32 = [beach, gravel, rock].iter().map(|i| paint[*i]).sum();
    let patches = noise::fbm2(0x6E1B, x * 0.19, z * 0.19, 2);
    let stone = smoothstep(0.15, 0.75, 1. - aisle + 0.5 * patches);
    let grit = 0.55 * smoothstep(0.1, 0.5, aisle + patches) * (1. - smoothstep(0.75, 1., aisle));
    let own = [(1. - stone) * (1. - grit), (1. - stone) * grit, stone];
    for (i, own) in [beach, gravel, rock].into_iter().zip(own) {
        paint[i] += (bed * own - paint[i]) * share;
    }
}

/// In a valley of the whales, however steep it stands: a living crust on the
/// ridge and the small reefs, the same in patches between the grass of the
/// slope, so that it is no pale dune from afar, and bright sand.
fn whale_valley(paint: &mut [f32; recipes::MAX_SETS], beach: usize, v: &solvane_areas::continent::valley::Trough, x: f32, z: f32) {
    let bed: f32 = paint.iter().sum();
    let patches = noise::fbm2(0x6E1C, x * 0.21, z * 0.21, 2);
    let ridge = smoothstep(0.12, 0.4, v.ridge.max(2. * v.isle) + 0.3 * patches * v.ridge.sqrt());
    let crust = ridge.max(0.75 * smoothstep(0.05, 0.4, v.slope + 0.4 * patches * v.slope.sqrt()));
    paint.iter_mut().for_each(|w| *w *= 1. - v.share);
    for (set, own) in [(recipes::CORAL, crust), (beach, 1. - crust)] {
        paint[set] += bed * own * v.share;
    }
}

/// Lays a habitat pocket's ragged ground patina over the paint palette using
/// region roles (`BANK`, `TALUS`, `FLOOR`, `TOWN_EARTH`) or named Palette sets.
fn lay_habitat(
    w: &mut [f32; engine::ground_paint::MAX_GROUND_LAYERS],
    layers: HabitatLayers,
    roles: Option<[usize; recipes::ROLES]>,
    kind: HabitatPaint,
    strength: f32,
) {
    let role = |slot: usize| roles.map(|r| r[slot]);
    let idx = match kind {
        HabitatPaint::MossHollow => layers.moss_hollow.or_else(|| role(recipes::BANK)),
        HabitatPaint::Mud => layers.mud.or_else(|| role(recipes::BANK)),
        HabitatPaint::TroddenEarth => role(recipes::TOWN_EARTH).or(layers.trodden),
        HabitatPaint::RiverStones => layers
            .river_stones
            .or(layers.gravel)
            .or_else(|| role(recipes::TALUS)),
        HabitatPaint::Gravel => layers.gravel.or_else(|| role(recipes::TALUS)),
        HabitatPaint::ForestLitter => layers
            .pine_litter
            .or_else(|| role(recipes::SCRUB))
            .or_else(|| role(recipes::FLOOR)),
        HabitatPaint::MeadowGlade => layers
            .clover_meadow
            .or(layers.turf)
            .or_else(|| role(recipes::FLOOR)),
        HabitatPaint::RedDust => layers
            .red_earth
            .or(layers.red_sand)
            .or_else(|| role(recipes::TOWN_EARTH)),
        HabitatPaint::RegionTalus => role(recipes::TALUS).or(layers.gravel),
        HabitatPaint::RegionBank => role(recipes::BANK).or(layers.trodden),
        HabitatPaint::RegionFloor => role(recipes::FLOOR).or(layers.turf),
    };
    let Some(idx) = idx else {
        return;
    };
    if idx >= w.len() {
        return;
    }
    let k = strength.clamp(0.0, 1.0);
    for v in w.iter_mut() {
        *v *= 1.0 - k;
    }
    w[idx] += k;
}

/// Lays a town's surfaces over the land's paint (roles turf, verge, soil,
/// field, road, bank, then the towns' earth and mud): cobbles and gravel as
/// road, trodden earth and ploughed land as earth, ruts as mud (each in `sets`), standing
/// grain as field.
/// The sets a town paints with: streets, trodden earth and ruts.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TownSets {
    /// Paved and gravel streets: a set without loose stones (the palette
    /// sees to it, `Palette::streets_without_stones`).
    street: usize,
    earth: usize,
    mud: usize,
}

impl TownSets {
    /// In the region's own sets where it has a recipe: its town street (its
    /// `town_street`, else its road's set without loose stones), and where it
    /// names a `town_earth`, that and its ruts (else grey earth and mud).
    fn of(roles: Option<[usize; recipes::ROLES]>) -> TownSets {
        let Some(r) = roles else {
            return TownSets {
                street: 4,
                earth: recipes::EARTH,
                mud: recipes::MUD,
            };
        };
        let own = r[recipes::TOWN_EARTH] != recipes::EARTH;
        TownSets {
            street: r[recipes::TOWN_STREET],
            earth: r[recipes::TOWN_EARTH],
            mud: if own { r[recipes::RUTS] } else { recipes::MUD },
        }
    }
}

fn lay_town(
    w: &mut [f32; engine::ground_paint::MAX_GROUND_LAYERS],
    t: &engine::settlement::ground::TownPaint,
    sets: TownSets,
) {
    let road = (t.paved + t.gravel).min(1.0);
    let earth = t.earth.min(1.0 - road);
    let mud = t.ruts.min(1.0 - road - earth);
    let field = t.grain.min(1.0 - road - earth - mud);
    let rest = (1.0 - road - earth - mud - field).max(0.0);
    for v in w.iter_mut() {
        *v *= rest;
    }
    w[sets.street] += road;
    w[3] += field;
    w[sets.earth] += earth;
    w[sets.mud] += mud;
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    noise::smoothstep(a, b, x)
}

impl Land {
    /// Rise per run of the ground at (x, z), over a metre each way.
    fn slope(&self, x: f32, z: f32) -> f32 {
        let dx = self.height(x + 1.0, z) - self.height(x - 1.0, z);
        let dz = self.height(x, z + 1.0) - self.height(x, z - 1.0);
        dx.hypot(dz) * 0.5
    }

    /// How much (x, z) is the foot of a dungeon site's wall: level floor
    /// with steep rock a few metres off (0 elsewhere, and by its gates).
    fn wall_foot(&self, x: f32, z: f32) -> f32 {
        if self.site_floor(x, z) <= 0.05 || self.slope(x, z) > 0.5 {
            return 0.0;
        }
        let Some(c) = self.continent.as_ref() else {
            return 0.0;
        };
        if c.dungeons.iter().any(|w| w.entrance_lane(x, z)) {
            return 0.0;
        }
        // Two rings, 3 and 6 m out: the foot reaches past the rock the
        // cliff face pushes out over the floor.
        let steep = (0..16)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let r = if i < 8 { 3.0 } else { 6.0 };
                self.slope(x + a.cos() * r, z + a.sin() * r)
            })
            .fold(0.0, f32::max);
        smoothstep(0.8, 1.6, steep)
    }

    // Scatter and all three grass channels start at the uncut height map.
    // Probe just beneath the roots so intact ground above a tunnel stays green.
    // The ground is drawn from voxels a metre apart, so it falls away that far
    // beside a cut: a stone on the rim of the Root Maw's yard hung over it.
    fn excavated(&self, x: f32, z: f32) -> bool {
        self.continent
            .as_ref()
            .is_some_and(|c| {
                c.dungeons_at(x, z).any(|w| beside_a_cut(w, x, z, |x, z| self.height(x, z)))
                    || c.cellars().is_some_and(|c| c.holds([x, self.height(x, z) - 0.3, z]))
            })
    }

    /// Under rock that hangs over the land (a tunnel's roof, an overhang):
    /// no rain and little light reach the ground, so no grass or flowers.
    fn under_rock(&self, x: f32, z: f32) -> bool {
        self.continent
            .as_ref()
            .is_some_and(|c| c.rock_at(x, z).is_some())
    }

    /// Under a bridge's deck: no grass, flowers or scatter (where the
    /// ground eases up to the road at the ends they would show through).
    fn under_deck(&self, x: f32, z: f32) -> bool {
        self.towns.as_ref().is_some_and(|t| t.on_span(x, z, 0.))
            || self
                .continent
                .as_ref()
                .is_some_and(|c| !self.in_patch(x, z) && c.under_deck(x, z))
    }

    /// How much of a dungeon site's trodden floor is at (x, z) (0 elsewhere).
    fn site_floor(&self, x: f32, z: f32) -> f32 {
        self.continent.as_ref().map_or(0.0, |c| {
            c.dungeons
                .iter()
                .map(|d| d.site_floor(x, z))
                .fold(0.0, f32::max)
        })
    }
}

impl Land {
    /// Hold what this returns while asking for the land at a point: a height
    /// worked out once on this thread is not worked out again.
    fn remember(&self) -> Option<height_memo::Scope<'_>> {
        self.heights.as_ref().map(Remembered::scope)
    }

    /// [`Self::height`] as the voxels draw it: what is laid on the ground
    /// stands on this ([`Continent::drawn_height`]).
    pub(crate) fn drawn_height(&self, x: f32, z: f32) -> f32 {
        let _kept = self.remember();
        match &self.continent {
            Some(c) => c.drawn_height(x, z),
            None => self.area.drawn_height(x, z),
        }
    }
}

fn surface_cut(w: &Warren, x: f32, h: f32, z: f32) -> bool {
    w.open([x, h - 0.3, z]) > 0.
}

/// Whether the ground at (x, z) is cut away, or drawn lower for a cut next to it.
fn beside_a_cut(w: &Warren, x: f32, z: f32, height: impl Fn(f32, f32) -> f32) -> bool {
    const BESIDE: [[f32; 2]; 4] = [[0.9, 0.], [-0.9, 0.], [0., 0.9], [0., -0.9]];
    let open = w.open([x, height(x, z) - 0.3, z]);
    // Metres to the nearest carved room or passage: far from any there is no
    // need to look on all sides.
    let near = open > -2.5;
    open > 0. || near && BESIDE.iter().any(|[a, b]| surface_cut(w, x + a, height(x + a, z + b), z + b))
}

impl WorldGenerator for Land {
    fn height(&self, x: f32, z: f32) -> f32 {
        let _kept = self.remember();
        match &self.continent {
            Some(c) => c.height(x, z),
            None => self.area.height(x, z),
        }
    }

    fn density(&self, p: Vec3, ground: f32) -> f32 {
        self.density_on_face(p, ground, ground)
    }

    /// The land stands at `face` (a cliff's blocks pushed out of the wall);
    /// rock in the air is measured from the ground itself, or a bed would
    /// climb over its wall's rim by as much as the face stands out.
    fn density_on_face(&self, p: Vec3, ground: f32, face: f32) -> f32 {
        let d = face - p.y;
        let d = self.window.as_ref().map_or(d, |w| w.add(p, d));
        // A district's jutting beds and roofed clefts stand over the land.
        let d = match self.continent.as_ref().and_then(|c| c.rock_at(p.x, p.z)) {
            Some((rock, rise)) => d.max(rock.solid(p.y - (ground - rise))),
            None => d,
        };
        let dungeons = self.continent.iter().flat_map(|c| c.dungeons_at(p.x, p.z));
        let d = dungeons.fold(d, |d, w| w.carve([p.x, p.y, p.z], d));
        let cellars = self.continent.as_ref().and_then(|c| c.cellars());
        cellars.map_or(d, |c| c.carve([p.x, p.y, p.z], d))
    }

    fn cliff_face(&self, x: f32, z: f32) -> Option<CliffFace> {
        let _kept = self.remember();
        let c = self.continent.as_ref()?;
        if self.in_patch(x, z) || quarried(c, x, z) {
            return None;
        }
        // A second voxel bulge would push through the planar limestone.
        if self.wall_rock.is_some()
            && c.groves.iter().any(|g| g.contains(x, z) && gorge::bank(g, x, z))
        {
            return None;
        }
        let spec = c
            .recipes
            .recipes
            .get(c.scatter_region(x, z))?
            .as_ref()?
            .cliffs?;
        let face = CliffFace::new(spec.amount)
            .beds(spec.bed_m)
            .depth(spec.depth_m)
            .joints(spec.joint_m)
            .rough(spec.rough_m)
            .seed(c.map.seed as u32);
        // The walls of a tunnel people cut are worked: pick marks, no
        // blocks standing out into the way. And in a natural one the
        // blocks of its two walls leave a walker's way between them.
        let face = match c.passage_room(x, z, 4.0) {
            Some((kind, half_m)) => {
                let face = face.depth(tunnel_floor::wall_depth(kind, half_m, spec.depth_m));
                if kind == solvane_areas::continent::PassageKind::Made { face.rough(0.08) } else { face }
            }
            None => face,
        };
        // Not on a road's bed, a site's floor or a lake's edge.
        // Rock only stands on steep ground, so a site's level floor needs no
        // test: its walls get rock right down to it.
        if c.road_at(x, z)
            .is_some_and(|rd| rd.distance < rd.width_m * 0.5 + 1.0)
        {
            return None;
        }
        if c.water_level(x, z)
            .is_some_and(|l| l > c.height(x, z) - 1.0)
        {
            return None;
        }
        // A projected cliff must not seal a walk-in mouth.
        if c.dungeons
            .iter()
            .any(|w| w.is_walk_in() && w.site_floor(x, z) > 0.)
        {
            return None;
        }
        // Clear of a dungeon's gates: rock pushed out would close a doorway.
        let near_gate = c.dungeons.iter().filter(|w| w.covers(x, z)).any(|w| {
            w.file()
                .gates
                .iter()
                .any(|g| (g.outside.at[0] - x).hypot(g.outside.at[2] - z) < 10.0)
        });
        if near_gate {
            return None;
        }
        if self
            .pockets
            .as_ref()
            .is_some_and(|p| p.suppress_cliffs(x, z))
            || self
                .habitat_pockets
                .as_ref()
                .is_some_and(|hp| hp.suppress_cliffs(x, z))
        {
            return None;
        }
        Some(face)
    }

    /// Under a tunnel's roof or a natural bridge the sky is shut out, as
    /// in a cave: no sun, no sky light (and the belt lantern lights itself).
    fn land_top(&self, x: f32, z: f32) -> f32 {
        let _kept = self.remember();
        let ground = self.height(x, z);
        self.continent
            .as_ref()
            .and_then(|c| c.roof_top(x, z))
            .map_or(ground, |roof| roof.max(ground))
    }

    fn solid_above(&self, min: Vec2, max: Vec2) -> Option<f32> {
        let window = self.window.as_ref().and_then(|w| w.peak(min, max));
        let rock = self
            .continent
            .as_ref()
            .and_then(|c| c.rock_peak([min.x, min.y], [max.x, max.y]));
        match (window, rock) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        }
    }

    fn carved_below(&self, min: Vec2, max: Vec2) -> Option<f32> {
        let c = self.continent.as_ref()?;
        let (min, max) = ([min.x, min.y], [max.x, max.y]);
        (c.dungeons.iter().filter_map(|w| w.carved_below(min, max)))
            .chain(c.cellars().and_then(|c| c.carved_below(min, max)))
            .chain(c.holds.iter().filter_map(|h| h.floor_within(min, max)))
            .reduce(f32::min)
    }

    fn far_foliage(&self, x: f32, z: f32, height: f32, _green: f32) -> Option<engine::stream::FarFoliage> {
        let _kept = self.remember();
        self.distant_cover(x, z, height)
    }

    fn low_cover(&self, x: f32, z: f32, height: f32, _green: f32) -> Option<engine::stream::FarFoliage> {
        let _kept = self.remember();
        self.low_plants(false, x, z, height)
    }

    fn ground_cover(&self, x: f32, z: f32) -> Option<GroundCover> {
        let _kept = self.remember();
        let green = match &self.continent {
            Some(c) if !self.in_patch(x, z) => c.look_at(x, z).0,
            _ => self.area.cover(x, z).green,
        };
        let town = self.town_paint(x, z).map_or(1.0, |t| t.green);
        let site = if self.excavated(x, z) || self.under_deck(x, z) || self.estate_roofed(x, z) || self.under_rock(x, z) {
            0.
        } else {
            1. - self.site_floor(x, z)
        };
        let camp = 1.0 - self.camp_worn(x, z);
        let pocket = self.pockets.as_ref().map_or(1.0, |p| p.grass_factor(x, z));
        let hab = self
            .habitat_pockets
            .as_ref()
            .map_or(1.0, |hp| hp.grass_factor(x, z));
        let soil = match &self.continent {
            Some(c) if !self.in_patch(x, z) => c.soil_at(x, z),
            _ => 0.0,
        };
        Some(GroundCover {
            green: (green * town * site * camp * pocket * hab * (1. - self.built_paving(x, z)) * self.unburnt(x, z))
                .clamp(0.0, 1.0),
            snow_line: 1.0e4,
            soil,
        })
    }

    fn grain(&self, x: f32, z: f32) -> f32 {
        let _kept = self.remember();
        if self.excavated(x, z) || self.under_deck(x, z) || self.estate_roofed(x, z) || self.under_rock(x, z) {
            return 0.;
        }
        let own = match &self.continent {
            Some(c) if !self.in_patch(x, z) => {
                if self.towns.as_ref().is_some_and(|t| t.farmed(x, z)) {
                    0.0
                } else {
                    c.grain_at(x, z)
                }
            }
            _ => self.area.grain(x, z),
        };
        let pocket = self.pockets.as_ref().map_or(1.0, |p| p.grass_factor(x, z));
        let hab = self
            .habitat_pockets
            .as_ref()
            .map_or(1.0, |hp| hp.grass_factor(x, z).min(1.0));
        own.max(self.town_paint(x, z).map_or(0.0, |t| t.grain))
            * (1.0 - self.camp_worn(x, z))
            * pocket
            * hab
            * self.unburnt(x, z)
    }

    fn wild(&self, x: f32, z: f32) -> f32 {
        let _kept = self.remember();
        if self.excavated(x, z) || self.under_deck(x, z) || self.estate_roofed(x, z) || self.under_rock(x, z) {
            return 0.;
        }
        let own = match &self.continent {
            Some(c) if !self.in_patch(x, z) => c.look_at(x, z).2,
            _ => self.area.wild(x, z),
        };
        let own = own * (1.0 - self.site_floor(x, z));
        let wild = match self.town_paint(x, z) {
            // Hay meadows and fallow stand tall; the town's surfaces and
            // mown greens do not.
            Some(t) => (own * t.green).max(t.wild),
            None => own,
        };
        let pocket = self.pockets.as_ref().map_or(1.0, |p| p.wild_factor(x, z));
        let hab = self
            .habitat_pockets
            .as_ref()
            .map_or(1.0, |hp| hp.wild_factor(x, z));
        (wild * (1.0 - self.camp_worn(x, z)) * pocket * hab * (1. - self.built_paving(x, z)) * self.unburnt(x, z))
            .clamp(0.0, 1.0)
    }

    fn paint(&self, x: f32, z: f32) -> [f32; engine::ground_paint::MAX_GROUND_LAYERS] {
        let _kept = self.remember();
        let mut w = match &self.continent {
            Some(c) if !self.in_patch(x, z) => {
                let mut open = c.paint(x, z, &self.roles);
                let t = smoothstep(0.0, PAINT_EASE_M, c.outside_patch(x, z));
                if t < 1.0 {
                    let own = self.area.paint(x, z);
                    for (i, v) in open.iter_mut().enumerate() {
                        *v *= t;
                        if i < own.len() {
                            *v += own[i] * (1.0 - t);
                        }
                    }
                }
                open
            }
            _ => {
                let own = self.area.paint(x, z);
                let mut p = [0.0; recipes::MAX_SETS];
                p[..own.len()].copy_from_slice(&own);
                p
            }
        };
        let region_roles = self
            .continent
            .as_ref()
            .filter(|_| !self.in_patch(x, z))
            .and_then(|c| self.roles.get(c.region_index(x, z)).copied().flatten());
        if let (
            Some(c),
            Some(roles),
            Some(HabitatLayers {
                reef_rock: Some(rock),
                gravel: Some(gravel),
                ..
            }),
        ) = (&self.continent, region_roles, self.habitat_layers)
        {
            let beach = roles[recipes::BEACH];
            if w[beach] > 0. && c.coast_distance(x, z) < 0. && c.coral(x, z).is_none() {
                let depth = c.map.frame.sea_level_m - c.height(x, z);
                let bright = w;
                sea_sediment(&mut w, beach, [gravel, rock], depth, x, z);
                // A lagoon keeps its bright sand.
                if let Some(s) = c.shoal(x, z) {
                    w.iter_mut().zip(bright).for_each(|(w, own)| *w += (own - *w) * s.share);
                }
                if let Some(k) = c.kelp(x, z) {
                    broken_floor(&mut w, [beach, gravel, rock], [k.share, k.aisle], x, z);
                }
                if let Some(v) = c.vale(x, z) {
                    broken_floor(&mut w, [beach, gravel, rock], [v.share, v.path], x, z);
                }
            }
            if let Some(v) = c.trough(x, z) {
                whale_valley(&mut w, beach, &v, x, z);
            }
        }
        if let Some(t) = self.town_paint(x, z) {
            // A town's streets in its region's own road set where it has one.
            lay_town(&mut w, &t, TownSets::of(region_roles));
        }
        // A starter quarry exposes bedrock even in paved or farmed country.
        // Leave the existing palette alone on the uncut ground beyond it.
        if let Some(roles) = region_roles.filter(|_| {
            self.continent
                .as_ref()
                .is_some_and(|c| c.dungeons.iter().any(|d| d.hollow_exclusion(x, z)))
        }) {
            let steep = smoothstep(0.35, 0.95, self.slope(x, z));
            for v in &mut w {
                *v *= 1. - steep;
            }
            w[roles[recipes::CLIFF]] += steep;
        }
        // A dungeon's yard and gorge: trodden earth, mud in the hollows;
        // its walls keep their rock down to the floor.
        let site = self.site_floor(x, z);
        let site = if site > 0.0 {
            site * (1.0 - smoothstep(0.7, 1.4, self.slope(x, z)))
        } else {
            site
        };
        if site > 0.0 {
            let mud = (0.5 + 0.5 * noise::fbm2(91, x * 0.12, z * 0.12, 2)).clamp(0.0, 0.6);
            self.trodden(region_roles, x, z).lay(&mut w, [x, z], site, mud);
        }
        for q in &self.quarries {
            q.lay(&mut w, x, z, self.slope(x, z));
        }
        let (worn, mud) = self.camp_wear(x, z);
        if worn > 0.0 {
            self.trodden(region_roles, x, z).lay(&mut w, [x, z], worn, mud);
        }
        // A bog camp's reed beds stand in sodden mud.
        let bed = self.camps.as_ref().map_or(0.0, |c| c.bed(x, z)) * 0.8;
        if bed > 0.0 {
            for v in w.iter_mut() {
                *v *= 1.0 - bed;
            }
            w[recipes::MUD] += bed;
        }
        if let (Some(layers), Some((kind, strength))) = (
            self.habitat_layers,
            self.habitat_pockets
                .as_ref()
                .and_then(|hp| hp.paint_at(x, z)),
        ) {
            lay_habitat(&mut w, layers, region_roles, kind, strength);
        }
        if let (Some(layers), Some((kind, strength))) = (
            self.pocket_layers,
            self.pocket_paint(x, z),
        ) {
            lay_pocket(&mut w, layers.in_region(region_roles, self.trodden(region_roles, x, z)), kind, strength, x, z);
        }
        // Round a fallen star the ground is burnt and torn up.
        let burnt = 1. - self.unburnt(x, z);
        if let Some(layers) = self.pocket_layers.filter(|_| burnt > 0.) {
            lay_pocket(&mut w, layers, PocketPaint::Scorched, burnt, x, z);
        }
        let paved = self.built_paving(x, z);
        if paved > 0. {
            for v in &mut w {
                *v *= 1. - paved;
            }
            w[TownSets::of(region_roles).street] += paved;
        }
        if self.cut_rock.strewn(&w) && self.excavated(x, z) {
            self.cut_rock.lay(&mut w, [x, self.height(x, z), z], self.slope(x, z));
        }
        w
    }

    fn has_water(&self) -> bool {
        self.continent.is_some()
    }

    fn sea(&self) -> Option<engine::water::Sea> {
        self.continent.as_ref().map(|c| {
            engine::water::Sea::calm(c.map.frame.sea_level_m)
                .with_swell(engine::water::Swell {
                    height: 0.5,
                    period: 7.0,
                    direction_deg: 250.0,
                })
                .with_surf(engine::water::Surf {
                    height: 0.85,
                    period: 7.0,
                })
        })
    }

    fn water_level(&self, x: f32, z: f32) -> Option<f32> {
        let _kept = self.remember();
        // The town owns its stepped pools. The stream window would join
        // neighbouring pools across the vertical faces of the falls.
        if self.continent.as_ref().is_some_and(|c| c.groves.iter().any(|g| g.water(x, z).is_some())) {
            return None;
        }
        // (A dungeon's pools are still water drawn by `spawn_dungeon`: the
        // water window would pour them down its tunnels.)
        self.continent
            .as_ref()
            .and_then(|c| c.water_level(x, z))
            .or_else(|| self.pockets.as_ref().and_then(|p| p.water_level(x, z)))
            .or_else(|| {
                self.habitat_pockets
                    .as_ref()
                    .and_then(|hp| hp.water_level(x, z))
            })
    }

    fn water_width(&self, x: f32, z: f32) -> f32 {
        let river = self.continent.as_ref().and_then(|c| c.river_at(x, z));
        river.filter(|r| r.brook).map_or(f32::INFINITY, |r| r.width_m)
    }

    fn perennial_channel(&self, x: f32, z: f32, level: f32) -> bool {
        self.continent
            .as_ref()
            .is_some_and(|c| c.perennial_channel(x, z, level))
    }

    fn water_sources(&self, min: Vec2, max: Vec2) -> Vec<engine::water::WaterSource> {
        let Some(c) = &self.continent else {
            return vec![];
        };
        river_sources(c, min, max)
    }

    fn populate(&self, tile: &mut Tile) -> EngineResult<()> {
        let _kept = self.remember();
        self.populate_patch(tile)?;
        if let Some(window) = &self.window {
            window.dress(self, tile);
        }
        if let Some(c) = &self.continent {
            self.populate_open(c, tile)?;
            seabed::stream(self, c, tile)?;
            strand::stream(self, c, tile, &|x, z| {
                !(self.building_clear(x, z)
                    || self.pocket_clear(x, z)
                    || self.habitat_clear(x, z)
                    || self.built_paving(x, z) > 0.
                    || self.under_deck(x, z)
                    || self.monuments.iter().any(|m| solvane_base::flat::dist(m.middle, [x, z]) < 8.))
            });
            streams::stream(self, c, tile, &|x, z| {
                !(self.building_clear(x, z)
                    || self.pocket_clear(x, z)
                    || self.habitat_clear(x, z)
                    || self.built_paving(x, z) > 0.)
            });
            outcrops::stream(c, tile, &self.roles, &self.rock_layers, |x, z| {
                seabed::own_rock_near(c, x, z)
                    || self.building_clear(x, z)
                    || self.pocket_clear(x, z)
                    || self.habitat_clear(x, z)
                    || self.built_paving(x, z) > 0.
                    || self.under_deck(x, z)
            })?;
            ledge_slabs::stream(c, tile, &self.roles, &self.rock_layers, |x, z| {
                seabed::own_rock_near(c, x, z)
                    || self.building_clear(x, z)
                    || self.pocket_clear(x, z)
                    || self.habitat_clear(x, z)
                    || self.built_paving(x, z) > 0.
                    || self.under_deck(x, z)
            })?;
            scarps::stream(c, tile, &self.roles, &self.rock_layers, |x, z| {
                seabed::own_rock_near(c, x, z)
                    || self.building_clear(x, z)
                    || self.pocket_clear(x, z)
                    || self.habitat_clear(x, z)
            })?;
            tunnel_mouths::stream(c, tile, &self.looks)?;
            old_roads::stream(self, c, tile)?;
            if let Some(stone) = self.wall_rock.as_deref() {
                for grove in &c.groves {
                    gorge::stream(grove, tile, stone, &self.models)?;
                }
            }
            self.populate_camp_beds(c, tile);
        }
        Ok(())
    }

}

fn river_sources(c: &Continent, min: Vec2, max: Vec2) -> Vec<engine::water::WaterSource> {
    c.springs([min.x, min.y], [max.x, max.y])
        .into_iter()
        .map(|s| engine::water::WaterSource {
            position: Vec3::new(s.at[0], s.level, s.at[1]),
            rate: s.flow,
        })
        .collect()
}

/// A bridge's parts and the point that decides which tile spawns it.
pub type BridgeParts = ([f32; 2], Vec<(Mesh, Place)>);

/// Deck thickness under its top, m.
const DECK_DEPTH_M: f32 = 0.8;
/// A stone bridge at every bridge the land makes ([`Continent::bridges`]):
/// the deck follows the road from bank to bank (its ends are the road, so
/// they rest on the ground by construction, `every_bridge_rests_on_its_banks`
/// checks it; the land lies [`solvane_areas::bridges::UNDER_DECK_M`] below
/// the deck under it, so the two never z-fight), with parapets, a stone abutment under each end filling the
/// bank down into the ground, and piers in the water. Each part is its own
/// convex piece, so the body made from its hull is exact: walkers stand on
/// the deck, not on a hull over the parapets.
pub fn bridges(c: &Continent, looks: &Looks) -> EngineResult<Vec<BridgeParts>> {
    let stone = rgb(176, 166, 148);
    let mut out = vec![];
    for b in &c.bridges {
        let mut parts = vec![];
        let w = b.width_m;
        let n = b.deck.len();
        // Deck and parapets, one run per stretch of road.
        for k in 1..n {
            let (p0, p1) = (b.deck[k - 1], b.deck[k]);
            let l = flat::dist(p1, p0);
            if l < 0.05 {
                continue;
            }
            let yaw = flat::yaw_to(p0, p1);
            let rise = p1[1] - p0[1];
            let z0 = if k == 1 { -DECK_OVERRUN_M } else { -0.2 };
            let z1 = if k == n - 1 {
                l + DECK_OVERRUN_M
            } else {
                l + 0.2
            };
            let top = |z: f32| rise * z / l;
            let place = Place::new(p0[0], p0[1], p0[2]).with_yaw_deg(yaw);
            let mut deck = Mesh::new();
            sloped_block(
                &mut deck,
                [-w * 0.5, w * 0.5],
                [z0, z1],
                [top(z0), top(z1)],
                DECK_DEPTH_M,
                0.0,
                stone,
            )?;
            parts.push((looks.finish(deck, "ashlar")?, place));
            for side in [-1.0f32, 1.0] {
                let x = side * (w * 0.5 - 0.2);
                let mut wall = Mesh::new();
                sloped_block(
                    &mut wall,
                    [x - 0.2, x + 0.2],
                    [z0, z1],
                    [top(z0), top(z1)],
                    0.0,
                    0.75,
                    stone,
                )?;
                parts.push((looks.finish(wall, "ashlar")?, place));
            }
        }
        let length = b.length();
        let water_edge = c.rivers[b.river].width_m * 0.5;
        // Abutments: from each end in to the water's edge, under the deck,
        // down past the lowest ground under them.
        let wet = |d: f32| {
            let p = b.deck_at(d);
            c.river_at(p[0], p[2])
                .is_some_and(|r| r.river == b.river && r.distance < water_edge)
        };
        let mut dry = [0.0f32, length];
        for (e, dir) in [(0usize, 1.0f32), (1, -1.0)] {
            let mut d = dry[e];
            while (0.0..=length).contains(&d) && !wet(d) {
                d += dir * 0.5;
            }
            dry[e] = d.clamp(0.0, length);
        }
        for (from, to) in [(-DECK_OVERRUN_M, dry[0]), (dry[1], length + DECK_OVERRUN_M)] {
            if to - from < 0.5 {
                continue;
            }
            let (a, e) = (b.deck_at(from.max(0.0)), b.deck_at(to.min(length)));
            let l = flat::dist(e, a).max(0.5);
            let yaw = flat::yaw_to(a, e);
            let mut low = f32::MAX;
            for i in 0..=8 {
                let p = b.deck_at(from + (to - from) * i as f32 / 8.0);
                for side in [-0.5f32, 0.5] {
                    let [sin, cos] = flat::toward(yaw);
                    let (sx, sz) = (cos, -sin);
                    low = low.min(c.height(p[0] + sx * side * w, p[2] + sz * side * w));
                }
            }
            let place = Place::new(a[0], a[1], a[2]).with_yaw_deg(yaw);
            let tops = [-DECK_DEPTH_M + 0.3, e[1] - a[1] - DECK_DEPTH_M + 0.3];
            let depth = (a[1].max(e[1]) - low + 1.0).max(1.5);
            let mut m = Mesh::new();
            sloped_block(
                &mut m,
                [-w * 0.5 - 0.4, w * 0.5 + 0.4],
                [0.0, l],
                tops,
                depth,
                0.0,
                stone,
            )?;
            parts.push((looks.finish(m, "ashlar")?, place));
        }
        let wet_len = dry[1] - dry[0];
        // A named bridge of arches (the Three-Arches Toll Bridge): cut-stone
        // arches spring from piers in the river, the spandrels up to the deck.
        if let Some(n) = b.name.as_deref().and_then(arch_count) {
            arched_spans(&mut parts, b, looks, dry, n)?;
            let mid = b.deck_at(length * 0.5);
            out.push(([mid[0], mid[2]], parts));
            continue;
        }
        // Piers in the water, evenly, no span longer than 12 m.
        let piers = (wet_len / 12.0).ceil() as i32 - 1;
        for i in 1..=piers {
            let d = dry[0] + wet_len * i as f32 / (piers + 1) as f32;
            let p = b.deck_at(d);
            let q = b.deck_at((d + 0.5).min(length));
            let yaw = flat::yaw_to(p, q);
            let h = p[1] - DECK_DEPTH_M + 0.2 - (b.bed - 0.6);
            let mut m = Mesh::new();
            m.add_box((0.0, -h * 0.5, 0.0), (w * 0.9, h, 1.6), stone)?;
            let place = Place::new(p[0], p[1] - DECK_DEPTH_M + 0.2, p[2]).with_yaw_deg(yaw);
            parts.push((looks.finish(m, "ashlar")?, place));
        }
        let mid = b.deck_at(length * 0.5);
        out.push(([mid[0], mid[2]], parts));
    }
    Ok(out)
}

/// How many arches a named bridge has ("Three-Arches ..."), if it is one.
fn arch_count(name: &str) -> Option<usize> {
    name.starts_with("Three-Arches").then_some(3)
}

/// The arches of a bridge of `n` arches over its wet stretch `dry` (arc
/// lengths along the deck): piers from below the bed to the springing a
/// little under the water, and a masonry arch per span up to the deck.
fn arched_spans(
    parts: &mut Vec<(Mesh, Place)>,
    b: &solvane_areas::bridges::Bridge,
    looks: &Looks,
    dry: [f32; 2],
    n: usize,
) -> EngineResult<()> {
    let w = b.width_m + 0.8;
    let pier = 2.6;
    // The arches stand a pier's width into each bank, so the end piers sit
    // on the shore.
    let (a0, a1) = (dry[0] - pier * 0.5, dry[1] + pier * 0.5);
    let span = (a1 - a0) / n as f32;
    let m = Masonry {
        course: [0.38, 0.52],
        block: [0.6, 1.2],
        missing: 0.003,
        ..Masonry::default()
    };
    let along = |d: f32| {
        let p = b.deck_at(d);
        let q = b.deck_at(d + 0.5);
        let yaw = flat::yaw_to(p, q);
        (p, yaw)
    };
    for i in 0..n {
        let mid = a0 + span * (i as f32 + 0.5);
        let (p, yaw) = along(mid);
        let top = p[1] - DECK_DEPTH_M + 0.25;
        let open = span - pier;
        // A round arch springs from its piers at the water, or below it when
        // the deck is low for the span (the springing then stands in the
        // river, as on old bridges), never below the bed.
        let spring = (b.water - 0.8).min(top - open * 0.5 - 0.6);
        if spring < b.bed + 0.5 {
            return Err(EngineError::InvalidValue(format!(
                "{}: deck {top:.1} m too low over the bed ({:.1} m) for {n} arches of {open:.1} m",
                b.name.as_deref().unwrap_or("bridge"),
                b.bed
            )));
        }
        let h = top - spring;
        let arch = masonry_arch(Vec3::new(open + 0.02, h, w), &m, 700 + i as u32)?;
        let place = Place::new(p[0], spring, p[2]).with_yaw_deg(yaw - 90.0);
        parts.push((looks.finish(arch, "concord_block")?, place));
    }
    // Piers between and at the ends of the arches, from under the bed.
    for i in 0..=n {
        let d = a0 + span * i as f32;
        let (p, yaw) = along(d.clamp(0.0, b.length()));
        let foot = b.bed - 0.8;
        let top = p[1] - DECK_DEPTH_M + 0.25;
        let pm = masonry_box(Vec3::new(pier, top - foot, w), &m, 720 + i as u32)?;
        let place = Place::new(p[0], foot, p[2]).with_yaw_deg(yaw - 90.0);
        parts.push((looks.finish(pm, "concord_block")?, place));
    }
    Ok(())
}

/// A block whose top slopes along +Z: across `x`, along `z`, top at
/// `top[0]` and `top[1]` at the two ends (local heights), reaching `below`
/// under the top and `above` over it. Planar faces, convex.
fn sloped_block(
    m: &mut Mesh,
    x: [f32; 2],
    z: [f32; 2],
    top: [f32; 2],
    below: f32,
    above: f32,
    color: Color,
) -> EngineResult<()> {
    let y = |k: usize, up: bool| if up { top[k] + above } else { top[k] - below };
    // Same corner order and faces as `Mesh::add_box`.
    let corners = [
        Vec3::new(x[0], y(0, false), z[0]),
        Vec3::new(x[1], y(0, false), z[0]),
        Vec3::new(x[1], y(0, true), z[0]),
        Vec3::new(x[0], y(0, true), z[0]),
        Vec3::new(x[0], y(1, false), z[1]),
        Vec3::new(x[1], y(1, false), z[1]),
        Vec3::new(x[1], y(1, true), z[1]),
        Vec3::new(x[0], y(1, true), z[1]),
    ];
    let mut ids = vec![];
    for c in corners {
        let id = m.add_point(c)?;
        m.set_point_color(id, color)?;
        ids.push(id);
    }
    for f in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [3, 7, 6, 2],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
    ] {
        m.add_quad(ids[f[0]], ids[f[1]], ids[f[2]], ids[f[3]])?;
    }
    Ok(())
}

/// Puts the area's pieces into the world one group at a time (a landmark, a
/// hand-placed set, a POI, or the field walls of one 128 m square): merged
/// meshes per material (so each texture is held once per group), masonry,
/// walls, and the trees and rocks placed as LOD instances at the end.
pub struct PieceSpawner {
    /// The pieces of each group (a landmark, a hand spot, a POI, a square of field walls).
    groups: Vec<Vec<Piece>>,
    next: usize,
    model_places: BTreeMap<LodId, Vec<Place>>,
    walls: BTreeMap<String, WallSet>,
    meshes: usize,
    /// What stops walkers at the placed trees and rocks.
    solids: Vec<Solid>,
    hulls: Vec<(Solid, SolidHull, Place)>,
}

impl PieceSpawner {
    pub fn new(area: &Area) -> PieceSpawner {
        let mut groups: Vec<Vec<Piece>> = vec![];
        for p in area
            .landmark_pieces
            .values()
            .chain(area.hand_pieces.values())
        {
            groups.push(p.clone());
        }
        for p in &area.pois {
            groups.push(p.pieces.clone());
        }
        // Field walls and hedgerows: one group per 128 m square, so each merged
        // mesh stays small enough to cull.
        let mut tiles: BTreeMap<(i32, i32), Vec<Piece>> = BTreeMap::new();
        for p in &area.bounds {
            tiles
                .entry((
                    (p.pos[0] / 128.0).floor() as i32,
                    (p.pos[2] / 128.0).floor() as i32,
                ))
                .or_default()
                .push(p.clone());
        }
        groups.extend(tiles.into_values());
        PieceSpawner {
            groups,
            next: 0,
            model_places: BTreeMap::new(),
            walls: BTreeMap::new(),
            meshes: 0,
            solids: Vec::new(),
            hulls: Vec::new(),
        }
    }

    pub fn done(&self) -> bool {
        self.next >= self.groups.len()
    }

    pub fn progress(&self) -> f32 {
        if self.groups.is_empty() {
            1.0
        } else {
            self.next as f32 / self.groups.len() as f32
        }
    }

    /// The next group.
    pub fn step(
        &mut self,
        world: &mut World,
        area: &Area,
        models: &Models,
        looks: &Looks,
        solid: bool,
    ) -> EngineResult<()> {
        let gi = self.next;
        self.next += 1;
        let pieces = &self.groups[gi];
        let Some(first) = pieces.first() else {
            return Ok(());
        };
        let origin = Vec3::from(first.pos);
        let mut by_material: BTreeMap<String, Mesh> = BTreeMap::new();
        for (k, p) in pieces.iter().enumerate() {
            let def = &area.parts.parts[&p.part];
            let size = Vec3::from(def.size);
            if matches!(def.shape, PartShape::Tree | PartShape::Rock) {
                if let Some(model) = models.pick(area, &p.part, (gi * 31 + k) as u64) {
                    let size = if def.shape == PartShape::Tree {
                        Vec3::ONE
                    } else {
                        size
                    };
                    let place = model_place(p, size);
                    self.model_places.entry(model).or_default().push(place);
                    if solid {
                        let solids = models.solids(model, &place);
                        match models.footing.get(&model) {
                            Some(Footing::Rock { hull, .. }) => {
                                self.hulls.extend(solids.into_iter().map(|s| (s, hull.clone(), place)));
                            }
                            _ => self.solids.extend(solids),
                        }
                    }
                }
                continue;
            }
            let material = def.material.clone().unwrap_or_else(|| "limestone".into());
            if def.shape == PartShape::Wall {
                if !self.walls.contains_key(&p.part) {
                    self.walls.insert(
                        p.part.clone(),
                        WallSet::build(world, area, looks, def, &material)?,
                    );
                }
                let (model, place) = self.walls[&p.part].place(p, size, (gi * 31 + k) as u64);
                self.model_places.entry(model).or_default().push(place);
                if solid {
                    let s = Vec3::from(p.scale) * size;
                    let mid = Vec3::from(p.pos) + Vec3::Y * s.y * 0.5;
                    world.add_collider_box(
                        Place::new(mid.x, mid.y, mid.z).with_yaw_deg(p.yaw_deg),
                        s * Vec3::new(0.5, 0.5, 0.42),
                    )?;
                }
                continue;
            }
            if let Some(look) = def.masonry.as_deref().filter(|_| p.roll_deg.abs() <= 45.0) {
                spawn_masonry(
                    world,
                    area,
                    looks,
                    p,
                    def,
                    look,
                    &material,
                    (gi * 131 + k) as u32,
                    solid,
                )?;
                self.meshes += 1;
                continue;
            }
            let mesh = by_material.entry(material).or_default();
            let color = rgb(235, 232, 226);
            match def.shape {
                PartShape::Box => {
                    let (m, s) = piece_matrix(p, size, origin);
                    add_box(mesh, &m, s, color)?;
                }
                PartShape::Cylinder => {
                    let (m, s) = piece_matrix(p, size, origin);
                    add_cylinder(mesh, &m, s, color)?;
                }
                PartShape::Arch => {
                    let (m, s) = piece_matrix(p, size, origin);
                    add_arch(mesh, &m, s, color)?;
                }
                PartShape::Tree | PartShape::Rock | PartShape::Wall => {}
            }
        }
        for (material, mesh) in by_material {
            if mesh.face_count() == 0 {
                continue;
            }
            let mut mesh = looks.finish(mesh, &material)?;
            if let Some(&[moss, lichen, stains]) = area.parts.age.get(&material) {
                mesh.set_growth(Growth {
                    moss,
                    lichen,
                    stains,
                })?;
            }
            let id = world.spawn(mesh);
            world.set_place(id, Place::new(origin.x, origin.y, origin.z))?;
            if solid {
                world.add_body(id, Body::fixed().shape(BodyShape::Mesh))?;
            }
            self.meshes += 1;
        }
        Ok(())
    }

    /// Places the trees, rocks and wall stretches; returns the merged meshes made.
    /// The wall sections of `part` (built now if no piece used them yet),
    /// with the part's size; `None` if the part is not a wall.
    pub fn wall_set(
        &mut self,
        world: &mut World,
        area: &Area,
        looks: &Looks,
        part: &str,
    ) -> EngineResult<Option<(WallSet, Vec3)>> {
        let Some(def) = area.parts.parts.get(part) else {
            return Ok(None);
        };
        if def.shape != PartShape::Wall {
            return Ok(None);
        }
        if !self.walls.contains_key(part) {
            let material = def.material.clone().unwrap_or_else(|| "limestone".into());
            self.walls.insert(
                part.into(),
                WallSet::build(world, area, looks, def, &material)?,
            );
        }
        Ok(Some((self.walls[part].clone(), Vec3::from(def.size))))
    }

    pub fn finish(&mut self, world: &mut World) -> EngineResult<usize> {
        for (model, places) in std::mem::take(&mut self.model_places) {
            world.set_lod_places(model, &places)?;
        }
        // The placed trees and rocks stop walkers, like the scattered ones.
        let solids = std::mem::take(&mut self.solids);
        if !solids.is_empty() {
            world.add_solids(solids)?;
        }
        let hulls = std::mem::take(&mut self.hulls);
        if !hulls.is_empty() {
            world.add_hulls(hulls)?;
        }
        Ok(self.meshes)
    }
}

/// Distance (m) out to which masonry is drawn block by block.
const MASONRY_NEAR_M: f32 = 140.0;

/// A piece built of cut blocks near by (Engine masonry) and as its plain
/// textured shape from afar, as one LOD entity at the piece's foot.
#[allow(clippy::too_many_arguments)]
fn spawn_masonry(
    world: &mut World,
    area: &Area,
    looks: &Looks,
    p: &Piece,
    def: &PartDef,
    look: &str,
    material: &str,
    seed: u32,
    solid: bool,
) -> EngineResult<()> {
    let s = Vec3::from(p.scale) * Vec3::from(def.size);
    // Few holes: from afar a missing block reads as a dark window.
    let spec = Masonry {
        missing: 0.004,
        ruin: def.ruin.unwrap_or(0.0).clamp(0.0, 1.0),
        ..Masonry::default()
    };
    let near = match def.shape {
        PartShape::Arch => masonry_arch(s, &spec, seed)?,
        _ => masonry_box(s, &spec, seed)?,
    };
    let mut far = Mesh::new();
    let color = rgb(235, 232, 226);
    match def.shape {
        PartShape::Arch => add_arch(&mut far, &Mat4::IDENTITY, s, color)?,
        _ => add_box(&mut far, &Mat4::IDENTITY, s, color)?,
    }
    let age = area
        .parts
        .age
        .get(material)
        .map(|&[moss, lichen, stains]| Growth {
            moss,
            lichen,
            stains,
        });
    let ledge = match (def.shape, def.ledge) {
        (PartShape::Box, Some(cover)) if cover > 0.0 => {
            masonry_ledge(&near, s, cover, def.ledge_depth, seed)
        }
        _ => None,
    };
    let mut near = looks.finish(near, look)?;
    let mut far = looks.finish(far, material)?;
    if let Some(g) = age {
        near.set_growth(g)?;
        far.set_growth(g)?;
    }
    let mut place = Place::new(p.pos[0], p.pos[1], p.pos[2])
        .with_yaw_deg(p.yaw_deg)
        .with_pitch_deg(p.pitch_deg)
        .with_roll_deg(p.roll_deg);
    if let Some([r, g, b]) = def.tint {
        place = place.with_tint(rgb(r, g, b));
    }
    world.spawn_lod_at(
        vec![
            LodLevel::new(near, MASONRY_NEAR_M),
            LodLevel::new(far, 5000.0),
        ],
        &[place],
    )?;
    if let Some([climb, hang]) = def.ivy {
        if let Some(ivy) = masonry_ivy(def.shape, s, climb, hang, seed) {
            let bare = Place::new(p.pos[0], p.pos[1], p.pos[2])
                .with_yaw_deg(p.yaw_deg)
                .with_pitch_deg(p.pitch_deg)
                .with_roll_deg(p.roll_deg);
            world.spawn_lod_at(ivy.lod_levels(), &[bare])?;
        }
    }
    if let Some(ledge) = ledge {
        world.spawn_lod_at(ledge.lod_levels(), &[bare_place(p)])?;
    }
    if solid && def.shape == PartShape::Box {
        let mid = Mat4::from_rotation_y(p.yaw_deg.to_radians())
            * Mat4::from_rotation_x(p.pitch_deg.to_radians());
        let up = mid.transform_vector3(Vec3::Y * s.y * 0.5);
        let at = Vec3::from(p.pos) + up;
        world.add_collider_box(
            Place::new(at.x, at.y, at.z)
                .with_yaw_deg(p.yaw_deg)
                .with_pitch_deg(p.pitch_deg)
                .with_roll_deg(p.roll_deg),
            s * 0.5,
        )?;
    }
    Ok(())
}

fn bare_place(p: &Piece) -> Place {
    Place::new(p.pos[0], p.pos[1], p.pos[2])
        .with_yaw_deg(p.yaw_deg)
        .with_pitch_deg(p.pitch_deg)
        .with_roll_deg(p.roll_deg)
}

/// Moss over the lips and grass along the top edges of a masonry box of
/// size `s` (its own frame: foot at y = 0, centred), rooted on its stone
/// `near` so nothing stands over a fallen block. `depth`: how far the top
/// runs back from each lip (an impost ledge round its pier); none: the
/// whole top is open and only the two long edges grow.
pub(crate) fn masonry_ledge(
    near: &Mesh,
    s: Vec3,
    cover: f32,
    depth: Option<f32>,
    seed: u32,
) -> Option<LedgeModel> {
    let (hw, hd, y) = (s.x * 0.5, s.z * 0.5, s.y);
    // A narrow ledge holds short grass; an open top holds weeds.
    let (tuft_height, tufts_per_m) = if depth.is_some() {
        (0.3, 3.5)
    } else {
        (0.9, 6.0)
    };
    let mut g = LedgeGrowth::new(
        Ledge {
            cover: cover.min(1.0),
            tuft_height,
            tufts_per_m,
            ..Ledge::default()
        },
        seed ^ 0x1ED6E,
    );
    let long = [
        ([Vec3::new(-hw, y, hd), Vec3::new(hw, y, hd)], Vec3::Z, s.z),
        (
            [Vec3::new(hw, y, -hd), Vec3::new(-hw, y, -hd)],
            -Vec3::Z,
            s.z,
        ),
    ];
    let short = [
        ([Vec3::new(hw, y, hd), Vec3::new(hw, y, -hd)], Vec3::X, s.x),
        (
            [Vec3::new(-hw, y, -hd), Vec3::new(-hw, y, hd)],
            -Vec3::X,
            s.x,
        ),
    ];
    match depth {
        Some(d) => {
            for (edge, out, _) in long.iter().chain(short.iter()) {
                g.edge(edge, *out, d);
            }
        }
        None => {
            // Each long edge grows half the open top.
            for (edge, out, across) in long.iter() {
                g.edge(edge, *out, across * 0.5);
            }
        }
    }
    g.settle_on(near);
    g.build().ok()
}

/// Ivy on a masonry piece of size `s` (its own frame: foot at y = 0,
/// centred): each standing face climbed with chance `climb`, each long top
/// edge or arch ring hung with chance `hang`. None when nothing grows.
fn masonry_ivy(shape: PartShape, s: Vec3, climb: f32, hang: f32, seed: u32) -> Option<IvyModel> {
    let roll = |k: u32| (noise::hash3(seed as u64 ^ 0x1A7, k as i64, 0) % 10_000) as f32 / 10_000.0;
    let mut ivy = IvyGrowth::new(Ivy::default(), seed);
    let mut grown = false;
    let (hw, hd) = (s.x * 0.5, s.z * 0.5);
    let lift = 0.02;
    if shape == PartShape::Box {
        for (k, (foot, along, out, width)) in [
            (Vec3::new(0.0, 0.0, hd + lift), Vec3::X, Vec3::Z, s.x),
            (Vec3::new(0.0, 0.0, -hd - lift), -Vec3::X, -Vec3::Z, s.x),
            (Vec3::new(hw + lift, 0.0, 0.0), -Vec3::Z, Vec3::X, s.z),
            (Vec3::new(-hw - lift, 0.0, 0.0), Vec3::Z, -Vec3::X, s.z),
        ]
        .into_iter()
        .enumerate()
        {
            if roll(k as u32) < climb {
                ivy.climb(foot, along, out, width, s.y);
                grown = true;
            }
            // Strands over the long top edges (a deck's parapets).
            if out.z != 0.0 && roll(10 + k as u32) < hang {
                let z = out.z * (hd + lift);
                ivy.hang(&[Vec3::new(-hw, s.y, z), Vec3::new(hw, s.y, z)], out);
                grown = true;
            }
        }
    } else if shape == PartShape::Arch {
        // From the ring near the crown, on either face.
        for (k, out) in [Vec3::Z, -Vec3::Z].into_iter().enumerate() {
            if roll(20 + k as u32) < hang {
                let z = out.z * (hd - 0.15);
                let ring: Vec<Vec3> = (0..=6)
                    .map(|i| {
                        let a = std::f32::consts::PI * (0.3 + 0.4 * i as f32 / 6.0);
                        Vec3::new(a.cos() * hw, a.sin() * hw, z)
                    })
                    .collect();
                ivy.hang(&ring, out);
                grown = true;
            }
        }
    }
    grown.then(|| ivy.build().ok()).flatten()
}

/// Dry-stone wall sections for one wall part: a few seeds at each of a few
/// heights, so a stretch on a slope (sunk at its low end) is stretched by
/// little. Built once, placed as LOD instances.
#[derive(Clone)]
pub struct WallSet {
    /// (height to the coping top, models of that height).
    classes: Vec<(f32, Vec<LodId>)>,
    length: f32,
}

impl WallSet {
    const HEIGHTS: [f32; 5] = [1.05, 1.35, 1.75, 2.3, 3.0];
    const SEEDS: u32 = 3;

    pub fn build(
        world: &mut World,
        area: &Area,
        looks: &Looks,
        def: &PartDef,
        material: &str,
    ) -> EngineResult<Self> {
        let length = 2.5;
        let size = def.size;
        let tint = def.tint.map_or(Color::WHITE, |[r, g, b]| rgb(r, g, b));
        let specs: Vec<(WallSpec, u32)> = Self::HEIGHTS
            .iter()
            .enumerate()
            .flat_map(|(hi, &h)| {
                (0..Self::SEEDS).map(move |k| {
                    let spec = WallSpec {
                        base_width: size[2] * 1.1,
                        top_width: size[2] * 0.72,
                        tint,
                        ..WallSpec::default()
                    };
                    (spec.height(h).length(length), hi as u32 * 10 + k)
                })
            })
            .collect();
        let models = build_all(&specs, |(spec, seed)| drystone_wall_with(spec, *seed, None))?;
        let mut classes: Vec<(f32, Vec<LodId>)> =
            Self::HEIGHTS.iter().map(|&h| (h, vec![])).collect();
        for ((spec, _), mut m) in specs.iter().zip(models) {
            for level in m.levels_mut() {
                let mesh = std::mem::take(level);
                *level = looks.finish(mesh, material)?;
                if let Some(&[moss, lichen, stains]) = area.parts.age.get(material) {
                    level.set_growth(Growth {
                        moss,
                        lichen,
                        stains,
                    })?;
                }
            }
            let id = world.spawn_lod(m.lod_levels())?;
            if let Some(c) = classes.iter_mut().find(|c| c.0 == spec.height) {
                c.1.push(id);
            }
        }
        Ok(Self { classes, length })
    }

    /// The section and place for a wall piece: the lowest height class that
    /// needs no more than a little stretch, then stretched to fit exactly.
    pub fn place(&self, p: &Piece, size: Vec3, k: u64) -> (LodId, Place) {
        let s = Vec3::from(p.scale) * size;
        let (h, ids) = self
            .classes
            .iter()
            .find(|c| c.0 * 1.12 >= s.y)
            .unwrap_or_else(|| self.classes.last().expect("classes"));
        let id = ids[(k % ids.len() as u64) as usize];
        let stretch = Vec3::new(s.x / self.length, s.y / h, p.scale[2]);
        (
            id,
            Place::new(p.pos[0], p.pos[1], p.pos[2])
                .with_yaw_deg(p.yaw_deg)
                .with_stretch(stretch),
        )
    }
}

/// The road: a ribbon of flagstones laid on the ground, in 100 m pieces.
pub fn spawn_road(world: &mut World, area: &Area, looks: &Looks) -> EngineResult<()> {
    for road in &area.map.roads {
        let mut samples = vec![];
        for w in road.points.windows(2) {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let n = ((b - a).length() / 1.0).ceil() as usize;
            for i in 0..n {
                samples.push(a + (b - a) * (i as f32 / n as f32));
            }
        }
        samples.push(Vec2::from(*road.points.last().unwrap_or(&[0.0, 0.0])));
        let half = road.width_m * 0.5;
        for chunk in samples.windows(2).collect::<Vec<_>>().chunks(100) {
            let origin = chunk[0][0];
            let o3 = Vec3::new(origin.x, area.height(origin.x, origin.y), origin.y);
            let mut mesh = Mesh::new();
            for w in chunk {
                let (a, b) = (w[0], w[1]);
                let d = (b - a).normalize_or_zero();
                let side = Vec2::new(-d.y, d.x) * half;
                let at = |p: Vec2| Vec3::new(p.x, area.height(p.x, p.y) + 0.07, p.y) - o3;
                let ps = [at(a - side), at(a + side), at(b + side), at(b - side)];
                quad(&mut mesh, &Mat4::IDENTITY, ps, Vec3::Y, rgb(225, 220, 210))?;
            }
            let mesh = looks.finish(mesh, &road.material)?;
            let id = world.spawn(mesh);
            world.set_place(id, Place::new(o3.x, o3.y, o3.z))?;
        }
    }
    Ok(())
}

/// How wooded the land is at a point, 0 (open) to 1 (in a wood), from the
/// same clumps the scatter plants trees in: the patch's clumped tree rules
/// inside it, the continent's forest and grove clumps outside. Wild
/// animals and small life read their habitat from it.
pub fn tree_cover(area: &Area, c: &Continent, x: f32, z: f32) -> f32 {
    if c.patch_at(x, z).is_some() {
        let mut v: f32 = 0.0;
        for rule in &area.biome.scatter {
            let tree = area
                .parts
                .parts
                .get(&rule.part)
                .is_some_and(|p| p.shape == PartShape::Tree);
            if !tree || rule.coverage >= 1.0 || rule.patch_m <= 0.0 {
                continue;
            }
            let margin = foliage::patch_margin(area, rule, x, z);
            v = v.max(smoothstep(-0.02, 0.04, margin));
        }
        return v;
    }
    let look = &c.wooded_look(tree_region(c, x, z));
    let forest = foliage::forest(c.map.seed, x, z, look.trees);
    let grove = foliage::grove(c.map.seed, x, z, look.trees);
    forest.max(grove * 0.7)
}

/// The rock each district's faces, overhangs and tunnels are drawn in, the
/// turf that grows on that rock where it lies level under the sky, and the
/// box they hold in (min x, min z, max x, max z): its own region's cliff
/// and the ground of its open land (a region's `top` is the bare cap of
/// its buttes, on the Suncoast chalk again). Never one rock for the whole world: outside its district a
/// rock would turn every cave of the continent into that district's stone.
fn district_rocks(
    districts: &[(usize, [f32; 4])],
    roles: &[Option<[usize; recipes::ROLES]>],
) -> Vec<(usize, usize, [f32; 4])> {
    districts
        .iter()
        .filter_map(|&(region, bbox)| {
            let roles = roles.get(region)?.as_ref()?;
            Some((roles[recipes::CLIFF], roles[recipes::FLOOR], bbox))
        })
        .collect()
}

/// A stand of one kind of tree in a hanger is about this wide, metres.
const STAND_M: f32 = 48.0;

/// How thick ferns stand at a point: `shade` of the woods, `patch` of their own.
fn fern_share(
    c: &Continent,
    recipe: Option<&solvane_areas::recipes::ScatterRecipe>,
    x: f32,
    z: f32,
    shade: f32,
    patch: f32,
) -> f32 {
    // Thick in the woods' shade, in patches; a few out in the open.
    let wood = recipe.map_or(0.0, |r| r.ferns) * (0.1 + 0.9 * shade);
    // And on a gorge's floor too dark for trees.
    let ferns = recipe.map_or(0.0, |r| r.gorge_ferns);
    // And before a tunnel's mouth and under a hole in its roof.
    let way = if c.passage_floor(x, z).is_some() { 1.0 } else { c.gorge_shade(x, z) };
    wood.max(ferns * way) * (0.45 + 0.55 * patch)
}

/// A hanger: the wood out of the wind under a district's scarps (its
/// share and its tree), where the region's recipe grows one.
fn hanger<'c>(
    c: &Continent,
    recipe: &'c solvane_areas::recipes::ScatterRecipe,
    x: f32,
    z: f32,
    tree: &'c str,
    clump: &dyn Fn(f32, f32) -> f32,
) -> Option<(f32, &'c str)> {
    if recipe.hanger <= 0.0 {
        return None;
    }
    let lee = recipe.hanger * c.shelter_at(x, z) * (0.45 + 0.55 * clump(42.0, 0.8));
    // Stands of one kind each, their edges wandering.
    let kind = stand_kind(c.map.seed ^ 0x4a9e, &recipe.hanger_trees, STAND_M, x, z);
    Some((lee, kind.unwrap_or(tree)))
}

/// The kind of the stand at a point, of the `kinds` a growth is made of
/// (none named: `None`), in stands about `wide` metres across.
fn stand_kind(seed: u64, kinds: &[String], wide: f32, x: f32, z: f32) -> Option<&str> {
    if kinds.is_empty() {
        return None;
    }
    let bend = wide / STAND_M;
    let wander = noise::fbm2(seed, x / (40.0 * bend), z / (40.0 * bend), 2) * 20.0 * bend;
    let stand = noise::hash3(
        seed,
        ((x + wander) / wide).floor() as i64,
        ((z - wander) / wide).floor() as i64,
    );
    Some(kinds[(stand % kinds.len() as u64) as usize].as_str())
}

/// Of a mixed wood's trees, the share that is not its stand's kind.
const STRAYS: f32 = 0.3;

/// The kind of the tree at a point of a mixed wood (recipe `tree_mix`): its
/// stand's, or now and then any of the others.
fn mixed_tree(seed: u64, kinds: &[String], x: f32, z: f32) -> Option<&str> {
    mixed(seed, kinds, STAND_M, x, z)
}

/// [`mixed_tree`] in stands about `wide` metres across.
fn mixed(seed: u64, kinds: &[String], wide: f32, x: f32, z: f32) -> Option<&str> {
    let own = stand_kind(seed ^ 0x71E5, kinds, wide, x, z)?;
    let lot = noise::hash3(seed ^ 0x57AA, (x * 2.0) as i64, (z * 2.0) as i64);
    if noise::unit(lot) >= STRAYS {
        return Some(own);
    }
    Some(kinds[((lot >> 17) % kinds.len() as u64) as usize].as_str())
}

/// The region whose trees stand at a point (the forest, grove and lone-tree
/// rules). Like `Continent::scatter_region`, a seeded dither between the
/// heaviest regions, but sharper: a region under `TREE_BLEND_FLOOR` of the
/// weight puts out no trees, and the rest are weighed cubed. Otherwise a
/// dense forest a few percent into the blend (Pineward's ponderosas) puts out
/// more trees than the sparse region it reaches into (Valenport's stone
/// pines), far from the border.
pub fn tree_region(c: &Continent, x: f32, z: f32) -> usize {
    if let Some(lava) = c.lava_rock_region(x, z) {
        return lava;
    }
    let t = c.regions_at(x, z);
    let w = t.map(|(_, w)| if w < TREE_BLEND_FLOOR { 0.0 } else { w * w * w });
    let sum: f32 = w.iter().sum();
    if sum <= 0.0 {
        return t[0].0;
    }
    let u = noise::unit(noise::hash3(
        c.map.seed ^ 0xD17,
        (x * 0.5) as i64,
        (z * 0.5) as i64,
    )) * sum;
    let mut acc = 0.0;
    for (i, (r, _)) in t.iter().enumerate() {
        acc += w[i];
        if u <= acc {
            return *r;
        }
    }
    t[0].0
}

/// Below this share of a point's region weight, a region's trees stop.
pub const TREE_BLEND_FLOOR: f32 = 0.2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seas_bed_is_sorted_under_water_and_the_strand_stays_sand() {
        let mut original = [0.; recipes::MAX_SETS];
        original[0] = 0.8;
        original[1] = 0.2;
        let mut most = [0.0f32; 3];
        for i in 0..400 {
            let x = i as f32 * 1.75;
            let at = |depth: f32| {
                let mut paint = original;
                sea_sediment(&mut paint, 0, [2, 3], depth, x, 12.);
                assert!((paint.iter().sum::<f32>() - 1.).abs() < 1e-5);
                assert_eq!(paint[1], 0.2, "rock is no sediment");
                paint
            };
            assert_eq!(at(-0.1), original);
            assert_eq!(at(0.6), original);
            assert_eq!(at(2.4)[3], 0., "no reef where the waves break");
            let deep = at(8.);
            for (most, layer) in most.iter_mut().zip([0, 2, 3]) {
                *most = most.max(deep[layer]);
            }
        }
        assert!(most.iter().all(|m| *m > 0.4), "{most:?}");
    }

    #[test]
    fn a_mixed_wood_grows_in_stands_of_one_kind() {
        let kinds = ["spruce", "spruce", "pine"].map(String::from);
        let at = |x: f32, z: f32| super::mixed_tree(7, &kinds, x, z).unwrap();
        let spots = (0..2000).map(|i| (i as f32 * 37.3, i as f32 * -21.9));
        let (mut spruce, mut same) = (0, 0);
        for (x, z) in spots {
            spruce += usize::from(at(x, z) == "spruce");
            same += usize::from(at(x, z) == at(x + 3.0, z + 2.0));
        }
        assert!((1150..1500).contains(&spruce), "{spruce} of 2000 are spruce");
        assert!(same > 1300, "{same} of 2000 neighbours are alike");
        assert!(super::mixed_tree(7, &[], 0.0, 0.0).is_none());
    }

    #[test]
    fn ground_tiling_names_real_sets_once() {
        let laying = GroundTiling::load().unwrap();
        let mut seen = std::collections::HashSet::new();
        for set in laying.upright.iter().chain(&laying.bedded).chain(&laying.plain) {
            assert!(textures_dir().join(set).join("albedo.png").exists(), "no texture set {set}");
            assert!(seen.insert(set.clone()), "{set} is named twice");
        }
        for set in laying.strata.keys() {
            assert!(textures_dir().join(set).join("albedo.png").exists(), "no texture set {set}");
        }
        assert_eq!(laying.of("road_flags"), Tiling::Plain);
        assert_eq!(laying.of("stubble"), Tiling::Upright);
        assert_eq!(laying.of("ash_floor"), Tiling::Hex);
        assert_eq!(laying.of("river_stones"), Tiling::Hex);
    }

    #[test]
    fn a_districts_rock_stays_in_its_own_district() {
        let mut chalk = [0; recipes::ROLES];
        chalk[recipes::CLIFF] = 4;
        chalk[recipes::FLOOR] = 2;
        let mut sandstone = [0; recipes::ROLES];
        sandstone[recipes::CLIFF] = 9;
        sandstone[recipes::FLOOR] = 7;
        let roles = [Some(chalk), None, Some(sandstone)];
        let west = [-1700.0, 0.0, 0.0, 1500.0];
        let east = [3200.0, -1400.0, 4800.0, 0.0];
        // Each district's rock in its own box; a region without paint has none.
        assert_eq!(
            district_rocks(&[(0, west), (2, east), (1, east), (7, west)], &roles),
            vec![(4, 2, west), (9, 7, east)]
        );
        // And no rock for the whole world: it made chalk of every cave.
        let source = include_str!("land.rs");
        let arm = source
            .split("(Some(layers), None, Some(c), Some(p)) => {")
            .nth(1)
            .and_then(|rest| rest.split("(layers, ..) => layers").next())
            .expect("the game's arm of rock_layers");
        assert!(arm.contains("with_exposed_rock_within(") && !arm.contains("with_exposed_rock("));
        assert!(arm.contains("with_rock_cap(layer, turf)"));
    }

    #[test]
    fn game_land_gets_its_dungeons_only_from_the_loaded_continent() {
        let crypt = crate::dungeon::keep::crypt::test_crypt();
        let same = vec![crypt.clone(), crypt.clone()];
        assert!(checked_dungeons("draft", same, |_| true).is_err());
        assert!(checked_dungeons("draft", vec![crypt.clone()], |_| false).is_err());
        assert!(checked_dungeons("veridia", vec![crypt], |p| p == crate::dungeon::keep::SITE).is_ok());

        let source = include_str!("land.rs").split("mod tests {").next().unwrap();
        assert_eq!(source.matches("Warren::for_continent(data, &land)").count(), 1);
        assert!(source.contains("land.with_dungeons(sites)"));
        for caller in [source, concat!(include_str!("main.rs"), include_str!("play_loop.rs"))] {
            for bypass in ["Warren::load", "Warren::hollows", "Warren::delves"] {
                assert!(
                    !caller.contains(bypass),
                    "live terrain bypasses the selected map: {bypass}"
                );
            }
        }
    }

    #[test]
    fn a_town_opening_cannot_share_its_column_with_another_dungeon() {
        let dir = solvane_base::repo::data().join("dungeons");
        let site = Warren::load(&dir, "underways").unwrap();
        let mut other = site.file().clone();
        other.id = "other".into();
        for entry in &mut other.town_entries {
            entry.pin.push_str("_other");
        }
        let sites = vec![Warren::new(other).unwrap(), site];
        let Err(error) = checked_dungeons("veridia", sites, |id| id == "cinderwick") else {
            panic!("overlap allowed");
        };
        assert!(error.to_string().contains("overlaps the footprint"));
    }

    #[test]
    fn no_rock_lies_over_a_ridge_like_a_board() {
        let at = Vec3::new(0., -0.4, 0.);
        // Level ground and an even slope carry it, however steep.
        assert!(!lies_over_a_ridge(at, 3., |_, _| 0.));
        assert!(!lies_over_a_ridge(at, 3., |x, z| 1.4 * x - 0.5 * z));
        // A ridge and a summit fall away at both its ends.
        assert!(lies_over_a_ridge(at, 3., |x, _| -0.8 * x.abs()));
        assert!(lies_over_a_ridge(at, 3., |x, z| -0.6 * x.hypot(z)));
        assert!(!lies_over_a_ridge(at, 0.6, |x, z| -0.6 * x.hypot(z)));
    }

    #[test]
    fn excavated_surface_rejects_all_foliage_but_keeps_the_tunnel_roof() {
        let w = crate::dungeon::keep::crypt::test_crypt();
        assert!(surface_cut(&w, 15., 0., 0.));
        assert!(!surface_cut(&w, 15., 0., -30.));
        assert!(!surface_cut(&w, 0., 0., 0.));
        let flat = |x, z| beside_a_cut(&w, x, z, |_, _| 0.);
        assert!(flat(15., 0.) && !flat(0., 0.));
        let rim = (0..300).map(|i| i as f32 * 0.05).find(|x| surface_cut(&w, *x, 0., 0.)).unwrap();
        assert!(flat(rim - 0.8, 0.) && !flat(rim - 1.2, 0.), "a metre beside the cut is bare too");
        let code = include_str!("land.rs").split("mod tests {").next().unwrap();
        let foot = code.split_once("fn wall_foot(").unwrap().1;
        assert!(foot.split_once("\n    }").unwrap().0.contains(".entrance_lane("));
        for entry in ["fn ground_cover(", "fn grain(", "fn wild("] {
            let body = code
                .split_once(entry)
                .unwrap()
                .1
                .split("\n    }")
                .next()
                .unwrap();
            assert!(
                body.contains("self.excavated("),
                "{entry} ignores the excavation"
            );
        }
    }

    /// The Valen itself, where it runs fast: it takes a swimmer who does
    /// nothing down its course, and one who swims against it gets up it.
    #[test]
    #[ignore = "slow: builds Veridia and a live water window"]
    fn the_valen_carries_a_swimmer_who_can_still_swim_up_it() {
        use engine::water::{HeightMapTerrain, Water, WaterRegion};
        const CARRIED_MPS: f32 = 1.5;
        let data = solvane_base::repo::data();
        let land = game_continent(&data, game_area().unwrap(), 8.).unwrap();
        let mid = Vec2::new(-1097., -773.);
        let (lo, hi) = (mid - Vec2::splat(64.), mid + Vec2::splat(64.));
        let mut water = Water::new(
            WaterRegion::new(lo, hi, 1., 0., 500.),
            &HeightMapTerrain(|x, z| land.height(x, z)),
        );
        water.fill_channels(
            |x, z| land.water_level(x, z),
            |x, z, level| land.perennial_channel(x, z, level),
        );
        water.set_open_edges(|x, z| land.water_level(x, z));
        for source in river_sources(&land, lo, hi) {
            water.add_source(source);
        }
        for _ in 0..300 {
            water.update(1. / 30.);
        }
        // The middle of the river near there, deep enough to swim.
        let deep = |x: f32, z: f32| land.water_level(x, z).map_or(0., |l| l - land.height(x, z));
        let at = (-20..=20)
            .flat_map(|i| (-20..=20).map(move |j| mid + Vec2::new(i as f32, j as f32)))
            .max_by(|a, b| deep(a.x, a.y).total_cmp(&deep(b.x, b.y)))
            .unwrap();
        let level = land.water_level(at.x, at.y).unwrap();
        assert!(deep(at.x, at.y) > 1.5, "no deep water at {at}");
        let mut world = World::new();
        world.set_water(Some(water));
        let ways = [0.0, 3.0].map(|swims: f32| {
            let me = world.spawn_pivot(Place::new(at.x, level - 1.35, at.y));
            let spec = Character::default();
            let swim = Swim { carried_mps: CARRIED_MPS, ..Swim::for_height(spec.height) };
            world.add_character(me, spec.swim(swim)).unwrap();
            let mut along = 0.;
            for _ in 0..240 {
                let feet = world.character(me).unwrap().feet;
                let runs = world.water_current_at(feet.x, feet.y, feet.z).normalize_or_zero();
                world.walk(me, -runs * swims).unwrap();
                world.tick_physics(1. / 60.);
                along += (world.character(me).unwrap().feet - feet).dot(runs);
            }
            eprintln!("swims {swims} m/s against it: {along:.1} m down the river in 4 s from {at}");
            world.despawn(me);
            along
        });
        assert!((3.0..6.1).contains(&ways[0]), "{ways:?}");
        assert!(ways[1] < -3.0, "{ways:?}");
    }

    // The Valen used to break its banks at the Watch Road bridge and
    // flood the road for over 100 m. Check both sides of a streaming step.
    #[test]
    #[ignore = "slow: builds Veridia and simulates two live water windows"]
    fn watch_road_stays_dry_through_the_rapids() {
        use engine::water::{HeightMapTerrain, Water, WaterRegion};
        let data = solvane_base::repo::data();
        let land = game_continent(&data, game_area().unwrap(), 8.).unwrap();
        let mut previous = None;
        for centre_x in [96., 0.] {
            let lo = Vec2::new(centre_x, -2592.) - Vec2::splat(192.);
            let hi = lo + Vec2::splat(384.);
            let mut water = Water::new(
                WaterRegion::new(lo, hi, 1., 0., 500.),
                &HeightMapTerrain(|x, z| land.height(x, z)),
            );
            water.fill_channels(
                |x, z| land.water_level(x, z),
                |x, z, level| land.perennial_channel(x, z, level),
            );
            water.set_open_edges(|x, z| land.water_level(x, z));
            for source in river_sources(&land, lo, hi) {
                water.add_source(source);
            }
            if let Some(old) = previous.take() {
                water.adopt_state(&old);
            }
            let bed = land.height(166.5, -2750.5);
            let rapid = Vec3::new(166.5, bed + 0.1, -2750.5);
            assert!(water.surface_at(rapid).is_some_and(|h| h > bed + 2.5));
            let mut channel = Vec::new();
            let mut road = Vec::new();
            for i in 0..384 {
                for j in 0..384 {
                    let x = lo.x + i as f32 + 0.5;
                    let z = lo.y + j as f32 + 0.5;
                    if i % 4 == 0 && j % 4 == 0 {
                        if let Some(r) = land.river_at(x, z).filter(|r| {
                            r.distance < r.width_m * 0.2 && land.perennial_channel(x, z, r.surface)
                        }) {
                            let ground = land.height(x, z);
                            if ground < r.surface - 0.5 {
                                channel.push((Vec3::new(x, ground + 0.1, z), r.surface));
                            }
                        }
                    }
                    if land
                        .road_at(x, z)
                        .is_some_and(|r| r.distance < r.width_m * 0.5)
                        && land
                            .river_at(x, z)
                            .is_none_or(|r| r.distance > r.width_m * 0.5 + 9.)
                    {
                        road.push(Vec3::new(x, land.height(x, z), z));
                    }
                }
            }
            assert!(road.len() > 100, "missing road in window at {centre_x}");
            assert!(channel.len() > 10, "missing river in window at {centre_x}");
            let mut min_depth = f32::INFINITY;
            let mut peak_rise = 0.0_f32;
            for second in 1..=60 {
                for _ in 0..30 {
                    water.update(1. / 30.);
                }
                for &(p, level) in &channel {
                    let head = water.surface_at(p).unwrap_or(p.y);
                    assert!(
                        head >= level - 0.02,
                        "river dried at {p:?} after {second}s in window {centre_x}"
                    );
                    min_depth = min_depth.min(head - p.y + 0.1);
                    peak_rise = peak_rise.max(head - level);
                }
                for &p in &road {
                    assert!(
                        water
                            .surface_at(p + Vec3::Y * 0.1)
                            .is_none_or(|h| h <= p.y + 0.02),
                        "water reached Watch Road at {p:?} after {second}s in window {centre_x}"
                    );
                }
            }
            eprintln!("x={centre_x}, {} river probes, {} road probes, minimum depth {min_depth:.3} m, peak rise {peak_rise:.3} m", channel.len(), road.len());
            previous = Some(water);
        }
    }

    #[test]
    fn pineward_outer_trees_leave_the_road_and_upper_walk_clear() {
        for seed in [11, 42, 137] {
            let mut count = 0;
            Land::pineward_margin(seed, |_, x, z, _, _, _, _| {
                assert!(x.abs() >= 5.8 && (x.abs() >= 30. || z <= -21.));
                assert!(x.hypot(z) < Land::WOOD_EDGE);
                count += 1;
            });
            assert!((80..280).contains(&count));
        }
    }

    #[test]
    fn pineward_frames_the_walk_without_growing_on_it() {
        for seed in [0, 1, 13, u32::MAX as u64] {
            let mut supports = Vec::new();
            let mut flanks = [false; 2];
            Land::pineward_plants(seed, |kind, x, z, wide, _, _, key| {
                assert!(x.abs() >= 4.0, "{kind} on road");
                assert!(!(4.4..8.6).contains(&x.abs()) || !(-4.0..7.0).contains(&z));
                assert!(x.hypot(z) < 32.0, "{kind} outside streamed radius");
                if kind == "ponderosa" {
                    supports.push((x, z));
                }
                if kind == "pine" && key % 3 == 1 {
                    // The low crown reaches 3.4 m at unit scale. Leave
                    // the stair rails and the corner of each deck free.
                    let r = 3.4 * wide;
                    assert!(x.abs() - r > 7.6);
                    assert!((x.abs() - 9.85).max(0.0).hypot((6.65 - z).max(0.0)) > r);
                    if x.abs() < 15.0 && (0.0..6.0).contains(&z) {
                        flanks[(x > 0.0) as usize] = true;
                    }
                }
            });
            assert_eq!(supports, [(-6.5, 12.3), (6.5, 12.3)]);
            assert_eq!(flanks, [true; 2]);
        }
    }

    /// Pineward's ponderosas stood deep in Valenport (0.225): a region a
    /// few percent into the border blend put out its dense forest there.
    /// Trees only come from a region holding at least the floor's weight.
    #[test]
    #[ignore = "slow: 733 ms here, over the 100 ms fast-test limit"]
    fn trees_come_only_from_a_heavy_region() {
        let data = solvane_base::repo::data();
        let c = continent(&data, "veridia", None, 32.0).expect("continent");
        let mut blended = 0;
        for i in 0..4000 {
            // Along Valenport's border with the Pineward March.
            let (x, z) = (
                -2600.0 + (i % 80) as f32 * 15.0,
                -2200.0 + (i / 80) as f32 * 30.0,
            );
            let t = c.regions_at(x, z);
            if t[1].1 > 0.0 {
                blended += 1;
            }
            let r = tree_region(&c, x, z);
            let w = t
                .iter()
                .filter(|(q, _)| *q == r)
                .map(|(_, w)| *w)
                .sum::<f32>();
            assert!(
                w >= TREE_BLEND_FLOOR || r == t[0].0,
                "({x}, {z}): region {r} at weight {w}"
            );
        }
        assert!(
            blended > 100,
            "the probe should cross a border ({blended} blended points)"
        );
    }

    /// Ferns, reeds and sprigs drawn out to a tree's 450 m took Oakhaven
    /// from about 116 fps to 25 (Solvane 0.161 to 0.164, mostly shadows):
    /// every ground cover kind the scatter can place ends near, whatever
    /// shrub a region's recipe names.
    #[test]
    fn ground_cover_is_drawn_only_near() {
        let src = include_str!("land.rs").split("mod tests {").next().unwrap();
        assert!(src.contains("c.brush_at("));
        assert!(!src.contains("slope_cover("));
        let dir =
            solvane_base::repo::data().join("world/veridia/biomes");
        let mut shrubs = vec!["shrub".to_string()];
        for e in std::fs::read_dir(&dir).unwrap() {
            let v: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(e.unwrap().path()).unwrap()).unwrap();
            if let Some(s) = v["scatter"]["shrub"].as_str() {
                shrubs.push(s.to_string());
            }
        }
        let kinds: Vec<&str> = shrubs
            .iter()
            .map(|s| sprig_kind(s))
            .chain(["fern", "reed"])
            .collect();
        for kind in kinds {
            let far = lod_range(kind)
                .unwrap_or_else(|| panic!("{kind}: ground cover without its own LOD range"))[2];
            assert!(far <= 150.0, "{kind} is drawn out to {far} m");
            assert!(
                shrubs.iter().any(|s| sprig_kind(s) == kind) || kind == "fern" || kind == "reed"
            );
        }
        for s in &shrubs {
            assert!(
                matches!(s.as_str(), "shrub" | "dry_shrub" | "rust_shrub" | "heath_shrub" | "char_shrub"),
                "a region's shrub {s} has no sprig model (generate_models makes sprig_<shrub>)"
            );
        }
    }

    /// A mob chasing someone behind a tree walked through the trunk (Arnd,
    /// 2026-12-07). Now it goes round, even with the trunk dead ahead.
    #[test]
    fn a_body_walks_round_a_trunk_dead_ahead() {
        let mut world = World::new();
        world
            .add_solids(vec![Solid::post((0.0, -0.5, 5.0), 0.5, 6.0)])
            .unwrap();
        let goal = Vec3::new(0.0, 0.0, 10.0);
        let mut feet = Vec3::ZERO;
        let (mut held_ever, mut closest) = (false, f32::MAX);
        for _ in 0..360 {
            let to = goal - feet;
            if to.length() < 0.1 {
                break;
            }
            let v = to.normalize() * 3.0;
            let (next, held) = walk_body(&world, feet, v.to_array(), 1.0 / 60.0, BODY_RADIUS_M);
            held_ever |= held;
            feet = next;
            closest = closest.min(Vec2::new(feet.x, feet.z - 5.0).length());
        }
        assert!(held_ever, "the trunk was in the way");
        assert!(
            closest >= 0.5 + BODY_RADIUS_M - 1e-3,
            "never inside the trunk: {closest}"
        );
        assert!(feet.distance(goal) < 0.2, "it got there: {feet}");
    }

    /// A long fence across the way holds a body; it slides along it.
    #[test]
    fn a_fence_holds_a_body() {
        let mut world = World::new();
        world
            .add_solids(vec![Solid::cuboid(
                (0.0, 0.6, 5.0),
                (0.07, 0.6, 40.0),
                90.0,
            )])
            .unwrap();
        let mut feet = Vec3::ZERO;
        for _ in 0..600 {
            feet = walk_body(&world, feet, [0.0, 0.0, 3.0], 1.0 / 60.0, BODY_RADIUS_M).0;
        }
        assert!(
            feet.z < 5.0 - BODY_RADIUS_M + 0.01,
            "still this side of the fence: {feet}"
        );
    }

    /// Data-driven GPU biome scatter compiles across Veridia + Suncoast into
    /// 1..=MAX_SCATTER_RULES valid coalesced rules, keeps Red Crags bank
    /// distinct from its desert floor, and attaches cleanly to GroundLayers.
    /// Ground trodden bare in a land with an earth and a road dust of its own
    /// is never one even sheet: earth and dust lie in patches, and the ground
    /// from before shows through, most of all towards the edge. A region without them keeps its even earth.
    #[test]
    fn trodden_ground_is_broken_up_where_the_land_has_its_own_dust() {
        const OLD: usize = 40;
        let lead = |t: Trodden, worn: f32, i: usize| {
            let mut w = [0.0; engine::ground_paint::MAX_GROUND_LAYERS];
            w[OLD] = 1.0;
            t.lay(&mut w, [(i % 40) as f32 * 3.0, (i / 40) as f32 * 3.0], worn, 0.0);
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-3 && w.iter().all(|v| *v >= 0.0));
            (0..w.len()).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap()
        };
        let own = Trodden { dry: 10, wet: 11, wetness: 1.0, dust: Some(12) };
        let spots = |layer: usize, worn: f32| (0..1600).filter(|i| lead(own, worn, *i) == layer).count();
        let (earth, dust, old) = (spots(10, 1.0), spots(12, 1.0), spots(OLD, 1.0));
        assert!(earth >= 160 && dust >= 160, "earth leads on {earth} of 1600 spots, dust on {dust}");
        let edge = spots(OLD, 0.7);
        assert!(old > 0 && edge > 4 * old, "the old ground leads on {old} inside, {edge} at the edge");
        let even = Trodden { dust: None, ..own };
        assert!((0..1600).all(|i| lead(even, 1.0, i) == 10));
    }

    /// Grom-Vash's lanes are the Red Crags' own red dust and ruts, not the
    /// grey earth and mud of the green lands' towns, which keep theirs.
    #[test]
    #[ignore = "slow: 94 ms here, too close to the 100 ms fast-test limit"]
    fn a_desert_town_lays_its_regions_dust() {
        let data = solvane_base::repo::data();
        let area = Area::load(&data.join("areas"), "suncoast_patch").unwrap();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let recipes = RegionRecipes::load(&data, "veridia", &map, |_| {
            Arc::new(NoLandform) as Arc<dyn Landform>
        })
        .unwrap();
        let p = area.biome.ground.paint.as_ref().unwrap();
        let first = [
            p.turf.clone(),
            p.verge.clone(),
            p.soil.clone(),
            p.field.clone(),
            p.road.clone(),
            p.bank.clone(),
        ];
        let pal = Palette::new(first, &recipes).unwrap();
        let region = |biome: &str| map.regions.iter().position(|r| r.biome == biome).unwrap();
        let crags = pal.roles[region("grom_vash_the_red_crags")];
        let town = TownSets::of(crags);
        assert_eq!(pal.sets[town.earth].set, "red_trampled");
        assert_eq!(pal.sets[town.mud].set, "red_ruts");
        assert_eq!(pal.sets[town.street].set, "red_track");
        // The crags' road has loose stones; their town streets do not.
        assert!(pal.sets[crags.unwrap()[recipes::ROAD]].stones.is_some());
        assert!(pal.sets[town.street].stones.is_none());
        let pine = TownSets::of(pal.roles[region("oakhaven_the_pineward_march")]);
        assert_eq!((pine.earth, pine.mud), (recipes::EARTH, recipes::MUD));
        let patch = TownSets::of(None);
        assert_eq!(
            (patch.street, patch.earth, patch.mud),
            (4, recipes::EARTH, recipes::MUD)
        );
    }

    #[test]
    #[ignore = "slow: build Veridia and load the ground textures"]
    fn cinderwick_paving_stays_in_the_drains() {
        let area = game_area().unwrap();
        let data = solvane_base::repo::data();
        let c = game_continent(&data, area.clone(), 8.).unwrap();
        let pal = palette(&area, Some(&c)).unwrap().unwrap();
        let gl = ground_layers(&pal, &c.recipes, &area).unwrap();
        let rock = gl.under_land().unwrap();
        assert_eq!(pal.sets[rock.walls].set, "bedded_limestone");
        assert_eq!(pal.sets[rock.floors].set, "cave_floor");
        let mut lined = 0;
        for site in &c.dungeons {
            let (lo, hi) = site.bounds();
            let at = (Vec3::from_array(lo) + Vec3::from_array(hi)) * 0.5;
            if site.linings().is_empty() {
                assert_eq!(gl.under_land_at(at), Some(rock), "{}", site.id());
                continue;
            }
            if site.file().lining.as_deref() != Some("cinderwick_drains") {
                continue;
            }
            // The Crooked Drains keep the city's paving, the brick cellars don't.
            let stone = |room: &str| {
                let ([x, y, z], _) = site.chamber_spot(room, [0., 0.]).unwrap();
                gl.under_land_at(Vec3::new(x, y + 1., z)).unwrap()
            };
            if site.id() == "underways" {
                let pair = stone("split");
                assert_eq!(pal.sets[pair.walls].set, "ashlar");
                assert_eq!(pal.sets[pair.floors].set, "limestone_setts");
                assert_eq!(gl.tiling()[pair.walls], Tiling::Plain);
                assert_eq!(gl.tiling()[pair.floors], Tiling::Plain);
                assert_eq!(pal.sets[stone("cooperage").walls].set, "sewer_brick");
            }
            lined += 1;
            assert_eq!(gl.under_land_at(Vec3::new(at.x, lo[1] - 1., at.z)), Some(rock));
        }
        assert!(lined >= 2);
        eprintln!(
            "{lined} lined sites of {}, {} ground texture sets",
            c.dungeons.len(),
            pal.sets.len()
        );
    }

    #[test]
    #[ignore = "slow: 2476 ms here, over the 100 ms fast-test limit"]
    fn gpu_scatter_compiles_coalesces_and_attaches() {
        let data = solvane_base::repo::data();
        let area = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let map = WorldMap::load(&data, "veridia").unwrap();
        let recipes = RegionRecipes::load(&data, "veridia", &map, |_| {
            Arc::new(NoLandform) as Arc<dyn Landform>
        })
        .unwrap();
        let p = area.biome.ground.paint.as_ref().unwrap();
        let pal = Palette::from_paint(p, &recipes).unwrap();

        // An earth building pad must never inherit the Bloodsteppe's
        // broken stone. Its wild floor must keep that same rule.
        let rules = compile_gpu_scatter(&pal, &recipes, &area).unwrap();
        let mut pads = 0;
        for (region, slots) in map.regions.iter().zip(&pal.roles) {
            let Some(slots) = slots else {
                continue;
            };
            if region.biome == "the_eastern_bloodsteppe" {
                assert!(rules.iter().any(|r| r.kind == ScatterKind::Shard
                    && r.layer_mask & (1 << slots[recipes::FLOOR]) != 0));
            }
            let pad = slots[recipes::TOWN_EARTH];
            if matches!(pal.sets[pad].set.as_str(), "red_earth" | "red_trampled" | "earth_lane") {
                assert!(
                    rules.iter().all(|r| r.layer_mask & (1 << pad) == 0),
                    "{}",
                    region.biome
                );
                pads += 1;
            }
        }
        assert!(pads >= 6);

        // Over a dungeon's cut nothing is strewn, in no region.
        let strewn = rules.iter().fold(0, |all, r| all | r.layer_mask);
        let cut = cut::CutRock::from_palette(&pal, strewn);
        const SETS: usize = engine::ground_paint::MAX_GROUND_LAYERS;
        for slot in pal.roles.iter().flatten().flatten().filter(|s| **s < SETS) {
            let mut w = [0.; SETS];
            w[*slot] = 1.;
            cut.lay(&mut w, [0., 500., 0.], 0.);
            assert!(!cut.strewn(&w), "{} keeps what lies on it over a cut", pal.sets[*slot].set);
        }

        // Nothing of a wood lies on a beach: the burnt coast was painted with
        // the ash woods' floor, twigs and mushrooms down into the waves.
        use ScatterKind::{Fern, Leaf, Mushroom, Tussock, Twig};
        for (region, slots) in map.regions.iter().zip(&pal.roles) {
            let Some(beach) = slots.map(|s| s[recipes::BEACH]) else {
                continue;
            };
            let litter = rules.iter().find(|r| {
                matches!(r.kind, Twig | Leaf | Mushroom | Fern | Tussock) && r.matches_layer(beach)
            });
            assert!(litter.is_none(), "{}: {:?} on its beach", region.biome, litter.map(|r| r.kind));
        }

        // The fen's sedge keeps to the fen: Oakhaven's green is painted with
        // the same moss, and stood full of it.
        let sedge = |x: f32, z: f32, biome: &str| {
            let i = map.regions.iter().position(|r| r.biome == biome).unwrap();
            let layer = pal.roles[i].unwrap()[recipes::SCRUB];
            let at = engine::glam::Vec2::new(x, z);
            rules.iter().any(|r| {
                r.kind == ScatterKind::Tussock
                    && r.matches_layer(layer)
                    && r.within.0.cmple(at).all()
                    && r.within.1.cmpge(at).all()
            })
        };
        assert!(sedge(1300., 2150., "duskhollow_fen"));
        assert!(!sedge(-150., -2340., "oakhaven_the_pineward_march"));

        // The mud set is the ruts of every town and camp: with it for a bank
        // in the Marches, reeds stood all over the Downs' battlefields.
        assert!(rules.iter().all(|r| r.kind != ScatterKind::Reed || !r.matches_layer(recipes::MUD)));

        // Count raw authored specs across Suncoast + all region recipes.
        let raw_count: usize = area.biome.gpu_scatter.len()
            + recipes
                .recipes
                .iter()
                .flatten()
                .map(|r| r.gpu_scatter.len())
                .sum::<usize>();
        assert!(!rules.is_empty(), "expected compiled GPU scatter rules");
        assert!(
            rules.len() <= MAX_SCATTER_RULES,
            "coalesced {} rules exceeds {MAX_SCATTER_RULES}",
            rules.len()
        );
        assert!(
            rules.len() < raw_count,
            "expected coalescing to reduce {raw_count} raw rules (got {})",
            rules.len()
        );

        let valid_bits = if pal.sets.len() >= engine::ground_paint::MAX_GROUND_LAYERS {
            GroundLayerMask::MAX
        } else {
            (1 << pal.sets.len()) - 1
        };
        for r in &rules {
            assert_ne!(r.layer_mask, 0, "rule {:?} has empty layer_mask", r.kind);
            assert_eq!(
                r.layer_mask & !valid_bits,
                0,
                "rule {:?} mask {:#x} references layer >= {}",
                r.kind,
                r.layer_mask,
                pal.sets.len()
            );
            assert!(r.is_active(), "rule {:?} should be active", r.kind);
        }

        // Red Crags bank must not share its layer index with its desert floor.
        let crags = map
            .regions
            .iter()
            .position(|r| r.biome == "grom_vash_the_red_crags")
            .unwrap();
        let crags_roles = pal.roles[crags].unwrap();
        assert_ne!(
            crags_roles[recipes::BANK],
            crags_roles[recipes::FLOOR],
            "Red Crags bank layer must be distinct from desert floor so reeds stay off desert floor"
        );

        // Attach via ground_layers (end-to-end validation with Engine's GroundLayers).
        let gl = ground_layers(&pal, &recipes, &area).unwrap();
        let caves = gl.under_land().unwrap();
        assert_eq!(Some([caves.walls, caves.floors]), pal.under_land);
        assert!(gl.has_scatter());
        assert_eq!(gl.scatter().len(), rules.len());
    }

    /// One rule more than Engine takes and the game stops while loading, so
    /// the data files are counted here without the continent they are for.
    #[test]
    fn the_biomes_scatter_rules_fit_the_engine() {
        let data = solvane_base::repo::data();
        let mut files = vec![data.join("areas/biomes/suncoast_downs.json")];
        let biomes = std::fs::read_dir(data.join("world/veridia/biomes")).unwrap();
        files.extend(biomes.map(|f| f.unwrap().path()));
        let mut rules = std::collections::BTreeSet::new();
        for file in files {
            let biome: serde_json::Value = solvane_base::files::read_json(&file).unwrap();
            for spec in biome["gpu_scatter"].as_array().into_iter().flatten() {
                let mut rule = spec.as_object().unwrap().clone();
                rule.remove("note");
                rule.remove("roles");
                // A rule for one region alone is never shared.
                let home = rule.get("only_here").map(|_| file.clone());
                rules.insert((serde_json::to_string(&rule).unwrap(), home));
            }
        }
        assert!(
            rules.len() <= MAX_SCATTER_RULES,
            "{} different scatter rules, Engine takes {MAX_SCATTER_RULES}: share one (all but roles and note the same)",
            rules.len()
        );
    }

    #[test]
    #[ignore = "slow: 93 ms here, too close to the 100 ms fast-test limit"]
    fn gpu_scatter_rejects_unknown_role_and_budget_overflow() {
        let data = solvane_base::repo::data();
        let mut area = Area::load(&data.join("areas"), "suncoast_patch").unwrap();
        let p = area.biome.ground.paint.as_ref().unwrap();
        let first = [
            p.turf.clone(),
            p.verge.clone(),
            p.soil.clone(),
            p.field.clone(),
            p.road.clone(),
            p.bank.clone(),
        ];
        let empty = RegionRecipes::default();
        let pal = Palette::new(first, &empty).unwrap();

        // Unknown role fails loudly.
        area.biome.gpu_scatter = vec![GpuScatterSpec {
            only_here: false,
            kind: GpuScatterKind::Pebble,
            roles: vec!["not_a_role".into()],
            min_layer_weight: None,
            density: None,
            spacing_m: None,
            scale: None,
            reach_m: None,
            max_slope: None,
            altitude: None,
            clump_m: None,
            clump_strength: None,
            colors: None,
            roughness: None,
            wind: None,
            seed: None,
            like_ground: None,
            note: None,
        }];
        let err = compile_gpu_scatter(&pal, &empty, &area)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("not_a_role"),
            "error should name unknown role: {err}"
        );

        // Exceeding MAX_SCATTER_RULES (17 distinct uncoalesceable rules) fails loudly.
        area.biome.gpu_scatter = (0..=MAX_SCATTER_RULES as u32)
            .map(|i| GpuScatterSpec {
                only_here: false,
                kind: GpuScatterKind::Pebble,
                roles: vec!["turf".into()],
                min_layer_weight: None,
                density: None,
                spacing_m: None,
                scale: None,
                reach_m: None,
                max_slope: None,
                altitude: None,
                clump_m: None,
                clump_strength: None,
                colors: None,
                roughness: None,
                wind: None,
                seed: Some(1000 + i),
                like_ground: None,
                note: None,
            })
            .collect();
        let err = compile_gpu_scatter(&pal, &empty, &area)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("16"),
            "error should cite max scatter rule budget: {err}"
        );
    }

    struct NoLandform;
    impl Landform for NoLandform {
        fn sample(&self, _x: f32, _z: f32, _bias: &dyn Fn(f32, f32) -> f32) -> LandformSample {
            LandformSample::default()
        }
    }
}
