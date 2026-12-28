//! Wild animals in the open land: red deer at the wood edges, wild boar in
//! the woods, foxes, rabbits and pheasants in the grass. `data/wildlife.json`
//! says which kinds live where and how they meet people; Engine's `Herds`
//! walks, grazes and rests them, and runs them off when alarmed.
//!
//! Each animal near a player is also a unit in the host's fight
//! ([`Host::spawn_wild`]), so it can be targeted and hunted:
//!
//! - `flee` (deer, foxes, rabbits, pheasants): they lift their heads when
//!   someone comes near (`alert_m`), run at `flee_m`, and a blow sends the
//!   whole group off. They never fight back. Small game dies to one blow.
//! - `defend` (wild boar): they watch, and stand their ground; the one that
//!   is attacked charges (it leaves the herd and the host fights it like a
//!   mob) while the rest run. When it gives up it walks back and rejoins.
//!
//! A dying animal leaves the herd for its own body, which plays its death
//! clip (or, for the ones without one, topples over) and lies there as a
//! corpse to loot. Models and their far meshes are prepared on first use.
//! The offline check verifies the entire roster.

use crate::ambient::CritterLand;
use crate::bodies::Stands;
use crate::host::{Host, WildWay};
use engine::glam::Vec2;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::Continent;
use solvane_areas::height_memo::Remembered;
use solvane_areas::Area;
use solvane_base::flat;
use solvane_rules::fight::Depths;
use solvane_rules::{FightEvent, Rules, UnitId};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `data/wildlife.json`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WildFile {
    #[serde(rename = "_about", default)]
    pub about: String,
    pub deal: Deal,
    pub kinds: BTreeMap<String, WildKind>,
    pub animals: BTreeMap<String, WildAnimal>,
}

/// How herds are dealt round the player.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Deal {
    /// Square cells: each may hold one group of each kind.
    pub cell_m: f32,
    /// Cells within this are dealt...
    pub near_m: f32,
    /// ... and dropped beyond this.
    pub far_m: f32,
    /// Radius of the ground a group roams.
    pub pen_m: f32,
    /// Animals this close to a player are units in the fight (targetable).
    pub unit_m: f32,
}

impl Deal {
    fn cell(&self, x: f32, z: f32) -> (i32, i32) {
        let index = |v: f32| (v / self.cell_m).floor() as i32;
        (index(x), index(z))
    }

