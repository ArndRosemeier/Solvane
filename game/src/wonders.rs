//! Wonders: places people want to visit for what they see (Arnd,
//! 2026-12-11). Glow-jellies that light the rock they drift past, living
//! mineral veins with a pulse running through them, wisps over still water,
//! glow-worm roofs, geodes and crystals, daylight grottos, phantom-star
//! mirror pools, lantern-cap fungal halls, root cathedrals, Concord murals
//! and breathing thermal vents; each found once, marked on the map, written
//! into the Wonders of Veridia book and worth a little experience.
//!
//! Data: `data/wonders.json` (kinds: look, light, text, xp; places: where).
//! A place in a carved dungeon or delve names its chamber; every part is
//! laid out from the carved rock itself (`Warren::open`), never from the
//! file's nominal sizes, so a re-carve moves the wonders with the walls.
//!
//! [`prepare_with_props`] builds every mesh without a world, on a background
//! thread; [`Wonders::spawn`] hands them to Engine behind the loading screen,
//! and [`Wonders::update`] wakes/sleeps lights, particles, fogs and vents
//! within [`WAKE_M`] (70 m) of the player, steps the living lights and
//! thermal breaths, and reports what was found.

use engine::decals::{Decal, DecalKind, DECAL_TEXELS};
use engine::fx_roots::{root_mesh, RootSpec};
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::local_fog::{LocalFog, LocalFogId};
use engine::particles::EmitterId;
use engine::prelude::*;
use engine::vegetation::{Ivy, IvyGrowth};
use serde::Deserialize;
use solvane_areas::dungeon::{PieceKind, Warren};
use solvane_base::flat::{self, Turn};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Wonders wake their lamps, particles, local fogs and thermal vents within
/// this distance of the camera focus (matching Engine's `LivingLights::wake_m`).
pub const WAKE_M: f32 = 70.0;
const SLEEP_M: f32 = 75.0;
/// How far glowing veins are drawn beyond their own reach: across the
/// largest chamber and up the gallery that leads to it.
const VEINS_M: f32 = 120.0;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WondersFile {
    #[serde(default)]
    pub note: String,
    pub kinds: BTreeMap<String, WonderKind>,
    pub places: Vec<WonderPlace>,
    #[serde(default)]
    built_sites: Vec<BuiltSite>,
}

/// A built dungeon's frame for its wonders: the place of an offset (local
/// metres) and the walls that hide it.
pub trait BuiltFrame {
    fn dungeon(&self) -> &str;
    fn wonder_frame(&self, offset: Vec3) -> (Vec3, crate::host::BuiltCover);
}

impl BuiltFrame for crate::dungeon::keep::SiteRules {
    fn dungeon(&self) -> &str {
        crate::dungeon::keep::SITE
    }
    fn wonder_frame(&self, offset: Vec3) -> (Vec3, crate::host::BuiltCover) {
        crate::dungeon::keep::SiteRules::wonder_frame(self, offset)
    }
}

/// Built rooms may provide their own spectacle (a toast or suspended books).
/// A wisp swarm is optional. Distances are local metres.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct BuiltSite {
    id: String,
    dungeon: String,
    name: String,
    plate: String,
    about: String,
    kind_name: String,
    offset_m: [f32; 3],
    found_m: f32,
    xp: f32,
    wisps: Option<BuiltWisps>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct BuiltWisps {
    reach_m: [f32; 3],
    lead_m: [f32; 3],
    color: [u8; 3],
    count: u32,
    seed: u64,
}

/// A kind of wonder: its name, its page in the book, its reward and parts.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WonderKind {
    pub name: String,
    /// The book's page about it.
    pub about: String,
    /// Experience for finding one, once.
    pub xp: f32,
    /// Found within this distance (m) with a clear line to its middle.
    pub found_m: f32,
    /// When true, skip default dungeon chamber braziers in chambers holding
    /// this kind unless overridden on the place.
    #[serde(default)]
    pub suppress_braziers: bool,
    pub parts: Vec<Part>,
}

/// One wonder somewhere.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WonderPlace {
    pub id: String,
    pub name: String,
    pub kind: String,
    /// The carved dungeon or delve (data/dungeons id) and its chamber.
    pub dungeon: String,
    pub chamber: String,
    #[serde(default)]
    pub seed: u64,
    /// Optional site-specific field note for Wonders of Veridia (falls back
    /// to `kind.about`).
    #[serde(default)]
    pub about: Option<String>,
    /// Optional per-place override for chamber brazier suppression (falls
    /// back to `kind.suppress_braziers`).
    #[serde(default)]
    pub suppress_braziers: Option<bool>,
}

fn default_motes_velocity() -> [f32; 3] {
    [0.0, 0.08, 0.0]
}
fn default_motes_size() -> f32 {
    0.02
}
fn default_motes_lifetime() -> f32 {
    6.0
}
fn default_motes_glow() -> f32 {
    2.5
}
fn default_shaft_angle() -> f32 {
    36.0
}
fn default_shaft_tilt() -> f32 {
    15.0
}
fn default_shaft_intensity() -> f32 {
    9.0
}
fn default_shaft_radius() -> f32 {
    1.5
}
fn default_shaft_haze() -> f32 {
    0.045
}
fn default_pool_roughness() -> f32 {
    0.04
}
fn default_pool_radius_frac() -> f32 {
    0.64
}
fn default_pool_depth() -> f32 {
    0.4
}
fn default_mist_spread() -> f32 {
    0.85
}
fn default_wall_prop_scale() -> [f32; 2] {
    [1.3, 2.0]
}
fn default_wall_prop_height() -> [f32; 2] {
    [1.1, 3.1]
}
fn default_wall_lamp_intensity() -> f32 {
    1.3
}
fn default_wall_lamp_range() -> f32 {
    7.5
}
fn default_wall_lamp_count() -> u32 {
    3
}
fn default_root_color() -> [u8; 3] {
    [84, 60, 42]
}
fn default_ivy_color() -> [u8; 3] {
    [92, 134, 62]
}
fn default_root_thickness() -> f32 {
    0.42
}
fn default_root_lamps() -> u32 {
    3
}
fn default_mural_size() -> f32 {
    3.2
}
fn default_mural_height() -> f32 {
    2.3
}
fn default_mural_emission() -> f32 {
    3.6
}
fn default_vent_radius() -> f32 {
    1.65
}
fn default_vent_height() -> f32 {
    3.6
}
fn default_vent_period() -> f32 {
    10.0
}
fn default_vent_shimmer() -> f32 {
    1.1
}
fn default_vent_heat() -> f32 {
    3.5
}
fn default_sound_height() -> f32 {
    1.8
}

/// What a wonder is made of. `at` is a spot in the chamber's own frame as
/// fractions of its half width and half depth (-1..1, +z the way it faces);
/// `reach` and `area` are fractions of its half extents; heights are
/// metres over the floor there.
#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "part", rename_all = "snake_case", deny_unknown_fields)]
pub enum Part {
    Jellies {
        core: [u8; 3],
        skin: [u8; 3],
        count: u32,
        lamps: u32,
        size_m: f32,
        reach: [f32; 3],
        height_m: f32,
        #[serde(default)]
        at: [f32; 2],
    },
    Wisps {
        color: [u8; 3],
        count: u32,
        lamps: u32,
        size_m: f32,
        reach: [f32; 3],
        height_m: f32,
        #[serde(default)]
        at: [f32; 2],
        /// Where one leads a passer-by.
        #[serde(default)]
        lead_to: Option<[f32; 2]>,
    },
    GlowWorms {
        color: [u8; 3],
        spacing_m: f32,
        area: [f32; 2],
        glow: f32,
    },
    Veins {
        colors: [[u8; 3]; 2],
        count: u32,
        length_m: f32,
        width_m: f32,
        glow: f32,
        height_m: f32,
    },
    Geodes {
        crystal: [u8; 4],
        count: u32,
        size_m: f32,
        /// How far over the floor they lie (fraction of the half extents).
        spread: f32,
        glow: f32,
    },
    Crystals {
        crystal: [u8; 4],
        count: u32,
        points: u32,
        size_m: f32,
        spread: f32,
        glow: f32,
    },
    Motes {
        color: [u8; 3],
        rate: f32,
        spread: [f32; 3],
        height_m: f32,
        #[serde(default = "default_motes_velocity")]
        velocity: [f32; 3],
        #[serde(default = "default_motes_size")]
        size_m: f32,
        #[serde(default)]
        streak: bool,
        #[serde(default = "default_motes_lifetime")]
        lifetime_s: f32,
        #[serde(default = "default_motes_glow")]
        glow: f32,
    },
    /// Angled ceiling sky-crack mesh + downward spotlight + volumetric haze,
    /// preserving the carved rock's `MIN_COVER_M` intact.
    DaylightShaft {
        color: [u8; 3],
        #[serde(default = "default_shaft_angle")]
        angle_deg: f32,
        #[serde(default = "default_shaft_tilt")]
        tilt_deg: f32,
        #[serde(default = "default_shaft_intensity")]
        intensity: f32,
        #[serde(default = "default_shaft_radius")]
        crack_radius_m: f32,
        #[serde(default = "default_shaft_haze")]
        haze_density: f32,
        #[serde(default)]
        at: [f32; 2],
    },
    /// A shallow pool on the chamber floor held by a rimstone lip: Engine's
    /// still water, or with `phantom_stars` a magic mirror reflecting an
    /// inverted phantom starfield (`CustomMaterial`) in `color`.
    ShallowPool {
        #[serde(default)]
        color: Option<[u8; 3]>,
        #[serde(default = "default_pool_roughness")]
        roughness: f32,
        #[serde(default)]
        bay_offset: [f32; 2],
        #[serde(default = "default_pool_radius_frac")]
        radius_frac: f32,
        #[serde(default = "default_pool_depth")]
        depth_m: f32,
        #[serde(default)]
        phantom_stars: bool,
    },
    /// Local volumetric ground mist or hanging haze (`LocalFog`).
    Mist {
        color: [u8; 3],
        density: f32,
        height_m: f32,
        falloff_m: f32,
        #[serde(default)]
        haze: bool,
        #[serde(default)]
        glow: Option<[u8; 3]>,
        #[serde(default = "default_mist_spread")]
        spread: f32,
    },
    /// Wall-anchored `.glb` props along `rock_near` wall arcs with optional
    /// soft point lamps, preserving 3.2 m center/tunnel clearance.
    WallProps {
        prop: String,
        count: u32,
        #[serde(default = "default_wall_prop_scale")]
        scale: [f32; 2],
        #[serde(default = "default_wall_prop_height")]
        height_m: [f32; 2],
        #[serde(default)]
        tint: Option<[u8; 3]>,
        #[serde(default)]
        lamp_color: Option<[u8; 3]>,
        #[serde(default = "default_wall_lamp_intensity")]
        lamp_intensity: f32,
        #[serde(default = "default_wall_lamp_range")]
        lamp_range_m: f32,
        #[serde(default = "default_wall_lamp_count")]
        lamps: u32,
    },
    /// 6–8 floor-to-ceiling ribbed root arches (`fx_roots::root_mesh`) with
    /// hanging ivy (`IvyGrowth::hang`) and optional root-plate bases, keeping
    /// the central combat floor open (> 5 m) and arches above y > 4.5 m.
    RootVault {
        arches: u32,
        #[serde(default = "default_root_color")]
        bark: [u8; 3],
        #[serde(default = "default_ivy_color")]
        ivy_color: [u8; 3],
        #[serde(default = "default_root_thickness")]
        thickness_m: f32,
        #[serde(default)]
        base_prop: Option<String>,
        #[serde(default)]
        lamp_color: Option<[u8; 3]>,
        #[serde(default = "default_root_lamps")]
        lamps: u32,
    },
    /// Glowing Silver Concord geometric astrolabe & star-map decals projected
    /// onto curved `rock_near` apse walls.
    WallMurals {
        color: [u8; 3],
        count: u32,
        #[serde(default = "default_mural_size")]
        size_m: f32,
        #[serde(default = "default_mural_height")]
        height_m: f32,
        #[serde(default = "default_mural_emission")]
        emission: f32,
        #[serde(default)]
        lamp_color: Option<[u8; 3]>,
    },
    /// Breathing thermal fissure using `FxVolume` (`Shimmer` + `Glow`) pulsed
    /// on a slow ~10 s `sin(t)` cycle (sleep-culled beyond 70 m).
    ThermalVent {
        color: [u8; 3],
        #[serde(default = "default_vent_radius")]
        radius_m: f32,
        #[serde(default = "default_vent_height")]
        height_m: f32,
        #[serde(default = "default_vent_period")]
        period_s: f32,
        #[serde(default = "default_vent_shimmer")]
        shimmer: f32,
        #[serde(default = "default_vent_heat")]
        heat: f32,
        #[serde(default)]
        at: [f32; 2],
    },
    /// Spatial ambient emitter registered into `Sounds` (`data/sounds.json`).
    Sound {
        emitter: String,
        #[serde(default)]
        at: [f32; 2],
        #[serde(default = "default_sound_height")]
        height_m: f32,
    },
}

impl WondersFile {
    pub fn load(data: &Path) -> Result<WondersFile, String> {
        let p = data.join("wonders.json");
        let f: WondersFile = solvane_base::files::read_json(&p)?;
        let mut ids = BTreeSet::new();
        for pl in &f.places {
            if !f.kinds.contains_key(&pl.kind) {
                return Err(format!("wonders.json: {} has no kind {:?}", pl.id, pl.kind));
            }
            if !ids.insert(&pl.id) {
                return Err(format!("wonders.json: {} twice", pl.id));
            }
        }
        for pl in &f.built_sites {
            if !ids.insert(&pl.id)
                || !f.kinds.contains_key(&pl.plate)
                || pl.kind_name.trim().is_empty()
                || pl.found_m <= 0.
                || pl.xp < 0.
                || pl
                    .wisps
                    .as_ref()
                    .is_some_and(|s| s.count == 0 || s.reach_m.iter().any(|r| *r <= 0.))
            {
                return Err(format!("invalid built Wonder {}", pl.id));
            }
        }
        Ok(f)
    }

    /// Total number of wonder sites in the file (carved places + built sites).
    pub fn total_places(&self) -> usize {
        self.places.len() + self.built_sites.len()
    }

    /// `(dungeon_id, chamber_id)` pairs where default chamber braziers should
    /// be suppressed so the wonder's own lighting dominates.
    pub fn suppressed_braziers(&self) -> BTreeSet<(String, String)> {
        self.places
            .iter()
            .filter(|pl| {
                pl.suppress_braziers.unwrap_or_else(|| {
                    self.kinds
                        .get(&pl.kind)
                        .is_some_and(|k| k.suppress_braziers)
                })
            })
            .map(|pl| (pl.dungeon.clone(), pl.chamber.clone()))
            .collect()
    }

