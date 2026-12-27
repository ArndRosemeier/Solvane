//! Dungeons are furnished when someone comes near: the props, lamps, fires,
//! litter and solid boxes of one dungeon at a time are worked out on a thread
//! of low priority and then handed over to the world piece by piece, so that
//! no frame of play waits for them. What stands stays.
//!
//! The rock itself is the streamed land's (land.rs), and the host knows every
//! dungeon from the start: only what one sees and bumps into comes later.

use super::*;
use engine::parallel::Job;
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How far beyond the distance its things are drawn at a dungeon is begun:
/// a rider at a gallop needs 15 s for it.
const AHEAD_M: f32 = 250.0;
/// Collider boxes in one piece.
const BOXES: usize = 64;
/// Shapes that only stop a walker in one piece: they are cheap.
const SOLIDS: usize = 512;

/// How much of a dungeon one frame takes in. At least one piece goes in.
#[derive(Clone, Copy, Debug)]
pub struct Share {
    pub time: Duration,
    /// What the graphics card has to take in the same frame.
    pub vertices: usize,
}

impl Share {
    /// For a frame that somebody sees.
    pub const SEEN: Share = Share { time: Duration::from_millis(1), vertices: 60_000 };

    /// Behind a flight: drawn, but nobody steers.
    pub const FLIGHT: Share = Share { time: Duration::from_millis(6), vertices: 400_000 };

    /// What a frame of play has time to spare for; `None`: nothing in this one.
    fn spare(world: &mut World) -> Option<Share> {
        let time = Duration::try_from_secs_f32(world.spare_ms("dungeon") / 1000.0).unwrap_or(Duration::MAX);
        (!time.is_zero()).then(|| Share { time: time.min(Self::SEEN.time), ..Self::SEEN })
    }

    /// Behind the loading screen.
    pub fn covered(time: Duration) -> Share {
        Share { time, vertices: usize::MAX }
    }
}

/// What all dungeons share in the world.
#[derive(Default)]
pub(super) struct Kept {
    /// Registered once for all: Engine holds a few dozen materials, not one
    /// for every dungeon of the world.
    materials: BTreeMap<&'static str, CustomMaterialId>,
    falls: Option<Arc<engine_waterfalls::WaterfallMaterial>>,
    litter: crate::cave_litter::Owners,
}

type Put = Box<dyn FnOnce(&mut World, &mut Kept, &mut DungeonShown) -> EngineResult<()> + Send>;

/// One dungeon on its way into the world.
pub(super) struct Coming {
    pieces: VecDeque<(usize, Put)>,
    shown: DungeonShown,
}

/// Mutate only via [`Furnisher::step`].
enum Stage {
    Bare,
    Making(Job<EngineResult<Coming>>),
    Coming(Box<Coming>),
    Stands,
}

/// The dungeons that stand, with what moves and opens in them.
pub struct Dungeons {
    furnisher: Furnisher,
    pub hinges: crate::doors::Doors,
    pub rotors: Vec<tide::Rotor>,
    pub spills: Vec<spill::Spill>,
    /// What a quest takes away for whoever has done it (the chains of the realms).
    pub until_done: Vec<(EntityId, &'static str)>,
    pub embers: Vec<embers::Embers>,
    pub reveal: Option<underways::Reveal>,
    pub grille: Option<underways::sluice::Grille>,
    pub slime: Option<underways::slime::Warning>,
    pub ladders: Vec<ladder::Ladder>,
    pub lamps: usize,
    pub props: usize,
}

impl Dungeons {
    /// `looks` and `unlit` (chambers whose braziers a wonder replaces) in the
    /// order of the continent's dungeons.
    pub fn new(continent: Arc<Continent>, looks: Vec<DungeonLooks>, unlit: Vec<BTreeSet<String>>) -> EngineResult<Self> {
        Ok(Self {
            furnisher: Furnisher::new(continent, looks, unlit),
            hinges: crate::doors::Doors::new()?,
            rotors: vec![],
            spills: vec![],
            until_done: vec![],
            embers: vec![],
            reveal: None,
            grille: None,
            slime: None,
            ladders: vec![],
            lamps: 0,
            props: 0,
        })
    }

