//! The part of a play's world that is the same whoever enters, brought into
//! Engine's world while the title room still shows: the streamed land, the
//! town at the likely start, the camps, the dungeons near it, the pockets
//! and the wonders. The title room stands in a space of its own
//! ([`stand_title`]), so nothing of this is seen from it. A few milliseconds
//! a frame there; whatever is left when the player enters is done at full
//! speed behind the loading screen, by the same [`Backstage::step`].
use super::{bad, root, startup_mark};
use engine::error::EngineResult;
use engine::parallel::Job;
use engine::prelude::*;
use engine::stream::Surroundings;
use solvane_areas::continent::Continent;
use solvane_game::camps::PreparedCamps;
use solvane_game::dungeon::furnish::{Dungeons, Share};
use solvane_game::land::LandLoader;
use solvane_game::loading::{self, Phase};
use solvane_game::pockets::PocketWorld;
use solvane_game::shelf;
use solvane_game::towns::NearTowns;
use solvane_game::wonders::{PreparedWonders, Wonders};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The main thread's share of a frame while the title room shows.
const BEHIND_TITLE: Duration = Duration::from_millis(3);
/// And of a covered frame. The loading screen has its own thread, so this
/// only keeps the window answering; verify runs (fixed 1/60 s frames, slow
/// software GPU) take bigger steps.
fn covered_budget() -> Duration {
    Duration::from_millis(if engine::env::verify_run() { 400 } else { 100 })
}
/// What Engine may upload in a covered frame.
const COVERED_UPLOADS: Duration = Duration::from_millis(32);
/// The title room's space.
const HALL: &str = "title hall";
/// A start this near to where the world was made ready is the same start.
const SAME_START_M: f32 = 8.0;
/// Over the feet, where the player's eye will be.
const EYE_M: f32 = 2.0;

type CampProps = Option<BTreeMap<&'static str, Vec<engine::mesh::PreparedMesh>>>;

/// The front end lives in a space of its own, under the outdoor sky but
/// without the land: the world can be made in the default space meanwhile.
pub(super) fn stand_title(world: &mut World) -> EngineResult<()> {
    let hall = world.space(HALL)?;
    world.set_space_draws_environment(hall, true)?;
    world.in_space(hall)?;
    world.live_in(hall)
}

/// What goes on for as long as somebody plays.
pub(super) struct Stock {
    pub(super) towns: NearTowns,
    pub(super) dungeons: Dungeons,
}

/// What stands in the world for the play to take over.
pub(super) struct Shown {
    /// The sounds that stay where they are: kind and place.
    pub(super) emitters: Vec<(String, Vec3)>,
    /// The ground round the start came from the disk.
    pub(super) ground_kept: bool,
    /// The towns drawn on the way ([`super::town_arrived`] is still owed).
    pub(super) towns: Vec<String>,
    pub(super) camp_fires: Vec<Vec3>,
    pub(super) pocket_world: Option<PocketWorld>,
    pub(super) wonders: Option<Wonders>,
    pub(super) piece_meshes: usize,
}

/// Mutate only via [`Backstage::step`].
pub(super) struct Backstage {
    continent: Arc<Continent>,
    pockets_plan: Arc<solvane_areas::pockets::PocketPlan>,
    /// What the play takes over as soon as it is there.
    stock: Option<Stock>,
    animals_ready: bool,
    /// Reads the land's pictures and models, then registers them.
    loader: Option<LandLoader>,
    camp_props: CampProps,
    camps_job: Option<Job<EngineResult<PreparedCamps>>>,
    wonders_job: Option<JoinHandle<Result<PreparedWonders, String>>>,
    /// Where the player will stand, as far as known.
    feet: Option<Vec3>,
    /// The same worked out to the step (the town is planned for it).
    whereabouts: Option<Job<Result<Vec3, String>>>,
    /// The start whose towns are drawn.
    towns_at: Option<Vec3>,
    /// The start the land streams round while the camera is elsewhere.
    aimed_at: Option<Vec3>,
    /// The ground round a start, on its way from the disk.
    ground: Option<Job<Option<Surroundings>>>,
    /// The start it was last asked for.
    ground_at: Option<Vec3>,
    shown: Shown,
}