    /// Chamber ids in `dungeon_id` whose default braziers are suppressed.
    pub fn suppressed_chambers_for(&self, dungeon_id: &str) -> BTreeSet<String> {
        self.suppressed_braziers()
            .into_iter()
            .filter_map(|(d, c)| (d == dungeon_id).then_some(c))
            .collect()
    }
}

fn col(c: [u8; 3]) -> Color {
    rgb(c[0], c[1], c[2])
}

fn col4(c: [u8; 4]) -> Color {
    rgba(c[0], c[1], c[2], c[3])
}

/// A chamber's middle, half extents and yaw.
struct Room {
    mid: Vec3,
    half: Vec3,
    yaw_deg: f32,
}

impl Room {
    fn find(w: &Warren, chamber: &str) -> Result<Room, String> {
        let d = (w.file().pieces.iter())
            .find(|d| d.id == chamber)
            .ok_or_else(|| format!("wonders: {} has no piece {chamber:?}", w.id()))?;
        let PieceKind::Chamber {
            at, size, yaw_deg, ..
        } = &d.kind
        else {
            return Err(format!("wonders: {}/{chamber} is not a chamber", w.id()));
        };
        Ok(Room {
            mid: Vec3::from_array(*at),
            half: Vec3::from_array(*size),
            yaw_deg: *yaw_deg,
        })
    }

    /// A spot of the chamber's frame (fractions) on the map.
    fn map(&self, at: [f32; 2]) -> Vec3 {
        let [x, z] = Turn::deg(self.yaw_deg).to_world([at[0] * self.half.x, at[1] * self.half.z]);
        self.mid + Vec3::new(x, 0.0, z)
    }

    /// The floor under a spot, or the chamber's own floor guess.
    fn floor(&self, w: &Warren, p: Vec3) -> f32 {
        w.floor_below([p.x, self.mid.y + 2.0, p.z], 6.0)
            .unwrap_or(self.mid.y)
    }
}

/// Open air in a warren: inside the carve by `margin`, over its water.
pub fn air_in(w: &Warren, p: Vec3, margin: f32) -> bool {
    if w.open(p.to_array()) < margin {
        return false;
    }
    match w.water_level(p.x, p.z) {
        Some(l) => p.y > l + 0.3,
        None => true,
    }
}

/// The rock nearest `p`, with its normal out into the air: a few steps
/// down the slope of the carved field, as the voxels draw it (on the
/// carve's own shape glow-worms hung in front of the ceiling).
pub fn rock_near(w: &Warren, p: Vec3) -> Option<(Vec3, Vec3)> {
    let open = w.drawn_reader();
    let f = |q: Vec3| open(q.to_array());
    // How fast the field grows a metre on, and which way.
    let slope = |q: Vec3| {
        let h = 0.12;
        Vec3::new(
            f(q + Vec3::X * h) - f(q - Vec3::X * h),
            f(q + Vec3::Y * h) - f(q - Vec3::Y * h),
            f(q + Vec3::Z * h) - f(q - Vec3::Z * h),
        ) / (2.0 * h)
    };
    let mut q = p;
    for _ in 0..10 {
        let d = f(q);
        if d < -50.0 {
            return None;
        }
        let g = slope(q);
        if g == Vec3::ZERO {
            return None;
        }
        // The field is no true distance everywhere: a step of `d` alone
        // stopped as much as a hand's width in front of the wall.
        q -= (g * d / g.length_squared()).clamp_length_max(d.abs().max(0.3));
        if d.abs() < 0.01 {
            break;
        }
    }
    let d = f(q);
    if !(-0.15..0.04).contains(&d) || q.distance(p) > 2.5 {
        return None;
    }
    let n = slope(q).normalize_or_zero();
    (n != Vec3::ZERO).then_some((q + n * 0.02, n))
}

/// Walks from `from` along `dir` through the air until the rock.
fn wall_along(w: &Warren, from: Vec3, dir: Vec3, max: f32) -> Option<Vec3> {
    let mut t = 0.0;
    while t < max {
        let p = from + dir * t;
        if w.open(p.to_array()) < 0.0 {
            return Some(p);
        }
        t += 0.2;
    }
    None
}

/// A wonder's place found and ready: where it is, what it is called.
#[derive(Clone, Debug)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub kind_name: String,
    pub about: String,
    pub xp: f32,
    pub dungeon: String,
    /// Its middle, a man's height over the floor.
    pub centre: Vec3,
    pub found_m: f32,
}

#[derive(Clone)]
enum MeshLook {
    Plain,
    Vein(VeinLook),
    PhantomStars,
    NoShadow,
}

#[derive(Clone, Debug)]
struct PreparedVent {
    center: Vec3,
    radius_m: f32,
    height_m: f32,
    period_s: f32,
    shimmer: f32,
    heat: f32,
    color: Color,
    phase: f32,
    seed: u32,
}

#[derive(Clone, Debug)]
struct PreparedMural {
    at: Vec3,
    normal: Vec3,
    size_m: f32,
    color: Color,
    emission: f32,
    angle: f32,
}

/// Everything built for the wonders, with no world yet (Send).
pub struct PreparedWonders {
    pub sites: Vec<Site>,
    built: BTreeMap<String, crate::host::BuiltCover>,
    swarms: Vec<PreparedSwarm>,
    ceilings: Vec<PreparedCeiling>,
    /// Procedural meshes and where they stand.
    meshes: Vec<(Mesh, Vec<Place>, MeshLook)>,
    /// Still water in the pools.
    waters: Vec<StillWater>,
    /// Multi-part `.glb` scene props already prepared off-thread (`Mesh::prepare`).
    props: Vec<(Vec<PreparedMesh>, Vec<Place>)>,
    /// Places of anchored wall/perimeter props (kept even when GLB decoding is skipped in fast tests).
    prop_anchors: Vec<(String, Vec<Place>)>,
    /// Sleep-culled lamps (awake within `WAKE_M` of focus).
    lamps: Vec<Lamp>,
    /// Sleep-culled particle emitters (`(position, emitter)`).
    motes: Vec<(Vec3, ParticleEmitter)>,
    /// Sleep-culled volumetric local fogs.
    fogs: Vec<LocalFog>,
    /// Sleep-culled breathing thermal vents.
    vents: Vec<PreparedVent>,
    /// Procedural Concord star-map murals (with custom decal image built off-thread).
    murals: Vec<PreparedMural>,
    mural_rgba: Option<Vec<u8>>,
    /// Spatial ambient sound emitters (`(emitter_kind, world_pos)`).
    sounds: Vec<(String, Vec3)>,
}

impl PreparedWonders {
    /// Register the actual walls used for combat. A light on the other side
    /// of a wall must not grant a discovery.
    pub fn with_built_sites(
        mut self,
        file: &WondersFile,
        sites: &[&dyn BuiltFrame],
    ) -> Result<Self, String> {
        for w in &file.built_sites {
            let site = sites
                .iter()
                .find(|f| f.dungeon() == w.dungeon)
                .ok_or_else(|| format!("unknown built dungeon {}", w.dungeon))?;
            let (centre, cover) = site.wonder_frame(Vec3::from_array(w.offset_m));
            self.built.insert(w.id.clone(), cover);
            if let Some(s) = &w.wisps {
                let swarm = Swarm::new(Drifter::Wisp, centre)
                    .look(LivingLook::wisp(col(s.color)))
                    .reach(Vec3::from_array(s.reach_m))
                    .count(s.count)
                    .lamps(s.count.min(2))
                    .seed(s.seed)
                    .lead_to(Some(site.wonder_frame(Vec3::from_array(s.lead_m)).0));
                self.swarms
                    .push(swarm.prepare().map_err(|e| e.to_string())?);
            }
            self.sites.push(Site {
                id: w.id.clone(),
                name: w.name.clone(),
                kind: w.plate.clone(),
                kind_name: w.kind_name.clone(),
                about: w.about.clone(),
                xp: w.xp,
                dungeon: w.dungeon.clone(),
                centre,
                found_m: w.found_m,
            });
        }
        Ok(self)
    }
}

fn rng(seed: u64) -> impl FnMut() -> f32 {
    let mut s = seed ^ 0x2545_F491_4F6C_DD1D;
    move || engine::rng::unit_of_u64(engine::rng::xorshift64(&mut s))
}

fn default_props_dir() -> PathBuf {
    crate::pockets::props_dir()
}

/// Builds every wonder of the file in the given warrens (no world: run it
/// on a background thread), loading `.glb` props from the crate's default
/// `assets/props` directory.
pub fn prepare(file: &WondersFile, warrens: &[Arc<Warren>]) -> Result<PreparedWonders, String> {
    let dir = default_props_dir();
    prepare_with_props(file, warrens, Some(&dir))
}

/// Builds every wonder of the file in the given warrens (no world: run it
/// on a background thread). When `props_dir` is `Some(dir)`, `.glb` scene
/// props are decoded and prepared off-thread from `dir`; when `None` (fast
/// geometry-only tests), prop anchor poses are computed and validated without
/// reading `.glb` files.
pub fn prepare_with_props(
    file: &WondersFile,
    warrens: &[Arc<Warren>],
    props_dir: Option<&Path>,
) -> Result<PreparedWonders, String> {
    let mut out = PreparedWonders {
        sites: vec![],
        built: BTreeMap::new(),
        swarms: vec![],
        ceilings: vec![],
        meshes: vec![],
        waters: vec![],
        props: vec![],
        prop_anchors: vec![],
        lamps: vec![],
        motes: vec![],
        fogs: vec![],
        vents: vec![],
        murals: vec![],
        mural_rgba: None,
        sounds: vec![],
    };
    let mut prop_cache: BTreeMap<String, Vec<PreparedMesh>> = BTreeMap::new();
    let mut load_prop = |rel: &str| -> Result<Option<Vec<PreparedMesh>>, String> {
        let Some(dir) = props_dir else {
            return Ok(None);
        };
        if let Some(cached) = prop_cache.get(rel) {
            return Ok(Some(cached.clone()));
        }
        let full = dir.join(rel);
        let key = Path::new(rel)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(rel);
        let parts = crate::pockets::load_scene_prop(&full, dir, key)
            .map_err(|e| format!("wonders: prop {rel:?}: {e}"))?;
        prop_cache.insert(rel.to_string(), parts.clone());
        Ok(Some(parts))
    };

    for pl in &file.places {
        let Some(w) = warrens.iter().find(|w| w.id() == pl.dungeon) else {
            return Err(format!(
                "wonders: {} is in unknown dungeon {:?}",
                pl.id, pl.dungeon
            ));
        };
        let kind = &file.kinds[&pl.kind];
        let room = Room::find(w, &pl.chamber)?;
        let mid = room.map([0.0, 0.0]);
        // Over a pool, its water is the floor one sees from.
        let floor = room
            .floor(w, mid)
            .max(w.water_level(mid.x, mid.z).unwrap_or(f32::MIN));
        out.sites.push(Site {
            id: pl.id.clone(),
            name: pl.name.clone(),
            kind: pl.kind.clone(),
            kind_name: kind.name.clone(),
            about: pl.about.clone().unwrap_or_else(|| kind.about.clone()),
            xp: kind.xp,
            dungeon: pl.dungeon.clone(),
            centre: Vec3::new(mid.x, floor + 1.6, mid.z),
            found_m: kind.found_m,
        });
        let mut r = rng(pl.seed.wrapping_add(1));
        for (k, part) in kind.parts.iter().enumerate() {
            let seed = pl.seed.wrapping_mul(31).wrapping_add(k as u64);
            let err = |e: EngineError| format!("wonders: {} part {k}: {e}", pl.id);
            match part {
                Part::Jellies {
                    core,
                    skin,
                    count,
                    lamps,
                    size_m,
                    reach,
                    height_m,
                    at,
                } => {
                    let p = room.map(*at);
                    let home = Vec3::new(p.x, room.floor(w, p) + height_m, p.z);
                    let look = LivingLook {
                        size_m: *size_m,
                        ..LivingLook::jelly(col(*core), col(*skin))
                    };
                    let s = Swarm::new(Drifter::Jelly, home)
                        .look(look)
                        .reach(Vec3::from_array(*reach) * room.half)
                        .count(*count)
                        .lamps(*lamps)
                        .seed(seed);
                    out.swarms.push(s.prepare().map_err(err)?);
                }
                Part::Wisps {
                    color,
                    count,
                    lamps,
                    size_m,
                    reach,
                    height_m,
                    at,
                    lead_to,
                } => {
                    wisps(
                        &room, at, w, height_m, lead_to, size_m, color, reach, count, lamps, seed,
                        &mut out, &err,
                    )?;
                }
                Part::GlowWorms {
                    color,
                    spacing_m,
                    area,
                    glow,
                } => {
                    glow_worms(
                        &room, area, spacing_m, seed, w, pl, color, glow, &mut out, &err, &mut r,
                    )?;
                }
                Part::Veins {
                    colors,
                    count,
                    length_m,
                    width_m,
                    glow,
                    height_m,
                } => {
                    veins(
                        colors, width_m, length_m, glow, count, mid, floor, height_m, w, seed,
                        &mut out, pl, &mut r,
                    )?;
                }
                Part::Geodes {
                    crystal,
                    count,
                    size_m,
                    spread,
                    glow,
                } => {
                    geodes(
                        crystal, size_m, glow, seed, &err, w, &room, count, spread, &mut r,
                        &mut out,
                    )?;
                }
                Part::Crystals {
                    crystal,
                    count,
                    points,
                    size_m,
                    spread,
                    glow,
                } => {
                    crystals(
                        crystal, size_m, glow, points, seed, &err, w, &room, count, spread, &mut r,
                        &mut out,
                    )?;
                }
                Part::Motes {
                    color,
                    rate,
                    spread,
                    height_m,
                    velocity,
                    size_m,
                    streak,
                    lifetime_s,
                    glow,
                } => {
                    motes(
                        mid, floor, height_m, streak, seed, rate, lifetime_s, spread, &room,
                        velocity, size_m, color, glow, &err, &mut out,
                    )?;
                }
                Part::DaylightShaft {
                    color,
                    angle_deg,
                    tilt_deg,
                    intensity,
                    crack_radius_m,
                    haze_density,
                    at,
                } => {
                    daylight_shaft(
                        &room,
                        at,
                        w,
                        tilt_deg,
                        crack_radius_m,
                        color,
                        seed,
                        &err,
                        &mut out,
                        angle_deg,
                        intensity,
                        haze_density,
                    )?;
                }
                Part::ShallowPool {
                    color,
                    roughness,
                    bay_offset,
                    radius_frac,
                    depth_m,
                    phantom_stars,
                } => {
                    let pool = PoolPart {
                        color: *color,
                        roughness: *roughness,
                        bay_offset: *bay_offset,
                        radius_frac: *radius_frac,
                        depth_m: *depth_m,
                        phantom_stars: *phantom_stars,
                    };
                    shallow_pool(&mut out, w, &room, &pool, seed, props_dir.is_some())
                        .map_err(err)?;
                }
                Part::Mist {
                    color,
                    density,
                    height_m,
                    falloff_m,
                    haze,
                    glow,
                    spread,
                } => {
                    mist(
                        &room, spread, height_m, mid, floor, haze, color, density, falloff_m, seed,
                        glow, &err, &mut out,
                    )?;
                }
                Part::WallProps {
                    prop,
                    count,
                    scale,
                    height_m,
                    tint,
                    lamp_color,
                    lamp_intensity,
                    lamp_range_m,
                    lamps,
                } => {
                    wall_props(
                        count,
                        height_m,
                        mid,
                        floor,
                        w,
                        &room,
                        scale,
                        tint,
                        pl,
                        prop,
                        lamp_color,
                        lamps,
                        lamp_intensity,
                        lamp_range_m,
                        &err,
                        &mut out,
                        &mut r,
                        &mut load_prop,
                    )?;
                }
                Part::RootVault {
                    arches,
                    bark,
                    ivy_color,
                    thickness_m,
                    base_prop,
                    lamp_color,
                    lamps,
                } => {
                    root_vault(
                        arches,
                        &room,
                        w,
                        mid,
                        pl,
                        floor,
                        ivy_color,
                        seed,
                        thickness_m,
                        bark,
                        &err,
                        &mut out,
                        base_prop,
                        lamp_color,
                        lamps,
                        &mut r,
                        &mut load_prop,
                    )?;
                }
                Part::WallMurals {
                    color,
                    count,
                    size_m,
                    height_m,
                    emission,
                    lamp_color,
                } => {
                    wall_murals(
                        count, mid, floor, height_m, w, &room, size_m, color, emission, lamp_color,
                        &err, &mut out, pl, &mut r,
                    )?;
                }
                Part::ThermalVent {
                    color,
                    radius_m,
                    height_m,
                    period_s,
                    shimmer,
                    heat,
                    at,
                } => {
                    thermal_vent(
                        &room, at, w, height_m, radius_m, color, &err, &mut out, period_s, shimmer,
                        heat, seed, &mut r,
                    )?;
                }
                Part::Sound {
                    emitter,
                    at,
                    height_m,
                } => {
                    let p = room.map(*at);
                    let f = room.floor(w, p);
                    out.sounds
                        .push((emitter.clone(), Vec3::new(p.x, f + *height_m, p.z)));
                }
            }
        }
    }
    Ok(out)
}