    /// Once a frame ([`Furnisher::step`]). Returns the fires of a dungeon
    /// that came in, for the sound: kind and place.
    pub fn step(&mut self, world: &mut World, near: &[Vec3], share: Option<Share>, alone: bool) -> EngineResult<Vec<(&'static str, Vec3)>> {
        let Some((k, shown)) = self.furnisher.step(world, near, share, alone)? else { return Ok(vec![]) };
        let warren = &self.furnisher.continent.dungeons[k];
        crate::gnote!("solvane: furnished the dungeon {}", warren.id());
        self.hinges.install(world, warren)?;
        self.rotors.extend(shown.rotors);
        self.spills.extend(shown.spills);
        self.until_done.extend(shown.until);
        self.embers.extend(shown.embers);
        self.ladders.extend(shown.ladders);
        if shown.grille.is_some() {
            self.grille = shown.grille;
        }
        if shown.reveal.is_some() {
            self.slime = Some(underways::slime::Warning::new(world)?);
            self.reveal = shown.reveal;
        }
        self.lamps += shown.lamps.len();
        self.props += shown.props;
        Ok(shown.fires)
    }

    /// Begins the nearest dungeon that can be seen from `feet`, before there
    /// is a world to put it into: [`Self::step`] takes it in.
    pub fn prepare_start(&mut self, feet: Vec3) -> EngineResult<()> {
        if self.making() || self.ready_near(feet) {
            return Ok(());
        }
        self.furnisher.begin_near(&[feet], false)
    }

    /// Whether a thread is making one: there is nothing to do but wait.
    pub fn making(&self) -> bool {
        self.furnisher.stages.iter().any(|s| matches!(s, Stage::Making(_)))
    }

    /// Whether every dungeon that can be seen from `feet` stands.
    pub fn ready_near(&self, feet: Vec3) -> bool {
        self.missing_near(feet).is_none()
    }

    /// The nearest dungeon that can be seen from `feet` and is not there yet.
    pub fn missing_near(&self, feet: Vec3) -> Option<&str> {
        self.furnisher.missing_near(feet)
    }
}

/// Furnishes the dungeons round whoever plays.
struct Furnisher {
    continent: Arc<Continent>,
    looks: Arc<Vec<DungeonLooks>>,
    /// Chambers whose braziers a wonder replaces, by dungeon.
    unlit: Arc<Vec<BTreeSet<String>>>,
    stages: Vec<Stage>,
    kept: Kept,
}

impl Furnisher {
    fn new(continent: Arc<Continent>, looks: Vec<DungeonLooks>, unlit: Vec<BTreeSet<String>>) -> Self {
        let n = continent.dungeons.len();
        assert_eq!((looks.len(), unlit.len()), (n, n), "every dungeon has its looks");
        Self {
            continent,
            looks: Arc::new(looks),
            unlit: Arc::new(unlit),
            stages: (0..n).map(|_| Stage::Bare).collect(),
            kept: Kept::default(),
        }
    }

    /// How far beyond its reach the nearest of `near` is from dungeon `k`
    /// (m, on the map; below 0 it belongs in the world).
    fn beyond(&self, near: &[Vec3], k: usize) -> f32 {
        let away = near.iter().map(|p| self.continent.dungeons[k].apart(p.x, p.z));
        away.fold(f32::MAX, f32::min) - self.looks[k].dressing.seen_m - AHEAD_M
    }

    fn wanted<'a>(&'a self, near: &'a [Vec3]) -> impl Iterator<Item = (f32, usize)> + 'a {
        let missing = |k: &usize| !matches!(self.stages[*k], Stage::Stands);
        (0..self.stages.len()).filter(missing).map(|k| (self.beyond(near, k), k)).filter(|(d, _)| *d < 0.0)
    }

    fn missing_near(&self, feet: Vec3) -> Option<&str> {
        (self.wanted(&[feet]))
            .filter(|(d, _)| *d < -AHEAD_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, k)| self.continent.dungeons[k].id())
    }