    fn margin(&self) -> f32 {
        self.pen_m.min(self.cell_m * 0.3)
    }
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Behaviour {
    Flee,
    Defend,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Where {
    Meadow,
    WoodEdge,
    Wood,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WildKind {
    /// Map region ids (`data/world/veridia/map.json`).
    pub regions: Vec<String>,
    pub habitat: Vec<Where>,
    /// Mutate only via WildFile::load. A kind has a density or surveyed
    /// roaming centres, never both. Wildlife::site resolves either for all callers.
    per_km2: Option<f32>,
    #[serde(default)]
    homes: Vec<[f32; 2]>,
    pub members: Vec<Member>,
    pub behaviour: Behaviour,
    pub alert_m: f32,
    pub flee_m: f32,
    /// How far an alarmed animal runs.
    pub run_m: f32,
    #[serde(default)]
    pub group: Option<[u32; 2]>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// `bestiary.json` creature id.
    pub creature: String,
    /// Key in `animals`.
    pub animal: String,
    /// How many of it (inclusive range).
    pub count: [u32; 2],
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WildAnimal {
    pub herd: AnimalSpec,
    /// Use the creature book's body-plan gestures and the engine's falls.
    #[serde(default)]
    pub shared_moves: bool,
    /// The charge of one that stands its ground (defaults to the herd run).
    #[serde(default)]
    pub run_fight: Option<String>,
    #[serde(default)]
    pub attack: Option<String>,
    #[serde(default)]
    pub hit: Option<String>,
    #[serde(default)]
    pub death: Option<String>,
    /// No death clip: the body tips over on its side.
    #[serde(default)]
    pub topple: bool,
}

impl WildAnimal {
    /// Wildlife has no individual scale on the wire. Use the middle of the
    /// herd range on guests, exact for a species with a single size.
    fn typical_scale(&self) -> f32 {
        self.herd.scale.map_or(1.0, |[lo, hi]| lo.midpoint(hi))
    }

    /// Takes the jerks out of every clip this animal plays.
    fn smooth(&self, model: &mut AnimatedModel) -> EngineResult<()> {
        let once = [&self.attack, &self.hit, &self.death];
        model.smooth_clips(
            self.herd.round_clips().chain(&self.run_fight),
            self.herd.once_clips().chain(once.into_iter().flatten()),
        )
    }
}

fn data_path(root: &Path) -> PathBuf {
    root.join("../data/wildlife.json")
}

fn models_dir(licensed: &Path) -> PathBuf {
    licensed.join("wildmesh3d")
}

impl WildFile {
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = data_path(root);
        let file: WildFile = solvane_base::files::read_json(&path)?;
        file.check()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(file)
    }

    /// Everything the file says must hang together.
    fn check(&self) -> Result<(), String> {
        let d = &self.deal;
        if !(d.cell_m > 10.0
            && d.near_m > 0.0
            && d.far_m > d.near_m
            && d.pen_m > 5.0
            && d.unit_m > 0.0)
        {
            return Err("deal: cell_m > 10, 0 < near_m < far_m, pen_m > 5 and unit_m > 0".into());
        }
        for (id, k) in &self.kinds {
            if k.members.is_empty() || k.regions.is_empty() || k.habitat.is_empty() {
                return Err(format!("kind {id} needs members, regions and a habitat"));
            }
            if k.per_km2.is_some() != k.homes.is_empty() || k.per_km2.is_some_and(|p| p < 0.0) {
                return Err(format!("kind {id}: give a nonnegative per_km2 or a list of homes"));
            }
            let mut cells = BTreeSet::new();
            for &[x, z] in &k.homes {
                let inside = |v: f32| {
                    let offset = v.rem_euclid(d.cell_m);
                    (d.margin()..=d.cell_m - d.margin()).contains(&offset)
                };
                if !inside(x) || !inside(z) || !cells.insert(d.cell(x, z)) {
                    return Err(format!("kind {id}: home [{x}, {z}] needs its own cell with room to roam"));
                }
            }
            if !(k.flee_m > 0.0 && k.alert_m >= k.flee_m && k.run_m > 0.0) {
                return Err(format!(
                    "kind {id}: 0 < flee_m <= alert_m, run_m > 0"
                ));
            }
            for m in &k.members {
                if m.count[0] > m.count[1] {
                    return Err(format!("kind {id}: member {} count is backwards", m.animal));
                }
                if !self.animals.contains_key(&m.animal) {
                    return Err(format!("kind {id}: no animal {}", m.animal));
                }
            }
            if k.members.iter().all(|m| m.count[1] == 0) {
                return Err(format!("kind {id} can never have an animal"));
            }
            if k.behaviour == Behaviour::Defend {
                for m in &k.members {
                    if self.animals[&m.animal].attack.is_none() {
                        return Err(format!(
                            "kind {id} defends, but {} has no attack clip",
                            m.animal
                        ));
                    }
                }
            }
        }
        for (id, a) in &self.animals {
            if a.death.is_some() == a.topple {
                return Err(format!(
                    "animal {id}: give it a death clip or topple: true (one of them)"
                ));
            }
        }
        Ok(())
    }

    /// Every clip the data names, by model file.
    fn clips(&self) -> Vec<(String, String)> {
        let mut v = vec![];
        for a in self.animals.values() {
            let h = &a.herd;
            let mut names: Vec<&String> = vec![&h.idle, &h.walk];
            names.extend(h.idles.iter());
            names.extend(h.graze.iter());
            names.extend(h.graze_walk.iter());
            names.extend(h.run.iter());
            if let Some(r) = &h.rest {
                names.push(&r.lying);
                names.extend(r.down.iter());
                names.extend(r.up.iter());
            }
            names.extend(a.run_fight.iter());
            names.extend(a.attack.iter());
            names.extend(a.hit.iter());
            names.extend(a.death.iter());
            for n in names {
                v.push((h.file.clone(), n.clone()));
            }
        }
        v
    }
}

/// The model files the wildlife needs that are not there (and the data file
/// when it cannot be read or does not hang together).
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    let Ok(file) = WildFile::load(root) else {
        return vec![data_path(root)];
    };
    let dir = models_dir(&crate::bodies::assets(root));
    let mut files: Vec<PathBuf> = file
        .animals
        .values()
        .map(|a| dir.join(&a.herd.file))
        .collect();
    files.sort();
    files.dedup();
    files.retain(|f| !f.is_file());
    files
}

/// One animal of a dealt group.
struct Beast {
    index: usize,
    animal: String,
    creature: String,
    level: u32,
    unit: Option<UnitId>,
    /// Out of the herd: fighting, dying or dead (drawn by [`Body`]).
    taken: bool,
}

struct Group {
    kind: String,
    herd: HerdId,
    beasts: Vec<Beast>,
    /// Seconds until the next alert or alarm may sound.
    calm_s: f32,
}

/// A taken animal's own body.
struct Body {
    entity: EntityId,
    animal: String,
    cell: (i32, i32),
    index: usize,
    feet: Vec3,
    heading: crate::bodies::heading::Heading,
    scale: f32,
    /// Seconds since it died (it topples or plays its death clip).
    dead_s: Option<f32>,
    /// Whether it swims, and how it lies along its way then.
    swims: bool,
    afloat: crate::bodies::swims::Afloat,
}

impl Body {
    /// Puts it at `to`, on the `floor` or as deep in the water as its fight
    /// takes it. Says how fast it swims (m/s).
    fn swim_to(&mut self, host: &mut Host, unit: UnitId, mut to: Vec3, floor: f32, level: Option<f32>, dt: f32) -> f32 {
        // About a metre of beast: back and head out.
        let tall = 1.0 * self.scale;
        let water = Depths { ground: floor, float: crate::land::afloat_y(level, floor, tall) };
        to.y = host.mob_depth(unit, to.y, tall, water, Some(dt));
        self.swims = water.afloat();
        let mps = self.afloat.follow((to - self.feet) / dt.max(1e-3), self.swims, dt);
        self.feet = to;
        mps
    }
}

/// What [`Wildlife::update`] reports.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WildStats {
    pub groups: usize,
    pub animals: usize,
    pub units: usize,
    pub alarms: usize,
    pub fighting: usize,
    pub dead: usize,
}

/// Mutate only via Wildlife::prepare, before the herd and individual share the model.
struct PreparedAnimal {
    model: Arc<AnimatedModel>,
    rig: Arc<LifeRig>,
    kind: Animal,
    size: (f32, f32),
    graph: AnimGraph,
}

/// The wild animals round the players.
pub struct Wildlife {
    file: WildFile,
    licensed: PathBuf,
    land: CritterLand,
    /// The ground as drawn, which the animals stand and walk on.
    ground: Arc<Remembered>,
    herds: Herds,
    kinds: BTreeMap<String, AnimalKind>,
    pending: BTreeMap<String, engine::parallel::Job<Result<PreparedAnimal, String>>>,
    models: BTreeMap<String, Arc<AnimatedModel>>,
    /// How each animal is built, for standing on the ground as it is.
    rigs: BTreeMap<String, Arc<LifeRig>>,
    graphs: BTreeMap<String, AnimGraph>,
    groups: BTreeMap<(i32, i32, usize), Group>,
    bodies: BTreeMap<UnitId, Body>,
    /// Each animal's height and half length (its model's bounds), metres.
    sizes: BTreeMap<String, (f32, f32)>,
    /// Cells dealt (some hold no group), so each is dealt once while near.
    dealt: BTreeSet<(i32, i32)>,
    seed: u64,
    alarms: usize,
}

fn hash(seed: u64, a: i64, b: i64, c: u64) -> u64 {
    engine::rng::mix64(
        seed ^ (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ c.wrapping_mul(0x1656_67B1_9E37_79F9),
    )
}

use engine::rng::unit_of_u64 as unit;

/// A level for `creature` in `zone`: inside both ranges (the creature's
/// own when they do not meet).
fn level(rules: &Rules, creature: &str, zone: &str, h: u64) -> EngineResult<u32> {
    let def = rules
        .creature(creature)
        .map_err(|e| EngineError::InvalidValue(format!("data/wildlife.json: {e}")))?;
    let (mut lo, mut hi) = (def.levels[0], def.levels[1]);
    if let Some(z) = rules.bestiary.zones.iter().find(|z| z.id == zone) {
        let (a, b) = (lo.max(z.levels[0]), hi.min(z.levels[1]));
        if a <= b {
            (lo, hi) = (a, b);
        }
    }
    Ok(lo + (h % (hi - lo + 1) as u64) as u32)
}

impl Wildlife {
    /// The same herds in play and when surveying destinations.
    pub const WORLD_SEED: u64 = 0x3117_D11F;

    pub fn load(
        root: &Path,
        area: Arc<Area>,
        continent: Arc<Continent>,
        seed: u64,
    ) -> EngineResult<Self> {
        let file = WildFile::load(root).map_err(EngineError::InvalidValue)?;
        Ok(Self {
            file,
            licensed: crate::bodies::assets(root),
            ground: Arc::new(Remembered::new(continent.clone())),
            land: CritterLand { area, continent },
            herds: Herds::new(),
            kinds: BTreeMap::new(),
            pending: BTreeMap::new(),
            models: BTreeMap::new(),
            rigs: BTreeMap::new(),
            graphs: BTreeMap::new(),
            groups: BTreeMap::new(),
            bodies: BTreeMap::new(),
            sizes: BTreeMap::new(),
            dealt: BTreeSet::new(),
            seed,
            alarms: 0,
        })
    }

    /// Full clip validation for offline checks. Runtime uses the same worker
    /// preparation only for species encountered by a player.
    pub fn check(&mut self, rules: &Rules) -> EngineResult<()> {
        self.check_rules(rules)?;
        for animal in self.file.animals.keys() {
            self.prepare(animal)().map_err(EngineError::InvalidValue)?;
        }
        Ok(())
    }

    pub fn check_rules(&self, rules: &Rules) -> EngineResult<()> {
        for (id, k) in &self.file.kinds {
            for m in &k.members {
                rules.creature(&m.creature).map_err(|e| {
                    EngineError::InvalidValue(format!("data/wildlife.json kind {id}: {e}"))
                })?;
            }
        }
        Ok(())
    }

    fn prepare(
        &self,
        animal: &str,
    ) -> impl FnOnce() -> Result<PreparedAnimal, String> + Send + 'static {
        let licensed = self.licensed.clone();
        let name = animal.to_string();
        let mut wild = self.file.animals[animal].clone();
        let clips = self.file.clips();
        move || {
            let dir = models_dir(&licensed);
            let scale = wild.typical_scale();
            let spec = &mut wild.herd;
            let mut model = crate::character::load_model(dir.join(&spec.file), &dir)
                .map_err(|e| e.to_string())?;
            let size = crate::bodies::model_extent(&model);
            let rig = Arc::new(LifeRig::of(&model));
            let stands = if wild.shared_moves {
                let stands = Stands::roaming(&licensed, &mut model, &rig, &spec.idle, size.0 * scale)
                    .map_err(|e| e.to_string())?;
                spec.idles.extend(stands.fidgets.iter().cloned());
                stands
            } else {
                Stands::default()
            };
            for (file, clip) in clips {
                if file == spec.file && model.find_clip(&clip).is_none() {
                    return Err(format!("data/wildlife.json: {file} has no clip {clip:?}"));
                }
            }
            wild.smooth(&mut model).map_err(|e| e.to_string())?;
            let model = Arc::new(model);
            let animal = wild.herd.animal(&name, model.clone());
            // A spread wing can still fill the view at the usual herd cutoff.
            let near = detail_range(size, animal.scale.1, animal.near_m, animal.far_m);
            let limit = animal.max_near;
            let kind = animal.near(near, limit).prepare_far();
            let graph = Self::graph(&wild, &model, &stands);
            Ok(PreparedAnimal { model, rig, kind, size, graph })
        }
    }

    fn ready(&mut self, animal: &str) -> EngineResult<bool> {
        if self.kinds.contains_key(animal) {
            return Ok(true);
        }
        let Some(job) = self.pending.get(animal) else {
            let job = engine::parallel::Job::start("nearby wildlife", self.prepare(animal))
                .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
            self.pending.insert(animal.to_owned(), job);
            return Ok(false);
        };
        let Some(result) = job.poll() else {
            return Ok(false);
        };
        self.pending.remove(animal);
        let PreparedAnimal { model, rig, kind, size, graph } =
            result.and_then(|m| m).map_err(EngineError::InvalidValue)?;
        let key = self.herds.add_rigged_animal(kind, rig.clone())?;
        self.models
            .insert(self.file.animals[animal].herd.file.clone(), model);
        self.rigs.insert(animal.to_owned(), rig);
        self.graphs.insert(animal.to_owned(), graph);
        self.sizes.insert(animal.to_owned(), size);
        self.kinds.insert(animal.to_owned(), key);
        Ok(true)
    }

    fn model(&self, file: &str) -> EngineResult<Arc<AnimatedModel>> {
        self.models
            .get(file)
            .cloned()
            .ok_or_else(|| EngineError::InvalidValue(format!("wildlife model {file} is not ready")))
    }

    /// The body graph of a taken animal: idle, run (matched to its speed),
    /// attack (trigger), hit (trigger) and death (flag).
    fn graph(a: &WildAnimal, model: &AnimatedModel, stands: &Stands) -> AnimGraph {
        let run = a
            .run_fight
            .clone()
            .or(a.herd.run.clone())
            .unwrap_or(a.herd.walk.clone());
        let run_mps = model.stance_speed(&run).unwrap_or(4.0).max(0.5) * a.typical_scale();
        let mut g = AnimGraph::new("idle")
            .state(stands.idle(model, &a.herd.idle))
            .state(AnimState::looped("run", run).match_speed("speed", run_mps))
            .transition("idle", "run", When::above("speed", 0.6))
            .blend(0.2)
            .transition("run", "idle", When::below("speed", 0.3))
            .blend(0.25);
        if let Some(c) = &a.attack {
            g = g
                .state(AnimState::once("attack", c.clone()).then("idle"))
                .transition_any("attack", When::trigger("attack"))
                .blend(0.1)
                .transition("attack", "run", When::above("speed", 1.2))
                .blend(0.2);
        }
        if let Some(c) = &a.hit {
            g = g
                .state(AnimState::once("hit", c.clone()).then("idle"))
                .transition_any("hit", When::trigger("hit"))
                .blend(0.1);
        }
        if let Some(c) = &a.death {
            g = g
                .state(AnimState::once("death", c.clone()).lifeless())
                .transition_any("death", When::flag("dead", true))
                .blend(0.15);
        }
        // Afloat it paddles with the legs it walks on.
        let swims = crate::bodies::swims::Swims::paddling(&a.herd.walk, run_mps);
        swims.install(g, ["idle", "run"], a.attack.is_some())
    }

    fn habitat(&self, x: f32, z: f32) -> Option<Where> {
        match self.land.habitat(x, z) {
            Habitat::Meadow => Some(Where::Meadow),
            Habitat::WoodEdge => Some(Where::WoodEdge),
            Habitat::Wood => Some(Where::Wood),
            _ => None,
        }
    }

    /// The region id at a point.
    fn region(&self, x: f32, z: f32) -> &str {
        let c = &self.land.continent;
        &c.map.regions[c.region_index(x, z)].id
    }

    /// Where cell (cx, cz) holds a group of kind number `ki`, if it holds
    /// one: the cell's hash and the pen's middle.
    fn site(&self, cx: i32, cz: i32, ki: usize, k: &WildKind) -> Option<(u64, f32, f32)> {
        let d = &self.file.deal;
        let h = hash(self.seed, cx as i64, cz as i64, ki as u64 + 1);
        let [x, z] = if let Some(density) = k.per_km2 {
            if unit(h) >= density * (d.cell_m / 1000.0).powi(2) {
                return None;
            }
            let m = d.margin();
            let axis = |cell: i32, salt| {
                cell as f32 * d.cell_m + m + unit(hash(h, salt, 0, 0)) * (d.cell_m - 2.0 * m)
            };
            [axis(cx, 1), axis(cz, 2)]
        } else {
            *k.homes.iter().find(|&&[x, z]| d.cell(x, z) == (cx, cz))?
        };
        if !k.regions.iter().any(|r| r == self.region(x, z)) {
            return None;
        }
        if !self.habitat(x, z).is_some_and(|w| k.habitat.contains(&w)) {
            return None;
        }
        Some((h, x, z))
    }

    /// The nearest place within `max_m` of `from` where a group of `kind`
    /// lives (for shots: start the player near one). An unknown kind is an
    /// error; `None` when there is none that near.
    pub fn find(&self, kind: &str, from: Vec2, max_m: f32) -> EngineResult<Option<Vec2>> {
        let ki = (self.file.kinds.keys().position(|k| k == kind)).ok_or_else(|| {
            let known: Vec<&String> = self.file.kinds.keys().collect();
            EngineError::InvalidValue(format!("no wild kind {kind:?} (known: {known:?})"))
        })?;
        let k = &self.file.kinds[kind];
        let (c0x, c0z) = self.file.deal.cell(from.x, from.y);
        let reach = (max_m / self.file.deal.cell_m).ceil() as i32;
        let mut best: Option<(f32, Vec2)> = None;
        for cx in c0x - reach..=c0x + reach {
            for cz in c0z - reach..=c0z + reach {
                if let Some((_, x, z)) = self.site(cx, cz, ki, k) {
                    let at = Vec2::new(x, z);
                    let dist = at.distance(from);
                    if dist <= max_m && best.is_none_or(|b| dist < b.0) {
                        best = Some((dist, at));
                    }
                }
            }
        }
        Ok(best.map(|b| b.1))
    }

    /// Deals the groups of cell (cx, cz).
    fn deal_cell(
        &mut self,
        world: &mut World,
        rules: &Rules,
        cx: i32,
        cz: i32,
    ) -> EngineResult<bool> {
        let mut complete = true;
        let d = self.file.deal.clone();
        let kinds: Vec<(usize, String, WildKind)> = (self.file.kinds.iter().enumerate())
            .map(|(i, (id, k))| (i, id.clone(), k.clone()))
            .collect();
        for (ki, id, k) in kinds {
            if self.groups.contains_key(&(cx, cz, ki)) {
                continue;
            }
            let Some((h, x, z)) = self.site(cx, cz, ki, &k) else {
                continue;
            };
            let mut ready = true;
            for mem in &k.members {
                ready &= self.ready(&mem.animal)?;
            }
            if !ready {
                complete = false;
                continue;
            }
            let pen: Vec<Vec2> = (0..10)
                .map(|i| {
                    let a = i as f32 / 10.0 * std::f32::consts::TAU;
                    let r = d.pen_m * (0.8 + 0.3 * unit(hash(h, 3, i, 0)));
                    Vec2::new(x + a.cos() * r, z + a.sin() * r)
                })
                .collect();
            let mut herd = Herd::new(pen).seed(h as u32);
            let mut beasts = vec![];
            let zone = self.region(x, z).to_string();
            for (mi, mem) in k.members.iter().enumerate() {
                let span = mem.count[1] - mem.count[0] + 1;
                let n = mem.count[0] + (hash(h, 4, mi as i64, 0) % span as u64) as u32;
                if n == 0 {
                    continue;
                }
                let kind = self.kinds[&mem.animal];
                herd = herd.animals(kind, n as usize);
                for _ in 0..n {
                    beasts.push(Beast {
                        index: 0,
                        animal: mem.animal.clone(),
                        creature: mem.creature.clone(),
                        level: 1,
                        unit: None,
                        taken: false,
                    });
                }
            }
            if beasts.is_empty() {
                continue;
            }
            let ground = self.ground.clone();
            let id_ = self.herds.add_herd(world, herd, &|x, z| ground.drawn_height(x, z))?;
            // The herd lists its animals in the order they were added.
            for (b, v) in beasts.iter_mut().zip(self.herds.animals(id_)) {
                b.index = v.index;
            }
            for (bi, b) in beasts.iter_mut().enumerate() {
                b.level = level(rules, &b.creature, &zone, hash(h, 5, bi as i64, 0))?;
            }
            self.groups.insert(
                (cx, cz, ki),
                Group {
                    kind: id,
                    herd: id_,
                    beasts,
                    calm_s: 0.0,
                },
            );
        }
        Ok(complete)
    }

    fn drop_group(&mut self, world: &mut World, host: &mut Host, key: (i32, i32, usize)) {
        let Some(g) = self.groups.remove(&key) else {
            return;
        };
        for b in &g.beasts {
            if let Some(u) = b.unit {
                // A corpse already has its own body. Its herd can leave.
                if host.has_loot(u) {
                    continue;
                }
                host.park_wild(u);
                if let Some(body) = self.bodies.remove(&u) {
                    world.despawn(body.entity);
                }
            }
        }
        self.herds.remove_herd(world, g.herd);
    }

    fn stream_cells(
        &mut self,
        world: &mut World,
        host: &mut Host,
        players: &[Vec3],
        d: &Deal,
    ) -> EngineResult<()> {
        // The host can reuse a faded animal's unit this frame. Detach the
        // old body and its group reference before any new animal can claim it.
        self.bodies.retain(|&u, b| {
            if host.mob(u).is_some_and(|m| !m.gone()) {
                return true;
            }
            world.despawn(b.entity);
            for (_, group) in self
                .groups
                .range_mut((b.cell.0, b.cell.1, 0)..=(b.cell.0, b.cell.1, usize::MAX))
            {
                if let Some(beast) = group.beasts.iter_mut().find(|x| x.unit == Some(u)) {
                    beast.unit = None;
                    break;
                }
            }
            false
        });
        // A cell belongs to the union, even if the host stays in another town.
        let centre = |cx: i32, cz: i32| {
            Vec3::new(
                (cx as f32 + 0.5) * d.cell_m,
                0.0,
                (cz as f32 + 0.5) * d.cell_m,
            )
        };
        let within = |p: Vec3, r: f32| players.iter().any(|&player| flat::dist(p, player) <= r);
        let mut visited = BTreeSet::new();
        for p in players {
            let span = |v: f32| {
                ((v - d.near_m) / d.cell_m).floor() as i32
                    ..=((v + d.near_m) / d.cell_m).floor() as i32
            };
            for cx in span(p.x) {
                for cz in span(p.z) {
                    if !self.dealt.contains(&(cx, cz))
                        && flat::dist(centre(cx, cz), *p) <= d.near_m
                        && visited.insert((cx, cz))
                        && self.deal_cell(world, host.rules(), cx, cz)?
                    {
                        self.dealt.insert((cx, cz));
                    }
                }
            }
        }
        let far: Vec<(i32, i32, usize)> = self
            .groups
            .keys()
            .filter(|k| !within(centre(k.0, k.1), d.far_m))
            .copied()
            .collect();
        for k in far {
            // A boar may have chased a player well outside its home cell.
            let busy = self.groups[&k].beasts.iter().any(|b| {
                b.unit.is_some_and(|u| {
                    host.fight().unit(u).engaged()
                        && host
                            .mob(u)
                            .is_some_and(|m| within(Vec3::from_array(m.feet), d.far_m))
                })
            });
            if !busy {
                self.drop_group(world, host, k);
            }
        }
        // No fresh deal on top of a pile of unclaimed loot.
        let loot_cells: BTreeSet<_> = self
            .bodies
            .iter()
            .filter(|(u, _)| host.has_loot(**u))
            .map(|(_, b)| b.cell)
            .collect();
        self.dealt
            .retain(|&(cx, cz)| within(centre(cx, cz), d.far_m) || loot_cells.contains(&(cx, cz)));

        Ok(())
    }

    /// Every frame. `players` are living players’ feet and `unnoticed[i]` is true for a player the animals
    /// do not notice (the GM power Aggro Off).
    pub fn update(
        &mut self,
        world: &mut World,
        host: &mut Host,
        players: &[Vec3],
        unnoticed: &[bool],
        dt: f32,
    ) -> EngineResult<WildStats> {
        if unnoticed.len() != players.len() {
            return Err(EngineError::InvalidValue(format!(
                "wildlife: {} players but {} unnoticed flags",
                players.len(),
                unnoticed.len()
            )));
        }
        let d = self.file.deal.clone();
        // Steps over 0.5 ms are named in hitch.log.
        let mut t = std::time::Instant::now();
        let mut mark = |world: &mut World, name: &str| {
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            t = std::time::Instant::now();
            if ms >= 0.5 {
                world.hitch_span(name, ms, "");
            }
        };
        self.stream_cells(world, host, players, &d)?;
        mark(world, "wildlife: deal and drop");
        // 2. Walk them.
        let (c, stands) = (self.land.continent.clone(), self.ground.clone());
        let ground = |x: f32, z: f32| stands.drawn_height(x, z);
        self.herds.tick(world, dt, &ground)?;
        mark(world, "wildlife: herds walk");

        // 3. They notice people.
        let keys: Vec<(i32, i32, usize)> = self.groups.keys().copied().collect();
        for key in &keys {
            let g = self.groups.get_mut(key).expect("listed");
            g.calm_s = (g.calm_s - dt).max(0.0);
            let k = &self.file.kinds[&g.kind];
            let centre = self
                .herds
                .animals(g.herd)
                .fold((Vec2::ZERO, 0), |(s, n), v| (s + v.at, n + 1));
            if centre.1 == 0 {
                continue;
            }
            let mid = centre.0 / centre.1 as f32;
            // A player with Aggro Off (GM) does not alarm them.
            let near = players
                .iter()
                .enumerate()
                .filter(|(i, _)| !unnoticed[*i])
                .map(|(_, p)| p)
                .map(|p| (Vec2::new(p.x, p.z), Vec2::new(p.x, p.z).distance(mid)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((from, dist)) = near else { continue };
            if g.calm_s > 0.0 {
                continue;
            }
            if dist < k.flee_m && k.behaviour == Behaviour::Flee {
                self.herds.alarm(g.herd, from, k.alert_m + d.pen_m, k.run_m);
                g.calm_s = 3.0;
                self.alarms += 1;
            } else if dist < k.alert_m {
                self.herds.alert(g.herd, from, k.alert_m + d.pen_m);
                g.calm_s = 4.0;
            }
        }

        mark(world, "wildlife: notice");
        // 4. Units in the fight for the animals near a player.
        let mut views: HashMap<(HerdId, usize), AnimalView> = HashMap::new();
        for g in self.groups.values() {
            for v in self.herds.animals(g.herd) {
                views.insert((g.herd, v.index), v);
            }
        }
        for key in &keys {
            let Some(g) = self.groups.get_mut(key) else {
                continue;
            };
            let way = match self.file.kinds[&g.kind].behaviour {
                Behaviour::Flee => WildWay::Flee,
                Behaviour::Defend => WildWay::Defend,
            };
            for b in &mut g.beasts {
                if b.taken {
                    continue;
                }
                let Some(v) = views.get(&(g.herd, b.index)) else {
                    continue;
                };
                let at = Vec3::new(v.at.x, ground(v.at.x, v.at.y), v.at.y);
                let close = players
                    .iter()
                    .map(|p| flat::dist(*p, at))
                    .fold(f32::MAX, f32::min);
                match b.unit {
                    None if close < d.unit_m => {
                        let u = host
                            .spawn_wild(&b.creature, b.level, at.to_array(), v.yaw, way)
                            .map_err(EngineError::InvalidValue)?;
                        b.unit = Some(u);
                    }
                    Some(u) if close > d.unit_m + 15.0 && !host.fight().unit(u).engaged() => {
                        host.park_wild(u);
                        b.unit = None;
                    }
                    Some(u) => host.report_wild(u, at.to_array(), v.yaw),
                    None => {}
                }
            }
        }

        // 5. Blows and deaths: the hit one and its group react.
        for key in &keys {
            let Some(g) = self.groups.get(key) else {
                continue;
            };
            let k = self.file.kinds[&g.kind].clone();
            let herd = g.herd;
            let mut take = vec![];
            let mut alarm_from = None;
            for b in &g.beasts {
                let Some(u) = b.unit else { continue };
                if b.taken {
                    continue;
                }
                let fu = host.fight().unit(u);
                let attacker = fu.target().map(|t| host.fight().unit(t).pos());
                if !fu.alive() {
                    take.push((b.index, u));
                    alarm_from = alarm_from.or(attacker).or(Some(fu.pos()));
                } else if fu.engaged() {
                    alarm_from = alarm_from.or(attacker);
                    if k.behaviour == Behaviour::Defend {
                        take.push((b.index, u));
                    }
                }
            }
            if let Some(p) = alarm_from {
                self.herds.alarm(herd, Vec2::new(p[0], p[2]), 1e4, k.run_m);
                self.alarms += 1;
            }
            for (index, u) in take {
                self.take(world, host, *key, index, u)?;
            }
        }

        // 6. The taken ones: fighting boar move as the host says; the dead
        // lie, then go when the host lets the corpse fade.
        let units: Vec<UnitId> = self.bodies.keys().copied().collect();
        for u in units {
            let alive = host.fight().unit(u).alive();
            let gone = host.mob(u).is_none_or(|m| m.gone());
            let b = self.bodies.get_mut(&u).expect("listed");
            if gone {
                world.despawn(b.entity);
                self.bodies.remove(&u);
                continue;
            }
            if !alive {
                let first = b.dead_s.is_none();
                let t = b.dead_s.get_or_insert(0.0);
                *t += dt;
                let a = &self.file.animals[&b.animal];
                if a.topple {
                    // Onto its side over 0.35 s, then still.
                    let roll = (*t / 0.35).min(1.0) * 88.0;
                    world.set_place(
                        b.entity,
                        Place::new(b.feet.x, b.feet.y, b.feet.z)
                            .with_yaw_deg(b.heading.deg())
                            .with_roll_deg(roll)
                            .with_scale(b.scale),
                    )?;
                    world.set_anim_value(b.entity, "speed", 0.0)?;
                } else if first {
                    world.set_anim_value(b.entity, "speed", 0.0)?;
                    world.set_anim_flag(b.entity, "dead", true)?;
                }
                continue;
            }
            // Fighting (a boar that stood its ground).
            match host.mob_order(u, dt) {
                Some(o) => {
                    // Round trunks and rocks, like the camps' mobs.
                    let (mut f, held) = match o.teleport {
                        Some(t) => (Vec3::from_array(t), false),
                        None => crate::land::ordered_step(world, b.feet, &o, dt, |p| ground(p.x, p.z)),
                    };
                    // Afloat in deep water (about a metre of beast: back and head out).
                    let floor = ground(f.x, f.z);
                    let mps = b.swim_to(host, u, f, floor, c.water_now(f.x, f.z), dt);
                    f = b.feet;
                    b.heading.turn(o.yaw_deg, dt);
                    world.set_place(
                        b.entity,
                        Place::new(f.x, f.y, f.z)
                            .with_yaw_deg(b.heading.deg())
                            .with_pitch_deg(b.afloat.pitch_deg())
                            .with_scale(b.scale),
                    )?;
                    host.report_mob(u, f.to_array(), held);
                    // Round the hedgerow or rocks it bumped into (main.rs does the same).
                    if held && host.wants_land_map(u, f.to_array()) {
                        let map = crate::land::land_walk_map(world, f, |x, z| c.height(x, z));
                        host.add_land_map(std::sync::Arc::new(map));
                    }
                    let speed = if b.swims { mps } else { o.velocity[0].hypot(o.velocity[2]) };
                    world.set_anim_value(b.entity, "speed", speed)?;
                    world.set_anim_flag(b.entity, "swim", b.swims)?;
                }
                None => {
                    // Back home and calm: it rejoins its herd.
                    let (cell, index, at, yaw) = (b.cell, b.index, b.feet, b.heading.deg());
                    world.despawn(b.entity);
                    self.bodies.remove(&u);
                    if let Some(g) = self.groups.iter_mut().find_map(|(k, g)| {
                        ((k.0, k.1) == cell && g.beasts.iter().any(|x| x.unit == Some(u)))
                            .then_some(g)
                    }) {
                        self.herds.put_back(
                            world,
                            g.herd,
                            index,
                            Vec2::new(at.x, at.z),
                            yaw,
                            &ground,
                        )?;
                        if let Some(x) = g.beasts.iter_mut().find(|x| x.unit == Some(u)) {
                            x.taken = false;
                        }
                    }
                }
            }
        }

        self.on_ground(world)?;
        Ok(self.count(host))
    }

    /// How many there are now, and what they are about.
    fn count(&self, host: &Host) -> WildStats {
        let mut s = WildStats {
            groups: self.groups.len(),
            alarms: self.alarms,
            ..Default::default()
        };
        for g in self.groups.values() {
            for b in &g.beasts {
                s.animals += 1;
                if b.unit.is_some() && !b.taken {
                    s.units += 1;
                }
            }
        }
        for (u, b) in &self.bodies {
            if b.dead_s.is_some() || !host.fight().unit(*u).alive() {
                s.dead += 1;
            } else {
                s.fighting += 1;
            }
        }
        s
    }

    /// Those with a body of their own stand on the ground as it is, and lie on
    /// it when they are dead. One that topples over is turned as a whole.
    fn on_ground(&self, world: &mut World) -> EngineResult<()> {
        for b in self.bodies.values() {
            let a = &self.file.animals[&b.animal];
            if b.swims || a.topple && b.dead_s.is_some() {
                world.set_footing(b.entity, None)?;
                continue;
            }
            crate::bodies::moves::stand_on_ground(world, b.entity, b.feet, &self.rigs[&b.animal])?;
        }
        Ok(())
    }

    /// Takes an animal out of its herd for its own body (to fight or die).
    fn take(
        &mut self,
        world: &mut World,
        host: &mut Host,
        key: (i32, i32, usize),
        index: usize,
        u: UnitId,
    ) -> EngineResult<()> {
        let herd = self.groups[&key].herd;
        let Some(v) = self.herds.take(world, herd, index) else {
            return Ok(());
        };
        let animal = {
            let g = self.groups.get_mut(&key).expect("checked");
            let b = g
                .beasts
                .iter_mut()
                .find(|b| b.index == index)
                .expect("in its group");
            b.taken = true;
            b.animal.clone()
        };
        let file = self.file.animals[&animal].herd.file.clone();
        let model = self.model(&file)?;
        let graph = self.graphs[&animal].clone();
        let feet = Vec3::new(v.at.x, self.ground.drawn_height(v.at.x, v.at.y), v.at.y);
        let e = world.spawn_animated_shared(
            model,
            Place::new(feet.x, feet.y, feet.z)
                .with_yaw_deg(v.yaw)
                .with_scale(v.scale),
        )?;
        world.set_anim_graph(e, graph)?;
        host.report_wild(u, feet.to_array(), v.yaw);
        self.bodies.insert(
            u,
            Body {
                entity: e,
                animal,
                cell: (key.0, key.1),
                index,
                feet,
                heading: crate::bodies::heading::Heading::new(v.yaw),
                scale: v.scale,
                dead_s: None,
                swims: false,
                afloat: Default::default(),
            },
        );
        Ok(())
    }

    /// A co-op guest's frame. The host's machine runs the herds; a guest
    /// draws the animals the host has as units (those near a player), each
    /// with a body of its own that follows where the host last saw it.
    pub fn update_guest(
        &mut self,
        world: &mut World,
        host: &mut Host,
        dt: f32,
    ) -> EngineResult<WildStats> {
        let wild: Vec<UnitId> = host
            .mobs()
            .filter(|m| m.wild.is_some())
            .map(|m| m.unit)
            .collect();
        for u in wild {
            let Some(m) = host.mob(u) else { continue };
            // The animal that draws this creature (data/wildlife.json members).
            let animal = self
                .file
                .kinds
                .values()
                .flat_map(|k| k.members.iter())
                .find(|x| x.creature == m.creature)
                .map(|x| x.animal.clone())
                .ok_or_else(|| {
                    EngineError::InvalidValue(format!(
                        "data/wildlife.json: no kind has the creature {} the host sent",
                        m.creature
                    ))
                })?;
            // Gone, or made over into another animal: the old body goes.
            if self
                .bodies
                .get(&u)
                .is_some_and(|b| m.gone() || b.animal != animal)
            {
                if let Some(b) = self.bodies.remove(&u) {
                    world.despawn(b.entity);
                }
            }
            if m.gone() {
                continue;
            }
            let (to, yaw) = (Vec3::from_array(m.feet), m.yaw_deg);
            if !self.bodies.contains_key(&u) {
                if !self.ready(&animal)? {
                    continue;
                }
                let file = self.file.animals[&animal].herd.file.clone();
                let model = self.model(&file)?;
                let graph = self.graphs[&animal].clone();
                let scale = self.file.animals[&animal].typical_scale();
                let feet = Vec3::new(to.x, self.ground.drawn_height(to.x, to.z), to.z);
                let e = world.spawn_animated_shared(
                    model,
                    Place::new(feet.x, feet.y, feet.z).with_yaw_deg(yaw).with_scale(scale),
                )?;
                world.set_anim_graph(e, graph)?;
                self.bodies.insert(
                    u,
                    Body {
                        entity: e,
                        animal: animal.clone(),
                        cell: (i32::MIN, i32::MIN),
                        index: 0,
                        feet,
                        heading: crate::bodies::heading::Heading::new(yaw),
                        scale,
                        dead_s: None,
                        swims: false,
                        afloat: Default::default(),
                    },
                );
            }
            let alive = host.fight().unit(u).alive();
            let b = self.bodies.get_mut(&u).expect("made above");
            if !alive {
                let first = b.dead_s.is_none();
                let t = b.dead_s.get_or_insert(0.0);
                *t += dt;
                if self.file.animals[&b.animal].topple {
                    let roll = (*t / 0.35).min(1.0) * 88.0;
                    world.set_place(
                        b.entity,
                        Place::new(b.feet.x, b.feet.y, b.feet.z)
                            .with_yaw_deg(b.heading.deg())
                            .with_roll_deg(roll)
                            .with_scale(b.scale),
                    )?;
                    world.set_anim_value(b.entity, "speed", 0.0)?;
                } else if first {
                    world.set_anim_value(b.entity, "speed", 0.0)?;
                    world.set_anim_flag(b.entity, "dead", true)?;
                }
                continue;
            }
            if b.dead_s.take().is_some() {
                world.set_anim_flag(b.entity, "dead", false)?;
            }
            let Some(o) = host.follow_order(u, b.feet.to_array(), dt) else {
                continue;
            };
            let mut f = o.teleport.map_or(b.feet, Vec3::from_array);
            f.x += o.velocity[0] * dt;
            f.z += o.velocity[2] * dt;
            let floor = self.ground.drawn_height(f.x, f.z);
            let mps = b.swim_to(host, u, f, floor, self.land.continent.water_now(f.x, f.z), dt);
            f = b.feet;
            b.heading.turn(o.yaw_deg, dt);
            world.set_place(
                b.entity,
                Place::new(f.x, f.y, f.z)
                    .with_yaw_deg(b.heading.deg())
                    .with_pitch_deg(b.afloat.pitch_deg())
                    .with_scale(b.scale),
            )?;
            let speed = if b.swims { mps } else { o.velocity[0].hypot(o.velocity[2]) };
            world.set_anim_value(b.entity, "speed", speed)?;
            world.set_anim_flag(b.entity, "swim", b.swims)?;
        }
        // Units the host no longer has at all (a new world arrived).
        let stale: Vec<UnitId> = self
            .bodies
            .keys()
            .copied()
            .filter(|u| host.mob(*u).is_none())
            .collect();
        for u in stale {
            if let Some(b) = self.bodies.remove(&u) {
                world.despawn(b.entity);
            }
        }
        self.on_ground(world)?;
        let dead = self.bodies.values().filter(|b| b.dead_s.is_some()).count();
        Ok(WildStats {
            animals: self.bodies.len(),
            units: self.bodies.len() - dead,
            dead,
            ..Default::default()
        })
    }

    /// Swings and hits on the animals this file draws.
    pub fn on_fight_event(&mut self, world: &mut World, e: &FightEvent) -> EngineResult<()> {
        match e {
            FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. } => {
                if let Some(b) = self.bodies.get(unit) {
                    if self.file.animals[&b.animal].attack.is_some() {
                        world.anim_trigger(b.entity, "attack")?;
                    }
                }
            }
            FightEvent::Hit { target, .. } => {
                if let Some(b) = self.bodies.get(target) {
                    if self.file.animals[&b.animal].hit.is_some() && b.dead_s.is_none() {
                        world.anim_trigger(b.entity, "hit")?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Where the wild animals near the player are (for the small life:
    /// running deer flush birds too).
    pub fn movers(&self) -> Vec<Vec3> {
        let mut v: Vec<Vec3> = vec![];
        for g in self.groups.values() {
            for a in self.herds.animals(g.herd) {
                if a.state == AnimalState::Fleeing {
                    v.push(Vec3::new(a.at.x, self.ground.drawn_height(a.at.x, a.at.y), a.at.y));
                }
            }
        }
        v.extend(self.bodies.values().map(|b| b.feet));
        v
    }

    /// Each group's kind and middle, for shots.
    pub fn groups(&self) -> Vec<(String, Vec3)> {
        self.groups
            .values()
            .filter_map(|g| {
                let at: Vec<Vec2> = self.herds.animals(g.herd).map(|a| a.at).collect();
                let mid = at.iter().copied().sum::<Vec2>() / at.len().max(1) as f32;
                (!at.is_empty()).then(|| {
                    (
                        g.kind.clone(),
                        Vec3::new(mid.x, self.ground.drawn_height(mid.x, mid.y), mid.y),
                    )
                })
            })
            .collect()
    }

    /// Is this unit one of the wild animals (drawn here, not as a camp mob)?
    pub fn draws(&self, unit: UnitId) -> bool {
        self.bodies.contains_key(&unit)
    }

    /// The actual model and scale, whether in a herd or drawn individually.
    pub fn unit_model(&self, unit: UnitId) -> Option<(&str, f32)> {
        match self.bodies.get(&unit) {
            Some(b) => Some((b.animal.as_str(), b.scale)),
            None => self.groups.values().find_map(|g| {
                let b = g.beasts.iter().find(|b| b.unit == Some(unit))?;
                let view = self.herds.animals(g.herd).find(|v| v.index == b.index)?;
                Some((b.animal.as_str(), view.scale))
            }),
        }
    }

    /// How tall a wild animal's unit stands and half its length, metres
    /// (for clicking it and for the numbers over its head). `None` when the
    /// unit is not one of the animals drawn here.
    pub fn unit_size(&self, unit: UnitId) -> Option<(f32, f32)> {
        let (animal, scale) = self.unit_model(unit)?;
        let (h, half) = *self.sizes.get(animal)?;
        Some((h * scale, half * scale))
    }

    /// A body's place (for effects and the target ring).
    pub fn body_feet(&self, unit: UnitId) -> Option<Vec3> {
        self.bodies.get(&unit).map(|b| b.feet)
    }
}

/// Keep full detail for six body lengths, including the tail and open wings.
/// Small animals retain the usual promotion range and all keep the herd cap.
fn detail_range((height, radius): (f32, f32), scale: f32, near: f32, far: f32) -> f32 {
    (6.0 * height.max(2.0 * radius) * scale).clamp(near, far)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildlife_detail_follows_the_largest_scaled_span() {
        assert_eq!(detail_range((1., 1.), 1., 30., 420.), 30.);
        assert_eq!(detail_range((3., 4.), 2., 30., 420.), 96.);
        assert_eq!(detail_range((8., 1.), 1., 30., 420.), 48.);
        assert_eq!(detail_range((8., 1.), 1., 30., 40.), 40.);
    }

    #[test]
    fn a_surveyed_herd_has_one_home_per_cell_and_no_random_spawns() {
        let mut file = WildFile::load(solvane_base::repo::game()).unwrap();
        let id = "wild_starwing";
        assert!(!file.kinds[id].homes.is_empty());
        let mut invalid = |density, homes| {
            let k = file.kinds.get_mut(id).unwrap();
            k.per_km2 = density;
            k.homes = homes;
            assert!(file.check().is_err());
        };
        invalid(Some(1.0), vec![[80.0, 80.0]]);
        invalid(None, vec![]);
        invalid(None, vec![[1.0, 80.0]]);
        invalid(None, vec![[-80.0, 80.0], [-81.0, 79.0]]);
        assert_eq!(file.deal.cell(-0.1, 0.1), (-1, 0));
    }

    #[test]
    fn starwings_watch_alone_and_never_fight_back() {
        let file = WildFile::load(solvane_base::repo::game()).unwrap();
        let k = &file.kinds["wild_starwing"];
        assert_eq!(k.behaviour, Behaviour::Flee);
        assert!(k.alert_m > k.flee_m);
        assert_eq!(k.members.len(), 1);
        assert_eq!(k.members[0].count, [1, 1]);
        let a = &file.animals[&k.members[0].animal];
        assert!(a.attack.is_none() && a.shared_moves && a.herd.idles.is_empty());
        let scale = a.typical_scale();
        assert!(scale > 1.0);
        assert_eq!(a.herd.scale, Some([scale, scale]));
        let source = include_str!("wildlife.rs").split("mod tests {").next().unwrap();
        assert!(source.contains(".add_rigged_animal("));
        assert!(!source.contains(".add_animal("));
        for primitive in ["anim_moves", "anim_fall", "BlowBook", ".bake("] {
            assert!(!source.contains(primitive), "route {primitive} through Stands");
        }
    }

    #[test]
    #[ignore = "slow: load the continent and bake the dragon's movements"]
    fn starwing_uses_the_beast_book_in_the_meadows() {
        use solvane_areas::destinations::Destinations;
        let area = crate::land::game_area().unwrap();
        let land = Arc::new(crate::land::game_continent(solvane_base::repo::data(), area.clone(), 8.0).unwrap());
        let wild = Wildlife::load(solvane_base::repo::game(), area, land.clone(), Wildlife::WORLD_SEED).unwrap();
        check_starwing_meadows(&wild, &land);
        let PreparedAnimal { model, rig, kind, size, graph } = wild.prepare("starwing")().unwrap();
        println!("Starwing {size:?}, {:?}, {:?}", rig.plan(), kind.idles);
        assert_eq!(rig.plan(), BodyPlan::Beast);
        assert!(kind.idles.iter().any(|name| name.contains("follow a mote")));
        let idle = graph.states.iter().find(|state| state.name == "idle").unwrap();
        assert_eq!(kind.idles, idle.fidgets.1);
        assert_eq!(kind.scale.0, wild.file.animals["starwing"].typical_scale());
        assert!(size.0 * kind.scale.0 > 6.0);
        assert!((95.0..97.0).contains(&kind.near_m));
        assert!(kind.far.is_some());
        assert!(model.find_clip("falls back").is_some());
        let gate = crate::gate::Land {
            towns: Arc::new(crate::towns::MapTowns::new(land.clone())),
            continent: land,
            camps: BTreeMap::new(),
        };
        let list = Destinations::load(solvane_base::repo::data(), "veridia").unwrap();
        let dest = list.of_group("wildlife").find(|d| d.id == "starwing").unwrap();
        let crate::gate::Stand::Herd(herd) = gate.stand(&dest.spot).unwrap() else {
            panic!("the gate must follow the herd");
        };
        assert_eq!(herd.kind, "wild_starwing");
        println!("Gate landing {:?}", gate.herd_end(&herd, &wild).unwrap().at);
    }

    /// Survey the whole meadow offline. A centre can be grass even when a
    /// mountain cuts through the animal's stride a few metres away.
    fn check_starwing_meadows(wild: &Wildlife, land: &Continent) {
        let k = &wild.file.kinds["wild_starwing"];
        assert!(wild.find("wild_starwing", Vec2::new(9697., -576.), 1500.).unwrap().is_none());
        // Allow for a pen up to 10% wider, a run up to 20% longer and
        // ten metres beyond the animal's centre for its wings and tail.
        let roam = wild.file.deal.pen_m * 1.1 + 10.;
        let reach = roam + k.run_m * 1.2;
        for &home in &k.homes {
            let p = Vec2::from(home);
            assert_eq!(wild.find("wild_starwing", p, 1.).unwrap(), Some(p));
            let pad = Vec2::splat(reach);
            assert!(land.rock_peak((p - pad).to_array(), (p + pad).to_array()).is_none());
            let steps = (reach / 4.).ceil() as i32;
            for dx in -steps..=steps {
                for dz in -steps..=steps {
                    let offset = Vec2::new(dx as f32, dz as f32) * 4.;
                    if offset.length() > reach {
                        continue;
                    }
                    let [x, z] = (p + offset).to_array();
                    assert_eq!(wild.habitat(x, z), Some(Where::Meadow), "{x} {z}");
                    assert!(!land.is_farmland(x, z), "field at {x} {z}");
                    let limit = if offset.length() <= roam { 0.2 } else { 0.55 };
                    assert!(land.slope(x, z) <= limit, "steep ground at {x} {z}");
                }
            }
        }
    }

    #[test]
    #[ignore = "slow: load both skins and follow their paws through a quarter turn"]
    fn a_dragon_and_a_stag_step_round_a_sound() {
        let area = crate::land::game_area().unwrap();
        let land = Arc::new(crate::land::game_continent(solvane_base::repo::data(), area.clone(), 8.0).unwrap());
        let wildlife = Wildlife::load(solvane_base::repo::game(), area, land, Wildlife::WORLD_SEED).unwrap();
        for name in ["starwing", "red-deer-stag"] {
            let PreparedAnimal { model, rig, kind: animal, .. } = wildlife.prepare(name)().unwrap();
            assert_eq!(rig.leg_count(), 4);
            if name == "red-deer-stag" {
                assert!(rig.feet().all(|j| model.skeleton.joint_names[j].ends_with("Ankle")));
            }
            let mut herds = Herds::new();
            let kind = herds.add_rigged_animal(animal, rig.clone()).unwrap();
            let mut w = World::new();
            let flat = |_: f32, _: f32| 0.;
            let pen = [(-20., -20.), (20., -20.), (20., 20.), (-20., 20.)].map(Vec2::from);
            let id = herds.add_herd(&mut w, Herd::new(pen.to_vec()).animals(kind, 1), &flat).unwrap();
            herds.take(&mut w, id, 0).unwrap();
            herds.put_back(&mut w, id, 0, Vec2::ZERO, 0., &flat).unwrap();
            w.look_first_person((0., 2., -10.), 0., 0.);
            assert_eq!(herds.alert(id, Vec2::X * 12., 20.), 1);
            let mut last: Vec<Vec3> = vec![];
            let mut support = Vec::new();
            let mut yaw = 0.;
            for _ in 0..210 {
                let dt = crate::roaming::DT;
                herds.tick(&mut w, dt, &flat).unwrap();
                w.tick_crowds(dt);
                w.tick_animations(dt);
                let view = herds.animals(id).next().unwrap();
                let (_, body) = w.animated_entities().next().unwrap();
                let pose = body.animator().joint_globals();
                let paws: Vec<_> = rig.feet().map(|j| (body.transform() * pose[j]).w_axis.truncate()).collect();
                if view.yaw > yaw + 0.01 && !last.is_empty() {
                    let mut speeds: Vec<_> = last.iter().zip(&paws)
                        .map(|(a, b)| flat::dist(*a, *b) / dt).collect();
                    speeds.sort_by(f32::total_cmp);
                    support.push((speeds[0] + speeds[1]) * 0.5);
                }
                last = paws;
                yaw = view.yaw;
                if yaw > 89.99 { break; }
            }
            assert!((yaw - 90.).abs() < 0.02 && support.len() > 30);
            let drift = support.iter().sum::<f32>() / support.len() as f32;
            println!("{name} supporting pair mean {drift:.4} m/s");
            assert!(drift < 0.12, "{name}: {drift} m/s");
        }
    }

    #[test]
    fn the_wildlife_data_hangs_together_and_its_models_are_there() {
        let root = solvane_base::repo::game();
        let file = WildFile::load(root).expect("data/wildlife.json reads");
        let rules = solvane_rules::test_rules();
        for k in file.kinds.values() {
            for m in &k.members {
                let def = rules.creature(&m.creature).expect("a bestiary creature");
                assert!(
                    k.regions.iter().all(|r| def.r#where.contains(r)),
                    "{} has habitat outside its bestiary range",
                    m.creature
                );
            }
        }
        assert_eq!(missing_files(root), Vec::<PathBuf>::new());
    }

    #[test]
    #[ignore = "slow: 604 ms here, over the 100 ms fast-test limit"]
    fn every_kind_lives_within_reach_of_the_start() {
        use solvane_areas::world::WorldMap;
        let root = solvane_base::repo::game();
        let data = root.join("../data");
        let area =
            Arc::new(Area::load(&crate::land::areas_dir(), "suncoast_patch").expect("patch"));
        let map = WorldMap::load(&data, "veridia").expect("map");
        let start = area.map.start.clone().expect("a start").at;
        let continent = Arc::new(Continent::new(map, Some(area.clone()), 16.0));
        let mut wild = Wildlife::load(root, area, continent, Wildlife::WORLD_SEED).expect("wildlife");
        assert!(wild.models.is_empty());
        wild.check(solvane_rules::test_rules()).unwrap();
        let from = Vec2::new(start[0], start[1]);
        for kind in wild.file.kinds.keys() {
            let at = wild.find(kind, from, 4000.0).expect("a known kind");
            let at = at.unwrap_or_else(|| panic!("no {kind} within 4 km of the start"));
            crate::glog!("{kind}: {:.0} m from the start", at.distance(from));
        }
        assert!(wild.find("unicorns", from, 100.0).is_err());
    }

    /// Thirty animals walk ten seconds over the hills by the start, each asking
    /// for the ground at its middle, head and tail. The ground as drawn is
    /// the same with and without the memory, and with it cheaper than the
    /// exact height, which is a new point for every step.
    #[test]
    #[ignore = "slow: needs the continent"]
    fn walking_on_the_drawn_ground_costs_less_than_on_the_exact_one() {
        use solvane_areas::world::WorldMap;
        let data = solvane_base::repo::data();
        let area =
            Arc::new(Area::load(&crate::land::areas_dir(), "suncoast_patch").expect("patch"));
        let map = WorldMap::load(&data, "veridia").expect("map");
        let continent = Arc::new(Continent::new(map, Some(area), 16.0));
        let ground = Remembered::new(continent.clone());
        let steps = || {
            (0..600).flat_map(|frame| {
                (0..30).flat_map(move |i| {
                    let (home, way) = (i as f32 * 7.3, i as f32 * 0.7);
                    let far = frame as f32 / 60.0 * 1.4;
                    [-0.8f32, 0.0, 0.8].map(|half| {
                        let (s, c) = way.sin_cos();
                        (900.0 + home + c * (far + half), 2300.0 - home + s * (far + half))
                    })
                })
            })
        };
        let timed = |ask: &dyn Fn(f32, f32) -> f32| {
            let t = std::time::Instant::now();
            let sum: f64 = steps().map(|(x, z)| f64::from(ask(x, z))).sum();
            assert!(sum.is_finite());
            t.elapsed().as_secs_f64() * 1000.0 / 600.0
        };
        let exact = timed(&|x, z| continent.height(x, z));
        let drawn = timed(&|x, z| ground.drawn_height(x, z));
        let hung = steps()
            .map(|(x, z)| {
                let y = ground.drawn_height(x, z);
                assert_eq!(y, continent.drawn_height(x, z));
                continent.height(x, z) - y
            })
            .fold(0.0, f32::max);
        println!("30 animals: {exact:.3} ms a frame before, {drawn:.3} now, hung up to {hung:.2} m");
        assert!(drawn < exact, "{drawn} ms against {exact}");
    }

    /// Every kind where it lives, somebody by it who comes too close now and
    /// then: it looks up, runs, calms down and goes back to its grass.
    #[test]
    #[ignore = "slow: every kind for forty seconds"]
    fn no_wild_animal_jumps_or_shakes() {
        use crate::roaming::{land, Watched, DT};
        let area = Arc::new(Area::load(&crate::land::areas_dir(), "suncoast_patch").unwrap());
        let mut wild = Wildlife::load(solvane_base::repo::game(), area, land(), 7).unwrap();
        let mut seen = Watched::new();
        let stands = wild.ground.clone();
        let ground = |x: f32, z: f32| stands.drawn_height(x, z);
        let kinds: Vec<WildKind> = wild.file.kinds.values().cloned().collect();
        for (i, k) in kinds.into_iter().enumerate() {
            let mid = wild
                .find(
                    &wild.file.kinds.keys().nth(i).unwrap().clone(),
                    Vec2::new(-1800.0, 2400.0),
                    6000.0,
                )
                .unwrap();
            let mid = mid.unwrap_or_else(|| panic!("no home for {k:?}"));
            let pen =
                (0..10).map(|c| mid + Vec2::from_angle(c as f32 * 0.628) * wild.file.deal.pen_m);
            let mut herd = Herd::new(pen.collect::<Vec<_>>()).seed(i as u32);
            for m in &k.members {
                while !wild.ready(&m.animal).unwrap() {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                herd = herd.animals(wild.kinds[&m.animal], m.count[1].max(1) as usize);
            }
            let id = wild.herds.add_herd(&mut seen.world, herd, &ground).unwrap();
            for frame in 0..60 * 40 {
                let at = wild.herds.animals(id).next().unwrap().at;
                let from = at + Vec2::from_angle(frame as f32 * 0.003) * 12.0;
                seen.from(Vec3::new(from.x, ground(from.x, from.y) + 1.7, from.y));
                match frame % 1200 {
                    300 => _ = wild.herds.alert(id, from, 80.0),
                    420 => _ = wild.herds.alarm(id, from, 80.0, k.run_m),
                    _ => {}
                }
                wild.herds.tick(&mut seen.world, DT, &ground).unwrap();
                seen.frame();
            }
            wild.herds.remove_herd(&mut seen.world, id);
            // Whoever is gone counts too.
            seen.frame();
        }
        // Left: the forefeet of a small one at full run, under 5 cm a frame.
        seen.calm("wild animals", 56);
    }

    #[test]
    fn levels_stay_inside_the_creature_and_the_zone() {
        let rules = solvane_rules::test_rules();
        for h in 0..50 {
            let l = level(&rules, "red_deer_hind", "suncoast_downs", h).unwrap();
            assert!((1..=10).contains(&l), "{l}");
        }
        assert!(level(&rules, "no_such_beast", "suncoast_downs", 0).is_err());
    }
}