/// What [`Backstage::new`] is made of, from [`super::ahead::Stage`].
pub(super) struct Props {
    pub(super) continent: Arc<Continent>,
    pub(super) pockets_plan: Arc<solvane_areas::pockets::PocketPlan>,
    pub(super) towns: NearTowns,
    pub(super) loader: LandLoader,
    pub(super) dungeons: Dungeons,
    pub(super) camps_job: Job<EngineResult<PreparedCamps>>,
    pub(super) wonders_job: JoinHandle<Result<PreparedWonders, String>>,
    pub(super) whereabouts: Option<Job<Result<Vec3, String>>>,
}

impl Backstage {
    pub(super) fn new(p: Props) -> EngineResult<Self> {
        Ok(Backstage {
            continent: p.continent,
            pockets_plan: p.pockets_plan,
            stock: Some(Stock { towns: p.towns, dungeons: p.dungeons }),
            animals_ready: false,
            loader: Some(p.loader),
            camp_props: None,
            camps_job: Some(p.camps_job),
            wonders_job: Some(p.wonders_job),
            feet: None,
            whereabouts: p.whereabouts,
            towns_at: None,
            aimed_at: None,
            ground: None,
            ground_at: None,
            shown: Shown {
                emitters: vec![],
                ground_kept: false,
                towns: vec![],
                camp_fires: vec![],
                pocket_world: None,
                wonders: None,
                piece_meshes: 0,
            },
        })
    }

    /// The player will stand at `feet`: the town there is built from now on.
    pub(super) fn aim(&mut self, feet: Vec3) -> EngineResult<()> {
        self.whereabouts = None;
        self.feet = Some(feet);
        match self.stock.as_mut() {
            Some(stock) if !towns_arrive() => stock.towns.prepare_start(feet),
            _ => Ok(()),
        }
    }

    /// The same once the play has taken `towns` over: the host's world puts
    /// a guest at `feet`, and the ground there loads next.
    pub(super) fn aim_guest(&mut self, world: &mut World, towns: &mut NearTowns, feet: Vec3, cam: (f32, f32)) -> EngineResult<()> {
        self.feet = Some(feet);
        world.look_first_person(feet, cam.0, cam.1);
        if towns_arrive() {
            return Ok(());
        }
        towns.prepare_start(feet)
    }

    pub(super) fn continent(&self) -> &Arc<Continent> {
        &self.continent
    }

    /// Whether the land is made, and only what stands on it may be missing.
    pub(super) fn land_stands(&self) -> bool {
        self.loader.is_none()
    }

    /// A frame's work for the front end, which keeps its own space and
    /// camera. The stock stays with `self` until the play takes it.
    pub(super) fn step_behind_title(&mut self, world: &mut World) -> EngineResult<()> {
        let mut stock = self.take_stock()?;
        let spawning_in = world.spawning_in();
        world.in_space(engine::SpaceId::DEFAULT)?;
        let done = self.step(world, &mut stock.towns, &mut stock.dungeons);
        world.in_space(spawning_in)?;
        self.stock = Some(stock);
        done?;
        self.lend_eye(world)
    }

    /// The land and its detail come in round the start, not round the room.
    fn lend_eye(&mut self, world: &mut World) -> EngineResult<()> {
        if self.loader.is_some() || self.aimed_at == self.feet {
            return Ok(());
        }
        let Some(feet) = self.feet else { return Ok(()) };
        if let Some(stream) = world.stream_mut() {
            stream.set_focus(Some(feet));
            world.set_far_views(&[feet + Vec3::Y * EYE_M])?;
            self.aimed_at = self.feet;
        }
        Ok(())
    }

    /// The towns and dungeons, for the play. (From then on it lends them to
    /// [`Self::step`].)
    pub(super) fn take_stock(&mut self) -> EngineResult<Stock> {
        self.stock.take().ok_or_else(|| bad("the towns already went to a play"))
    }

    /// The play takes the world over: the camera goes to `feet` (for a guest
    /// only until [`Self::aim_guest`]).
    pub(super) fn open(&mut self, world: &mut World, feet: Vec3, yaw: f32, pitch: f32) -> EngineResult<()> {
        world.in_space(engine::SpaceId::DEFAULT)?;
        world.live_in(engine::SpaceId::DEFAULT)?;
        // The camera is there before Engine next ticks the stream, so its
        // workers never build land round the menu.
        world.look_first_person(feet, yaw, pitch);
        if self.aimed_at.take().is_some() {
            world.set_far_views(&[])?;
            if let Some(stream) = world.stream_mut() {
                stream.set_focus(None);
            }
        }
        Ok(())
    }