    /// Once a frame: takes `share` of a dungeon that is made into the world
    /// (`None`, while somebody plays: what the frame has time to spare for),
    /// or begins the nearest one that is missing round `near`. `alone`: the
    /// thread keeps to one core (somebody plays). Returns a dungeon and what
    /// moves and sounds in it on the frame its last piece is in.
    fn step(&mut self, world: &mut World, near: &[Vec3], share: Option<Share>, alone: bool) -> EngineResult<Option<(usize, DungeonShown)>> {
        if let Some(k) = self.stages.iter().position(|s| matches!(s, Stage::Making(_))) {
            let Stage::Making(job) = std::mem::replace(&mut self.stages[k], Stage::Bare) else { unreachable!() };
            // (Verify runs repeat frame by frame: they wait for the thread.)
            let made = if engine::env::verify_run() { Ok(job.wait()) } else { job.poll().ok_or(job) };
            match made {
                Ok(made) => {
                    let coming = made.map_err(bad)??;
                    self.stages[k] = Stage::Coming(Box::new(coming));
                }
                Err(job) => {
                    self.stages[k] = Stage::Making(job);
                    return Ok(None);
                }
            }
        }
        if let Some(k) = self.stages.iter().position(|s| matches!(s, Stage::Coming(_))) {
            let Stage::Coming(coming) = &mut self.stages[k] else { unreachable!() };
            let began = Instant::now();
            let Some(some) = share.or_else(|| Share::spare(world)) else { return Ok(None) };
            let all = coming.some(world, &mut self.kept, some)?;
            if share.is_none() {
                world.spend_spare(began);
            }
            if !all {
                return Ok(None);
            }
            let Stage::Coming(coming) = std::mem::replace(&mut self.stages[k], Stage::Stands) else { unreachable!() };
            return Ok(Some((k, coming.shown)));
        }
        self.begin_near(near, alone)?;
        Ok(None)
    }

    fn begin_near(&mut self, near: &[Vec3], alone: bool) -> EngineResult<()> {
        match self.wanted(near).min_by(|a, b| a.0.total_cmp(&b.0)) {
            Some((_, k)) => self.begin(k, alone),
            None => Ok(()),
        }
    }

    fn begin(&mut self, k: usize, alone: bool) -> EngineResult<()> {
        let (land, looks, unlit) = (self.continent.clone(), self.looks.clone(), self.unlit.clone());
        let make = move || {
            let warren = &land.dungeons[k];
            let _timed = crate::loading::timeline::span(format!("dungeon {}", warren.id()));
            let props = {
                let _timed = crate::loading::timeline::span("props of the dungeon");
                DungeonProps::load(&looks[k], &crate::pockets::props_dir())?
            };
            // As the voxels draw it: a stone set on the calculated height
            // hung 0.4 m over the rim of the Root Maw's mouth.
            let height = |x: f32, z: f32| land.drawn_height(x, z);
            let print = land.craters().print();
            let cave = crate::shelf::fetch(&format!("dungeon {}", warren.id()), print, || {
                PreparedCave::prepare(warren, &looks[k], &height, &unlit[k])
            })?;
            Ok(Coming::new(warren, cave, &props))
        };
        let job = Job::start("dungeon", move || if alone { one_thread().install(make) } else { engine::parallel::on_background_threads(make) });
        self.stages[k] = Stage::Making(job?);
        Ok(())
    }
}

/// Where a dungeon's loops run while somebody plays: spread over all cores
/// they made the frames stutter, for all their low priority.
fn one_thread() -> &'static rayon::ThreadPool {
    static ONE: std::sync::OnceLock<rayon::ThreadPool> = std::sync::OnceLock::new();
    ONE.get_or_init(|| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .thread_name(|_| "solvane-dungeon".into())
            .start_handler(|_| engine::parallel::background_thread())
            .build()
            .expect("a thread for the dungeons")
    })
}

