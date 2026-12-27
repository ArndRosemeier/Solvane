//! Dungeons in Engine: the warren's lights and dressing, and the looks file
//! (`data/looks/dungeons/<id>.json`). The rock itself is the land's: the
//! streamed voxel ground takes the warren out of its density (land.rs).

use crate::host::DoorEnd;
use crate::land::Footing;
use crate::prop_bodies;
use fires::Blaze;
use engine::prelude::*;
use engine::solids::Solid;
use serde::Deserialize;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{Bridge, FrameSpot, LightKind, LightSpot, Warren, FLOOD_CELL_M};
use solvane_base::flat;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub mod delves;
mod fires;
#[cfg(test)]
mod faults;
pub mod hoist;
pub mod ladder;
mod hollow;
pub(crate) mod landmarks;
pub(crate) use landmarks::pale_stone;
pub(crate) use fires::material as burning;
pub(crate) use landmarks::briar::moving as beating_briar;
pub(crate) use landmarks::conclave::moving as drowned_conclave;
pub(crate) use landmarks::fang::material as reverse_current;
pub mod embers;
pub mod spill;
pub mod tide;
pub mod underways;
mod weather;
pub(crate) use hollow::in_route;
pub(crate) mod fittings;
pub mod gloom;
pub mod keep;
mod linen;
pub(crate) mod sluice;
#[cfg(test)]
mod stops;
mod survey;
pub mod thornwall;
pub mod veyn;
mod webs;

/// Every dungeon in `data/dungeons`, each loaded and handed to `check` on
/// a thread of its own, the answers in the order of the file names: the
/// list of dungeons grows, a fast test's 100 ms does not.
#[cfg(test)]
pub(crate) fn each_warren<T: Send>(check: impl Fn(Warren) -> T + Sync) -> Vec<T> {
    each_warren_of(|_| true, check)
}

/// [`each_warren`] of those whose id is picked.
#[cfg(test)]
fn each_warren_of<T: Send>(pick: impl Fn(&str) -> bool, check: impl Fn(Warren) -> T + Sync) -> Vec<T> {
    let dir = solvane_base::repo::data().join("dungeons");
    let mut ids: Vec<String> = (std::fs::read_dir(&dir).unwrap())
        .filter_map(|e| {
            let name = e.unwrap().file_name();
            Some(name.to_str()?.strip_suffix(".json")?.to_owned())
        })
        .filter(|id| pick(id))
        .collect();
    ids.sort();
    let (dir, check) = (&dir, &check);
    std::thread::scope(|s| {
        let runs: Vec<_> = (ids.iter())
            .map(|id| s.spawn(move || check(Warren::load(dir, id).unwrap())))
            .collect();
        (runs.into_iter())
            .map(|run| run.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    })
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DungeonLooks {
    #[serde(default)]
    pub hoist: Option<hoist::Drive>,
    #[serde(default)]
    pub tide_mill: Option<tide::Mill>,
    #[serde(default)]
    pub note: String,
    /// Calibration cameras: absolute eye and look points.
    pub views: BTreeMap<String, View>,
    #[serde(default)]
    pub landmarks: Vec<landmarks::Setting>,
    #[serde(default)]
    pub entrance_style: landmarks::EntranceStyle,
    /// The light of its torches, braziers and fires.
    pub lights: Lights,
    /// How far the eye may open up inside, in stops: low, so the dark
    /// between two fires stays dark.
    pub eye_brighter_stops: f32,
    /// Where the eye settles inside, in stops (Engine's compensation): below 0 the rock
    /// between two fires falls dark instead of being opened up to the fires' level.
    #[serde(default)]
    pub eye_compensation_stops: f32,
    /// Its light and air away from the fires.
    pub gloom: gloom::Gloom,
    /// What its dwellers built and left in it.
    pub dressing: Dressing,
    /// The colours of its loose stones, from its linings (`for_warren`).
    #[serde(skip)]
    pub stone: Option<crate::cave_litter::Stones>,
}

impl DungeonLooks {
    /// Castings to make for it, named one by one or built by its style.
    fn has_set_pieces(&self) -> bool {
        use landmarks::EntranceStyle::{
            AshWell, Barrow, FerrySlip, GriffinShelf, Mill, MudSlide, Quarry, Ravine, RoostCliff, Undercroft,
        };
        let own = matches!(self.entrance_style, AshWell | Barrow | Mill | Quarry | Undercroft);
        let wild = matches!(self.entrance_style, RoostCliff | Ravine | GriffinShelf | FerrySlip | MudSlide);
        own || wild || !self.landmarks.is_empty()
    }
}

/// A dungeon's dressing: the prop models, which of them the rules use
/// (a torch at each tunnel light, a brazier at each chamber light, a frame
/// across the tunnels), and the pieces placed by hand.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Dressing {
    /// Prop models by name.
    pub props: BTreeMap<String, PropLook>,
    pub torch: String,
    pub brazier: String,
    /// Only timbered passages get supports.
    pub frame: Option<String>,
    /// Props are drawn up to this far away, m.
    pub seen_m: f32,
    pub places: Vec<Dress>,
    /// Small groups set along the walls of every chamber, in metres, +z into
    /// the room (`hollow::along_walls`).
    #[serde(default)]
    pub clusters: Vec<Vec<Dress>>,
    /// Chambers that get no groups: a set piece or a fight fills them.
    #[serde(default)]
    pub bare: Vec<String>,
    /// Rooms without fire bowls: something else lights them, or nothing does.
    #[serde(default)]
    pub unlit: BTreeSet<String>,
}

/// One prop model: a glb under `game/assets/props/`, feet at its origin,
/// front +z.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PropLook {
    /// No file means an already prepared pocket model under this prop's key.
    #[serde(default)]
    pub file: String,
    /// Cool light instead of fire at this height above the model's base.
    #[serde(default)]
    pub glow_m: Option<f32>,
    /// Where it burns, for a torch or a bowl of coals.
    #[serde(default)]
    pub fire: Option<FireSeat>,
    #[serde(default = "one")]
    pub scale: f32,
    /// Half extents (x, y, z; before `scale`) of the box that stops
    /// walkers besides the model's own shape, standing on the prop's foot. What
    /// gives way is named in `prop_bodies`.
    #[serde(default)]
    pub solid: Option<[f32; 3]>,
    /// A texture set laid over a model that comes without maps of its own
    /// (a carved statue), and how many metres one tile of it covers.
    #[serde(default)]
    pub finish: Option<(String, f32)>,
    /// What darkens or stains a model made paler than this place wants it
    /// (sRGB, white leaves it alone).
    #[serde(default = "untinted")]
    pub tint: [u8; 3],
    /// How far its foot reaches to the sides (half, x and z) and how tall it
    /// is, in the model's own metres. Measured: `feet.json`, tools/prop_feet.py.
    #[serde(skip)]
    pub foot_m: Option<[f32; 3]>,
}

fn untinted() -> [u8; 3] {
    [255; 3]
}

impl PropLook {
    /// How far the foot reaches to the sides (half, x and z) and how tall the
    /// thing is, at `scale`.
    fn foot(&self, scale: f32) -> [f32; 3] {
        // (Looks read by a test without `for_warren` have the box that stops walkers.)
        let [x, y, z] = self.solid.unwrap_or([0.25; 3]);
        let own = self.foot_m.unwrap_or([x * 0.8, z * 0.8, y * 2.]);
        own.map(|m| m * self.scale * scale)
    }

    /// What tells its model from every other: the file and the finish on it.
    fn model(&self) -> String {
        match &self.finish {
            Some((set, tile_m)) => format!("{} in {set} at {tile_m}", self.file),
            None => self.file.clone(),
        }
    }

    fn model_and_body(&self, dir: &Path) -> EngineResult<(Vec<PreparedMesh>, Vec<Footing>)> {
        let parts = self.load(dir)?;
        let body = prop_bodies::read(&self.file, &parts);
        Ok((parts, body))
    }

    fn load(&self, dir: &Path) -> EngineResult<Vec<PreparedMesh>> {
        let mut parts = crate::pockets::scene_prop_meshes(&dir.join(&self.file), dir, &self.file)?;
        if let Some((set, tile_m)) = &self.finish {
            let layer =
                crate::material_assets::layer(crate::land::textures_dir().join(set), *tile_m)?;
            for mesh in &mut parts {
                layer.apply_triplanar(mesh)?;
            }
        }
        Ok(parts.into_iter().map(|m| m.prepare()).collect())
    }
}

/// Where a prop's fire burns, in the model's own metres (before `scale`).
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct FireSeat {
    /// The torch's head, or the middle of the coals.
    pub at: [f32; 3],
    /// Half across the coals. None: a torch's own flame, without coals.
    #[serde(default)]
    pub bowl_m: Option<f32>,
}

fn one() -> f32 {
    1.0
}