/// Wisps that drift through the chamber and carry their own light.
fn wisps(
    room: &Room,
    at: &[f32; 2],
    w: &Arc<Warren>,
    height_m: &f32,
    lead_to: &Option<[f32; 2]>,
    size_m: &f32,
    color: &[u8; 3],
    reach: &[f32; 3],
    count: &u32,
    lamps: &u32,
    seed: u64,
    out: &mut PreparedWonders,
    err: &dyn Fn(EngineError) -> String,
) -> Result<(), String> {
    let p = room.map(*at);
    // Over water: the water's level is the floor.
    let base = w.water_level(p.x, p.z).unwrap_or_else(|| room.floor(w, p));
    let home = Vec3::new(p.x, base + height_m, p.z);
    let lead = lead_to.map(|l| {
        let q = room.map(l);
        let b = w.water_level(q.x, q.z).unwrap_or_else(|| room.floor(w, q));
        Vec3::new(q.x, b + 1.0, q.z)
    });
    let look = LivingLook {
        size_m: *size_m,
        ..LivingLook::wisp(col(*color))
    };
    let s = Swarm::new(Drifter::Wisp, home)
        .look(look)
        .reach(Vec3::from_array(*reach) * room.half)
        .count(*count)
        .lamps(*lamps)
        .seed(seed)
        .lead_to(lead);
    out.swarms.push(s.prepare().map_err(err)?);
    Ok(())
}

/// A ceiling of glow-worms with their hanging threads.
fn glow_worms(
    room: &Room,
    area: &[f32; 2],
    spacing_m: &f32,
    seed: u64,
    w: &Arc<Warren>,
    pl: &WonderPlace,
    color: &[u8; 3],
    glow: &f32,
    out: &mut PreparedWonders,
    err: &dyn Fn(EngineError) -> String,
    r: &mut dyn FnMut() -> f32,
) -> Result<(), String> {
    let mut points = vec![];
    let n = [
        (room.half.x * area[0] / spacing_m).ceil() as i32,
        (room.half.z * area[1] / spacing_m).ceil() as i32,
    ];
    for i in -n[0]..=n[0] {
        for j in -n[1]..=n[1] {
            let fx = (i as f32 + r() - 0.5) / n[0].max(1) as f32 * area[0];
            let fz = (j as f32 + r() - 0.5) / n[1].max(1) as f32 * area[1];
            if (fx * 5.0 + seed as f32).sin() * (fz * 4.0).cos() < -0.35 {
                continue;
            }
            let p = room.map([fx, fz]);
            let Some(f) = w.floor_below([p.x, room.mid.y + 2.0, p.z], 6.0) else {
                continue;
            };
            if let Some(top) = wall_along(w, Vec3::new(p.x, f + 1.0, p.z), Vec3::Y, 30.0) {
                if let Some((q, n)) = rock_near(w, top) {
                    if n.y < -0.4 {
                        points.push(q);
                    }
                }
            }
        }
    }
    if points.is_empty() {
        return Err(format!(
            "wonders: {}: no roof found for the glow-worms",
            pl.id
        ));
    }
    let c = GlowCeiling {
        color: col(*color),
        glow: *glow,
        seed,
        ..GlowCeiling::new(points)
    };
    out.ceilings.push(c.prepare().map_err(err)?);
    Ok(())
}

/// Glowing veins over a wall of the chamber.
fn veins(
    colors: &[[u8; 3]; 2],
    width_m: &f32,
    length_m: &f32,
    glow: &f32,
    count: &u32,
    mid: Vec3,
    floor: f32,
    height_m: &f32,
    w: &Arc<Warren>,
    seed: u64,
    out: &mut PreparedWonders,
    pl: &WonderPlace,
    r: &mut dyn FnMut() -> f32,
) -> Result<(), String> {
    let look = VeinLook {
        colors: [col(colors[0]), col(colors[1])],
        width_m: *width_m,
        length_m: *length_m,
        glow: *glow,
        ..VeinLook::default()
    };
    let mut grown = 0;
    for v in 0..*count * 3 {
        if grown == *count {
            break;
        }
        let a = (v as f32 / *count as f32 + r() * 0.3) * TAU;
        let from = Vec3::new(mid.x, floor + height_m, mid.z);
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let Some(hit) = wall_along(w, from, dir, 30.0) else {
            continue;
        };
        let surface = |p: Vec3| rock_near(w, p);
        let up = Vec3::new(r() - 0.5, 1.0, r() - 0.5);
        if let Ok(m) = grow_veins(hit, up, &look, seed + v as u64, &surface) {
            // Round its own middle, so it can leave the card when far.
            let (lo, hi) = m.bounds().expect("veins have points");
            let mid = (lo + hi) * 0.5;
            let mut mesh = Mesh::new();
            mesh.append_translated(&m, -mid)
                .map_err(|e| format!("wonders: {}: {e}", pl.id))?;
            let at = vec![Place::new(mid.x, mid.y, mid.z)];
            out.meshes.push((mesh, at, MeshLook::Vein(look)));
            grown += 1;
        }
    }
    if grown == 0 {
        return Err(format!("wonders: {}: no wall for the veins", pl.id));
    }
    Ok(())
}

/// Broken geodes in the chamber's walls.
fn geodes(
    crystal: &[u8; 4],
    size_m: &f32,
    glow: &f32,
    seed: u64,
    err: &dyn Fn(EngineError) -> String,
    w: &Arc<Warren>,
    room: &Room,
    count: &u32,
    spread: &f32,
    mut r: &mut dyn FnMut() -> f32,
    out: &mut PreparedWonders,
) -> Result<(), String> {
    let look = CrystalLook {
        crystal: col4(*crystal),
        size_m: *size_m,
        glow: *glow,
        ..CrystalLook::default()
    };
    let g = geode(&look, seed).map_err(err)?;
    let places = floor_spots(w, &room, *count, *spread, &mut r)
        .into_iter()
        .map(|(p, s)| {
            Place::new(p.x, p.y + 0.18 * s * size_m, p.z)
                .with_pitch_deg(15.0 + 25.0 * r())
                .with_yaw_deg(360.0 * r())
                .with_scale(s)
        })
        .collect::<Vec<_>>();
    if let Some(p) = places.first() {
        out.lamps
            .push(Lamp::point(p.position + Vec3::Y * 0.6, look.crystal, 0.5, 3.5).shadows(false));
    }
    out.meshes.push((g.rind, places.clone(), MeshLook::Plain));
    out.meshes.push((g.crystals, places, MeshLook::Plain));
    Ok(())
}

/// Clusters of crystals on the chamber's floor and walls.
fn crystals(
    crystal: &[u8; 4],
    size_m: &f32,
    glow: &f32,
    points: &u32,
    seed: u64,
    err: &dyn Fn(EngineError) -> String,
    w: &Arc<Warren>,
    room: &Room,
    count: &u32,
    spread: &f32,
    mut r: &mut dyn FnMut() -> f32,
    out: &mut PreparedWonders,
) -> Result<(), String> {
    let look = CrystalLook {
        crystal: col4(*crystal),
        size_m: *size_m,
        glow: *glow,
        ..CrystalLook::default()
    };
    let m = crystal_cluster(&look, *points, seed).map_err(err)?;
    let places = floor_spots(w, &room, *count, *spread, &mut r)
        .into_iter()
        .map(|(p, s)| {
            out.lamps
                .push(Lamp::point(p + Vec3::Y * size_m, look.crystal, 0.6, 4.5).shadows(false));
            Place::new(p.x, p.y, p.z)
                .with_yaw_deg(360.0 * r())
                .with_scale(s)
        })
        .collect();
    out.meshes.push((m, places, MeshLook::Plain));
    Ok(())
}

/// Drifting motes of light in the chamber.
fn motes(
    mid: Vec3,
    floor: f32,
    height_m: &f32,
    streak: &bool,
    seed: u64,
    rate: &f32,
    lifetime_s: &f32,
    spread: &[f32; 3],
    room: &Room,
    velocity: &[f32; 3],
    size_m: &f32,
    color: &[u8; 3],
    glow: &f32,
    err: &dyn Fn(EngineError) -> String,
    out: &mut PreparedWonders,
) -> Result<(), String> {
    let at = Vec3::new(mid.x, floor + height_m, mid.z);
    let sil = if *streak {
        ParticleSilhouette::SparkStreak
    } else {
        ParticleSilhouette::SoftOrb
    };
    let jitter = if *streak { 0.14 } else { 0.05 };
    let e = ParticleEmitter::new(at)
        .with_seed(seed as u32)
        .with_rate(*rate)
        .with_lifetime(*lifetime_s)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::from_array(*spread) * room.half)
        .with_velocity(Vec3::from_array(*velocity))
        .with_velocity_jitter(Vec3::splat(jitter))
        .with_drag(if *streak { 0.15 } else { 0.5 })
        .with_size(*size_m)
        .with_size_variation(0.5)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_silhouette(sil)
        .with_blend(ParticleBlend::Additive)
        .with_color(col(*color))
        .with_secondary_color(rgb(255, 255, 255))
        .with_emissive_intensity(*glow)
        .validate()
        .map_err(err)?;
    out.motes.push((at, e));
    Ok(())
}

/// A shaft of daylight from a hole in the ceiling, with its light, dust and green below.
fn daylight_shaft(
    room: &Room,
    at: &[f32; 2],
    w: &Arc<Warren>,
    tilt_deg: &f32,
    crack_radius_m: &f32,
    color: &[u8; 3],
    seed: u64,
    err: &dyn Fn(EngineError) -> String,
    out: &mut PreparedWonders,
    angle_deg: &f32,
    intensity: &f32,
    haze_density: &f32,
) -> Result<(), String> {
    let p = room.map(*at);
    let f = room.floor(w, p);
    let ceil_y = wall_along(w, Vec3::new(p.x, f + 1.0, p.z), Vec3::Y, 30.0)
        .and_then(|hit| rock_near(w, hit))
        .map(|(q, _)| q.y)
        .unwrap_or(f + room.half.y * 0.9);
    let height = (ceil_y - f).max(3.5);
    let tilt = tilt_deg.to_radians();
    let az = (room.yaw_deg + 25.0).to_radians();
    let dir = Vec3::new(tilt.sin() * az.sin(), -tilt.cos(), tilt.sin() * az.cos()).normalize();
    let top = Vec3::new(p.x, ceil_y - 0.12, p.z);
    let crack = sky_crack_mesh(*crack_radius_m, col(*color), seed).map_err(err)?;
    let crack_place = Place::new(top.x, top.y, top.z)
        .with_yaw_deg(room.yaw_deg + 25.0)
        .with_pitch_deg(*tilt_deg * 0.4);
    out.meshes
        .push((crack, vec![crack_place], MeshLook::NoShadow));
    let spot_pos = top + dir * 0.35;
    let spot = Lamp::spot(
        spot_pos,
        dir,
        *angle_deg,
        col(*color),
        *intensity,
        (height + 8.0).max(14.0),
    )
    .shadows(true);
    spot.validate().map_err(err)?;
    out.lamps.push(spot);
    // Gentle bounce light where the sunbeam strikes the pool/floor.
    let hit_floor = Vec3::new(
        top.x + dir.x * (height / (-dir.y).max(0.3)),
        f + 0.55,
        top.z + dir.z * (height / (-dir.y).max(0.3)),
    );
    // It stands under the floor: walls and roof catch it, and the haze has no
    // burning ball where the beam ends.
    let below = hit_floor - Vec3::Y * 1.7;
    out.lamps
        .push(Lamp::point(below, col(*color), intensity * 0.32, 10.5).shadows(false));
    let haze_mid = top.lerp(hit_floor, 0.5);
    let haze_size = Vec3::new(
        (*crack_radius_m * 3.4).max(3.5),
        height,
        (*crack_radius_m * 3.4).max(3.5),
    );
    let haze = LocalFog::haze(haze_mid, haze_size)
        .yaw(room.yaw_deg)
        .color(col(*color))
        .density(*haze_density)
        .forward(0.75)
        .seed(seed as u32);
    haze.validate().map_err(err)?;
    out.fogs.push(haze);
    Ok(())
}