    /// Does what is ready to be done, for one frame. Whether everything
    /// stands. Call it with the default space to spawn in.
    pub(super) fn step(&mut self, world: &mut World, towns: &mut NearTowns, dungeons: &mut Dungeons) -> EngineResult<bool> {
        let covered = world.loading_shown();
        if covered {
            world.set_loading_upload_budget(Some(COVERED_UPLOADS));
        }
        // Never publish another slice into a backed-up renderer.
        if world.loading_uploads_pending() {
            return Ok(false);
        }
        if let Some(at) = self.whereabouts.as_ref().and_then(Job::poll) {
            let feet = at.map_err(bad)?.map_err(bad)?;
            self.whereabouts = None;
            self.feet = Some(feet);
            towns.prepare_start(feet)?;
        }
        let budget = if covered { covered_budget() } else { BEHIND_TITLE };
        let began = Instant::now();
        loop {
            let step = self.step_once(world, towns, dungeons, budget)?;
            // (Hundreds of small things: one for each covered frame would
            // take as many frames.)
            if step != Step::Did || !covered || began.elapsed() >= budget {
                return Ok(step == Step::Done);
            }
        }
    }

    /// One thing of what is left.
    fn step_once(&mut self, world: &mut World, towns: &mut NearTowns, dungeons: &mut Dungeons, budget: Duration) -> EngineResult<Step> {
        self.step_ground(world)?;
        if !self.animals_ready {
            // The cats' crowds (a far model per coat).
            towns.prepare_animals(world)?;
            self.animals_ready = true;
            return Ok(Step::Did);
        }
        if self.loader.is_some() {
            self.step_land(world, budget)?;
            // (Before the land's first frame, which would ask for all of it.)
            self.step_ground(world)?;
            return Ok(if self.loader.is_some() { Step::Waits } else { Step::Did });
        }
        let town = self.step_towns(world, towns, budget)?;
        if town == Step::Did {
            return Ok(Step::Did);
        }
        let camps = self.step_camps(world)?;
        if camps == Step::Did {
            return Ok(Step::Did);
        }
        let caves = self.step_dungeons(world, dungeons)?;
        if caves == Step::Did {
            return Ok(Step::Did);
        }
        let wonders = self.step_wonders(world)?;
        let waits = [(town, Phase::Towns), (camps, Phase::Camps), (caves, Phase::Dungeons), (wonders, Phase::Wonders)];
        if let Some((_, phase)) = waits.into_iter().find(|(s, _)| *s == Step::Waits) {
            tell(world, phase);
            return Ok(Step::Waits);
        }
        Ok(if wonders == Step::Done { Step::Done } else { Step::Did })
    }

    /// The ground round the start from the disk, where it is kept. The
    /// stream rests until it is read, so nothing is made twice.
    fn step_ground(&mut self, world: &mut World) -> EngineResult<()> {
        let there = |at: Option<Vec3>| at.zip(self.feet).is_some_and(|(a, b)| a.distance(b) < SAME_START_M);
        if let Some(feet) = self.feet.filter(|_| !there(self.ground_at)) {
            self.ground = Some(shelf::ground::read(self.continent.clone(), feet)?);
            self.ground_at = self.feet;
        }
        let Some(stream) = world.stream_mut() else { return Ok(()) };
        let Some(job) = &self.ground else { return Ok(()) };
        stream.hold(true);
        if let Some(read) = job.poll() {
            self.ground = None;
            stream.hold(false);
            let read = read.map_err(bad)?;
            self.shown.ground_kept = read.is_some();
            if let Some(made) = read {
                stream.take_up(made);
            }
        }
        Ok(())
    }

    fn step_land(&mut self, world: &mut World, budget: Duration) -> EngineResult<()> {
        let Some(l) = self.loader.as_mut() else { return Ok(()) };
        tell(world, l.phase());
        let Some(stats) = l.step(world, budget)? else {
            world.set_loading_progress(0.85 * l.progress());
            return Ok(());
        };
        startup_mark("land complete");
        let pocket_assets = l.take_pocket_assets();
        self.camp_props = l.take_camp_props();
        self.loader = None;
        self.shown.piece_meshes = stats.piece_meshes;
        let land = self.continent.clone();
        let pw = PocketWorld::spawn(
            world,
            self.pockets_plan.clone(),
            pocket_assets.as_ref(),
            &|x, z| land.drawn_height(x, z),
        )?;
        self.shown.emitters.extend(pw.audio_emitters.iter().map(|(kind, at)| (kind.clone(), *at)));
        self.shown.pocket_world = Some(pw);
        world.set_loading_progress(0.85);
        Ok(())
    }