impl Coming {
    /// `cave` cut into pieces, each no more than one frame can take. The
    /// copies are made here, on the thread that made the dungeon.
    pub(super) fn new(warren: &Warren, cave: PreparedCave, props: &DungeonProps) -> Self {
        let shown = DungeonShown { embers: embers::of(warren), ..DungeonShown::default() };
        let mut coming = Coming { pieces: VecDeque::new(), shown };
        let PreparedCave {
            ladders, live, until, drops, rotors, spills, reveal, grille, seen, lamps, fires, anchors,
            litter, stands, solids, bodies, rings, flames, glows, surfaces, waters,
        } = cave;
        coming.shown.embers.extend(drops);
        coming.shown.fires = fires;
        // What stops a walker first: nobody ever walks through what shows.
        let (batches, mut models, blocks) = litter.parts();
        let boxes: Vec<_> = solids.into_iter().chain(blocks).collect();
        for some in boxes.chunks(BOXES) {
            let some = some.to_vec();
            coming.put(0, move |world, _, _| {
                for (place, half) in some {
                    world.add_collider_box(place, half)?;
                }
                Ok(())
            });
        }
        let stood = stands.iter().flat_map(|(name, places)| prop_bodies::solids(&props.bodies[name], places));
        let stops: Vec<_> = bodies.into_iter().chain(stood).collect();
        for some in stops.chunks(SOLIDS) {
            let some = some.to_vec();
            coming.put(0, move |world, _, _| world.add_solids(some).map(|_| ()));
        }
        let always = live.into_iter().map(|l| (l, None));
        for (landmarks::Live { mesh, at, name, material }, quest) in always.chain(until.into_iter().map(|(l, q)| (l, Some(q)))) {
            coming.put(mesh.vertex_count(), move |world, kept, shown| {
                let id = world.place_prepared(mesh, at)?;
                let mat = shared_material(world, &mut kept.materials, name, || material)?;
                world.set_custom_material(id, mat)?;
                world.set_casts_shadow(id, false)?;
                shown.entities.push(id);
                shown.until.extend(quest.map(|q| (id, q)));
                Ok(())
            });
        }
        if let Some(gate) = grille {
            coming.put(0, move |world, _, shown| {
                shown.grille = Some(gate.spawn(world, &mut shown.entities)?);
                Ok(())
            });
        }
        if let Some(view) = reveal {
            coming.put(Share::SEEN.vertices, move |world, kept, shown| {
                let water = hoist::water_for(&mut kept.falls, world)?.clone();
                shown.reveal = Some(view.spawn(world, &mut shown.entities, water)?);
                Ok(())
            });
        }
        for fall in spills {
            coming.put(0, move |world, kept, shown| {
                let water = hoist::water_for(&mut kept.falls, world)?.clone();
                shown.spills.push(fall.spawn(water));
                Ok(())
            });
        }
        for wheel in rotors {
            coming.put(wheel.part().0.vertex_count(), move |world, _, shown| {
                let rotor = wheel.spawn(world)?;
                shown.entities.push(rotor.entity);
                shown.rotors.push(rotor);
                Ok(())
            });
        }
        for prepared in ladders {
            coming.put(0, move |world, _, shown| {
                let ladder = prepared.spawn(world)?;
                shown.entities.extend([ladder.lid, ladder.posts]);
                shown.ladders.push(ladder);
                Ok(())
            });
        }
        for (mesh, at) in rings.into_iter().chain(surfaces) {
            coming.put(mesh.vertex_count(), move |world, _, shown| {
                shown.entities.push(world.place_prepared(mesh, at)?);
                Ok(())
            });
        }
        for (hull, at) in flames {
            coming.put(hull.vertex_count(), move |world, kept, shown| {
                let burning = shared_material(world, &mut kept.materials, "fire", fires::material)?;
                let id = world.place_prepared(hull, at)?;
                world.set_custom_material(id, burning)?;
                world.set_casts_shadow(id, false)?;
                shown.entities.push(id);
                Ok(())
            });
        }
        for lamp in lamps {
            coming.put(0, move |world, _, shown| {
                if let Some(dust) = dust_in(&lamp) {
                    world.local_fog_mut().spawn(dust)?;
                }
                shown.lamps.push(world.add_lamp(lamp)?);
                Ok(())
            });
        }
        if let Some(rocks) = props.rocks.clone() {
            coming.put(0, move |world, _, _| anchors.spawn(world, &rocks, seen));
        }
        for batch in batches {
            let model = models.remove(&batch.0);
            let vertices = model.iter().flatten().map(|(mesh, _)| mesh.vertex_count()).sum();
            coming.put(vertices, move |world, kept, shown| {
                shown.litter += batch.1.len();
                crate::cave_litter::spawn_batch(world, batch, model, &mut kept.litter)
            });
        }
        for (name, places) in stands {
            coming.shown.props += places.len();
            let soft = props.bodies[&name].is_empty();
            for mesh in &props.meshes[&name] {
                let (mesh, places, name) = (mesh.clone(), places.clone(), name.clone());
                coming.put(mesh.vertex_count(), move |world, _, _| {
                    let id = world.spawn_lod_prepared(vec![(mesh, seen)])?;
                    for level in world.lod_levels(id)? {
                        world.set_name(level, name.as_str());
                        world.set_passable(level, soft)?;
                    }
                    world.set_lod_places(id, &places)
                });
            }
        }
        for (mesh, places) in glows {
            coming.lod(mesh, places, seen);
        }
        for water in waters {
            coming.put(0, move |world, _, _| world.add_still_water(water).map(|_| ()));
        }
        coming
    }

    fn put(&mut self, vertices: usize, put: impl FnOnce(&mut World, &mut Kept, &mut DungeonShown) -> EngineResult<()> + Send + 'static) {
        self.pieces.push_back((vertices, Box::new(put)));
    }