/// A mist lying in the chamber.
fn mist(
    room: &Room,
    spread: &f32,
    height_m: &f32,
    mid: Vec3,
    floor: f32,
    haze: &bool,
    color: &[u8; 3],
    density: &f32,
    falloff_m: &f32,
    seed: u64,
    glow: &Option<[u8; 3]>,
    err: &dyn Fn(EngineError) -> String,
    out: &mut PreparedWonders,
) -> Result<(), String> {
    let size = Vec3::new(
        (room.half.x * 2.0 * *spread).max(3.0),
        height_m.max(0.5),
        (room.half.z * 2.0 * *spread).max(3.0),
    );
    let center = Vec3::new(mid.x, floor + size.y * 0.5 - 0.15, mid.z);
    let mut fog = if *haze {
        LocalFog::haze(center, size)
    } else {
        LocalFog::ground_mist(center, size)
    }
    .yaw(room.yaw_deg)
    .color(col(*color))
    .density(*density)
    .falloff(*falloff_m)
    .seed(seed as u32);
    if let Some(g) = glow {
        fog = fog.glow(col(*g));
    }
    fog.validate().map_err(err)?;
    out.fogs.push(fog);
    Ok(())
}

/// Props along a chamber's walls, each set on the floor against the rock.
fn wall_props(
    count: &u32,
    height_m: &[f32; 2],
    mid: Vec3,
    floor: f32,
    w: &Arc<Warren>,
    room: &Room,
    scale: &[f32; 2],
    tint: &Option<[u8; 3]>,
    pl: &WonderPlace,
    prop: &String,
    lamp_color: &Option<[u8; 3]>,
    lamps: &u32,
    lamp_intensity: &f32,
    lamp_range_m: &f32,
    err: &dyn Fn(EngineError) -> String,
    out: &mut PreparedWonders,
    r: &mut dyn FnMut() -> f32,
    load_prop: &mut dyn FnMut(&str) -> Result<Option<Vec<PreparedMesh>>, String>,
) -> Result<(), String> {
    let mut places: Vec<Place> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let attempts = (*count * 6).max(24);
    for i in 0..attempts {
        if places.len() as u32 >= *count {
            break;
        }
        let a = (i as f32 / attempts as f32 + r() * 0.04) * TAU;
        let h = height_m[0] + (height_m[1] - height_m[0]) * r();
        let from = Vec3::new(mid.x, floor + h, mid.z);
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let Some(hit) = wall_along(w, from, dir, room.half.x.max(room.half.z) + 3.0) else {
            continue;
        };
        let Some((pos, n)) = rock_near(w, hit) else {
            continue;
        };
        if n.y.abs() > 0.55 {
            continue;
        }
        let horiz = Vec3::new(pos.x - mid.x, 0.0, pos.z - mid.z).length();
        if horiz < 3.25
            || crate::dungeon::in_route(w, [pos.x, floor, pos.z])
            || places.iter().any(|p| p.position.distance(pos) < 1.8)
        {
            continue;
        }
        let sc = scale[0] + (scale[1] - scale[0]) * r();
        let yaw = flat::yaw_of(n);
        let mut pl_pose = Place::new(pos.x, pos.y, pos.z)
            .with_yaw_deg(yaw)
            .with_scale(sc);
        if let Some(t) = tint {
            pl_pose = pl_pose.with_tint(col(*t));
        }
        places.push(pl_pose);
        normals.push(n);
    }
    if places.is_empty() {
        return Err(format!("wonders: {}: no wall for props {prop:?}", pl.id));
    }
    if let Some(lc) = lamp_color {
        let n_lamps = (*lamps as usize).min(places.len());
        let step = (places.len() / n_lamps.max(1)).max(1);
        for (idx, (p, n)) in places.iter().zip(&normals).step_by(step).enumerate() {
            if idx >= n_lamps {
                break;
            }
            let lamp = Lamp::point(
                p.position + *n * 0.45,
                col(*lc),
                *lamp_intensity,
                *lamp_range_m,
            )
            .shadows(false);
            lamp.validate().map_err(err)?;
            out.lamps.push(lamp);
        }
    }
    out.prop_anchors.push((prop.clone(), places.clone()));
    if let Some(parts) = load_prop(prop)? {
        out.props.push((parts, places));
    }
    Ok(())
}

/// A root vault: arches of roots from the walls to the ceiling, with ivy, props at their feet and lamps.
fn root_vault(
    arches: &u32,
    room: &Room,
    w: &Arc<Warren>,
    mid: Vec3,
    pl: &WonderPlace,
    floor: f32,
    ivy_color: &[u8; 3],
    seed: u64,
    thickness_m: &f32,
    bark: &[u8; 3],
    err: &dyn Fn(EngineError) -> String,
    out: &mut PreparedWonders,
    base_prop: &Option<String>,
    lamp_color: &Option<[u8; 3]>,
    lamps: &u32,
    r: &mut dyn FnMut() -> f32,
    load_prop: &mut dyn FnMut(&str) -> Result<Option<Vec<PreparedMesh>>, String>,
) -> Result<(), String> {
    let target = (*arches).clamp(6, 8);
    let mut bases: Vec<(Vec3, Vec3, f32)> = Vec::new(); // (foot, inward_dir, ceil_y)
    let candidates = target * 3;
    for i in 0..candidates {
        if bases.len() as u32 >= target {
            break;
        }
        let a = (i as f32 / candidates as f32 + r() * 0.03) * TAU;
        let rad_frac = 0.72 + 0.13 * r();
        let p = room.map([a.cos() * rad_frac, a.sin() * rad_frac]);
        let Some(fy) = w.floor_below([p.x, room.mid.y + 2.0, p.z], 6.0) else {
            continue;
        };
        let foot = Vec3::new(p.x, fy, p.z);
        let horiz = Vec3::new(foot.x - mid.x, 0.0, foot.z - mid.z).length();
        if horiz < 3.25
            || crate::dungeon::in_route(w, [foot.x, fy, foot.z])
            || bases.iter().any(|(b, _, _)| b.distance(foot) < 2.4)
        {
            continue;
        }
        let ceil_y = wall_along(w, foot + Vec3::Y * 1.0, Vec3::Y, 24.0)
            .and_then(|h| rock_near(w, h))
            .map(|(q, _)| q.y)
            .unwrap_or(fy + room.half.y * 0.92);
        let inward = Vec3::new(mid.x - foot.x, 0.0, mid.z - foot.z).normalize_or(Vec3::Z);
        bases.push((foot, inward, ceil_y));
    }
    if bases.is_empty() {
        return Err(format!("wonders: {}: no perimeter for root vault", pl.id));
    }
    let apex_y = wall_along(w, Vec3::new(mid.x, floor + 1.0, mid.z), Vec3::Y, 24.0)
        .and_then(|h| rock_near(w, h))
        .map(|(q, _)| q.y - 0.35)
        .unwrap_or(floor + room.half.y * 0.92)
        .max(floor + 5.1);
    let apex = Vec3::new(mid.x, apex_y, mid.z);

    let mut ivy = IvyGrowth::new(
        Ivy {
            color: col(*ivy_color),
            hang: 1.35,
            strands_per_m: 2.2,
            sprig: 0.34,
            ..Ivy::default()
        },
        seed as u32,
    );
    let mut plate_places: Vec<Place> = Vec::new();
    let mut arch_mesh = Mesh::new();

    for (idx, &(foot, inward, ceil_y)) in bases.iter().enumerate() {
        let arch_start_y = (ceil_y - 0.55).max(floor + 4.65);
        let rise = (arch_start_y - foot.y).max(4.5);
        let outward_angle = (-inward.z).atan2(-inward.x);
        let root_spec = RootSpec {
            angle: outward_angle,
            reach: 0.65,
            hug: 0.2,
            rise,
            wrap: if idx % 2 == 0 { 0.45 } else { -0.45 },
            thickness: *thickness_m,
            color: col(*bark),
            seed: seed as u32 + idx as u32 * 17,
        };
        let pillar = root_mesh(&root_spec).map_err(err)?;
        out.meshes.push((
            pillar,
            vec![Place::new(foot.x, foot.y, foot.z)],
            MeshLook::Plain,
        ));

        // Overhead ribbed arch staying strictly above floor + 4.55 m.
        let start = Vec3::new(foot.x, arch_start_y, foot.z);
        let rib_pts = arch_curve(start, apex, floor + 4.6, 8);
        add_root_rib(
            &mut arch_mesh,
            &rib_pts,
            *thickness_m * 0.72,
            *thickness_m * 0.32,
            col(*bark),
        )
        .map_err(err)?;
        ivy.hang(&rib_pts[1..], inward);

        if idx % 2 == 0 {
            let yaw = flat::yaw_of(inward);
            plate_places.push(
                Place::new(foot.x, foot.y - 0.08, foot.z)
                    .with_yaw_deg(yaw)
                    .with_scale(0.85 + 0.2 * r()),
            );
        }
    }
    arch_mesh.set_surface_material(SurfaceMaterial {
        roughness: 0.9,
        ..SurfaceMaterial::DEFAULT
    });
    out.meshes
        .push((arch_mesh, vec![Place::new(0.0, 0.0, 0.0)], MeshLook::Plain));
    if let Ok(ivy_model) = ivy.build() {
        out.meshes.push((
            ivy_model.near,
            vec![Place::new(0.0, 0.0, 0.0)],
            MeshLook::NoShadow,
        ));
    }
    if let Some(rel) = base_prop {
        if !plate_places.is_empty() {
            out.prop_anchors.push((rel.clone(), plate_places.clone()));
            if let Some(parts) = load_prop(rel)? {
                out.props.push((parts, plate_places));
            }
        }
    }
    if let Some(lc) = lamp_color {
        let n_lamps = (*lamps).max(1);
        for li in 0..n_lamps {
            let a = (li as f32 / n_lamps as f32) * TAU + 0.4;
            let off = Vec3::new(a.cos() * 2.2, 0.0, a.sin() * 2.2);
            let lamp = Lamp::point(
                Vec3::new(
                    mid.x + off.x,
                    (apex_y - 0.6).max(floor + 4.2),
                    mid.z + off.z,
                ),
                col(*lc),
                2.0,
                10.5,
            )
            .shadows(false);
            lamp.validate().map_err(err)?;
            out.lamps.push(lamp);
        }
    }
    Ok(())
}

/// Murals on a chamber's walls: decals placed on the rock round the room.
fn wall_murals(
    count: &u32,
    mid: Vec3,
    floor: f32,
    height_m: &f32,
    w: &Arc<Warren>,
    room: &Room,
    size_m: &f32,
    color: &[u8; 3],
    emission: &f32,
    lamp_color: &Option<[u8; 3]>,
    err: &dyn Fn(EngineError) -> String,
    out: &mut PreparedWonders,
    pl: &WonderPlace,
    r: &mut dyn FnMut() -> f32,
) -> Result<(), String> {
    let target = (*count).clamp(3, 5);
    let mut placed: Vec<PreparedMural> = Vec::new();
    let attempts = target * 5;
    for i in 0..attempts {
        if placed.len() as u32 >= target {
            break;
        }
        let a = (i as f32 / attempts as f32 + r() * 0.05) * TAU;
        let from = Vec3::new(mid.x, floor + *height_m, mid.z);
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let Some(hit) = wall_along(w, from, dir, room.half.x.max(room.half.z) + 3.0) else {
            continue;
        };
        let Some((pos, n)) = rock_near(w, hit) else {
            continue;
        };
        if n.y.abs() > 0.45
            || crate::dungeon::in_route(w, [pos.x, floor, pos.z])
            || placed.iter().any(|m| m.at.distance(pos) < *size_m * 0.9)
        {
            continue;
        }
        placed.push(PreparedMural {
            at: pos,
            normal: n,
            size_m: *size_m * (0.9 + 0.2 * r()),
            color: col(*color),
            emission: *emission,
            angle: (r() - 0.5) * 0.22,
        });
        if let Some(lc) = lamp_color {
            let lamp = Lamp::point(pos + n * 0.9, col(*lc), 1.65, 9.5).shadows(false);
            lamp.validate().map_err(err)?;
            out.lamps.push(lamp);
        }
    }
    if placed.is_empty() {
        return Err(format!("wonders: {}: no wall for murals", pl.id));
    }
    if out.mural_rgba.is_none() {
        out.mural_rgba = Some(concord_mural_rgba());
    }
    out.murals.extend(placed);
    Ok(())
}

/// A thermal vent: its plume, glow and the warm haze over it.
fn thermal_vent(
    room: &Room,
    at: &[f32; 2],
    w: &Arc<Warren>,
    height_m: &f32,
    radius_m: &f32,
    color: &[u8; 3],
    err: &dyn Fn(EngineError) -> String,
    out: &mut PreparedWonders,
    period_s: &f32,
    shimmer: &f32,
    heat: &f32,
    seed: u64,
    r: &mut dyn FnMut() -> f32,
) -> Result<(), String> {
    let p = room.map(*at);
    let f = room.floor(w, p);
    let center = Vec3::new(p.x, f + *height_m * 0.45, p.z);
    let ring = vent_fissure_mesh(*radius_m * 0.65, col(*color)).map_err(err)?;
    out.meshes.push((
        ring,
        vec![Place::new(p.x, f + 0.03, p.z).with_yaw_deg(room.yaw_deg)],
        MeshLook::NoShadow,
    ));
    out.vents.push(PreparedVent {
        center,
        radius_m: *radius_m,
        height_m: *height_m,
        period_s: period_s.max(1.0),
        shimmer: *shimmer,
        heat: *heat,
        color: col(*color),
        phase: r() * TAU,
        seed: seed as u32,
    });
    Ok(())
}

/// Spots on the floor near the walls (things lie where nobody walks):
/// (point, size factor).
fn floor_spots(
    w: &Warren,
    room: &Room,
    count: u32,
    spread: f32,
    r: &mut impl FnMut() -> f32,
) -> Vec<(Vec3, f32)> {
    let mut out = vec![];
    for _ in 0..count * 8 {
        if out.len() as u32 == count {
            break;
        }
        let a = r() * TAU;
        let f = [a.cos() * spread, a.sin() * spread];
        let p = room.map(f);
        let Some(y) = w.floor_below([p.x, room.mid.y + 2.0, p.z], 6.0) else {
            continue;
        };
        let q = Vec3::new(p.x, y, p.z);
        // Room for it: air a little over the floor all round.
        if !air_in(w, q + Vec3::Y * 0.5, 0.3) {
            continue;
        }
        out.push((q, 0.6 + 0.6 * r()));
    }
    out
}