/// One prop placed by hand. With `in` (a chamber's id) `at` is in the
/// chamber's own frame, as fractions of its half width and half depth
/// (-1..1, +z the way the chamber points), and `yaw_deg` turns from the
/// chamber's own yaw. Without, `at` is (x, z) on the land and `yaw_deg`
/// the map's.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Dress {
    pub prop: String,
    #[serde(default, rename = "in")]
    pub chamber: Option<String>,
    pub at: [f32; 2],
    #[serde(default)]
    pub yaw_deg: f32,
    #[serde(default = "one")]
    pub scale: f32,
    /// A boat: how deep it lies in the water over this spot, m.
    #[serde(default)]
    pub draught_m: Option<f32>,
    /// How far over the floor its foot hangs (a trophy on chains), m;
    /// of a `hung` prop, how far under the roof.
    #[serde(default)]
    pub up_m: f32,
    /// Tipped forward, as something that fell or looks down.
    #[serde(default)]
    pub pitch_deg: f32,
    /// Upside down from the roof over `at`, for a room that lies on its head.
    #[serde(default)]
    pub hung: bool,
    /// Tipped over sideways round its foot (90: a shelf on a wall that has
    /// become a floor, lying along its own height).
    #[serde(default)]
    pub roll_deg: f32,
}

impl Dress {
    /// Whether it stands upright on the floor: not hung up, afloat, raised or leaning.
    fn stands(&self) -> bool {
        !self.hung && self.draught_m.is_none() && [self.up_m, self.pitch_deg, self.roll_deg] == [0.; 3]
    }

    fn pose(
        &self,
        warren: &Warren,
        land: &dyn Fn(f32, f32) -> f32,
        scale: f32,
    ) -> EngineResult<Place> {
        let (at, yaw) = match &self.chamber {
            Some(c) => {
                let (at, yaw) = warren.chamber_spot(c, self.at).map_err(bad)?;
                (Vec3::from_array(at), yaw + self.yaw_deg)
            }
            None => (
                Vec3::new(self.at[0], land(self.at[0], self.at[1]), self.at[1]),
                self.yaw_deg,
            ),
        };
        let y = match self.draught_m {
            Some(deep) => {
                let level = warren.water_level(at.x, at.z);
                level.ok_or_else(|| bad(format!("{}: no water to float on", self.prop)))? - deep
            }
            None => at.y,
        };
        let place = Place::new(at.x, y + self.up_m, at.z)
            .with_yaw_deg(yaw)
            .with_pitch_deg(self.pitch_deg)
            .with_roll_deg(self.roll_deg)
            .with_scale(scale * self.scale);
        if !self.hung {
            return Ok(place);
        }
        let roof = roof_over(warren, at).ok_or_else(|| {
            bad(format!("{:?} hangs at {:?}, where there is no roof", self.prop, self.at))
        })?;
        Ok(Place { position: at.with_y(roof - self.up_m), roll_degrees: 180., ..place })
    }
}

/// How much of a thing goes into a floor at most so that none of its foot
/// hangs, and how far (m); beside a steeper edge it steps back instead.
const SETTLE: f32 = 0.4;
const SETTLE_M: f32 = 0.6;
/// The steps (m) it takes back from an edge, the last three only as a last resort.
const STEPS: [f32; 8] = [0.25, 0.5, 0.75, 1.1, 1.5, 2., 2.5, 3.];

/// `at` lowered until the ground is met all round the foot of a thing
/// ([`PropLook::foot`]): set by the height under its middle alone, a wide lamp
/// hung on the downhill side of a sloping floor. Where part of the foot stands
/// over an edge it is moved back from it by a step.
fn settled(warren: &Warren, land: &dyn Fn(f32, f32) -> f32, at: Vec3, yaw_deg: f32, foot: [f32; 3]) -> Vec3 {
    // Points round the foot, between an ellipse and its box, and two rings of
    // them farther in: a gully may run right under it.
    let round = std::array::from_fn::<_, 24, _>(|k| {
        let (v, u) = (k as f32 * std::f32::consts::TAU / 24.).sin_cos();
        [u, v].map(|c| (c * 1.15).clamp(-1., 1.))
    });
    let under = || round.iter().flat_map(|p| [1., 0.7, 0.35].map(|k| p.map(|c| c * k)));
    let [half_x, half_z, tall] = foot;
    let turn = flat::Turn::deg(yaw_deg);
    // (No floor near is rock, unless the spot lies over the land or in the air
    // over a deeper drop.)
    let ground = |x: f32, z: f32| {
        let (land, knee) = (land(x, z), at.y + 0.2);
        match warren.drawn_floor(x, at.y, z) {
            Some(y) => Some(y.min(land)),
            None if land < knee => Some(land),
            None if warren.drawn_open([x, knee, z]) > 0. => Some(f32::MIN),
            None => None,
        }
    };
    // The lowest ground met round the foot at `p`, how many points of it lie
    // over an edge, and how many in the rock.
    let stand = |p: Vec3, deepest: f32| {
        let (mut low, mut over, mut walled) = (p.y, 0, 0);
        for [u, v] in under() {
            let [x, z] = turn.to_world([u * half_x, v * half_z]);
            match ground(p.x + x, p.z + z) {
                Some(y) if p.y - y <= deepest => low = low.min(y),
                Some(_) => over += 1,
                None => walled += 1,
            }
        }
        (low, over, walled)
    };
    let deepest = (tall * SETTLE).min(SETTLE_M);
    let (low, over, walled) = stand(at, deepest);
    if over > 0 {
        // On its own floor if there is room, else on the next one up or down,
        // its back a little in the wall.
        for (rise, rock, steps) in [(0.3, 0, &STEPS[..5]), (1.0, 5, &STEPS[..])] {
            for step in steps {
                for [u, v] in round {
                    let (x, z) = (at.x + u * step, at.z + v * step);
                    let Some(y) = ground(x, z).filter(|y| (y - at.y).abs() < rise) else { continue };
                    let (low, over, in_rock) = stand(Vec3::new(x, y, z), deepest);
                    if over == 0 && in_rock <= walled + rock {
                        return Vec3::new(x, low, z);
                    }
                }
            }
        }
        // A long or a tall thing has more to let into the floor.
        return at.with_y(stand(at, deepest.max(tall * 0.25)).0);
    }
    at.with_y(low)
}

/// The height of the rock over a floor at `at`, as the voxels draw it.
fn roof_over(warren: &Warren, at: Vec3) -> Option<f32> {
    let read = warren.drawn_reader();
    (4..160)
        .map(|k| at.y + k as f32 * 0.25)
        .find(|&y| read([at.x, y, at.z]) <= 0.)
}

/// Models by what tells them apart, each with what of it stops a walker.
type Models = BTreeMap<String, (Vec<PreparedMesh>, Vec<Footing>)>;

/// The dressing's models, read and made ready for the GPU (call it while
/// loading, off the frame).
pub struct DungeonProps {
    rocks: Option<webs::Rocks>,
    meshes: BTreeMap<String, Vec<PreparedMesh>>,
    /// What of each prop stops a walker, read off its model.
    bodies: BTreeMap<String, Vec<Footing>>,
    /// Mutate only via bind_pockets after the land worker returns.
    pending: Vec<String>,
}

impl Dressing {
    fn validate(&self) -> EngineResult<()> {
        for name in [&self.torch, &self.brazier]
            .into_iter()
            .chain(&self.frame)
            .chain(self.places.iter().chain(self.clusters.iter().flatten()).map(|p| &p.prop))
        {
            if !self.props.contains_key(name) {
                return Err(bad(format!("dressing: no prop {name:?}")));
            }
        }
        for name in [&self.torch, &self.brazier] {
            let look = &self.props[name];
            if look.glow_m.is_some() == look.fire.is_some() {
                return Err(bad(format!("dressing: {name:?} needs glow_m or fire")));
            }
        }
        Ok(())
    }
}

impl DungeonProps {
    /// Single authored dungeon, including standalone calibration.
    pub fn load(looks: &DungeonLooks, dir: &Path) -> EngineResult<Self> {
        Self::prepare(looks, dir, &mut BTreeMap::new(), &mut None, false)
    }

    /// The game decodes each unique dungeon model once. Surface models
    /// already on the land worker are linked when that worker returns.
    pub fn load_all(looks: &[DungeonLooks], dir: &Path) -> EngineResult<Vec<Self>> {
        let wanted: BTreeMap<String, &PropLook> = looks
            .iter()
            .flat_map(|l| l.dressing.props.values())
            .filter(|look| !look.file.is_empty())
            .map(|look| (look.model(), look))
            .collect();
        let wanted: Vec<_> = wanted.into_iter().collect();
        let mut files: Models = engine::parallel::on_background_threads(|| {
            build_all(&wanted, |(model, look)| Ok((model.clone(), look.model_and_body(dir)?)))
        })?
        .into_iter()
        .collect();
        let mut rocks = None;
        looks
            .iter()
            .map(|l| Self::prepare(l, dir, &mut files, &mut rocks, true))
            .collect()
    }

    fn prepare(
        looks: &DungeonLooks,
        dir: &Path,
        files: &mut Models,
        rocks: &mut Option<webs::Rocks>,
        defer: bool,
    ) -> EngineResult<Self> {
        let d = &looks.dressing;
        d.validate()?;
        let (mut meshes, mut bodies) = (BTreeMap::new(), BTreeMap::new());
        let mut pending = Vec::new();
        for (name, look) in &d.props {
            if look.file.is_empty() {
                let rel = hollow::prop_path(name)?;
                if defer {
                    pending.push(name.clone());
                } else {
                    let parts = crate::pockets::load_scene_prop(&dir.join(rel), dir, name)?;
                    bodies.insert(name.clone(), prop_bodies::read(rel, &parts));
                    meshes.insert(name.clone(), parts);
                }
            } else {
                let model = look.model();
                if !files.contains_key(&model) {
                    files.insert(model.clone(), look.model_and_body(dir)?);
                }
                let (parts, body) = files[&model].clone();
                meshes.insert(name.clone(), parts);
                bodies.insert(name.clone(), body);
            }
        }
        Ok(Self {
            meshes,
            bodies,
            pending,
            rocks: webs::Rocks::prepare(d, rocks)?,
        })
    }