    /// Every town near the start before the world shows (no pop-in on the
    /// first frames), built on the towns' thread and handed over in slices.
    /// SOLVANE_TOWNS=arrive: none, so the start's town comes in the way a
    /// town does that one walks up to.
    fn step_towns(&mut self, world: &mut World, towns: &mut NearTowns, budget: Duration) -> EngineResult<Step> {
        let Some(feet) = self.feet else { return Ok(Step::Waits) };
        let there = |at: Vec3| at.distance(feet) < SAME_START_M;
        if towns_arrive() || self.towns_at.is_some_and(there) {
            return Ok(Step::Done);
        }
        let began = Instant::now();
        let (came, done) = towns.draw_near(world, feet, budget)?;
        for id in came {
            solvane_game::gnote!("solvane: drew the town {id}");
            self.shown.towns.push(id);
        }
        if done {
            self.towns_at = Some(feet);
            return Ok(Step::Did);
        }
        // (A look at a thread that still builds costs nothing.)
        Ok(if began.elapsed() > Duration::from_micros(300) { Step::Did } else { Step::Waits })
    }

    fn step_camps(&mut self, world: &mut World) -> EngineResult<Step> {
        let Some(job) = self.camps_job.as_ref() else { return Ok(Step::Done) };
        let Some(result) = job.poll() else { return Ok(Step::Waits) };
        tell(world, Phase::Camps);
        self.camps_job = None;
        let dressed = result.map_err(bad)??.spawn(world, self.camp_props.take())?;
        let emitters = &mut self.shown.emitters;
        emitters.extend(dressed.fires.iter().map(|f| ("campfire".to_string(), *f)));
        emitters.extend(dressed.drums.iter().map(|d| ("war_drum".to_string(), *d)));
        self.shown.camp_fires = dressed.fires;
        Ok(Step::Did)
    }

    /// The dungeons one can see from the start; every other one is furnished
    /// when somebody comes near it.
    fn step_dungeons(&mut self, world: &mut World, dungeons: &mut Dungeons) -> EngineResult<Step> {
        let Some(feet) = self.feet else { return Ok(Step::Waits) };
        if dungeons.ready_near(feet) {
            return Ok(Step::Done);
        }
        let share = if world.loading_shown() { Share::covered(covered_budget()) } else { Share::SEEN };
        let fires = dungeons.step(world, &[feet], share, false)?;
        self.shown.emitters.extend(fires.into_iter().map(|(kind, at)| (kind.to_string(), at)));
        Ok(if dungeons.making() { Step::Waits } else { Step::Did })
    }

    fn step_wonders(&mut self, world: &mut World) -> EngineResult<Step> {
        if self.shown.wonders.is_some() {
            return Ok(Step::Done);
        }
        let Some(job) = self.wonders_job.take_if(|j| j.is_finished()) else {
            return Ok(Step::Waits);
        };
        tell(world, Phase::Wonders);
        let prepared = job.join().map_err(|_| bad("the wonders thread panicked"))?.map_err(bad)?;
        let w = Wonders::spawn(world, prepared, self.continent.dungeons.clone())?;
        self.shown.emitters.extend(w.sound_emitters().iter().map(|(kind, at)| (kind.clone(), *at)));
        self.shown.wonders = Some(w);
        Ok(Step::Did)
    }

    /// What stands, once [`Self::step`] said that all of it does.
    pub(super) fn strike(self) -> Shown {
        self.shown
    }
}

/// How far one part came in a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Work of this frame: enough for it.
    Did,
    /// For a thread that is not finished.
    Waits,
    Done,
}

/// The passage says what is done, once it shows.
fn tell(world: &World, phase: Phase) {
    if world.loading_shown() {
        loading::tell(phase);
    }
}

/// SOLVANE_TOWNS=arrive.
pub(super) fn towns_arrive() -> bool {
    super::setting("SOLVANE_TOWNS").as_deref() == Some("arrive")
}

/// The towns' drawing with their animals, for a play.
pub(super) fn near_towns(map: &Arc<solvane_game::towns::MapTowns>, continent: &Arc<Continent>) -> EngineResult<NearTowns> {
    Ok(NearTowns::new(map.clone())
        .with_livestock(solvane_game::livestock::Livestock::load(&root())?)
        .with_cats(solvane_game::town_cats::TownCats::load(&root(), continent.clone())?))
}