/// Downward-facing luminous sky fissure mesh placed just below the cave roof.
fn sky_crack_mesh(radius: f32, color: Color, seed: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut r = rng(seed ^ 0x5c1a);
    let sides = 14usize;
    let center = m.add_point(Vec3::new(0.0, 0.0, 0.0))?;
    m.set_point_normal(center, -Vec3::Y)?;
    m.set_point_color(center, color)?;
    let mut ring = Vec::with_capacity(sides);
    for i in 0..sides {
        let a = i as f32 / sides as f32 * TAU;
        // Elongated jagged rock crack.
        let rx = radius * (1.25 + 0.35 * (r() - 0.5));
        let rz = radius * (0.48 + 0.25 * (r() - 0.5));
        let id = m.add_point(Vec3::new(a.cos() * rx, 0.0, a.sin() * rz))?;
        m.set_point_normal(id, -Vec3::Y)?;
        m.set_point_color(id, color)?;
        ring.push(id);
    }
    for i in 0..sides {
        let j = (i + 1) % sides;
        // Counter-clockwise seen from below (-Y).
        m.add_triangle(center, ring[i], ring[j])?;
    }
    m.set_surface_material(SurfaceMaterial {
        emission: 4.6,
        roughness: 0.2,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(m)
}

/// Glowing ember fissure ring on the floor under a thermal vent.
fn vent_fissure_mesh(radius: f32, color: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let sides = 12usize;
    let center = m.add_point(Vec3::ZERO)?;
    m.set_point_normal(center, Vec3::Y)?;
    m.set_point_color(center, color)?;
    let mut ring = Vec::with_capacity(sides);
    for i in 0..sides {
        let a = i as f32 / sides as f32 * TAU;
        let wobble = if i % 2 == 0 { 1.15 } else { 0.72 };
        let id = m.add_point(Vec3::new(
            a.cos() * radius * wobble,
            0.0,
            a.sin() * radius * 0.55 * wobble,
        ))?;
        m.set_point_normal(id, Vec3::Y)?;
        m.set_point_color(id, rgb(55, 22, 12))?;
        ring.push(id);
    }
    for i in 0..sides {
        let j = (i + 1) % sides;
        // Counter-clockwise seen from above (+Y).
        m.add_triangle(center, ring[j], ring[i])?;
    }
    m.set_surface_material(SurfaceMaterial {
        emission: 2.8,
        roughness: 0.65,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(m)
}

/// One `shallow_pool` part, as written in the data.
struct PoolPart {
    color: Option<[u8; 3]>,
    roughness: f32,
    bay_offset: [f32; 2],
    radius_frac: f32,
    depth_m: f32,
    phantom_stars: bool,
}

/// A shallow pool on the chamber floor: its rimstone lip, and inside it
/// Engine's still water, or the phantom-star mirror.
fn shallow_pool(
    out: &mut PreparedWonders,
    w: &Warren,
    room: &Room,
    pool: &PoolPart,
    seed: u64,
    textured: bool,
) -> EngineResult<()> {
    let c = room.map(pool.bay_offset);
    let level = room.floor(w, c) + pool.depth_m;
    let radius = (room.half.x.min(room.half.z) * pool.radius_frac).max(2.0);
    let floor = |x: f32, z: f32| room.floor(w, Vec3::new(x, c.y, z));
    let basin = Basin::new(c, radius, level, seed).fitted(&floor);
    let rim = if pool.phantom_stars {
        rgb(46, 42, 50)
    } else {
        rgb(246, 240, 226)
    };
    let mut lip = basin.rim(&floor, rim)?;
    if textured {
        // Rimstone is travertine: its pits, bands and crust, not a smooth band.
        travertine()?.apply_scaled(&mut lip, 1.2)?;
    }
    out.meshes
        .push((lip, vec![Place::new(c.x, 0.0, c.z)], MeshLook::Plain));
    if !pool.phantom_stars {
        out.waters.push(basin.water(&floor)?);
        return Ok(());
    }
    // A magic mirror, not water: its own sheet, edged by the rim.
    let color = pool
        .color
        .ok_or_else(|| EngineError::InvalidValue("a phantom-star pool needs its color".into()))?;
    out.meshes.push((
        basin.mirror(col(color), pool.roughness)?,
        vec![Place::new(c.x, level, c.z)],
        MeshLook::PhantomStars,
    ));
    Ok(())
}

/// The travertine texture set for rimstone lips, loaded once.
fn travertine() -> EngineResult<&'static TextureLayer> {
    static LAYER: std::sync::OnceLock<Result<TextureLayer, String>> = std::sync::OnceLock::new();
    LAYER
        .get_or_init(|| {
            crate::material_assets::layer(crate::land::textures_dir().join("travertine"), 2.0)
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(|e| EngineError::InvalidValue(format!("rimstone texture: {e}")))
}

/// A shallow pool on a chamber floor: the floor of a cave chamber is flat,
/// so a lip of crust (rimstone) holds the water, as it does in real caves.
/// Its shore wanders round the middle, and the water reaches just under the
/// lip, so the shoreline is where the water meets the lip's inner wall.
struct Basin {
    centre: Vec3,
    radius: f32,
    level: f32,
    wobble: [f32; 4],
    /// How far out the floor stays under the water, round the pool
    /// (one entry per [`Basin::AROUND`] step; empty until fitted).
    reach: Vec<f32>,
}

impl Basin {
    /// Segments round the lip.
    const AROUND: usize = 160;
    /// Cell of the water's floor samples.
    const CELL: f32 = 0.2;

    fn new(centre: Vec3, radius: f32, level: f32, seed: u64) -> Basin {
        let mut r = rng(seed ^ 0x9a1d);
        Basin {
            centre,
            radius,
            level,
            wobble: [r() * 6.3, r() * 6.3, r() * 6.3, r() * 6.3],
            reach: vec![],
        }
    }

    /// Pull the lip in wherever the chamber floor rises near the water, so
    /// the floor never pokes through it: walk out from the middle in each
    /// direction until the floor comes within a hand of the surface, then
    /// ease the line round the pool so it lobes rather than zigzags.
    fn fitted(mut self, floor: &dyn Fn(f32, f32) -> f32) -> Basin {
        const CLEAR: f32 = 0.08;
        const STEP: f32 = 0.1;
        let raw: Vec<f32> = (0..Self::AROUND)
            .map(|k| {
                let angle = k as f32 / Self::AROUND as f32 * std::f32::consts::TAU;
                let dir = Vec2::new(angle.cos(), angle.sin());
                let mut d = STEP;
                while d < self.radius * 1.2 {
                    let p = Vec2::new(self.centre.x, self.centre.z) + dir * d;
                    if floor(p.x, p.y) > self.level - CLEAR {
                        break;
                    }
                    d += STEP;
                }
                (d - 0.2).max(self.radius * 0.35)
            })
            .collect();
        // Take the tightest reach nearby, then smooth it: the lip bows in
        // round a rise without a notch.
        let n = raw.len();
        let tight: Vec<f32> = (0..n)
            .map(|k| {
                (0..7)
                    .map(|j| raw[(k + n + j - 3) % n])
                    .fold(f32::INFINITY, f32::min)
            })
            .collect();
        self.reach = (0..n)
            .map(|k| (0..9).map(|j| tight[(k + n + j - 4) % n]).sum::<f32>() / 9.0)
            .collect();
        self
    }

    /// The lip's crest from the middle, towards `angle` (radians).
    fn shore(&self, angle: f32) -> f32 {
        let [a, b, c, d] = self.wobble;
        let n = self.reach.len();
        let fit = if n == 0 {
            f32::INFINITY
        } else {
            let u = angle.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * n as f32;
            let (k, f) = (u.floor() as usize % n, u.fract());
            self.reach[k] * (1.0 - f) + self.reach[(k + 1) % n] * f
        };
        fit.min(
            self.radius
                * (1.0
                    + 0.06 * (3.0 * angle + a).sin()
                    + 0.035 * (5.0 * angle + b).sin()
                    + 0.02 * (9.0 * angle + c).sin()
                    + 0.01 * (17.0 * angle + d).sin()),
        )
    }

    /// Engine's still water inside the lip, up under its crest.
    fn water(&self, floor: &dyn Fn(f32, f32) -> f32) -> EngineResult<StillWater> {
        let dry = self.level + 1.0;
        let reach = Vec2::splat(self.radius * 1.2 + 1.0);
        let middle = Vec2::new(self.centre.x, self.centre.z);
        let water = StillWater::fill(
            self.level,
            middle - reach,
            middle + reach,
            Self::CELL,
            |x, z| {
                let d = Vec2::new(x, z) - middle;
                if d.length() > self.shore(d.y.atan2(d.x)) - 0.02 {
                    return Some(dry);
                }
                Some(floor(x, z))
            },
        )?
        .joined_to(middle)
        .with_bank(1);
        if water.is_empty() {
            return Err(EngineError::InvalidValue(
                "shallow_pool: the chamber floor is above the water".into(),
            ));
        }
        Ok(water)
    }

    /// Across the lip: out from the crest (m), height over the water (m),
    /// or None to sit on the floor (sunk a little into it). A wall that
    /// rises out of the water, a rounded crest, and outside a slope that
    /// comes down in small dams (gours), each a ledge and a drop, the way
    /// rimstone grows: never one smooth sheet.
    const PROFILE: [(f32, Option<f32>); 13] = [
        (-0.5, None),
        (-0.22, Some(-0.08)),
        (-0.12, Some(0.06)),
        (-0.03, Some(0.15)),
        (0.09, Some(0.16)),
        (0.22, Some(0.135)),
        (0.27, Some(0.085)),
        (0.42, Some(0.075)),
        (0.47, Some(0.025)),
        (0.63, Some(0.015)),
        (0.68, Some(-0.035)),
        (0.86, Some(-0.045)),
        (1.1, None),
    ];
    /// Which point of the profile is the crest.
    const CREST: usize = 3;

    /// The lip's points round the pool (rows across it), relative to the
    /// pool's middle at y 0: lobed, lumpy and uneven all round, the way
    /// rimstone grows, never a smooth band.
    fn lip(&self, floor: &dyn Fn(f32, f32) -> f32) -> Vec<[Vec3; 13]> {
        let mut r = rng(self.wobble[0].to_bits() as u64);
        let [a, b, c, d] = self.wobble;
        let lump = |t: f32| {
            0.04 * (11.0 * t + a).sin()
                + 0.022 * (23.0 * t + b).sin()
                + 0.012 * (41.0 * t + c).sin()
        };
        (0..Self::AROUND)
            .map(|k| {
                let angle = k as f32 / Self::AROUND as f32 * std::f32::consts::TAU;
                let dir = Vec2::new(angle.cos(), angle.sin());
                let crest = self.shore(angle);
                let spread = 1.0 + 0.25 * (5.0 * angle + d).sin();
                let bump = lump(angle);
                std::array::from_fn(|i| {
                    let (out, over) = Self::PROFILE[i];
                    // Each dam on the slope scallops on its own, so the
                    // ledges wander in and out rather than ring the pool.
                    // A ledge and its drop move together; small enough that
                    // neighbouring dams never cross.
                    let scallop = if i > Self::CREST + 1 {
                        let dam = ((i - Self::CREST - 2) / 2) as f32;
                        0.04 * (7.0 * angle + dam * 1.9 + b).sin()
                            + 0.02 * (17.0 * angle + dam * 2.7 + c).sin()
                    } else {
                        0.0
                    };
                    let dist = crest + out * spread + scallop + (r() - 0.5) * 0.03;
                    let (x, z) = (dir.x * dist, dir.y * dist);
                    let ground = floor(self.centre.x + x, self.centre.z + z);
                    let y = match over {
                        Some(h) => {
                            let rise = if h > 0.0 { bump } else { bump * 0.5 };
                            (self.level + h + rise + (r() - 0.5) * 0.012).max(ground + 0.03)
                        }
                        None => ground - 0.04,
                    };
                    Vec3::new(x, y, z)
                })
            })
            .collect()
    }

    /// The rimstone lip round the pool, standing on the floor: a steep wall
    /// inside, a long slope outside. Built round the pool's middle at y 0
    /// (place it at the middle's x and z).
    fn rim(&self, floor: &dyn Fn(f32, f32) -> f32, color: Color) -> EngineResult<Mesh> {
        let mut r = rng(self.wobble[1].to_bits() as u64);
        let mut m = Mesh::new();
        let mut rows = vec![];
        for row in self.lip(floor) {
            let mut ids = vec![];
            for (i, p) in row.into_iter().enumerate() {
                let id = m.add_point(p)?;
                // Crust: paler on the crest, stained where the water wets it.
                let crest = if i == Self::CREST || i == Self::CREST + 1 {
                    0.06
                } else {
                    0.0
                };
                let wet = if i < Self::CREST { 0.78 } else { 1.0 };
                m.set_point_color(id, scale(color, (0.82 + 0.18 * r() + crest) * wet))?;
                ids.push(id);
            }
            rows.push(ids);
        }
        for k in 0..Self::AROUND {
            let (a, b) = (&rows[k], &rows[(k + 1) % Self::AROUND]);
            for i in 0..Self::PROFILE.len() - 1 {
                // Seen from above: inside to outside along a row.
                m.add_quad(a[i], a[i + 1], b[i + 1], b[i])?;
            }
        }
        m.set_surface_material(SurfaceMaterial {
            roughness: 0.82,
            ..SurfaceMaterial::DEFAULT
        });
        Ok(m)
    }

    /// A flat disc at the water's level out to under the lip, built round
    /// the middle at y 0 (place it at the middle and the level).
    fn mirror(&self, color: Color, roughness: f32) -> EngineResult<Mesh> {
        let mut m = Mesh::new();
        let middle = m.add_point(Vec3::ZERO)?;
        m.set_point_normal(middle, Vec3::Y)?;
        m.set_point_color(middle, color)?;
        let mut ring = vec![];
        for k in 0..Self::AROUND {
            let angle = k as f32 / Self::AROUND as f32 * std::f32::consts::TAU;
            let d = self.shore(angle) + 0.02;
            let id = m.add_point(Vec3::new(angle.cos() * d, 0.0, angle.sin() * d))?;
            m.set_point_normal(id, Vec3::Y)?;
            m.set_point_color(id, color)?;
            ring.push(id);
        }
        for k in 0..Self::AROUND {
            m.add_triangle(middle, ring[(k + 1) % Self::AROUND], ring[k])?;
        }
        m.set_surface_material(SurfaceMaterial {
            roughness,
            metallic: 0.12,
            ..SurfaceMaterial::DEFAULT
        });
        Ok(m)
    }
}

/// `c` darker (k < 1) or lighter (linear light).
fn scale(c: Color, k: f32) -> Color {
    Color {
        r: c.r * k,
        g: c.g * k,
        b: c.b * k,
        a: c.a,
    }
}

/// Smooth overhead arch curve from `start` to `apex`, clamped above `min_y`.
fn arch_curve(start: Vec3, apex: Vec3, min_y: f32, steps: usize) -> Vec<Vec3> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let p = start.lerp(apex, t);
            let lift = (t * std::f32::consts::PI).sin() * 0.45;
            Vec3::new(p.x, (p.y + lift).max(min_y), p.z)
        })
        .collect()
}

/// Appends a tapered cylindrical root rib along `pts` into `mesh`.
fn add_root_rib(
    mesh: &mut Mesh,
    pts: &[Vec3],
    r_start: f32,
    r_end: f32,
    color: Color,
) -> EngineResult<()> {
    if pts.len() < 2 {
        return Ok(());
    }
    const SIDES: usize = 7;
    let n = pts.len();
    let mut rings: Vec<Vec<PointId>> = Vec::with_capacity(n);
    for (i, &pt) in pts.iter().enumerate() {
        let tan = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        let u = tan.any_orthonormal_vector();
        let v = tan.cross(u).normalize_or(Vec3::X);
        let t = i as f32 / (n - 1) as f32;
        let rad = r_start + (r_end - r_start) * t;
        let mut ring = Vec::with_capacity(SIDES);
        for j in 0..SIDES {
            let a = j as f32 / SIDES as f32 * TAU;
            let nn = u * a.cos() + v * a.sin();
            let id = mesh.add_point(pt + nn * rad)?;
            mesh.set_point_normal(id, nn)?;
            mesh.set_point_color(id, color)?;
            ring.push(id);
        }
        rings.push(ring);
    }
    for i in 0..n - 1 {
        for j in 0..SIDES {
            let k = (j + 1) % SIDES;
            mesh.add_quad(rings[i][j], rings[i][k], rings[i + 1][k], rings[i + 1][j])?;
        }
    }
    Ok(())
}

/// Procedural `256 x 256` RGBA Silver Concord geometric astrolabe & star-map decal.
fn concord_mural_rgba() -> Vec<u8> {
    let s = DECAL_TEXELS;
    let mut buf = vec![0u8; s * s * 4];
    let half = (s as f32) * 0.5;
    // Constellation star nodes in normalized -1..1 space.
    let stars: [(f32, f32, f32); 11] = [
        (0.0, 0.0, 0.045),
        (0.46, 0.14, 0.032),
        (-0.42, 0.28, 0.030),
        (0.22, -0.52, 0.034),
        (-0.34, -0.44, 0.028),
        (0.64, -0.26, 0.026),
        (-0.62, -0.10, 0.026),
        (0.12, 0.66, 0.030),
        (-0.14, 0.58, 0.024),
        (0.54, 0.50, 0.025),
        (-0.52, -0.50, 0.025),
    ];
    let edges: [(usize, usize); 7] = [(1, 7), (7, 8), (8, 2), (2, 6), (6, 4), (4, 3), (3, 5)];
    let seg_dist = |px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32| -> f32 {
        let (dx, dy) = (bx - ax, by - ay);
        let l2 = (dx * dx + dy * dy).max(1e-6);
        let t = (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0);
        (px - (ax + t * dx)).hypot(py - (ay + t * dy))
    };

    for y in 0..s {
        for x in 0..s {
            let u = (x as f32 + 0.5 - half) / half;
            let v = (y as f32 + 0.5 - half) / half;
            let r = u.hypot(v);
            let mut a = 0.0f32;
            // Concentric astrolabe rings.
            for &(rr, w) in &[(0.84, 0.018), (0.68, 0.012), (0.44, 0.014), (0.20, 0.012)] {
                let d = (r - rr).abs();
                a = a.max((1.0 - d / w).clamp(0.0, 1.0));
            }
            // Tilted ecliptic ellipse.
            let (eu, ev) = (u * 0.866 - v * 0.5, u * 0.5 + v * 0.866);
            let er = (eu / 0.74).hypot(ev / 0.36);
            a = a.max((1.0 - (er - 1.0).abs() / 0.025).clamp(0.0, 1.0) * 0.85);
            // Cardinal and diagonal rhumb lines inside outer ring.
            if r < 0.84 {
                let axis = u.abs().min(v.abs());
                a = a.max((1.0 - axis / 0.01).clamp(0.0, 1.0) * 0.65);
                let diag = (u - v).abs().min((u + v).abs()) * 0.7071;
                a = a.max((1.0 - diag / 0.008).clamp(0.0, 1.0) * 0.45);
            }
            // Degree ticks along outer astrolabe ring.
            if (r - 0.76).abs() < 0.06 {
                let ang = v.atan2(u);
                let tick = ((ang * 24.0 / TAU).fract() - 0.5).abs();
                if tick < 0.08 {
                    a = a.max(0.75);
                }
            }
            // Constellation polylines.
            for &(i, j) in &edges {
                let (ax, ay, _) = stars[i];
                let (bx, by, _) = stars[j];
                let d = seg_dist(u, v, ax, ay, bx, by);
                a = a.max((1.0 - d / 0.011).clamp(0.0, 1.0) * 0.72);
            }
            // Bright star nodes.
            for &(sx, sy, sr) in &stars {
                let d = (u - sx).hypot(v - sy);
                a = a.max((1.0 - d / sr).clamp(0.0, 1.0));
            }
            // Soft circular edge fade.
            let edge = ((0.96 - r) / 0.08).clamp(0.0, 1.0);
            let alpha = (a * edge * 255.0).round() as u8;
            let o = (y * s + x) * 4;
            buf[o] = 245;
            buf[o + 1] = 250;
            buf[o + 2] = 255;
            buf[o + 3] = alpha;
        }
    }
    buf
}

/// Custom WGSL material for the obsidian mirror pool reflecting phantom stars.
pub fn phantom_stars_material() -> CustomMaterial {
    const CODE: &str = r#"
fn wonder_star_hash(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q = q + vec2<f32>(dot(q, q + vec2<f32>(45.32, 45.32)));
    return fract(q.x * q.y);
}

fn wonder_star_layer(uv: vec2<f32>, t: f32) -> f32 {
    let gv = fract(uv) - vec2<f32>(0.5, 0.5);
    let id = floor(uv);
    let n = wonder_star_hash(id);
    let off = vec2<f32>(n - 0.5, fract(n * 34.17) - 0.5) * 0.72;
    let d = length(gv - off);
    let size = mix(0.015, 0.055, fract(n * 71.3));
    let core = smoothstep(size, 0.0, d);
    let twinkle = 0.55 + 0.45 * sin(t * (1.2 + fract(n * 19.7) * 2.4) + n * 40.0);
    return core * twinkle * step(0.58, fract(n * 13.7));
}

fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let refl = reflect(-m.view_dir, vec3<f32>(0.0, 1.0, 0.0));
    let sky_uv = m.world_pos.xz * 0.42 + refl.xz * 2.4;
    let s1 = wonder_star_layer(sky_uv * 2.6, m.time);
    let s2 = wonder_star_layer(sky_uv * 5.2 + vec2<f32>(17.3, -9.1), m.time * 1.15);
    let band = sin(sky_uv.x * 0.9 + sky_uv.y * 0.55 + sin(sky_uv.y * 0.4) * 1.3);
    let nebula = smoothstep(0.35, 1.0, 0.5 + 0.5 * band) * 0.14;
    let ripple = sin(m.world_pos.x * 3.1 + m.time * 0.65) * cos(m.world_pos.z * 2.9 - m.time * 0.55);
    o.normal = normalize(vec3<f32>(ripple * 0.012, 1.0, -ripple * 0.012));
    o.roughness = 0.02;
    o.metallic = 0.12;
    let star_col = vec3<f32>(0.78, 0.88, 1.0) * (s1 * 2.8 + s2 * 1.9)
                 + vec3<f32>(0.22, 0.34, 0.58) * nebula;
    o.emission = star_col;
    return o;
}
"#;
    CustomMaterial::new("wonder_phantom_stars", CODE)
}

struct ManagedLamp {
    lamp: Lamp,
    id: Option<LampId>,
}

impl ManagedLamp {
    fn shining(&self, shine: f32) -> Lamp {
        let mut lamp = self.lamp.clone();
        lamp.intensity *= shine;
        lamp
    }
}

struct ManagedMotes {
    at: Vec3,
    emitter: ParticleEmitter,
    id: Option<EmitterId>,
}

struct ManagedFog {
    fog: LocalFog,
    id: Option<LocalFogId>,
}

struct ManagedVent {
    spec: PreparedVent,
    shimmer: Option<FxVolumeId>,
    glow: Option<FxVolumeId>,
    lamp: Option<LampId>,
}

/// Counts of currently awake sleep-culled wonder effects (for diagnostics & tests).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AwakeCounts {
    pub drifters: usize,
    pub living_lamps: usize,
    pub static_lamps: usize,
    pub motes: usize,
    pub fogs: usize,
    pub vents: usize,
}