    /// Share all prepared material parts, including webs' translucency.
    /// No file access or fallback decoding on the frame thread.
    pub fn bind_pockets(
        all: &mut [Self],
        pockets: Option<&crate::pockets::PocketAssets>,
        camps: Option<&prop_bodies::CampProps>,
    ) -> EngineResult<()> {
        for props in all {
            for name in props.pending.drain(..) {
                let camp = |p: &prop_bodies::CampProps| {
                    let body = p.bodies.get(&name).cloned().unwrap_or_default();
                    Some((p.meshes.get(name.as_str())?.clone(), body))
                };
                let (parts, body) = camps
                    .and_then(camp)
                    .or_else(|| pockets.and_then(|p| Some((p.prop_prepared(&name)?, p.prop_body(&name)))))
                    .ok_or_else(|| bad(format!("missing prepared dungeon prop {name:?}")))?;
                props.bodies.insert(name.clone(), body);
                props.meshes.insert(name, parts);
            }
        }
        Ok(())
    }
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Lights {
    pub torch: FireLight,
    pub brazier: FireLight,
    pub fire: FireLight,
}

/// One kind of flame: its colour (sRGB), strength and reach.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct FireLight {
    pub color: [u8; 3],
    pub strength: f32,
    pub reach_m: f32,
}

impl FireLight {
    /// The lamp of one fire, `size` times the usual one.
    fn lamp(&self, at: Vec3, flicker: f32, size: f32) -> Lamp {
        let [r, g, b] = self.color;
        Lamp::point(at, rgb(r, g, b), self.strength * size, self.reach_m * size).flicker(flicker)
    }
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub eye: [f32; 3],
    pub look: [f32; 3],
}

impl DungeonLooks {
    pub fn load(dir: &Path, id: &str) -> EngineResult<Self> {
        let path = dir.join(format!("{id}.json"));
        solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)
    }
}

/// The warren's permanent doorways (`gates`): the end in the world, the
/// end inside, and the opening's width and height. Give them to
/// `Host::add_gate`.
pub fn gate_ends(warren: &Warren) -> Vec<(DoorEnd, DoorEnd, [f32; 2])> {
    warren
        .file()
        .gates
        .iter()
        .map(|g| {
            let end = |e: &solvane_areas::dungeon::GateEnd| DoorEnd {
                at: e.at,
                yaw_deg: e.yaw_deg,
            };
            (end(&g.outside), end(&g.inside), [g.width_m, g.height_m])
        })
        .collect()
}

/// Where a mob of a dungeon camp stands (`Camp::y` the camp's rough floor
/// height): the warren's floor under it, or the open ground of the yard
/// when that lies near it. An error when neither is there.
pub fn camp_floor(continent: &Continent, x: f32, z: f32, y: f32) -> Result<f32, String> {
    continent
        .dungeon_near([x, y + 1.0, z])
        .and_then(|w| w.floor_below([x, y + 2.0, z], 8.0))
        .or_else(|| Some(continent.drawn_height(x, z)).filter(|g| (g - y).abs() < 4.0))
        .ok_or_else(|| format!("no floor near ({x:.1}, {y:.1}, {z:.1})"))
}

/// The ground under a mob at `(x, z)` whose feet were at `y`: a warren's
/// floor when it stands in one, else the land when that lies at its feet,
/// else where it stood (a ledge the walk left the floor of). The land as it
/// is drawn: over a bank's rim the exact height hangs in the air.
pub fn ground_under(continent: &Continent, x: f32, z: f32, y: f32) -> f32 {
    let Some(w) = continent.dungeon_near([x, y + 1.0, z]) else {
        return continent.drawn_height(x, z);
    };
    if let Some(floor) = w.floor_below([x, y + 1.5, z], 5.0) {
        return floor;
    }
    let land = continent.drawn_height(x, z);
    if (land - y).abs() < 5.0 {
        land
    } else {
        y
    }
}

/// Where the feet of a body the game moves itself (a mob, an animal) of
/// height `tall` belong at `(x, z)`, its feet last at `y`: on the ground
/// under it ([`ground_under`]), or afloat where the water is deeper than
/// most of its height ([`crate::land::afloat_y`]). The one height for
/// placing such a body and for checking it.
pub fn body_y(continent: &Continent, x: f32, z: f32, y: f32, tall: f32) -> f32 {
    let ground = ground_under(continent, x, z, y);
    crate::land::afloat_y(water_over(continent, x, z, ground, tall), ground, tall)
}

/// The surface of the water a body on `ground` stands in. A room under the
/// land has only its own pools: the sea over the Vault's roof is not in it.
fn water_over(continent: &Continent, x: f32, z: f32, ground: f32, tall: f32) -> Option<f32> {
    let room = continent
        .dungeon_near([x, ground + 1.0, z])
        .filter(|w| w.open([x, ground + 1.0, z]) > 0.0 && continent.height(x, z) > ground + tall.max(1.0));
    match room {
        Some(w) => w.water_level(x, z),
        None => continent.water_now(x, z),
    }
}

/// The flame that burns for the drowned kings (sRGB).
const COLD_FIRE: [u8; 3] = [96, 176, 255];

/// The dust a shaft of daylight shows: a dungeon's only spotlights are the
/// holes in its roofs. A deep shaft holds no more of it than a room does, or
/// its far wall would be lost in it.
fn dust_in(lamp: &Lamp) -> Option<LocalFog> {
    let LampShape::Spot { direction, angle_deg, .. } = lamp.shape else {
        return None;
    };
    let tall = lamp.range * 0.7;
    let wide = (angle_deg * 0.5).to_radians().tan() * tall * 2. + 2.;
    let middle = lamp.position + direction.normalize_or(Vec3::NEG_Y) * tall * 0.5;
    Some(LocalFog::haze(middle, Vec3::new(wide, tall, wide)).edge(1.6).density(0.026 * (24. / tall).min(1.)).patchiness(0.4))
}