    fn lod(&mut self, mesh: PreparedMesh, places: Vec<Place>, seen: f32) {
        self.put(mesh.vertex_count(), move |world, _, _| {
            let id = world.spawn_lod_prepared(vec![(mesh, seen)])?;
            world.set_lod_places(id, &places)
        });
    }

    /// Puts pieces in until `share` is used up: whether all are in.
    fn some(&mut self, world: &mut World, kept: &mut Kept, share: Share) -> EngineResult<bool> {
        let began = Instant::now();
        let time = if engine::env::verify_run() { Duration::MAX } else { share.time };
        let mut vertices = 0;
        while let Some((n, put)) = self.pieces.pop_front() {
            put(world, kept, &mut self.shown)?;
            vertices += n;
            if vertices >= share.vertices || began.elapsed() >= time || world.picture_budget_spent() {
                break;
            }
        }
        Ok(self.pieces.is_empty())
    }

    /// The whole dungeon in one go (calibration, tests).
    pub(super) fn all(mut self, world: &mut World, kept: &mut Kept) -> EngineResult<DungeonShown> {
        while !self.some(world, kept, Share::covered(Duration::MAX))? {}
        Ok(self.shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_of(places: usize) -> Coming {
        let mut coming = Coming { pieces: VecDeque::new(), shown: DungeonShown::default() };
        for _ in 0..places {
            let mesh = Shape::box_at((0., 0., 0.), (1., 1., 1.), rgb(200, 190, 180)).unwrap().prepare();
            coming.lod(mesh, vec![Place::default()], 100.);
        }
        coming
    }

    #[test]
    fn a_seen_frame_takes_a_part_of_a_dungeon_and_a_covered_one_all_of_it() {
        let mut world = World::new();
        let mut coming = box_of(5);
        let two = Share { time: Duration::MAX, vertices: 2 * coming.pieces[0].0 };
        assert!(!coming.some(&mut world, &mut Kept::default(), two).unwrap());
        assert_eq!((world.entity_count(), coming.pieces.len()), (2, 3));
        assert!(coming.some(&mut world, &mut Kept::default(), Share::covered(Duration::MAX)).unwrap());
        assert_eq!(world.entity_count(), 5);
        // Even without any time something goes in, or it would never end.
        let mut slow = box_of(2);
        assert!(!slow.some(&mut world, &mut Kept::default(), Share { time: Duration::ZERO, vertices: 1 }).unwrap());
        assert!(slow.some(&mut world, &mut Kept::default(), Share { time: Duration::ZERO, vertices: 1 }).unwrap());
    }

    #[test]
    #[ignore = "slow: builds the whole continent and furnishes a dungeon"]
    fn only_the_dungeon_one_comes_near_is_furnished() {
        let data = solvane_base::repo::data();
        let land = Arc::new(crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap());
        let looks: Vec<_> = (land.dungeons.iter()).map(|w| DungeonLooks::for_warren(&data.join("looks/dungeons"), w).unwrap()).collect();
        let n = looks.len();
        let mut all = Furnisher::new(land.clone(), looks, vec![BTreeSet::new(); n]);
        let mut world = World::new();
        let sea = Vec3::new(-9000., 0., -9000.);
        assert_eq!(all.missing_near(sea), None);
        assert!(all.step(&mut world, &[sea], Some(Share::SEEN), true).unwrap().is_none());
        assert_eq!(world.entity_count(), 0, "nothing for someone far out at sea");
        let k = land.dungeons.iter().position(|w| w.id() == "barrow_hill").unwrap();
        let ([x0, y0, z0], [x1, _, z1]) = land.dungeons[k].bounds();
        let there = Vec3::new((x0 + x1) * 0.5, y0, (z0 + z1) * 0.5);
        assert_eq!(all.missing_near(there), Some("barrow_hill"));
        let (mut frames, mut lamps) = (0, 0);
        while all.missing_near(there).is_some() {
            match all.step(&mut world, &[there], Some(Share::SEEN), true).unwrap() {
                Some((which, shown)) => {
                    assert!(land.dungeons[which].apart(there.x, there.z) < AHEAD_M + 1200.);
                    lamps += shown.lamps.len();
                }
                None => std::thread::sleep(Duration::from_millis(2)),
            }
            frames += 1;
            assert!(frames < 60_000, "it never stands");
        }
        assert!(lamps > 0 && world.entity_count() > 0);
    }
}