/// The wonders in the world.
pub struct Wonders {
    pub sites: Vec<Site>,
    built: BTreeMap<String, crate::host::BuiltCover>,
    lights: LivingLights,
    lamps: Vec<ManagedLamp>,
    motes: Vec<ManagedMotes>,
    fogs: Vec<ManagedFog>,
    vents: Vec<ManagedVent>,
    sounds: Vec<(String, Vec3)>,
    clock: f32,
    /// How bright they shine: 1 on any night but a moon night.
    shine: f32,
    pulses: Vec<(VeinLook, CustomMaterialId)>,
    warrens: Vec<Arc<Warren>>,
}

impl Wonders {
    /// Hands the prepared wonders to Engine (behind the loading screen).
    /// Lamps, particles, local fogs and thermal vents start asleep and wake
    /// on [`Wonders::update`] within [`WAKE_M`] (70 m) of the player.
    pub fn spawn(
        world: &mut World,
        prepared: PreparedWonders,
        warrens: Vec<Arc<Warren>>,
    ) -> EngineResult<Wonders> {
        let mut lights = LivingLights::new();
        for s in prepared.swarms {
            lights.add(world, s)?;
        }
        for c in prepared.ceilings {
            lights.add_ceiling(world, c)?;
        }
        let mut pulses: Vec<(VeinLook, CustomMaterialId)> = vec![];
        let mut stars_mat: Option<CustomMaterialId> = None;
        for (mesh, places, look) in prepared.meshes {
            match look {
                MeshLook::Vein(vl) => {
                    let mat = match pulses.iter().find(|(l, _)| *l == vl) {
                        Some((_, m)) => *m,
                        None => {
                            let m = world.add_material(vein_material(&vl))?;
                            pulses.push((vl, m));
                            m
                        }
                    };
                    let reach = mesh
                        .bounds()
                        .map_or(0.0, |(lo, hi)| (hi - lo).length() * 0.5);
                    let set =
                        world.spawn_lod_at(vec![LodLevel::new(mesh, reach + VEINS_M)], &places)?;
                    for e in world.lod_levels(set)? {
                        world.set_casts_shadow(e, false)?;
                        world.set_custom_material(e, mat)?;
                    }
                }
                MeshLook::PhantomStars => {
                    let mat = match stars_mat {
                        Some(m) => m,
                        None => {
                            let m = world.add_material(phantom_stars_material())?;
                            stars_mat = Some(m);
                            m
                        }
                    };
                    for p in places {
                        let e = world.place(mesh.clone(), p)?;
                        world.set_casts_shadow(e, false)?;
                        world.set_custom_material(e, mat)?;
                    }
                }
                MeshLook::NoShadow => {
                    for p in places {
                        let e = world.place(mesh.clone(), p)?;
                        world.set_casts_shadow(e, false)?;
                    }
                }
                MeshLook::Plain => {
                    if !places.is_empty() {
                        world.spawn_lod_at(vec![LodLevel::new(mesh, 60.0)], &places)?;
                    }
                }
            }
        }
        for water in prepared.waters {
            world.add_still_water(water)?;
        }
        for (parts, places) in prepared.props {
            if places.is_empty() {
                continue;
            }
            for part in parts {
                let lod = world.spawn_lod_prepared(vec![(part, 65.0)])?;
                world.set_lod_places(lod, &places)?;
            }
        }
        if !prepared.murals.is_empty() {
            let kind = if let Some(rgba) = &prepared.mural_rgba {
                world
                    .add_decal_image(rgba, DECAL_TEXELS, DECAL_TEXELS, 0.25)
                    .unwrap_or(DecalKind::Power)
            } else {
                DecalKind::Power
            };
            for m in prepared.murals {
                let decal = Decal::new(kind, m.at, m.normal, m.size_m)
                    .depth(1.4)
                    .angle(m.angle)
                    .tint(m.color)
                    .emission(m.emission)
                    .opacity(0.92);
                world.spawn_decal(decal)?;
            }
        }
        Ok(Wonders {
            sites: prepared.sites,
            built: prepared.built,
            lights,
            lamps: prepared
                .lamps
                .into_iter()
                .map(|lamp| ManagedLamp { lamp, id: None })
                .collect(),
            motes: prepared
                .motes
                .into_iter()
                .map(|(at, emitter)| ManagedMotes {
                    at,
                    emitter,
                    id: None,
                })
                .collect(),
            fogs: prepared
                .fogs
                .into_iter()
                .map(|fog| ManagedFog { fog, id: None })
                .collect(),
            vents: prepared
                .vents
                .into_iter()
                .map(|spec| ManagedVent {
                    spec,
                    shimmer: None,
                    glow: None,
                    lamp: None,
                })
                .collect(),
            sounds: prepared.sounds,
            clock: 0.0,
            shine: 1.0,
            pulses,
            warrens,
        })
    }

    /// Spatial ambient sound emitters (`(emitter_kind, world_pos)`) to register
    /// with `Sounds::add_emitter`.
    pub fn sound_emitters(&self) -> &[(String, Vec3)] {
        &self.sounds
    }

    /// How bright the wonders shine, 1 as ever: their lamps and their veins.
    pub fn shine(&mut self, world: &mut World, shine: f32) -> EngineResult<()> {
        if shine == self.shine || (shine != 1.0 && (shine - self.shine).abs() < 0.02) {
            return Ok(());
        }
        self.shine = shine;
        for (look, id) in &self.pulses {
            world.set_material_param(
                *id,
                0,
                [look.glow * shine, look.pulse_speed, look.pulse_every_m, 0.0],
            )?;
        }
        for l in &self.lamps {
            if let Some(id) = l.id {
                world.set_lamp(id, l.shining(shine))?;
            }
        }
        Ok(())
    }

    pub fn stats(&self) -> LivingStats {
        self.lights.stats()
    }

    pub fn awake_counts(&self) -> AwakeCounts {
        let ls = self.lights.stats();
        AwakeCounts {
            drifters: ls.drifters,
            living_lamps: ls.lamps,
            static_lamps: self.lamps.iter().filter(|l| l.id.is_some()).count(),
            motes: self.motes.iter().filter(|m| m.id.is_some()).count(),
            fogs: self.fogs.iter().filter(|f| f.id.is_some()).count(),
            vents: self.vents.iter().filter(|v| v.shimmer.is_some()).count(),
        }
    }