/// What a dungeon put into Engine.
pub struct DungeonShown {
    pub ladders: Vec<ladder::Ladder>,
    pub rotors: Vec<tide::Rotor>,
    pub spills: Vec<spill::Spill>,
    /// What a quest takes away, for whoever has done it.
    pub until: Vec<(EntityId, &'static str)>,
    /// What rises from its lava.
    pub embers: Vec<embers::Embers>,
    pub reveal: Option<underways::Reveal>,
    pub grille: Option<underways::sluice::Grille>,
    pub lamps: Vec<LampId>,
    pub entities: Vec<EntityId>,
    /// How many props stand in it.
    pub props: usize,
    /// How many pieces of litter lie on its floors.
    pub litter: usize,
    /// Its flames, for the sound: (emitter kind of `data/sounds.json`, where).
    pub fires: Vec<(&'static str, Vec3)>,
}

/// The frame prop's own width (between the posts' outsides) and height, m.
const FRAME_WIDE_M: f32 = 5.32;
const FRAME_HIGH_M: f32 = 4.87;

/// Where a prop's fire burns in the world: the prop's foot, yaw and drawn scale.
fn seat_of(seat: &FireSeat, foot: Vec3, yaw_deg: f32, scale: f32) -> Vec3 {
    let [x, y, z] = seat.at.map(|v| v * scale);
    let [wx, wz] = flat::Frame::new([foot.x, foot.z], yaw_deg).to_world([x, z]);
    Vec3::new(wx, foot.y + y, wz)
}

fn glow(e: f32) -> SurfaceMaterial {
    SurfaceMaterial {
        emission: e,
        ..SurfaceMaterial::DEFAULT
    }
}

/// Lights the warren by its rules (torches, braziers, fires) and dresses
/// it: a torch prop at each tunnel light, a brazier at each chamber light,
/// timber frames across the tunnels and the pieces placed by hand.
/// `land`: the land's height, for pieces that stand outside.
/// `suppressed_braziers`: chamber ids whose default chamber braziers are
/// omitted (driven by `suppress_braziers` in `data/wonders.json`).
pub fn spawn_dungeon(
    world: &mut World,
    warren: &Warren,
    looks: &DungeonLooks,
    props: &DungeonProps,
    land: &(dyn Fn(f32, f32) -> f32 + Sync),
    suppressed_braziers: &BTreeSet<String>,
) -> EngineResult<DungeonShown> {
    let mut batch = DressingBatch::default();
    batch.prepare(warren, looks, land, suppressed_braziers)?;
    batch.spawn_next(world, warren, props)
}

/// All generated cave geometry, in canonical map order. Mutate only via
/// prepare on a worker and spawn_next on the world owner.
#[derive(Default)]
pub struct DressingBatch {
    models: crate::cave_litter::Models,
    owners: crate::cave_litter::Owners,
    pending: std::collections::VecDeque<PreparedCave>,
    /// Registered once for all caves: Engine holds a few dozen materials,
    /// not one for every dungeon of the world.
    materials: BTreeMap<&'static str, CustomMaterialId>,
    falls: Option<std::sync::Arc<engine_waterfalls::WaterfallMaterial>>,
}

/// The material kept under `name`, registered the first time a cave needs it.
fn shared_material(
    world: &mut World,
    kept: &mut BTreeMap<&'static str, CustomMaterialId>,
    name: &'static str,
    make: impl FnOnce() -> CustomMaterial,
) -> EngineResult<CustomMaterialId> {
    if let Some(id) = kept.get(name) {
        return Ok(*id);
    }
    let id = world.add_material(make())?;
    kept.insert(name, id);
    Ok(id)
}

struct PreparedCave {
    ladders: Vec<ladder::Prepared>,
    /// Surfaces with a moving material of their own.
    live: Vec<landmarks::Live>,
    until: Vec<(landmarks::Live, &'static str)>,
    /// What flies at its falls of lava.
    drops: Vec<embers::Embers>,
    rotors: Vec<tide::Wheel>,
    spills: Vec<spill::Prepared>,
    reveal: Option<underways::Prepared>,
    grille: Option<underways::sluice::Prepared>,
    id: String,
    seen: f32,
    lamps: Vec<Lamp>,
    fires: Vec<(&'static str, Vec3)>,
    anchors: webs::Anchors,
    litter: crate::cave_litter::Plan,
    stands: Vec<(String, Vec<Place>)>,
    solids: Vec<(Place, Vec3)>,
    /// What else of its built things stops a walker (`stops`).
    bodies: Vec<Solid>,
    rings: Vec<(PreparedMesh, Place)>,
    /// The hulls its flames burn in.
    flames: Vec<(PreparedMesh, Place)>,
    glows: Vec<(PreparedMesh, Vec<Place>)>,
    surfaces: Vec<(PreparedMesh, Place)>,
    waters: Vec<StillWater>,
}

type Fixture<'a> = (&'a String, Vec3, f32, f32, f32, bool);

fn cave_lights<'a>(
    spots: &[LightSpot],
    looks: &'a DungeonLooks,
    hearths: &mut Hearths,
) -> EngineResult<Vec<Fixture<'a>>> {
    let (lights, dress) = (&looks.lights, &looks.dressing);
    let mut fixtures = vec![];
    for (k, s) in spots.iter().enumerate() {
        let LightSpot {
            yaw_deg,
            kind,
            size,
            ..
        } = *s;
        let p = Vec3::from_array(s.foot());
        let flicker = 0.35 + (k % 5) as f32 * 0.05;
        match kind {
            LightKind::Torch => {
                // A torch on a pole at the wall's foot, leaning into the tunnel.
                fixtures.push((&dress.torch, p, yaw_deg, size, flicker, k % 3 == 0));
            }
            LightKind::Brazier => {
                fixtures.push((
                    &dress.brazier,
                    p,
                    k as f32 * 47.0,
                    size,
                    flicker,
                    k % 3 == 0,
                ));
            }
            LightKind::Fire => {
                let ring = fires::hearth_ring(0.62, k as u64)?;
                hearths.rings.push((ring.prepare(), Place::new(p.x, p.y, p.z)));
                let bed = fires::coals(0.5, &lights.fire, k as u64)?;
                let coals = p + Vec3::Y * 0.05;
                hearths.rings.push((bed.prepare(), Place::new(coals.x, coals.y, coals.z)));
                hearths.blazes.push(Blaze::over_coals(coals, 0.42, &lights.fire));
                hearths.fires.push(("campfire", p + Vec3::Y * 0.5));
                let lamp = lights
                    .fire
                    .lamp(p + Vec3::Y * 0.9, flicker, size)
                    .shadows(true);
                hearths.lamps.push(lamp);
            }
        }
    }
    Ok(fixtures)
}

/// Circles that keep litter clear of a solid box, strung along it when it
/// is long (a wall), so they do not sweep a whole room.
fn clear_of_box(place: &Place, half: Vec3) -> Vec<(Vec3, f32)> {
    let (short, long, axis) = if half.x >= half.z {
        (half.z, half.x, Vec3::X)
    } else {
        (half.x, half.z, Vec3::Z)
    };
    let r = short.max(0.25);
    let n = (long / r).ceil().max(1.) as usize;
    if n <= 2 {
        return vec![(place.position, long + 0.3)];
    }
    let along = place
        .to_matrix()
        .transform_vector3(axis)
        .normalize_or_zero();
    (0..=n)
        .map(|i| {
            let t = (i as f32 / n as f32 * 2. - 1.) * (long - r);
            (
                place.position + along * t,
                r * std::f32::consts::SQRT_2 + 0.3,
            )
        })
        .collect()
}

fn litter_clearance(
    warren: &Warren,
    dress: &Dressing,
    stands: &BTreeMap<&str, Vec<Place>>,
    solids: &[(Place, Vec3)],
    spots: &[LightSpot],
    anchors: &webs::Anchors,
) -> Vec<(Vec3, f32)> {
    // The floor's litter, clear of every prop, fire and light set on it.
    let mut keep_clear: Vec<(Vec3, f32)> = vec![];
    for (name, places) in stands {
        let look = &dress.props[*name];
        let r = look.solid.map_or(0.6, |h| h[0].max(h[2]) * 1.3);
        for p in places {
            keep_clear.push((p.position, r * p.scale.max(0.1) + 0.3));
        }
    }
    for (place, half) in solids {
        keep_clear.extend(clear_of_box(place, *half));
    }
    for s in spots {
        let r = match s.kind {
            LightKind::Torch => 0.5,
            LightKind::Brazier => 1.0 * s.size,
            LightKind::Fire => 1.3,
        };
        keep_clear.push((Vec3::from_array(s.foot()), r));
    }
    for b in &warren.file().bridges {
        for end in [b.from, b.to] {
            keep_clear.push((Vec3::from_array(end), b.width_m));
        }
    }
    anchors.reserve(&mut keep_clear);
    for e in warren.town_entries() {
        keep_clear.push((Vec3::from_array(e.landing()), e.width_m.max(e.depth_m)));
    }
    if let Some(plan) = warren.delve() {
        delves::reserve_deck(plan, &mut keep_clear);
    }
    keep_clear
}

/// What the open hearths of a cave add: their stones and coals, their light,
/// where they sound and the flames to draw.
#[derive(Default)]
struct Hearths {
    rings: Vec<(PreparedMesh, Place)>,
    lamps: Vec<Lamp>,
    fires: Vec<(&'static str, Vec3)>,
    blazes: Vec<Blaze>,
}

/// The one heap of coals is made for a bowl of this half width, m, and drawn
/// at the size of each.
const BOWL_M: f32 = 0.3;

/// The hulls the flames burn in, one a fire, and the coals in the bowls.
fn fire_meshes(
    lights: &Lights,
    glows: &mut Vec<(PreparedMesh, Vec<Place>)>,
    blazes: &[Blaze],
    coals: [Vec<Place>; 2],
) -> EngineResult<Vec<(PreparedMesh, Place)>> {
    for (places, light) in coals.into_iter().zip([&lights.brazier, &lights.torch]) {
        if !places.is_empty() {
            glows.push((fires::coals(BOWL_M, light, 0)?.prepare(), places));
        }
    }
    blazes
        .iter()
        .map(|b| b.hull().map(|(hull, at)| (hull.prepare(), at)))
        .collect()
}

/// Coals, flames and their sound in the bowls that belong to a set piece.
fn light_beds(
    beds: &[landmarks::Bed],
    light: &FireLight,
    blazes: &mut Vec<Blaze>,
    coals: &mut Vec<Place>,
    fires: &mut Vec<(&'static str, Vec3)>,
) {
    for &(at, r) in beds {
        blazes.push(Blaze::over_coals(at, r, light));
        coals.push(Place::new(at.x, at.y, at.z).with_scale(r / BOWL_M));
        fires.push(("campfire", at));
    }
}

/// The ladders down from every town that has a way in.
fn town_ladders(warren: &Warren, surfaces: &mut Vec<(PreparedMesh, Place)>, lamps: &mut Vec<Lamp>) -> EngineResult<Vec<ladder::Prepared>> {
    warren.town_entries().iter().map(|entry| ladder::prepare(warren, entry, surfaces, lamps)).collect()
}

/// Fires of a colour of their own: no coals, no smoke, no sound.
fn light_cold(beds: &[(landmarks::Bed, [u8; 3])], blazes: &mut Vec<Blaze>, lamps: &mut Vec<Lamp>) {
    for &((at, r), color) in beds {
        let light = FireLight { color, strength: 1.7, reach_m: 7.5 };
        blazes.push(Blaze::over_coals(at, r, &light));
        lamps.push(light.lamp(at + Vec3::Y * 0.35, 0.2, 1.));
    }
}

/// The [`cave_spots`] with the generated fire bowls and their colliders kept
/// off the walkable centreline.
fn lit_spots(warren: &Warren, suppressed: &BTreeSet<String>, unlit: &BTreeSet<String>) -> Vec<LightSpot> {
    let mut spots = cave_spots(warren, &suppressed.union(unlit).cloned().collect());
    spots.retain(|s| !matches!(s.kind, LightKind::Brazier) || !in_route(warren, s.foot()));
    spots
}

fn cave_spots(warren: &Warren, suppressed: &BTreeSet<String>) -> Vec<LightSpot> {
    if warren.id() == underways::ID {
        // Keep the deep floor dark below the keeper's window.
        let mut skip = suppressed.clone();
        skip.insert(underways::ABYSS.into());
        skip.extend(underways::deep::DEEP_ROOMS.iter().map(|id| id.to_string()));
        skip.extend(["keeper", "blackwater_lake", "surveyor", "upper_gauge", "wet_prints", "strongroom"].map(str::to_owned));
        // Lanterns on the ladders and the sea shelf keep each exit clear.
        skip.extend(["aqueduct_ledge", "factory_landing", "well_landing",
            "tide_landing", "tide_shelf"].map(str::to_owned));
        // Wall lights keep the apprentice's lunge clear of fire bowls.
        skip.insert("salt_cellar".into());
        return warren.light_spots_without_braziers(&skip);
    }
    warren.light_spots_without_braziers(suppressed)
}

fn prepare_bridges(
    warren: &Warren,
    surfaces: &mut Vec<(PreparedMesh, Place)>,
    solids: &mut Vec<(Place, Vec3)>,
) -> EngineResult<()> {
    // Rope bridges over the drops, walkable: a deck of boxes along the sag,
    // and the hand ropes as walls so nobody walks off the side.
    for b in &warren.file().bridges {
        let (mesh, boxes) = rope_bridge(b)?;
        surfaces.push((mesh.prepare(), Place::new(b.from[0], b.from[1], b.from[2])));
        solids.extend(boxes);
    }
    Ok(())
}

/// Timber frames across the tunnels (place, heading, size of the model), as
/// wide as the tunnel and no higher; the posts' feet a little in the floor.
fn tunnel_frames(warren: &Warren) -> impl Iterator<Item = (Vec3, f32, f32)> {
    warren.frame_spots().into_iter().map(|f| {
        let FrameSpot {
            at,
            yaw_deg,
            width_m,
            height_m,
        } = f;
        let fit = ((width_m + 0.5) / FRAME_WIDE_M).min((height_m - 0.1) / FRAME_HIGH_M);
        (Vec3::from_array(at) - Vec3::Y * 0.15, yaw_deg, fit)
    })
}

/// The pieces that hang upside down or lie on their side, and what of them
/// stops walkers.
fn stand_turned<'a>(
    dress: &'a Dressing,
    turned: Vec<(&'a Dress, Place)>,
    stands: &mut BTreeMap<&'a str, Vec<Place>>,
    solids: &mut Vec<(Place, Vec3)>,
) {
    for (d, place) in turned {
        if let (Some(h), false) = (dress.props[&d.prop].solid, d.hung) {
            let mid = place.to_matrix().transform_point3(Vec3::Y * h[1]);
            let half = Vec3::from_array(h) * place.scale;
            solids.push((Place { position: mid, scale: 1., ..place }, half));
        }
        stands.entry(d.prop.as_str()).or_default().push(place);
    }
}

fn owned(stands: BTreeMap<&str, Vec<Place>>) -> Vec<(String, Vec<Place>)> {
    (stands.into_iter()).map(|(name, places)| (name.to_owned(), places)).collect()
}

impl DressingBatch {
    pub fn prepare(
        &mut self,
        warren: &Warren,
        looks: &DungeonLooks,
        land: &(dyn Fn(f32, f32) -> f32 + Sync),
        suppressed_braziers: &BTreeSet<String>,
    ) -> EngineResult<()> {
        let (mut glows, mut surfaces) = (Vec::new(), Vec::new());
        let mut hearths = Hearths::default();
        let (lights, dress) = (&looks.lights, &looks.dressing);
        // Where each prop stands, and the boxes that stop walkers.
        let mut stands: BTreeMap<&str, Vec<Place>> = BTreeMap::new();
        let mut solids: Vec<(Place, Vec3)> = vec![];
        let mut stand = |name: &'_ str, at: Vec3, (yaw_deg, pitch_deg): (f32, f32), scale: f32| {
            let (name, look) =
                (dress.props.get_key_value(name)).expect("checked by DungeonProps::load");
            let s = look.scale * scale;
            let [r, g, b] = look.tint;
            stands.entry(name.as_str()).or_default().push(
                Place::new(at.x, at.y, at.z)
                    .with_yaw_deg(yaw_deg)
                    .with_pitch_deg(pitch_deg)
                    .with_scale(s)
                    .with_tint(rgb(r, g, b)),
            );
            if let Some(h) = look.solid {
                let half = Vec3::from_array(h) * s;
                solids.push((
                    Place::new(at.x, at.y + half.y, at.z).with_yaw_deg(yaw_deg),
                    half,
                ));
            }
            s
        };
        // The bowls' coals: one heap to a colour of fire (braziers', torches').
        let mut coals: [Vec<Place>; 2] = [vec![], vec![]];
        let spots = lit_spots(warren, suppressed_braziers, &dress.unlit);
        let mut fixtures = cave_lights(&spots, looks, &mut hearths)?;
        let Hearths { rings, mut lamps, mut fires, mut blazes } = hearths;
        if let Some(frame) = &dress.frame {
            for (at, yaw_deg, fit) in tunnel_frames(warren) {
                stand(frame, at, (yaw_deg, 0.), fit / dress.props[frame].scale);
            }
        }
        // The pieces placed by hand or by a hollow recipe.
        let mut anchors = webs::Anchors::default();
        let mut stands_turned = vec![];
        for d in &dress.places {
            let pose = d.pose(warren, land, dress.props[&d.prop].scale)?;
            if !anchors.accept(warren, d, pose, land) {
                continue;
            }
            let (mut at, yaw) = (pose.position, pose.yaw_degrees);
            if d.stands() {
                at = settled(warren, land, at, yaw, dress.props[&d.prop].foot(d.scale));
            }
            if d.hung || d.roll_deg != 0. {
                stands_turned.push((d, pose));
            } else if d.prop == dress.torch || d.prop == dress.brazier {
                let flicker = if d.prop == dress.torch { 0.4 } else { 0.45 };
                fixtures.push((&d.prop, at, yaw, d.scale, flicker, false));
            } else {
                stand(&d.prop, at, (yaw, d.pitch_deg), d.scale);
            }
        }
        // Natural crystal and fungus give steady light without fire audio,
        // sparks or a shadow map. Hand-placed and procedural lights agree.
        for (name, at, yaw, size, flicker, shadow) in fixtures {
            let at = settled(warren, land, at, yaw, dress.props[name].foot(size));
            let s = stand(name, at, (yaw, 0.), size);
            let torch = name == &dress.torch;
            let light = if torch { &lights.torch } else { &lights.brazier };
            let look = &dress.props[name];
            let lamp = if let Some(height) = look.glow_m {
                light.lamp(at + Vec3::Y * (height * s), 0.0, size)
            } else {
                let seat = look.fire.as_ref().expect("checked by DungeonProps::load");
                let head = seat_of(seat, at, yaw, s);
                fires.push((if torch { "torch" } else { "campfire" }, head));
                match seat.bowl_m {
                    None => {
                        blazes.push(Blaze::torch(head, s, light));
                        light.lamp(head + Vec3::Y * 0.1, flicker, size)
                    }
                    Some(bowl) => {
                        blazes.push(Blaze::over_coals(head, bowl * s, light));
                        let heap = Place::new(head.x, head.y, head.z)
                            .with_yaw_deg(yaw)
                            .with_scale(bowl * s / BOWL_M);
                        coals[usize::from(torch)].push(heap);
                        // (From the middle of the flames, over the rim of the bowl.)
                        light.lamp(head + Vec3::Y * (0.2 + bowl * s), flicker, size).shadows(shadow)
                    }
                }
            };
            lamps.push(lamp);
        }
        stand_turned(dress, stands_turned, &mut stands, &mut solids);
        if looks.has_set_pieces() || !warren.file().crossings.is_empty() {
            let cold = landmarks::prepare(warren, looks, land, &mut glows, &mut lamps, &mut solids)?;
            let blue: Vec<_> = cold.iter().map(|&bed| (bed, COLD_FIRE)).collect();
            light_cold(&blue, &mut blazes, &mut lamps);
        }
        let melt = landmarks::melt::lay(warren, &mut glows, &mut lamps, &mut solids, &mut fires)?;
        let landmarks::Art { mut rotors, mut live, until, drops, falls, beds, pale } =
            landmarks::built(looks.entrance_style, warren, land, &mut glows, &mut lamps, &mut solids)?;
        live.extend(melt);
        light_cold(&pale, &mut blazes, &mut lamps);
        light_beds(&beds, &lights.brazier, &mut blazes, &mut coals[0], &mut fires);
        if let Some(mill) = &looks.tide_mill {
            rotors.extend(mill.prepare(warren, &mut surfaces, &mut lamps, &mut solids)?);
        }
        let reveal = underways::Prepared::prepare(warren, &mut solids)?;
        if let Some(view) = &reveal {
            lamps.extend(view.lamps().chain(underways::apprentice::lamps()));
        }
        let keep_clear = litter_clearance(warren, dress, &stands, &solids, &spots, &anchors);
        let rock = looks.stone.as_ref().ok_or_else(|| bad("looks need DungeonLooks::for_warren"))?;
        let litter = crate::cave_litter::prepare_litter(warren, &keep_clear, rock, land, &mut self.models)?;
        let flames = fire_meshes(lights, &mut glows, &blazes, coals)?;
        prepare_bridges(warren, &mut surfaces, &mut solids)?;
        let bodies = stops::of_built(warren, land, (&glows, &surfaces, &rotors), &solids)?;
        let mut waters = pool_waters(warren)?;
        spill::foam(&falls, &mut waters)?;
        self.pending.push_back(PreparedCave {
            ladders: town_ladders(warren, &mut surfaces, &mut lamps)?,
            live,
            until,
            drops,
            rotors,
            spills: falls.into_iter().map(spill::Prepared::new).collect::<EngineResult<_>>()?,
            reveal,
            grille: underways::sluice::Prepared::prepare(warren)?,
            id: warren.id().to_owned(),
            seen: dress.seen_m,
            lamps,
            fires,
            anchors,
            litter,
            stands: owned(stands),
            solids,
            bodies,
            rings,
            flames,
            glows,
            surfaces,
            waters,
        });
        Ok(())
    }

    pub fn spawn_next(
        &mut self,
        world: &mut World,
        warren: &Warren,
        props: &DungeonProps,
    ) -> EngineResult<DungeonShown> {
        if self.pending.front().is_none_or(|c| c.id != warren.id()) {
            return Err(bad(format!(
                "missing prepared dressing for {}",
                warren.id()
            )));
        }
        if !props.pending.is_empty() {
            return Err(bad(
                "bind the land's prepared dungeon props before spawning",
            ));
        }
        let mut shown = DungeonShown {
            ladders: vec![],
            rotors: vec![],
            until: vec![],
            spills: vec![],
            embers: embers::of(warren),
            reveal: None,
            grille: None,
            lamps: vec![],
            entities: vec![],
            props: 0,
            litter: 0,
            fires: vec![],
        };
        let PreparedCave {
            ladders,
            live,
            until,
            drops,
            rotors,
            spills,
            reveal,
            grille,
            id: _,
            seen,
            lamps,
            fires,
            anchors,
            litter,
            stands,
            solids,
            bodies,
            rings,
            flames,
            glows,
            surfaces,
            waters,
        } = self.pending.pop_front().expect("checked above");
        shown.embers.extend(drops);
        let always = live.into_iter().map(|l| (l, None));
        for (landmarks::Live { mesh, at, name, material }, quest) in always.chain(until.into_iter().map(|(l, q)| (l, Some(q)))) {
            let id = world.place_prepared(mesh, at)?;
            let mat = shared_material(world, &mut self.materials, name, || material)?;
            world.set_custom_material(id, mat)?;
            world.set_casts_shadow(id, false)?;
            shown.entities.push(id);
            shown.until.extend(quest.map(|q| (id, q)));
        }
        if let Some(gate) = grille {
            shown.grille = Some(gate.spawn(world, &mut shown.entities)?);
        }
        if let Some(view) = reveal {
            let water = hoist::water_for(&mut self.falls, world)?.clone();
            shown.reveal = Some(view.spawn(world, &mut shown.entities, water)?);
        }
        for fall in spills {
            let water = hoist::water_for(&mut self.falls, world)?.clone();
            shown.spills.push(fall.spawn(water));
        }
        for wheel in rotors {
            let rotor = wheel.spawn(world)?;
            shown.entities.push(rotor.entity);
            shown.rotors.push(rotor);
        }
        for prepared in ladders {
            let ladder = prepared.spawn(world)?;
            shown.entities.push(ladder.lid);
            shown.ladders.push(ladder);
        }
        shown.fires = fires;
        for (mesh, at) in rings {
            shown.entities.push(world.place_prepared(mesh, at)?);
        }
        if !flames.is_empty() {
            let burning = shared_material(world, &mut self.materials, "fire", fires::material)?;
            for (hull, at) in flames {
                let id = world.place_prepared(hull, at)?;
                world.set_custom_material(id, burning)?;
                world.set_casts_shadow(id, false)?;
                shown.entities.push(id);
            }
        }
        for lamp in lamps {
            if let Some(dust) = dust_in(&lamp) {
                world.local_fog_mut().spawn(dust)?;
            }
            shown.lamps.push(world.add_lamp(lamp)?);
        }
        if let Some(rocks) = &props.rocks {
            anchors.spawn(world, rocks, seen)?;
        }
        shown.litter = litter.spawn(world, &mut self.models, &mut self.owners)?;
        for (name, places) in stands {
            world.add_solids(prop_bodies::solids(&props.bodies[&name], &places))?;
            for mesh in &props.meshes[&name] {
                let lod = world.spawn_lod_prepared(vec![(mesh.clone(), seen)])?;
                for level in world.lod_levels(lod)? {
                    world.set_name(level, name.as_str());
                    world.set_passable(level, props.bodies[&name].is_empty())?;
                }
                world.set_lod_places(lod, &places)?;
            }
            shown.props += places.len();
        }
        for (place, half) in solids {
            world.add_collider_box(place, half)?;
        }
        world.add_solids(bodies)?;
        for (mesh, places) in glows {
            let id = world.spawn_lod_prepared(vec![(mesh, seen)])?;
            world.set_lod_places(id, &places)?;
        }
        for (mesh, at) in surfaces {
            shown.entities.push(world.place_prepared(mesh, at)?);
        }
        for water in waters {
            world.add_still_water(water)?;
        }
        Ok(shown)
    }
}

/// A box turned to the axes `x` (across), `y` (up) and `z` (along), half
/// sizes `h`, centred on `c`: faces counter-clockwise seen from outside, as
/// `Mesh::add_box` makes them, whichever way round the axes are given.
pub(crate) fn add_turned_box(
    m: &mut Mesh,
    c: Vec3,
    axes: [Vec3; 3],
    h: Vec3,
    color: Color,
) -> EngineResult<()> {
    turned_box_faces(m, c, axes, h, color, 6)
}

/// [`add_turned_box`] set into a wall behind it, on its +z side: without the
/// face nobody sees there, which would share the wall's plane with every
/// other piece set in as deep.
pub(crate) fn add_turned_box_on_wall(
    m: &mut Mesh,
    c: Vec3,
    axes: [Vec3; 3],
    h: Vec3,
    color: Color,
) -> EngineResult<()> {
    turned_box_faces(m, c, axes, h, color, 5)
}

/// The first `faces` faces of a turned box, the one facing +z last.
fn turned_box_faces(
    m: &mut Mesh,
    c: Vec3,
    axes: [Vec3; 3],
    h: Vec3,
    color: Color,
    faces: usize,
) -> EngineResult<()> {
    // Left-handed axes would show the box from inside. The same box has a
    // right-handed set: the one with `x` the other way.
    let hand = axes[0].cross(axes[1]).dot(axes[2]).signum();
    let [x, y, z] = [axes[0] * hand * h.x, axes[1] * h.y, axes[2] * h.z];
    let corners = [
        c - x - y - z,
        c + x - y - z,
        c + x + y - z,
        c - x + y - z,
        c - x - y + z,
        c + x - y + z,
        c + x + y + z,
        c - x + y + z,
    ];
    #[cfg(test)]
    crate::flicker::note(&corners, 0.);
    let ids = corners
        .iter()
        .map(|p| {
            let id = m.add_point(*p)?;
            m.set_point_color(id, color)?;
            Ok(id)
        })
        .collect::<EngineResult<Vec<PointId>>>()?;
    let sides = [
        [0, 3, 2, 1],
        [0, 1, 5, 4],
        [3, 7, 6, 2],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
        [4, 5, 6, 7],
    ];
    for f in &sides[..faces] {
        m.add_quad(ids[f[0]], ids[f[1]], ids[f[2]], ids[f[3]])?;
    }
    Ok(())
}

/// How high the hand ropes run over the deck, m.
const HAND_ROPE_M: f32 = 1.0;
/// Planks along the deck: one every this many metres.
const PLANK_EVERY_M: f32 = 0.3;

/// A rope bridge's mesh (around its `from` end) and the boxes that carry
/// walkers over it and keep them on it (in the world's frame). Weathered
/// planks on two ropes, hand ropes on posts at each end, tied down to the
/// deck.
pub(crate) fn rope_bridge(b: &Bridge) -> EngineResult<(Mesh, Vec<(Place, Vec3)>)> {
    rope_bridge_parts(b, 12)
}

/// Short spans need fewer segments to follow their shallow sag.
pub(crate) fn rope_bridge_parts(
    b: &Bridge,
    pieces: usize,
) -> EngineResult<(Mesh, Vec<(Place, Vec3)>)> {
    assert!(pieces > 0);
    let origin = Vec3::from_array(b.from);
    let deck = |t: f32| Vec3::from_array(b.deck(t)) - origin;
    let len = b.length_m();
    let span = Vec3::from_array(b.to) - origin;
    let f = Vec3::new(span.x, 0.0, span.z).normalize();
    let across = Vec3::new(f.z, 0.0, -f.x);
    let half_w = b.width_m * 0.5;
    // A hand rope: up at the posts, sagging a little more than the deck.
    let rope = |t: f32, side: f32| {
        let flat = Vec3::from_array(b.from).lerp(Vec3::from_array(b.to), t) - origin;
        flat + across * side * (half_w + 0.05)
            + Vec3::Y * (HAND_ROPE_M + 0.15 - (b.sag_m + 0.12) * 4.0 * t * (1.0 - t))
    };
    // Along the deck at t (tilted with the sag), across, and the deck's up.
    let frame = |t: f32| {
        let a = (deck((t + 0.01).min(1.0)) - deck((t - 0.01).max(0.0))).normalize();
        [across, a.cross(across).normalize(), a]
    };
    let hash = |i: u32, k: u32| {
        let h =
            (i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B)).wrapping_mul(0xC2B2_AE35);
        (h >> 8) as f32 / (1u32 << 24) as f32
    };
    let mut m = Mesh::new();
    // Planks: worn, of uneven lengths and tones, a little askew.
    let n = (len / PLANK_EVERY_M).floor() as u32;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let [x, y, z] = frame(t);
        let skew = (hash(i, 1) - 0.5) * 0.08;
        let x = (x + z * skew).normalize();
        let z = x.cross(y).normalize();
        let tone = 0.8 + 0.35 * hash(i, 2);
        let color = rgb(
            (104.0 * tone) as u8,
            (82.0 * tone) as u8,
            (58.0 * tone) as u8,
        );
        let half = Vec3::new(
            half_w * (0.9 + 0.1 * hash(i, 3)),
            0.03,
            0.11 + 0.02 * hash(i, 4),
        );
        let shift = x * (hash(i, 5) - 0.5) * 0.12;
        add_turned_box(&mut m, deck(t) - y * 0.03 + shift, [x, y, z], half, color)?;
    }
    let rope_color = rgb(138, 118, 84);
    let segments = 24;
    for side in [-1.0f32, 1.0] {
        for k in 0..segments {
            let (t0, t1) = (k as f32 / segments as f32, (k + 1) as f32 / segments as f32);
            // The rope under the planks' ends.
            let (a, c) = (
                deck(t0) + across * side * (half_w - 0.18) - Vec3::Y * 0.09,
                deck(t1) + across * side * (half_w - 0.18) - Vec3::Y * 0.09,
            );
            let z = (c - a).normalize();
            let y = z.cross(across).normalize();
            let h = Vec3::new(0.045, 0.045, (c - a).length() * 0.5 + 0.02);
            add_turned_box(&mut m, (a + c) * 0.5, [across, y, z], h, rope_color)?;
            // The hand rope.
            let (a, c) = (rope(t0, side), rope(t1, side));
            let z = (c - a).normalize();
            let y = z.cross(across).normalize();
            let h = Vec3::new(0.03, 0.03, (c - a).length() * 0.5 + 0.02);
            add_turned_box(&mut m, (a + c) * 0.5, [across, y, z], h, rope_color)?;
        }
        // Ties from the hand rope down to the deck's edge.
        let ties = (len / 0.9).round() as u32;
        for k in 1..ties {
            let t = k as f32 / ties as f32;
            let (top, foot) = (rope(t, side), deck(t) + across * side * (half_w - 0.05));
            let up = (top - foot).normalize();
            let along = across.cross(up).normalize();
            let h = Vec3::new(0.018, (top - foot).length() * 0.5, 0.018);
            add_turned_box(
                &mut m,
                (top + foot) * 0.5,
                [across, up, along],
                h,
                rope_color,
            )?;
        }
        // The posts at both ends, sunk in the ground.
        for (t, out) in [(0.0f32, -1.0f32), (1.0, 1.0)] {
            let foot = deck(t) + across * side * (half_w + 0.12) + f * out * 0.15;
            let top = HAND_ROPE_M + 0.35;
            let c = foot + Vec3::Y * (top - 0.7) * 0.5;
            let h = Vec3::new(0.11, (top + 0.7) * 0.5, 0.11);
            add_turned_box(&mut m, c, [across, Vec3::Y, f], h, rgb(88, 70, 50))?;
        }
    }
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.9,
        ..SurfaceMaterial::DEFAULT
    });
    // What walkers stand on and lean against: short straight pieces.
    let mut boxes = vec![];
    let yaw = flat::yaw_of(f);
    for k in 0..pieces {
        let (a, c) = (
            deck(k as f32 / pieces as f32),
            deck((k + 1) as f32 / pieces as f32),
        );
        let d = c - a;
        let run = d.length();
        let pitch = -(d.y / run).asin().to_degrees();
        let mid = origin + (a + c) * 0.5;
        let place = |p: Vec3| {
            Place::new(p.x, p.y, p.z)
                .with_yaw_deg(yaw)
                .with_pitch_deg(pitch)
        };
        boxes.push((
            place(mid - Vec3::Y * 0.1),
            Vec3::new(half_w, 0.1, run * 0.5 + 0.05),
        ));
        for side in [-1.0f32, 1.0] {
            boxes.push((
                place(mid + across * side * (half_w + 0.05) + Vec3::Y * 0.6),
                Vec3::new(0.05, 0.6, run * 0.5 + 0.05),
            ));
        }
    }
    Ok((m, boxes))
}

/// Still water in the pools (the land's water window would pour it down the
/// tunnels): Engine's still water, drawn like the lakes and swum in.
fn pool_waters(warren: &Warren) -> EngineResult<Vec<StillWater>> {
    (0..warren.file().pools.len()).map(|i| pool_water(warren, i)).collect()
}

/// A pool's water: the warren's flood of it (the carved hollow under its
/// level joined to its middle, walls to walls; see `solvane_areas`'
/// `Flood`), so the sheet, swimming and what may stand where agree. Rock
/// at the level is bank, and the sheet runs three cells (1.5 m) on under
/// it: wider than the ground's 1 m voxels, so the drawn shore, which
/// wanders round the carved one by up to a voxel, still cuts it.
fn pool_water(warren: &Warren, index: usize) -> EngineResult<StillWater> {
    let pool = &warren.file().pools[index];
    let flood = warren.flood(index);
    const BANK: u32 = 3;
    if flood.spilled {
        return Err(EngineError::InvalidValue(format!(
            "pool {}: its hollow is open under the level",
            pool.id
        )));
    }
    let [x1, z1] = flood.max();
    let water = StillWater::fill(
        flood.level,
        Vec2::from(flood.min),
        Vec2::new(x1, z1),
        FLOOD_CELL_M,
        |x, z| flood.sheet_floor(warren, x, z),
    )?
    .with_bank(BANK);
    if water.is_empty() {
        return Err(EngineError::InvalidValue(format!(
            "pool {}: no carved air at its level",
            pool.id
        )));
    }
    Ok(water)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::EncountersFile;
    use solvane_areas::world::WorldMap;
    use solvane_areas::Area;
    
    use std::sync::Arc;

    /// A flooded sump is Engine's still water at the pool's level over the
    /// warren's flood of it: the whole room under the level, walls to walls
    /// (a circle of its radius ended in the air over a dry floor under its
    /// surface, the delves' staircase edge), and a room beside it behind dry
    /// rock stays dry. Never a coloured sheet.
    #[test]
    fn a_turned_box_faces_outward_whichever_way_its_axes_go() {
        for axes in [[Vec3::X, Vec3::Y, Vec3::Z], [Vec3::X, Vec3::Y, -Vec3::Z], [Vec3::Y, Vec3::Z, -Vec3::X]] {
            let mut m = Mesh::new();
            add_turned_box(&mut m, Vec3::ONE, axes, Vec3::new(1., 2., 3.), rgb(9, 9, 9)).unwrap();
            let volume = landmarks::volume(&m);
            assert!((volume - 48.).abs() < 1e-3, "{axes:?}: {volume}");
        }
    }

    #[test]
    fn dungeon_pools_are_engine_still_water() {
        let file: solvane_areas::dungeon::WarrenFile = serde_json::from_value(serde_json::json!({
            "id": "p", "name": "P", "place": "p", "seed": 7,
            "site": {
                "gorge": { "from": [0, 0, -100], "to": [0, 0, -60], "width_m": [10, 20], "wall_steep": 2.5 },
                "yard": { "at": [0, 0, -60], "radius_m": 15, "wall_steep": 2.5 }
            },
            "pieces": [
                { "id": "room", "kind": "chamber", "at": [0, 0, 0], "size": [5, 5, 5], "pillars": [] },
                { "id": "side", "kind": "chamber", "at": [12, 0, 0], "size": [3, 5, 3], "pillars": [] }
            ],
            "pools": [{ "id": "sump", "at": [0, 0], "radius_m": 2, "level": 1.2 }]
        }))
        .unwrap();
        let warren = Warren::new(file).unwrap();
        let water = pool_water(&warren, 0).unwrap();
        assert_eq!(water.level(), 1.2);
        assert_eq!(water.surface_at(0.0, 0.0), Some(1.2));
        for (x, z) in [(3.5, 0.0), (-3.5, 0.0), (0.0, 3.5), (2.5, -2.5)] {
            assert_eq!(
                water.surface_at(x, z),
                Some(1.2),
                "dry floor under the level at {x}, {z}"
            );
            assert_eq!(
                warren.water_level(x, z),
                Some(1.2),
                "the warren disagrees at {x}, {z}"
            );
        }
        assert_eq!(water.surface_at(12.0, 0.0), None, "the side room floods");
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            let (x, z) = (a.cos() * 8.0, a.sin() * 8.0);
            assert_eq!(
                water.depth_at(x, z),
                None,
                "the sheet runs on past its bank at {x}, {z}"
            );
        }
        let code = include_str!("dungeon.rs")
            .split("mod tests {")
            .next()
            .unwrap();
        assert!(
            !code.contains("fn pool_sheet("),
            "pools are Engine water, not a sheet"
        );
    }

    /// Whoever stands in a hall under the sea stands on its floor and does
    /// not swim on the sea above it (Malveron did, and nobody could fight him).
    #[test]
    #[ignore = "slow: loads every dungeon and the map"]
    fn nobody_in_a_hall_swims_on_the_sea_above_it() {
        let data = solvane_base::repo::data();
        let warrens: Vec<Arc<Warren>> = Warren::load_all(&data.join("dungeons")).unwrap().into_iter().map(Arc::new).collect();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let c = Continent::new(WorldMap::load(&data, "veridia").unwrap(), Some(patch), 32.0).with_dungeons(warrens.clone());
        let file = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let mut under_water = 0;
        for w in &warrens {
            for camp in &file.maps[w.id()].camps {
                let [x, z] = camp.at;
                let Some(floor) = camp.y.and_then(|y| camp_floor(&c, x, z, y).ok()) else { continue };
                let stands = body_y(&c, x, z, floor, 1.8);
                let wet = w.water_level(x, z).is_some_and(|l| l > floor);
                assert!(wet || (stands - floor).abs() < 0.6, "{}: camp {} on {floor} is put to {stands}", w.id(), camp.id);
                under_water += usize::from(c.water_now(x, z).is_some_and(|l| l > floor + 10.0));
            }
        }
        assert!(under_water > 5, "no hall lies under open water: {under_water}");
    }

    /// Every mob of every dungeon camp finds a floor near its camp's height
    /// (the game refuses to start otherwise).
    #[test]
    #[ignore = "slow: 326 ms here, over the 100 ms fast-test limit"]
    fn dungeon_camps_stand_on_floors() {
        let data = solvane_base::repo::data();
        let warrens: Vec<Arc<Warren>> = Warren::load_all(&data.join("dungeons"))
            .unwrap()
            .into_iter()
            .map(Arc::new)
            .collect();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let c = Continent::new(WorldMap::load(&data, "veridia").unwrap(), Some(patch), 32.0)
            .with_dungeons(warrens.clone());
        let file = EncountersFile::load(&data.join("encounters.json")).unwrap();
        for w in &warrens {
            let camps = &file.maps.get(w.id()).expect("the dungeon has camps").camps;
            for camp in camps {
                if camp.y.is_none() {
                    let (temple, pit) = (&w.file().terraces, &w.file().pit);
                    let lowest = temple.as_ref().map(|t| t.lowest()).or(pit.as_ref().map(|p| p.at[1]));
                    assert!(camp.patrol.is_none());
                    for i in 0..camp.mobs.len() {
                        let ([x, z], _) = camp.home(i);
                        let g = c.height(x, z);
                        assert!(g.is_finite() && g > 0.);
                        if w.covers(x, z) {
                            assert!(lowest.is_none_or(|low| g >= low - 0.1));
                            // (A pit is the land itself, a temple is carved over it.)
                            let floor = w.floor_below([x, g + 1., z], 2.);
                            assert!(pit.is_some() || (g - floor.unwrap()).abs() < 0.5, "{}", camp.id);
                        }
                    }
                    continue;
                }
                for i in 0..camp.mobs.len() {
                    let ([x, z], near) = camp.home(i);
                    let y = near.expect("a dungeon camp's mobs stand near a floor");
                    let f = camp_floor(&c, x, z, y)
                        .unwrap_or_else(|e| panic!("{}", camp.floor_error(i, e)));
                    assert!((f - y).abs() < 6.0, "{}: floor {f} far from {y}", camp.id);
                    clear_of_pillars(w, [x, f, z], &camp.id);
                }
                // A patrol's every point stands on its own floor.
                if let Some(p) = &camp.patrol {
                    let floors = p
                        .floors
                        .as_ref()
                        .expect("an underground patrol gives floors");
                    for (q, want) in p.route.iter().zip(floors) {
                        let (x, z) = (camp.at[0] + q[0], camp.at[1] + q[1]);
                        let f = camp_floor(&c, x, z, *want)
                            .unwrap_or_else(|e| panic!("{} at {q:?}: {e}", camp.id));
                        assert!(
                            (f - want).abs() < 2.0,
                            "{}: floor {f} at {q:?}, not {want}",
                            camp.id
                        );
                    }
                }
            }
        }
    }

    /// A rope bridge's deck boxes carry a walker along its sagging deck:
    /// the middle of each box's top lies on the deck, and the ends of
    /// neighbouring boxes meet.
    #[test]
    fn rope_bridge_deck_follows_the_sag() {
        let b = Bridge {
            id: "b".into(),
            from: [10.0, 50.0, 20.0],
            to: [19.0, 50.6, 28.0],
            width_m: 2.2,
            sag_m: 0.5,
        };
        let (_, boxes) = rope_bridge(&b).unwrap();
        let decks: Vec<_> = boxes.iter().filter(|(_, h)| h.x > 0.5).collect();
        assert_eq!(decks.len(), 12);
        for (k, (place, half)) in decks.iter().enumerate() {
            let m = place.to_matrix();
            let top = m.transform_point3(Vec3::new(0.0, half.y, 0.0));
            let want = Vec3::from_array(b.deck((k as f32 + 0.5) / 12.0));
            assert!(top.distance(want) < 0.05, "box {k}: top {top}, deck {want}");
            let front = m.transform_point3(Vec3::new(0.0, half.y, half.z - 0.05));
            let next = Vec3::from_array(b.deck((k + 1) as f32 / 12.0));
            assert!(
                front.distance(next) < 0.05,
                "box {k}: front {front}, deck {next}"
            );
        }
    }

    /// Nothing stands in or against a pillar of rock left standing.
    fn clear_of_pillars(w: &Warren, at: [f32; 3], what: &str) {
        use solvane_areas::dungeon::{PILLAR_FLARE_M, PILLAR_REACH};
        for (c, r) in w.pillars() {
            let d = flat::dist(at, c);
            let need = r * PILLAR_REACH + PILLAR_FLARE_M + 0.5;
            assert!(
                (at[1] - c[1]).abs() > 6.0 || d > need,
                "{what}: {d:.1} m from a pillar at {c:?}, at least {need:.1}"
            );
        }
    }

    /// Every dungeon's dressing names props that exist, every piece placed
    /// in a chamber finds the chamber's floor.
    #[test]
    fn dungeon_dressing_finds_its_floors() {
        let data = solvane_base::repo::data();
        let props = solvane_base::repo::game().join("assets/props");
        each_warren(|w| {
            let looks = DungeonLooks::load(&data.join("looks/dungeons"), w.id()).unwrap();
            let d = &looks.dressing;
            for (name, look) in &d.props {
                assert!(props.join(&look.file).exists(), "{name}: no {}", look.file);
            }
            for p in &d.places {
                assert!(d.props.contains_key(&p.prop), "no prop {:?}", p.prop);
                if let Some(c) = &p.chamber {
                    let (at, _) = w.chamber_spot(c, p.at).unwrap();
                    clear_of_pillars(&w, at, &format!("{} in {c}", p.prop));
                }
            }
        });
    }

    /// Every cave of the world is dressed on arrival. One material each once
    /// used up Engine's 64, and the game stopped on the way in (seen in 0.816).
    #[test]
    fn caves_share_their_fire_and_register_it_once() {
        let mut world = World::new();
        let mut batch = DressingBatch::default();
        for _ in 0..100 {
            shared_material(&mut world, &mut batch.materials, "fire", fires::material).unwrap();
            shared_material(&mut world, &mut batch.materials, "reverse current", landmarks::fang::material).unwrap();
        }
        assert_eq!(world.custom_material_count(), 2);
        let (code, _) = include_str!("dungeon.rs").split_once("mod tests {").unwrap();
        assert_eq!(code.matches(".add_material(").count(), 1, "only through shared_material");
    }

    /// Check the timber rules even in dungeons whose current look omits frames.
    fn frames_stand_in_carved_air(w: Warren) {
        let frames = w.frame_spots();
        // A place with a way of building of its own (a cleft that widens at
        // its foot) may have no wall a post could stand against.
        let few = if w.file().build == Default::default() { 8 } else { 0 };
        assert!(frames.len() >= few, "{}: {} frames", w.id(), frames.len());
        for f in frames {
            assert!(
                w.open([f.at[0], f.at[1] + 1.0, f.at[2]]) > 0.0,
                "{f:?} in rock"
            );
        }
    }

    #[test]
    fn tunnel_frames_stand_in_carved_air() {
        each_warren_of(|id| id < "n", frames_stand_in_carved_air);
    }

    /// (The second half of the alphabet: all at once take over 100 ms.)
    #[test]
    fn tunnel_frames_of_the_other_dungeons_stand_in_carved_air() {
        each_warren_of(|id| id >= "n" && id != underways::ID, frames_stand_in_carved_air);
    }

    /// (As many tunnels as five other dungeons: a test of its own.)
    #[test]
    fn tunnel_frames_of_the_underways_stand_in_carved_air() {
        each_warren_of(|id| id == underways::ID, frames_stand_in_carved_air);
    }
}