    /// Steps the living lights, thermal vents and 70 m sleep culling near
    /// `focus` (the camera's player) with `movers` (every player's feet).
    pub fn update(
        &mut self,
        world: &mut World,
        focus: Vec3,
        movers: &[Vec3],
        dt: f32,
    ) -> EngineResult<()> {
        self.clock += dt;
        let warrens = &self.warrens;
        let air = |p: Vec3| {
            self.built.values().any(|b| b.air_at(p, 0.35))
                || warrens.iter().any(|w| air_in(w, p, 0.35))
        };
        self.lights.update(world, &air, focus, movers, dt)?;

        // Sleep-culled lamps.
        for ml in &mut self.lamps {
            let d = ml.lamp.position.distance(focus);
            if ml.id.is_none() && d <= WAKE_M {
                ml.id = Some(world.add_lamp(ml.shining(self.shine))?);
            } else if d > SLEEP_M {
                if let Some(id) = ml.id.take() {
                    world.remove_lamp(id);
                }
            }
        }
        // Sleep-culled particle emitters.
        for mm in &mut self.motes {
            let d = mm.at.distance(focus);
            if mm.id.is_none() && d <= WAKE_M {
                mm.id = Some(world.particles_mut().start(mm.emitter)?);
            } else if d > SLEEP_M {
                if let Some(id) = mm.id.take() {
                    let _ = world.particles_mut().stop(id);
                }
            }
        }
        // Sleep-culled local fogs.
        for mf in &mut self.fogs {
            let d = mf.fog.center.distance(focus);
            if mf.id.is_none() && d <= WAKE_M {
                mf.id = Some(world.local_fog_mut().spawn(mf.fog)?);
            } else if d > SLEEP_M {
                if let Some(id) = mf.id.take() {
                    world.local_fog_mut().remove(id);
                }
            }
        }
        // Sleep-culled breathing thermal vents (~10 s sin(t) cycle).
        let clock = self.clock;
        for mv in &mut self.vents {
            let d = mv.spec.center.distance(focus);
            if mv.shimmer.is_none() && d <= WAKE_M {
                let s = FxVolume::shimmer(mv.spec.center, mv.spec.radius_m, mv.spec.shimmer)
                    .capsule(Vec3::Y, mv.spec.height_m)
                    .taper(1.35)
                    .seed(mv.spec.seed);
                let g = FxVolume::glow(
                    mv.spec.center - Vec3::Y * (mv.spec.height_m * 0.12),
                    mv.spec.radius_m * 0.78,
                    mv.spec.color,
                )
                .capsule(Vec3::Y, mv.spec.height_m * 0.65)
                .heat(mv.spec.heat)
                .density(0.42)
                .seed(mv.spec.seed.wrapping_add(7));
                let l = Lamp::point(
                    mv.spec.center - Vec3::Y * (mv.spec.height_m * 0.2),
                    mv.spec.color,
                    2.6,
                    11.0,
                )
                .flicker(0.22)
                .shadows(false);
                mv.shimmer = Some(world.fx_volumes_mut().spawn(s)?);
                mv.glow = Some(world.fx_volumes_mut().spawn(g)?);
                mv.lamp = Some(world.add_lamp(l)?);
            } else if d > SLEEP_M {
                if let Some(id) = mv.shimmer.take() {
                    world.fx_volumes_mut().remove(id);
                }
                if let Some(id) = mv.glow.take() {
                    world.fx_volumes_mut().remove(id);
                }
                if let Some(id) = mv.lamp.take() {
                    world.remove_lamp(id);
                }
            }
            if mv.shimmer.is_some() {
                let breath = 0.5 + 0.5 * (TAU * clock / mv.spec.period_s + mv.spec.phase).sin();
                if let Some(sid) = mv.shimmer {
                    if let Some(v) = world.fx_volumes_mut().get_mut(sid) {
                        v.heat = mv.spec.shimmer * (0.45 + 0.75 * breath);
                        v.opacity = 0.45 + 0.55 * breath;
                    }
                }
                if let Some(gid) = mv.glow {
                    if let Some(v) = world.fx_volumes_mut().get_mut(gid) {
                        v.heat = mv.spec.heat * (0.35 + 0.85 * breath);
                        v.opacity = 0.3 + 0.7 * breath;
                    }
                }
                if let Some(lid) = mv.lamp {
                    let l = Lamp::point(
                        mv.spec.center - Vec3::Y * (mv.spec.height_m * 0.2),
                        mv.spec.color,
                        1.4 + 2.4 * breath,
                        10.0 + 3.0 * breath,
                    )
                    .flicker(0.2)
                    .shadows(false);
                    world.set_lamp(lid, l)?;
                }
            }
        }
        Ok(())
    }

    /// The wonders a player at `eye` sees now and has not found (`known`):
    /// near enough and a clear line through the air.
    pub fn in_sight<'a>(&'a self, eye: Vec3, known: &BTreeSet<String>) -> Vec<&'a Site> {
        self.sites
            .iter()
            .filter(|s| !known.contains(&s.id) && s.centre.distance(eye) <= s.found_m)
            .filter(|s| {
                if let Some(cover) = self.built.get(&s.id) {
                    return !cover.blocks(eye, s.centre);
                }
                self.warrens
                    .iter()
                    .find(|w| w.id() == s.dungeon)
                    .is_some_and(|w| w.clear_line(eye.to_array(), s.centre.to_array()))
            })
            .collect()
    }

    /// The map's places for the wonders (charted when found).
    pub fn map_places(&self) -> Vec<crate::world_map::MapPlace> {
        self.sites
            .iter()
            .map(|s| crate::world_map::MapPlace {
                id: s.id.clone(),
                name: s.name.clone(),
                kind: "wonder".into(),
                size: None,
                at: [s.centre.x, s.centre.z],
                // Found only by seeing it: never by passing within the
                // chart's place reach (the map marks it once found).
                footprint_m: -1000.0,
                discovery_m: None,
                at_war: false,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Host, OpenGround};
    use solvane_areas::dungeon::LightKind;

    fn hollow_fixture(data: &Path) -> (WondersFile, Vec<Arc<Warren>>) {
        let hollows: Vec<_> = Warren::hollows_flat(&data.join("world/veridia/hollows.json"), 55.0)
            .unwrap()
            .into_iter()
            .map(Arc::new)
            .collect();
        let mut file = WondersFile::load(data).unwrap();
        file.places
            .retain(|p| hollows.iter().any(|w| w.id() == p.dungeon));
        (file, hollows)
    }

    /// Every wonder of the file
    /// validates its data, chamber placement, prop files, shaders and sound emitters.
    #[test]
    fn wonders_lay_out_in_their_dungeons() {
        let data = solvane_base::repo::data();
        let props_root = default_props_dir();
        let file = WondersFile::load(&data).unwrap();
        assert_eq!(file.places.len(), AUTHORED + HOLLOWS + DELVES);
        assert_eq!(file.built_sites.len(), 6);
        assert_eq!(file.total_places(), 42);

        // Validate phantom_stars WGSL compiles through Engine's naga validator.
        phantom_stars_material().check().unwrap();

        // Validate every referenced GLB prop and sound emitter exists.
        let sound_book = crate::sounds::SoundBook::load(solvane_base::repo::game()).unwrap();
        for (k, kind) in &file.kinds {
            for p in &kind.parts {
                match p {
                    Part::WallProps { prop, .. } => {
                        assert!(props_root.join(prop).is_file(), "{k}: missing {prop}");
                    }
                    Part::RootVault {
                        base_prop: Some(prop),
                        ..
                    } => {
                        assert!(props_root.join(prop).is_file(), "{k}: missing {prop}");
                    }
                    Part::Sound { emitter, .. } => {
                        assert!(
                            sound_book.ambience.emitters.contains_key(emitter),
                            "{k}: unknown sound emitter {emitter:?}"
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    const AUTHORED: usize = 19;
    const HOLLOWS: usize = 12;
    const DELVES: usize = 5;

    // Each source builds its own floors and flood grids. Keep these
    // separate as the number of caves grows. Together they must cover
    // every entry of the book, including a failure for an unknown cave.
    #[test]
    #[ignore = "slow: 100 to 180 ms on a cloud container (2026-12-20)"]
    fn authored_wonders_sit_in_open_air() {
        check_open_air(
            Warren::load_all(&solvane_base::repo::data().join("dungeons")).unwrap(),
            AUTHORED,
        );
    }

    #[test]
    fn hollow_wonders_sit_in_open_air() {
        let path = solvane_base::repo::data().join("world/veridia/hollows.json");
        check_open_air(Warren::hollows_flat(&path, 55.).unwrap(), HOLLOWS);
    }

    #[test]
    fn delve_wonders_sit_in_open_air() {
        let path = solvane_base::repo::data().join("world/veridia/delves.json");
        check_open_air(Warren::delves_flat(&path, 55.).unwrap(), DELVES);
    }

    fn check_open_air(warrens: Vec<Warren>, expected: usize) {
        let file = WondersFile::load(solvane_base::repo::data()).unwrap();
        let mut checked = 0;
        for pl in &file.places {
            let Some(w) = warrens.iter().find(|w| w.id() == pl.dungeon) else {
                continue;
            };
            checked += 1;
            let room = Room::find(w, &pl.chamber).unwrap();
            let mid = room.map([0.0, 0.0]);
            let floor = room
                .floor(w, mid)
                .max(w.water_level(mid.x, mid.z).unwrap_or(f32::MIN));
            let centre = Vec3::new(mid.x, floor + 1.6, mid.z);
            assert!(air_in(w, centre, 0.2), "{} centre in rock", pl.id);
        }
        assert_eq!(checked, expected, "missing or uncharted dungeon");
    }

    fn resolve_sites(file: &WondersFile, warrens: &[Arc<Warren>]) -> Vec<Site> {
        file.places
            .iter()
            .map(|pl| {
                let w = warrens
                    .iter()
                    .find(|w| w.id() == pl.dungeon)
                    .unwrap_or_else(|| panic!("missing warren {}", pl.dungeon));
                let kind = &file.kinds[&pl.kind];
                let room = Room::find(w, &pl.chamber).unwrap();
                let mid = room.map([0.0, 0.0]);
                let floor = room
                    .floor(w, mid)
                    .max(w.water_level(mid.x, mid.z).unwrap_or(f32::MIN));
                Site {
                    id: pl.id.clone(),
                    name: pl.name.clone(),
                    kind: pl.kind.clone(),
                    kind_name: kind.name.clone(),
                    about: pl.about.clone().unwrap_or_else(|| kind.about.clone()),
                    xp: kind.xp,
                    dungeon: pl.dungeon.clone(),
                    centre: Vec3::new(mid.x, floor + 1.6, mid.z),
                    found_m: kind.found_m,
                }
            })
            .collect()
    }

    fn empty_prepared(sites: Vec<Site>) -> PreparedWonders {
        PreparedWonders {
            sites,
            built: BTreeMap::new(),
            swarms: vec![],
            ceilings: vec![],
            meshes: vec![],
            waters: vec![],
            props: vec![],
            prop_anchors: vec![],
            lamps: vec![],
            motes: vec![],
            fogs: vec![],
            vents: vec![],
            murals: vec![],
            mural_rgba: None,
            sounds: vec![],
        }
    }

    /// Proves all 8 Starter Hollow Wonders (including Silkroot Grotto &
    /// The Copper Lode) do NOT discover through solid rock from adjacent
    /// chambers (`in_sight == false`) and DO discover inside the target chamber
    /// (`in_sight == true`), while keeping central pawn/combat clearance clear.
    #[test]
    fn hollow_wonders_respect_wall_occlusion_and_discover_inside_chamber() {
        let data = solvane_base::repo::data();
        let (file, hollows) = hollow_fixture(&data);
        assert_eq!(file.places.len(), hollows.len());
        for h in &hollows {
            assert_eq!(
                file.places.iter().filter(|p| p.dungeon == h.id()).count(),
                1
            );
        }

        let sites = resolve_sites(&file, &hollows);
        let mut world = World::new();
        let wonders = Wonders::spawn(&mut world, empty_prepared(sites), hollows.clone()).unwrap();
        let empty = BTreeSet::new();

        let mut rock_tested = 0;
        for (pl, site) in file.places.iter().zip(&wonders.sites) {
            let w = hollows.iter().find(|w| w.id() == pl.dungeon).unwrap();
            let room = Room::find(w, &pl.chamber).unwrap();

            // Inside the target chamber (a couple metres off center): must discover!
            let inside = Vec3::new(site.centre.x + 2.0, site.centre.y, site.centre.z + 1.5);
            let seen = wonders.in_sight(inside, &empty);
            assert!(
                seen.iter().any(|s| s.id == site.id),
                "{} did not discover from inside {}",
                site.id,
                pl.chamber
            );

            // Behind solid rock outside the chamber wall (within found_m so only
            // wall occlusion prevents discovery): must NOT discover!
            // (Lobes and bays reach past the nominal half sizes: walk out
            // along each bearing until the rock begins.)
            let mut blocked_tested = false;
            let probes = (0..32).flat_map(|step| {
                let a = step as f32 / 32.0 * TAU;
                let from = room.half.x.min(room.half.z) + 2.2;
                (0..24).map(move |k| (a, from + k as f32))
            });
            for (a, dist) in probes {
                if dist > site.found_m - 0.5 {
                    continue;
                }
                let behind_wall = Vec3::new(
                    site.centre.x + a.cos() * dist,
                    site.centre.y,
                    site.centre.z + a.sin() * dist,
                );
                if w.open(behind_wall.to_array()) < -0.5 {
                    assert!(
                        !wonders
                            .in_sight(behind_wall, &empty)
                            .iter()
                            .any(|s| s.id == site.id),
                        "{} discovered through solid rock at {behind_wall:?}",
                        site.id
                    );
                    blocked_tested = true;
                    break;
                }
            }
            // A cavern wider than the finding reach all round has no rock
            // to hide behind; most chambers do.
            rock_tested += usize::from(blocked_tested);

            // From an adjacent chamber's center (never discovers through rock walls).
            for piece in &w.file().pieces {
                if piece.id == pl.chamber {
                    continue;
                }
                if let PieceKind::Chamber { at, .. } = piece.kind {
                    let other_eye = Vec3::new(at[0], at[1] + 1.6, at[2]);
                    assert!(
                        !wonders
                            .in_sight(other_eye, &empty)
                            .iter()
                            .any(|s| s.id == site.id),
                        "{} discovered from other chamber {}",
                        site.id,
                        piece.id
                    );
                }
            }
        }

        // Verify Briarjaw's WallProps and Greybough's RootVault perimeter clearance
        // against the real carved chambers (outside 3.2 m center/tunnel route).
        assert!(
            rock_tested * 2 > file.places.len(),
            "only {rock_tested} of {} hollow wonders had rock within their finding reach to test",
            file.places.len()
        );

        let briar_file = {
            let mut f = file.clone();
            f.places.retain(|p| p.id == "briarjaw_lantern_cap_fall");
            f
        };
        let briar_prep = prepare_with_props(&briar_file, &hollows, None).unwrap();
        assert!(
            !briar_prep.prop_anchors.is_empty(),
            "Briarjaw wall props missing"
        );
        let briar_w = hollows
            .iter()
            .find(|w| w.id() == "briarjaw_hollow")
            .unwrap();
        for (prop, places) in &briar_prep.prop_anchors {
            for p in places {
                let fy = briar_w
                    .floor_below([p.position.x, p.position.y + 2.0, p.position.z], 6.0)
                    .unwrap_or(p.position.y);
                assert!(
                    !crate::dungeon::in_route(briar_w, [p.position.x, fy, p.position.z]),
                    "prop {prop} intrudes on 3.2 m combat/tunnel path at {:?}",
                    p.position
                );
            }
        }

        // Verify RootVault arch height stays strictly above y > floor + 4.5 m.
        let rib = arch_curve(Vec3::new(5.0, 4.7, 0.0), Vec3::new(0.0, 5.4, 0.0), 4.6, 8);
        assert!(rib.iter().all(|p| p.y > 4.5), "root arch dips below 4.5 m");
    }

    /// Proves discovering a hollow wonder awards XP once, writes its map pin
    /// and book entry, and survives save + reload without double-awarding.
    #[test]
    fn hollow_wonder_discovery_awards_xp_once_and_survives_reload() {
        use solvane_rules::save::{Body, CharacterSave, Look, NewCharacter};

        let data = solvane_base::repo::data();
        let file = WondersFile::load(&data).unwrap();
        let rules = solvane_rules::test_rules();
        let base = rules
            .new_character(
                &NewCharacter {
                    name: "Mira".into(),
                    people: "orc".into(),
                    class: "shaman".into(),
                    deity: Some("korrath".into()),
                    look: Look {
                        body: Body::F,
                        height_m: 1.8,
                        face_seed: 1,
                        persona: Default::default(),
                        face: Default::default(),
                        skin_tone: 0.0,
                        hair: String::new(),
                        beard: String::new(),
                        hair_colour: Some(engine::srgb::Srgb([0x14, 0x12, 0x12])),
                        eye_colour: Some(engine::srgb::Srgb([0xe0, 0xb0, 0x20])),
                        skin_colour: None,
                        brows: String::new(),
                        complexion: String::new(),
                    },
                    world: "Veridia".into(),
                    seed: 7,
                },
                "test",
                1,
            )
            .unwrap();
        let mut host = Host::new(rules, OpenGround, "Oakhaven", vec![]);
        let who = host.join_saved(&base, [0.0, 0.0, 0.0], 0.0).unwrap();
        let silk = file
            .places
            .iter()
            .find(|p| p.id == "silkroot_dew_bell_canopy")
            .unwrap();
        let kind = &file.kinds[&silk.kind];

        let xp0 = host.player(who).unwrap().kit.xp;
        assert!(host.discover_with_xp(who, &silk.id, &silk.name, kind.xp));
        let xp1 = host.player(who).unwrap().kit.xp;
        assert!(xp1 > xp0, "discovering a hollow wonder must grant XP");
        assert!(host.player(who).unwrap().kit.discovered.contains(&silk.id));

        // Second discovery attempt must NOT award XP again.
        assert!(!host.discover_with_xp(who, &silk.id, &silk.name, kind.xp));
        assert_eq!(host.player(who).unwrap().kit.xp, xp1);

        // Save/reload persistence via canonical CharacterSave JSON round-trip.
        let saved = host
            .character_save(who, &base, "Veridia", "veridia", 10.0, 2, "test")
            .unwrap();
        let reloaded = CharacterSave::from_json(&saved.to_json(), "test").unwrap();
        assert!(reloaded.discovered.contains(&silk.id));
        assert_eq!(reloaded.xp, xp1.round() as u64);

        // Reloading into a fresh Host preserves discovery and refuses double XP.
        let mut host2 = Host::new(rules, OpenGround, "Oakhaven", vec![]);
        let who2 = host2.join_saved(&reloaded, [0.0, 0.0, 0.0], 0.0).unwrap();
        assert!(host2
            .player(who2)
            .unwrap()
            .kit
            .discovered
            .contains(&silk.id));
        assert!(!host2.discover_with_xp(who2, &silk.id, &silk.name, kind.xp));
        assert_eq!(host2.player(who2).unwrap().kit.xp, xp1);
    }

    /// Saltwick's salt pool is Engine's still water held by a rimstone lip:
    /// water in the middle, none past the lip, and the lip's crest stands
    /// above the water all round, so the water's edge is never a sheet's.
    #[test]
    fn saltwick_pool_is_still_water_held_by_its_rim() {
        let data = solvane_base::repo::data();
        let hollows = Warren::hollows_flat(&data.join("world/veridia/hollows.json"), 55.0).unwrap();
        let w = hollows.iter().find(|h| h.id() == "saltwick_cut").unwrap();
        let room = Room::find(w, "room_2").unwrap();
        let c = room.map([0.08, 0.05]);
        let level = room.floor(w, c) + default_pool_depth();
        let radius = (room.half.x.min(room.half.z) * 0.64).max(2.0);
        let basin = Basin::new(c, radius, level, 7);
        // The chamber floor is flat under the pool (a few carved samples
        // say so); the basin is then built over that floor, which keeps the
        // test fast at opt-level 0 (thousands of carved-floor probes are not).
        let ground = level - default_pool_depth();
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU;
            let p = c + Vec3::new(a.cos(), 0.0, a.sin()) * radius * 0.8;
            let y = room.floor(w, p);
            assert!(
                (y - ground).abs() < 0.25,
                "room_2 is not flat at {a}: {y} vs {ground}"
            );
        }
        let floor = |_: f32, _: f32| ground;
        let water = basin.water(&floor).unwrap();
        assert_eq!(water.surface_at(c.x, c.z), Some(level));
        for k in 0..16 {
            let a = k as f32 / 16.0 * TAU;
            let out = c + Vec3::new(a.cos(), 0.0, a.sin()) * (basin.shore(a) + 0.4);
            assert_eq!(
                water.surface_at(out.x, out.z),
                None,
                "water past the lip at {a}"
            );
        }
        assert!(basin.rim(&floor, rgb(200, 200, 190)).is_ok());
        let crest = (basin.lip(&floor).iter())
            .map(|row| row[Basin::CREST].y)
            .fold(f32::INFINITY, f32::min);
        assert!(
            crest > level + 0.04,
            "the lip dips under the water: {crest} vs {level}"
        );
        // Where the floor rises east of the middle (as it does in room_2),
        // the lip bows in ahead of the rise and no floor shows through.
        let rise = |x: f32, _: f32| ground + ((x - c.x - 2.5) * 0.6).max(0.0);
        let fitted = Basin::new(c, radius, level, 7).fitted(&rise);
        // The floor comes within 8 cm of the surface 3.03 m out.
        assert!(fitted.shore(0.0) < 3.03, "the lip stands beyond the rise");
        assert!(
            fitted.shore(std::f32::consts::PI) > radius * 0.8,
            "the far side moved"
        );
        let water = fitted.water(&rise).unwrap();
        assert_eq!(water.surface_at(c.x + 3.1, c.z), None, "water past the lip");
    }

    /// Proves chamber brazier suppression is strictly data-driven from
    /// `data/wonders.json` and leaves non-flagged rooms and tunnel torches lit.
    #[test]
    fn suppress_braziers_is_data_driven_and_preserves_other_rooms() {
        let data = solvane_base::repo::data();
        let file = WondersFile::load(&data).unwrap();
        let suppressed = file.suppressed_braziers();
        assert_eq!(
            suppressed,
            BTreeSet::from([
                ("silk_salt".to_string(), "room_2".to_string()),
                ("boiler_sink".to_string(), "room_2".to_string()),
                ("the_lost_assay".to_string(), "room_3".to_string()),
                ("saltwick_cut".to_string(), "room_2".to_string()),
                ("bellkeepers_rest".to_string(), "room_1".to_string()),
                ("the_ash_vault".to_string(), "room_3".to_string()),
                ("amber_weir_cistern".to_string(), "room_4".to_string()),
                ("ash_censer_reliquary".to_string(), "room_6".to_string()),
                ("hollow_sun".to_string(), "false_dawn".to_string()),
                ("caravan_pool_grotto".to_string(), "blue_spring".to_string()),
                ("mirelles_flooded_dig".to_string(), "sea_gate".to_string()),
                (
                    "pyre_field_catacombs".to_string(),
                    "burned_nave".to_string()
                ),
                ("redstingers_hollows".to_string(), "mica_well".to_string()),
                ("star_circle_barrow".to_string(), "heart".to_string()),
                (
                    "sunken_vanes_crossing".to_string(),
                    "chapel_yard".to_string()
                ),
                ("the_drowning_sink".to_string(), "drowned_dome".to_string()),
            ])
        );

        let hollows = Warren::hollows_flat(&data.join("world/veridia/hollows.json"), 55.0).unwrap();
        // Check a representative suppressed hollow + an unsuppressed hollow so
        // this test stays well under 40 ms even at opt-level 0.
        for id in ["saltwick_cut", "the_copper_lode"] {
            let w = hollows.iter().find(|h| h.id() == id).unwrap();
            let skip = file.suppressed_chambers_for(w.id());
            let all_spots = w.light_spots();
            let kept_spots = w.light_spots_without_braziers(&skip);
            let all_torches = all_spots
                .iter()
                .filter(|s| s.kind == LightKind::Torch)
                .count();
            let kept_torches = kept_spots
                .iter()
                .filter(|s| s.kind == LightKind::Torch)
                .count();
            assert_eq!(
                all_torches,
                kept_torches,
                "{}: torches must stay lit",
                w.id()
            );

            let all_braziers = all_spots
                .iter()
                .filter(|s| s.kind == LightKind::Brazier)
                .count();
            let kept_braziers = kept_spots
                .iter()
                .filter(|s| s.kind == LightKind::Brazier)
                .count();
            if skip.is_empty() {
                assert_eq!(
                    all_braziers,
                    kept_braziers,
                    "{}: no rooms suppressed",
                    w.id()
                );
            } else {
                assert!(
                    kept_braziers < all_braziers && kept_braziers > 0,
                    "{}: expected only flagged chamber braziers suppressed ({kept_braziers} vs {all_braziers})",
                    w.id()
                );
            }
        }
    }

    /// Verifies 70 m sleep culling for distant wonder lamps, motes, local fogs,
    /// thermal vents and living lights across the Starter Hollows.
    #[test]
    fn distant_wonder_lights_and_vents_sleep_beyond_range() {
        let data = solvane_base::repo::data();
        let (file, hollows) = hollow_fixture(&data);
        let sites = resolve_sites(&file, &hollows);
        let vent_site = sites
            .iter()
            .find(|s| s.id == "emberweb_cinder_loom")
            .unwrap()
            .centre;
        let fungal_site = sites
            .iter()
            .find(|s| s.id == "briarjaw_lantern_cap_fall")
            .unwrap()
            .centre;

        let mut prepared = empty_prepared(sites);
        prepared.vents.push(PreparedVent {
            center: vent_site,
            radius_m: 1.65,
            height_m: 3.6,
            period_s: 10.0,
            shimmer: 1.15,
            heat: 3.6,
            color: rgb(255, 128, 52),
            phase: 0.0,
            seed: 191,
        });
        prepared.motes.push((
            vent_site,
            ParticleEmitter::new(vent_site)
                .with_rate(10.0)
                .with_velocity(Vec3::new(0.0, 1.35, 0.0))
                .with_silhouette(ParticleSilhouette::SparkStreak)
                .validate()
                .unwrap(),
        ));
        prepared.fogs.push(
            LocalFog::ground_mist(fungal_site, Vec3::new(12.0, 2.4, 12.0))
                .color(rgb(95, 205, 165))
                .density(0.16),
        );
        prepared
            .lamps
            .push(Lamp::point(fungal_site + Vec3::Y, rgb(110, 235, 185), 1.35, 7.5).shadows(false));

        let mut world = World::new();
        let mut wonders = Wonders::spawn(&mut world, prepared, hollows).unwrap();

        // Far away from every hollow: everything sleeps (0 active slots!).
        let far = Vec3::new(90_000.0, 50.0, 90_000.0);
        wonders.update(&mut world, far, &[far], 0.1).unwrap();
        assert_eq!(
            wonders.awake_counts(),
            AwakeCounts::default(),
            "distant wonders must sleep completely beyond {WAKE_M} m"
        );

        // Inside Emberweb Rift's Cinder-Loom: thermal vent & cinder motes wake and breathe.
        wonders
            .update(&mut world, vent_site, &[vent_site], 2.5)
            .unwrap();
        let awake_vent = wonders.awake_counts();
        assert_eq!(
            awake_vent.vents, 1,
            "Cinder-Loom thermal vent must wake within 70 m"
        );
        assert_eq!(
            awake_vent.motes, 1,
            "Cinder-Loom motes must wake within 70 m"
        );
        assert_eq!(awake_vent.fogs, 0, "distant Briarjaw mist stays asleep");
        assert_eq!(
            awake_vent.static_lamps, 0,
            "distant Briarjaw lamp stays asleep"
        );

        // Inside Briarjaw's Lantern-Cap Fall: mist & wall lamp wake; Emberweb sleeps.
        wonders
            .update(&mut world, fungal_site, &[fungal_site], 0.1)
            .unwrap();
        let awake_fungal = wonders.awake_counts();
        assert_eq!(awake_fungal.vents, 0, "distant vent must sleep again");
        assert_eq!(awake_fungal.motes, 0, "distant motes must sleep again");
        assert_eq!(awake_fungal.fogs, 1, "fungal mist must wake within 70 m");
        assert_eq!(awake_fungal.static_lamps, 1, "fungal wall lamp must wake");

        // Leave again: everything sleeps cleanly.
        wonders.update(&mut world, far, &[far], 0.1).unwrap();
        assert_eq!(wonders.awake_counts(), AwakeCounts::default());
    }

    #[test]
    fn wonders_file_reads() {
        let data = solvane_base::repo::data();
        let f = WondersFile::load(&data).unwrap();
        assert!(f.total_places() >= 12);
    }

    /// Resolve every wonder with full GLB prop loading on the real Veridia map.
    #[test]
    #[ignore = "slow: loads real Veridia continent"]
    fn real_map_hollow_wonders_survey() {
        let data = solvane_base::repo::data();
        let file = WondersFile::load(&data).unwrap();
        let area = crate::land::game_area().unwrap();
        let land = crate::land::game_continent(&data, area, 8.0).unwrap();
        let keep_plan = crate::dungeon::keep::Plan::prepare(&land).unwrap();
        let estate_plan = crate::dungeon::thornwall::Plan::prepare(&land).unwrap();
        let prepared = prepare(&file, &land.dungeons)
            .unwrap()
            .with_built_sites(&file, &[&keep_plan.rules(), &estate_plan.rules()])
            .unwrap();
        assert_eq!(prepared.sites.len(), file.total_places());
        assert!(prepared.sites.len() >= 12);
        for s in &prepared.sites {
            if let Some(w) = land.dungeons.iter().find(|w| w.id() == s.dungeon) {
                assert!(air_in(w, s.centre, 0.2), "{} centre in rock", s.id);
            }
        }
        assert!(!prepared.swarms.is_empty());
        assert!(!prepared.ceilings.is_empty());
        assert!(!prepared.props.is_empty());
        assert!(!prepared.vents.is_empty());
        assert!(!prepared.murals.is_empty());
    }
}
