//! Dungeons carved into the ground: a [`Warren`] is a dungeon file
//! (`data/dungeons/<id>.json`) turned into questions about space.
//!
//! The file lists simple pieces in the map's frame (metres, x east, z south,
//! y up): tunnels (a floor line with a width and a height), chambers (a
//! dome on a flat floor), shafts (a round well open to the sky, with a ramp
//! spiralling down its wall), cuts (trenches open to the sky: ravines) and
//! pools (still water at a level). The warren answers:
//!
//! - [`Warren::open`]: how far inside the carved air a point is (metres,
//!   positive in the air, negative in the rock). The land's density takes
//!   it away from the ground, so Engine's voxel ground has the caves;
//! - [`Warren::shape_height`]: the site's open-air shaping of the ground
//!   height (the gorge and the yard in front of the entrance), which the
//!   continent applies like any other land layer, so far ground matches;
//! - [`Warren::water_level`], [`Warren::carved_below`], [`Warren::floor_below`]
//!   and [`Warren::problems`] (the checks a dungeon file must pass).
//!
//! Engine-free, like the rest of the crate.

mod catalog;
mod lookup;
mod pit;
mod plug;
mod terraces;
pub use pit::Pit;
pub use terraces::Terraces;
mod raise;
pub use raise::{Raise, RaiseForm};
mod open_air;
pub use open_air::OpenAir;
mod realm;
pub use realm::{Pan, Realm, RingEnd};
mod crossing;
pub use crossing::{Crossing, SpanKind};
mod dark_hour;
pub use dark_hour::DarkHour;
mod high_water;
pub use high_water::HighWater;
mod people;
pub use people::DungeonPost;
mod town;
pub use town::TownEntry;
mod mouths;
pub use mouths::{Entrance, Mouth};
pub mod ways;
mod cyclic;
mod delves;
mod doors;
pub use doors::{blow_mark, bar_mark, fallen_key, fallen_mark, slain_mark, DoorLook, DoorOpens, DoorSide, DoorBar, DoorHandle, DoorSpec, KeyCarrier, DoorWords};
mod secrets;
pub use secrets::{Clue, Opener, Secret, Thing, FALSE_WALL_M, STONE_UP_M, WEB_HALF_M, WEB_UP_M, WIRE_UP_M, WRITING_UP_M};
mod excavation;
mod flood;
pub mod melt;
/// Stones that circle a middle on their beat.
mod lurker;
pub mod orbit;
mod form;
mod hollows;
mod own;
pub use own::HollowFile;
pub mod layout;
mod lining;
mod validate;
use crate::noise::{fbm2, hash3, smoothstep, unit};
use solvane_base::ease::s_curve;
use solvane_base::flat::{self, Turn};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
pub use flood::{Flood, FLOOD_CELL_M, FLOOD_REACH_M};
pub use form::{
    Aisles, Build, Ledge, Plan, RockForm, RockKind, Roof, RoomForm, Section, WayForm,
};
pub use cyclic::{Beat, CyclicGraph, GraphBuilder, LinkEdge, LinkKind, Pattern, RoomNode, RoomSize};
pub use delves::{
    wall_lever, LeverMount, NoteOn, Pull, LEVER_PIVOT_M,
    build_delve_checked, build_single_attempt, DelveArchetype, DelveFixture, DelvePassage,
    DelvePlan, DelveRoom, DelveSpec, DoorwayFrame, DropLip, FixtureKind, Flies, HazardKind, HazardPhase,
    HazardZone, InfillBox, StairFlight, SumpZone, GALLERY_RAIL_HEIGHT_M, JAMB_THICKNESS_M,
    JAMB_TOP_M, JAMB_WING_M, LEAF_EMBED_X_M, LEAF_EMBED_Y_M, MAX_ATTEMPTS, PORTCULLIS_HEIGHT_M,
    PORTCULLIS_WIDTH_M,
};
pub use hollows::{survey, Hollow, HollowRole};
pub use validate::{
    solo_can_escape, validate_geometry, validate_graph, FailureRule, SeedFailure, ValidationStage,
    CONSERVATIVE_SWIM_MPS, MAX_SUMP_SWIM_S,
};
use serde::Deserialize;
use std::path::Path;

/// Carved air must stand at least this high over a walkable floor (metres):
/// room for a big character and the camera behind it.
pub const MIN_HEADROOM_M: f32 = 4.5;
/// The land's voxels are this far apart (metres): what is smaller in the
/// carve is not drawn.
pub const VOXEL_M: f32 = 1.0;
/// Rock over a closed piece's roof, at least (metres): thinner and the
/// ground above breaks through, or light leaks in.
pub const MIN_COVER_M: f32 = 8.0;
/// The doorway outline's squareness (a superellipse power): the game's
/// see-through doorways are drawn with it, and a gate's rock is cut to it.
pub const DOOR_SQUARENESS: f32 = 2.6;
/// How far a gate's opening is sunk under its sill (the game draws the
/// doorway that much lower, so no gap shows at the floor).
pub const GATE_SUNK_M: f32 = 0.15;
/// How far the rock overlaps a gate's opening all round (metres).
pub const GATE_OVERLAP_M: f32 = 0.12;
/// The thickness of the rock collar cut exactly to a gate's opening.
pub const GATE_COLLAR_M: f32 = 0.8;
/// How far in front of and behind a gate its outline is kept clear.
pub const GATE_THROAT_M: f32 = 3.0;
/// How far a daylight tunnel (a cave mouth) may run in from the open air
/// before it needs its rock cover.
pub const DAYLIGHT_M: f32 = 10.0;
/// How near a warren's yard or any of its pieces counts as being in it, m.
pub const ARRIVAL_M: f32 = 22.0;
/// The steepest a tunnel floor or ramp may climb (rise per metre).
pub const MAX_FLOOR_GRADE: f32 = 0.36;

#[derive(Deserialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct WarrenFile {
    /// Named wall and floor finish from the ground palette. Omit for natural rock.
    #[serde(default)]
    pub lining: Option<String>,
    /// The finish of a tall room's rock from [`lining::HIGH_M`] over its floor. The
    /// lining's own sand or dust would lie on every shelf up there.
    #[serde(default)]
    pub high_lining: Option<String>,
    /// How its rooms and passages are built; left out, as natural caves.
    #[serde(default)]
    pub build: Build,
    /// Opt in to room-local populations. Extra lookout pairs can see one another.
    #[serde(default)]
    pub lookouts: Option<Vec<[String; 2]>>,
    #[serde(default)]
    pub fittings: Vec<Fitting>,
    pub id: String,
    pub name: String,
    /// The map place this dungeon is (`map.json` `places`).
    pub place: String,
    #[serde(default)]
    pub note: String,
    pub seed: u64,
    pub site: Site,
    #[serde(default)]
    pub entrances: Vec<Entrance>,
    #[serde(default)]
    pub town_entries: Vec<TownEntry>,
    #[serde(deserialize_with = "excavation::pieces")]
    pub pieces: Vec<PieceDef>,
    #[serde(default)]
    pub pools: Vec<Pool>,
    /// Lava running in beds cut into its floors.
    #[serde(default)]
    pub lava: Vec<melt::LavaRun>,
    #[serde(default)]
    pub gates: Vec<Gate>,
    #[serde(default)]
    pub wings: Vec<Wing>,
    #[serde(default)]
    pub bridges: Vec<Bridge>,
    #[serde(default, alias = "root_spans")]
    pub crossings: Vec<Crossing>,
    #[serde(default)]
    pub terraces: Option<Terraces>,
    /// Rock raised before anything is carved (a reef, a skerry, a tower).
    #[serde(default)]
    pub raises: Vec<Raise>,
    /// An open quarry with benches, sunk into the ground.
    #[serde(default)]
    pub pit: Option<Pit>,
    /// Pieces under the sky that follow the mountain ([`OpenAir`]).
    #[serde(default)]
    pub open_air: Option<OpenAir>,
    /// Ground of its own beyond the Veil, for a dungeon that is a realm.
    #[serde(default)]
    pub realm: Option<Realm>,
    /// It was a starter hollow, and is still dressed as one ([`HollowFile`]).
    #[serde(default)]
    pub hollow: Option<HollowFile>,
    /// It was a generated delve, and this is its plan. Its numbers may be edited;
    /// a room moved in `pieces` is moved here too.
    #[serde(default)]
    pub delve: Option<DelvePlan>,
    /// Its light turns from time to time, and its enemies are stronger while it does ([`DarkHour`]).
    #[serde(default)]
    pub dark_hour: Option<DarkHour>,
    /// Some of its pools rise over their banks from time to time ([`HighWater`]).
    #[serde(default)]
    pub high_water: Option<HighWater>,
    /// Named people with a post in here ([`DungeonPost`]).
    #[serde(default)]
    pub people: Vec<DungeonPost>,
}

/// A rope bridge of planks over a drop (the ravine in front of a mouth):
/// its deck runs from `from` (x, y, z) to `to`, `width_m` wide, and sags
/// `sag_m` in the middle. Both ends stand on the ground.
#[derive(Deserialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Bridge {
    pub id: String,
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub width_m: f32,
    pub sag_m: f32,
}

impl Bridge {
    /// The middle of the deck's top at `t` (0 at `from`, 1 at `to`).
    pub fn deck(&self, t: f32) -> [f32; 3] {
        let mut p = lerp3(self.from, self.to, t);
        p[1] -= self.sag_m * 4.0 * t * (1.0 - t);
        p
    }

    /// Its length over the ground, m.
    pub fn length_m(&self) -> f32 {
        flat::dist(self.to, self.from)
    }
}

/// The open-air ground in front of the entrance.
#[derive(Deserialize, serde::Serialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// A gorge from where the road comes in to the yard: its floor runs from
    /// `from` (x, y, z) to `to`, `width_m` wide at each end, its walls
    /// `wall_steep` rise per metre (2.5: about 68 degrees).
    pub gorge: Gorge,
    /// The yard: a level floor `radius_m` round `at` (x, y, z).
    pub yard: Yard,
}

#[derive(Deserialize, serde::Serialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Gorge {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub width_m: [f32; 2],
    pub wall_steep: f32,
}

#[derive(Deserialize, serde::Serialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Yard {
    pub at: [f32; 3],
    pub radius_m: f32,
    pub wall_steep: f32,
}

/// One carved piece.
#[derive(Deserialize, serde::Serialize, Clone, Debug, engine_shelf::Keep)]
pub struct PieceDef {
    pub id: String,
    #[serde(flatten)]
    pub kind: PieceKind,
    /// Where it differs from the place's own [`Build`]: a room's plan and roof,
    /// a passage's section, the rock, the stone it is lined with.
    #[serde(default)]
    pub form: Option<RoomForm>,
    #[serde(default)]
    pub way: Option<WayForm>,
    #[serde(default)]
    pub rock: Option<RockForm>,
    #[serde(default)]
    pub lining: Option<String>,
}

impl PieceDef {
    /// A piece built as its place is.
    pub fn new(id: impl Into<String>, kind: PieceKind) -> Self {
        PieceDef {
            id: id.into(),
            kind,
            form: None,
            way: None,
            rock: None,
            lining: None,
        }
    }
}

#[derive(Deserialize, serde::Serialize, Clone, Debug, engine_shelf::Keep)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PieceKind {
    /// A passage: its floor runs through `points` (x, y, z); `width_m`
    /// across, `height_m` from floor to the top of its rounded roof.
    Tunnel {
        points: Vec<[f32; 3]>,
        width_m: f32,
        height_m: f32,
        /// Its first point opens into the open air (a cave mouth): no rock
        /// cover is asked for over its first [`DAYLIGHT_M`].
        #[serde(default)]
        daylight: bool,
        /// Its width at each of `points` (as many), so the way pinches and
        /// swells: a squeeze, then a wide gallery. Left out, `width_m` all
        /// along; given, `width_m` is the widest of them.
        #[serde(default)]
        widths: Vec<f32>,
        /// Its height at each of `points`, as `widths` (a tall rift, a low
        /// crawl); given, `height_m` is the highest of them.
        #[serde(default)]
        heights: Vec<f32>,
    },
    /// A cave: a dome `size` (half width x, height, half depth z) on a flat
    /// floor centred on `at` (x, floor y, z), turned by `yaw_deg`.
    Chamber {
        at: [f32; 3],
        size: [f32; 3],
        #[serde(default)]
        yaw_deg: f32,
        /// Pillars of rock left standing, each `[x, z, radius_m]` with x and
        /// z in the chamber's own frame as fractions of its half width and
        /// half depth (as dressing spots are given). Left out, a big chamber
        /// gets its pillars by the rules; `[]` keeps it clear of them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pillars: Option<Vec<[f32; 3]>>,
        /// More domes run into this one on the same floor: a long hall's
        /// length, a cavern's lobes, a low side bay.
        #[serde(default)]
        lobes: Vec<Lobe>,
    },
    /// A round well, open from `at` (x, bottom y, z) up through the ground
    /// to the sky, with a ramp `ramp_m` wide along its wall spiralling down
    /// from `ramp_from_y` to `ramp_to_y` in `turns` turns, starting at
    /// `start_deg` (compass of the map frame: 0 = +z) and running clockwise
    /// seen from above when `turns` is positive.
    Shaft {
        at: [f32; 3],
        radius_m: f32,
        ramp_m: f32,
        ramp_from_y: f32,
        ramp_to_y: f32,
        turns: f32,
        start_deg: f32,
        ramp_thick_m: f32,
    },
    /// A trench open to the sky: its floor runs through `points`.
    Cut { points: Vec<[f32; 3]>, width_m: f32 },
}

/// One more dome of a chamber: its middle `at` (x, z) in the chamber's own
/// frame (metres) and its `size` (half width x, height, half depth z).
#[derive(Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Lobe {
    pub at: [f32; 2],
    pub size: [f32; 3],
}

/// A tunnel's width or height `along` its points: `given` per point, or
/// `base` all along when none are given. `i` is the segment, `t` how far
/// along it (0..1).
pub fn tunnel_profile(given: &[f32], base: f32, i: usize, t: f32) -> f32 {
    match (given.get(i), given.get(i + 1)) {
        (Some(a), Some(b)) => a + (b - a) * t,
        (Some(a), None) => *a,
        _ => base,
    }
}

/// Still water at `level`: it fills the carved hollow under the level that
/// is joined to `at` (the warren's [`Flood`]), walls to walls and up to
/// where the floor climbs out, never a circle ending in the air. `radius_m`
/// is the pool's size as planned: the middle is looked for within it, and
/// the water may reach [`FLOOD_REACH_M`] past it before the hollow counts as
/// open (a problem).
#[derive(Deserialize, serde::Serialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Pool {
    pub id: String,
    pub at: [f32; 2],
    pub radius_m: f32,
    pub level: f32,
}

/// A permanent see-through doorway: `outside` is the end you walk into from
/// the world, `inside` the one deep in the warren. Each end: the middle of
/// its sill (x, y, z) and the way its opening faces (yaw, 0 = +z).
#[derive(Deserialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    pub id: String,
    pub outside: GateEnd,
    pub inside: GateEnd,
    pub width_m: f32,
    pub height_m: f32,
}

#[derive(Deserialize, Clone, Copy, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct GateEnd {
    pub at: [f32; 3],
    pub yaw_deg: f32,
}

impl WarrenFile {
    /// Hand each wing's way of building down to its pieces that say nothing
    /// themselves.
    fn build_wings(&mut self) {
        for wing in &self.wings {
            for d in self.pieces.iter_mut().filter(|d| wing.pieces.contains(&d.id)) {
                if let Some(build) = &wing.build {
                    if d.form.is_none() && matches!(d.kind, PieceKind::Chamber { .. }) {
                        d.form = Some(form_of(d, build));
                    }
                    d.way.get_or_insert(build.way);
                    d.rock.get_or_insert(build.rock);
                }
                d.lining = d.lining.take().or_else(|| wing.lining.clone());
            }
        }
    }
}

/// A wing of the dungeon (bestiary `dungeons[].wings`), and its pieces.
#[derive(Deserialize, Clone, Debug, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Wing {
    pub name: String,
    pub levels: [u32; 2],
    pub pieces: Vec<String>,
    /// Where this wing is built and lined otherwise than the whole place.
    #[serde(default)]
    pub build: Option<Build>,
    #[serde(default)]
    pub lining: Option<String>,
}

/// Mutate only via Warren::light_spots_filtered. Every light has a supported base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightSpot {
    floor_y: f32,
    /// A torch: its flame; a brazier or fire: the middle of its foot.
    pub at: [f32; 3],
    /// The way it faces (yaw, 0 = +z): a torch out of its wall.
    pub yaw_deg: f32,
    pub kind: LightKind,
    /// How big it is against the usual one (1): the braziers of a great
    /// hall are bigger, burn brighter and reach further.
    pub size: f32,
}

impl LightSpot {
    /// Use the same support for placement, collisions and dressing clearance.
    pub fn foot(&self) -> [f32; 3] {
        [self.at[0], self.floor_y, self.at[2]]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    Torch,
    Brazier,
    Fire,
}

/// Torches along tunnels: this far apart, this high over the floor.
pub const TORCH_EVERY_M: f32 = 11.0;
pub const TORCH_HIGH_M: f32 = 2.6;
/// A chamber this long has braziers of the usual size; a longer one bigger ones.
pub const BRAZIER_ROOM_M: f32 = 12.0;
/// Timber frames in tunnels: this far from a tunnel's ends, about this far apart.
pub const FRAME_FROM_END_M: f32 = 1.2;
pub const FRAME_EVERY_M: f32 = 9.0;
/// No frame this near a gate's end: the doorway has its own.
pub const FRAME_OFF_GATE_M: f32 = 3.0;

/// A timber frame the warren's rules stand across a tunnel (see
/// [`Warren::frame_spots`]): two posts at the walls and a lintel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameSpot {
    /// The middle of its foot, on the floor.
    pub at: [f32; 3],
    /// The way the tunnel runs there (yaw, 0 = +z).
    pub yaw_deg: f32,
    /// The tunnel's width and height there.
    pub width_m: f32,
    pub height_m: f32,
}

/// Where a hand-worked fitting sits on a rock wall ([`Warren::wall_mount`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallMount {
    /// On the floor, in front of the rock face.
    pub at: [f32; 3],
    /// Metres from `at` back to the rock face, along the way it faces.
    pub gap: f32,
    /// The way the fitting faces, out of the wall (yaw, 0 faces +Z).
    pub yaw_deg: f32,
}

#[derive(Debug)]
pub struct WarrenError(pub String);

impl std::fmt::Display for WarrenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WarrenError {}

/// A piece ready for questions: its kind and the box it carves.
#[derive(Clone, Debug, engine_shelf::Keep)]
struct Piece {
    kind: PieceKind,
    form: RoomForm,
    way: WayForm,
    cut_in: RockForm,
    min: [f32; 3],
    max: [f32; 3],
    /// Whether it opens to the sky (shafts and cuts).
    open_top: bool,
    /// How the diggers met the rock round this piece.
    dig: Dig,
}

/// What [`dug`] needs to know about one piece: how far the rock may jut
/// into it, where timber frames shore its walls (the rock stays as cut
/// there), and the pillars of hard rock left standing in a chamber.
#[derive(Clone, Debug, Default, engine_shelf::Keep)]
struct Dig {
    cut_in: RockForm,
    /// The rock round the piece, and the rock of its pillars.
    rock: Rock,
    pillar_rock: Rock,
    max_in: f32,
    shores: Vec<[f32; 3]>,
    pillars: Vec<([f32; 3], f32)>,
}

/// One rock's seed and the ways its two sets of upright joints run (cos,
/// sin), the same all through it.
#[derive(Clone, Copy, Debug, Default, engine_shelf::Keep)]
struct Rock {
    seed: u64,
    joints: [(f32, f32); 2],
}

impl Rock {
    fn new(seed: u64) -> Self {
        let a1 = unit(hash3(seed ^ 0x105, 1, 2)) * std::f32::consts::PI;
        let a2 = a1 + 1.25 + 0.5 * unit(hash3(seed ^ 0x105, 3, 4));
        Rock {
            seed,
            joints: [a1, a2].map(|a| (a.cos(), a.sin())),
        }
    }
}

/// A dungeon carved into the ground.
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct Warren {
    pub fittings: Fittings,
    approaches: Vec<mouths::Approach>,
    lookup: lookup::Lookup,
    hollow: Option<Hollow>,
    delve: Option<DelvePlan>,
    /// It came with a hollow or a delve in its own file ([`Warren::rolled`]).
    own: bool,
    pub file: WarrenFile,
    pieces: Vec<Piece>,
    /// Everything carved, x z (min, max) and the lowest floor.
    min: [f32; 3],
    max: [f32; 3],
    /// Where each pool's water stands, in the order of the file's pools:
    /// each filled on the first question that needs it.
    floods: Vec<flood::Water>,
    risen: high_water::Risen,
    lava: Vec<melt::Lava>,
    /// The boxes of [`Warren::linings`], worked out on the first question.
    linings: std::sync::OnceLock<Vec<(String, [f32; 3], [f32; 3])>>,
    plugs: plug::Plugs,
}

/// Wall roughness (metres) and how deep the floor noise goes.
const WALL_ROUGH_M: f32 = 0.9;
const FLOOR_ROUGH_M: f32 = 0.12;
/// How far the site's shaping can reach from the yard or the gorge's start.
const SITE_REACH_M: f32 = 260.0;
/// How far round a piece the box reaches for its noise.
const PAD_M: f32 = 3.5;

/// What the voxels round `p` say of it, with straight lines between them.
fn between_voxels(p: [f32; 3], voxel: impl Fn([f32; 3]) -> f32) -> f32 {
    let q = p.map(|c| c / VOXEL_M);
    let low = q.map(f32::floor);
    let [u, h, v] = [q[0] - low[0], q[1] - low[1], q[2] - low[2]];
    let line = |dy: f32, dz: f32| {
        let at = |dx: f32| voxel([low[0] + dx, low[1] + dy, low[2] + dz].map(|c| c * VOXEL_M));
        at(0.0) * (1.0 - u) + at(1.0) * u
    };
    let face = |dy: f32| line(dy, 0.0) * (1.0 - v) + line(dy, 1.0) * v;
    if h == 0.0 {
        return face(0.0);
    }
    face(0.0) * (1.0 - h) + face(1.0) * h
}

/// Ground of the given `height` as it is drawn and walked on. Heights are read
/// at the voxels' corners only, so over a brow it lies under `height`.
pub fn as_drawn(x: f32, z: f32, height: impl Fn(f32, f32) -> f32) -> f32 {
    between_voxels([x, 0.0, z], |[x, _, z]| height(x, z))
}

/// Where the drawn land goes from rock to air between two voxel levels
/// (height, openness), if it does.
fn surface_between(under: (f32, f32), over: (f32, f32)) -> Option<f32> {
    (under.1 <= 0.0 && over.1 > 0.0).then(|| under.0 + VOXEL_M * under.1 / (under.1 - over.1))
}

/// A warren's land as the voxels draw it, each voxel worked out once and
/// remembered as long as this lives. Not for sharing between threads: each
/// takes its own ([`Warren::drawn`]).
pub(crate) struct Drawn<'a> {
    warren: &'a Warren,
    /// How open the voxels asked for are, by their place on the lattice.
    known: RefCell<HashMap<[i32; 3], f32>>,
}

impl Drawn<'_> {
    /// [`Warren::drawn_open`].
    pub(crate) fn open(&self, p: [f32; 3]) -> f32 {
        between_voxels(p, |corner| {
            let at = corner.map(|c| (c / VOXEL_M).round() as i32);
            let mut known = self.known.borrow_mut();
            *known.entry(at).or_insert_with(|| self.warren.open(corner))
        })
    }

    /// [`Warren::drawn_floor`].
    pub(crate) fn floor(&self, x: f32, y: f32, z: f32) -> Option<f32> {
        // Many floors lie at a whole metre, and `y` a hair over or under it: which gap that is
        // must not hang on the rounding.
        let base = ((y + 0.01) / VOXEL_M).floor();
        let level = |d: f32| self.level(x, base + d, z);
        let (under, over) = (level(0.0), level(1.0));
        // Rock under air in this gap leaves none in the gaps beside it.
        surface_between(under, over).or_else(|| {
            [surface_between(level(-1.0), under), surface_between(over, level(2.0))]
                .into_iter()
                .flatten()
                .min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))
        })
    }

    /// The height of a voxel level and how open the drawn land is there.
    fn level(&self, x: f32, level: f32, z: f32) -> (f32, f32) {
        let y = level * VOXEL_M;
        (y, self.open([x, y, z]))
    }
}

impl Warren {
    pub fn load(dir: &Path, id: &str) -> Result<Self, WarrenError> {
        let path = dir.join(format!("{id}.json"));
        let file: WarrenFile = solvane_base::files::read_json(&path).map_err(WarrenError)?;
        Self::new(file)
    }

    /// Every dungeon file in `dir` (`data/dungeons`), by file name.
    pub fn load_all(dir: &Path) -> Result<Vec<Self>, WarrenError> {
        let io = |e| WarrenError(format!("{}: {e}", dir.display()));
        let mut names = Vec::new();
        for entry in std::fs::read_dir(dir).map_err(io)? {
            let name = entry.map_err(io)?.file_name();
            if let Some(id) = name.to_str().and_then(|n| n.strip_suffix(".json")) {
                names.push(id.to_owned());
            }
        }
        names.sort();
        names.iter().map(|n| Self::load(dir, n)).collect()
    }

    pub fn new(mut file: WarrenFile) -> Result<Self, WarrenError> {
        file.build_wings();
        if let Some(t) = &file.terraces {
            t.check(&file)?;
        }
        for rock in &file.raises {
            rock.check(&file)?;
        }
        if let Some(p) = &file.pit {
            p.check(&file)?;
        }
        if let Some(o) = &file.open_air {
            o.check(&file)?;
        }
        if let Some(r) = &file.realm {
            r.check(&file.id)?;
        }
        if let Some(d) = &file.dark_hour {
            d.check(&file)?;
        }
        if let Some(h) = &file.high_water {
            h.check(&file)?;
        }
        for span in &file.crossings {
            span.validate()?;
        }
        let mut pieces = vec![];
        let mut min = [f32::MAX; 3];
        let mut max = [f32::MIN; 3];
        for d in &file.pieces {
            let (lo, hi, open_top) =
                bounds(d, &file.build).map_err(|e| WarrenError(format!("{}: {e}", d.id)))?;
            for k in 0..3 {
                min[k] = min[k].min(lo[k]);
                max[k] = max[k].max(hi[k]);
            }
            pieces.push(Piece {
                kind: d.kind.clone(),
                form: form_of(d, &file.build),
                way: d.way.unwrap_or(file.build.way),
                cut_in: d.rock.unwrap_or(file.build.rock),
                min: lo,
                max: hi,
                open_top,
                dig: Dig::default(),
            });
        }
        // Where every tunnel ends: the ways into a chamber, kept clear of pillars.
        let ends: Vec<[f32; 3]> = (file.pieces.iter())
            .filter_map(|d| match &d.kind {
                PieceKind::Tunnel { points, .. } => Some([points[0], points[points.len() - 1]]),
                _ => None,
            })
            .flatten()
            .collect();
        for (pc, d) in pieces.iter_mut().zip(&file.pieces) {
            pc.dig = dig_for(&d.kind, &pc.form, file.seed, &d.id, &ends);
            pc.dig.cut_in = pc.cut_in;
            pc.dig.rock = Rock::new(match d.kind {
                PieceKind::Cut { .. } => file.seed ^ 0x3c,
                _ => file.seed,
            });
            pc.dig.pillar_rock = Rock::new(file.seed ^ 0x132);
        }
        if pieces.is_empty() {
            return Err(WarrenError(format!("{}: no pieces", file.id)));
        }
        town::survey(&file, &mut min, &mut max)?;
        if let Some(p) = &file.pit {
            p.survey(&mut min, &mut max);
        }
        let fittings = Fittings::build(&file)?;
        let lava = (file.lava.iter()).map(melt::Lava::new).collect::<Result<Vec<_>, _>>()?;
        for (lo, hi) in lava.iter().map(melt::Lava::bounds) {
            for k in 0..3 {
                min[k] = min[k].min(lo[k]);
                max[k] = max[k].max(hi[k]);
            }
        }
        let floods = file.pools.iter().map(|_| Default::default()).collect();
        let risen = high_water::Risen::of(&file);
        let mut warren = Self {
            fittings: Fittings::default(),
            approaches: mouths::survey(&file)?,
            lookup: lookup::Lookup::build(&file, &pieces, min, max),
            hollow: None,
            delve: None,
            own: false,
            file,
            pieces,
            min,
            max,
            floods,
            risen,
            lava,
            linings: Default::default(),
            plugs: Default::default(),
        };
        warren.check_landings()?;
        warren.check_people()?;
        warren.fittings = fittings.mounted(&warren)?;
        warren.plugs = plug::Plugs::of(&warren);
        warren.measure_rock();
        warren.settle_own()?;
        Ok(warren)
    }

    pub fn id(&self) -> &str {
        &self.file.id
    }

    /// The warren's file (pieces, pools, gates, wings).
    pub fn file(&self) -> &WarrenFile {
        &self.file
    }

    /// The box holding every carved piece: (x, y, z) min and max.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        (self.min, self.max)
    }

    /// What it is lined with, by name, and where: the whole place first, then
    /// what has a stone of its own (the last box that holds a point wins).
    pub fn linings(&self) -> Vec<(&str, [f32; 3], [f32; 3])> {
        self.lined().iter().map(|(n, lo, hi)| (n.as_str(), *lo, *hi)).collect()
    }

    fn lined(&self) -> &[(String, [f32; 3], [f32; 3])] {
        self.linings.get_or_init(|| self.line())
    }

    fn line(&self) -> Vec<(String, [f32; 3], [f32; 3])> {
        let mut top = self.max;
        if let Some(p) = &self.file.pit {
            top[1] = top[1].max(p.top());
        }
        let whole = self.file.lining.as_deref().map(|name| (name, self.min, top));
        let own = lining::boxes(&self.file, self.pieces.iter().map(|pc| (pc.min, pc.max)));
        whole.into_iter().chain(own).map(|(n, lo, hi)| (n.to_owned(), lo, hi)).collect()
    }

    /// The lining of the place `p`, if it has one.
    pub fn lining_at(&self, p: [f32; 3]) -> Option<&str> {
        let holds = |(_, min, max): &&(String, [f32; 3], [f32; 3])| (0..3).all(|a| (min[a]..=max[a]).contains(&p[a]));
        self.lined().iter().rev().find(holds).map(|l| l.0.as_str())
    }

    /// How far (x, z) is from the nearest carved piece, m on the map (0 over
    /// one, and anywhere in its realm).
    pub fn apart(&self, x: f32, z: f32) -> f32 {
        if self.realm().is_some_and(|r| r.holds(x, z)) {
            return 0.0;
        }
        let out = |v: f32, lo: f32, hi: f32| (lo - v).max(v - hi).max(0.0);
        (self.pieces.iter())
            // seam-ok: to a box, not between two points.
            .map(|p| out(x, p.min[0], p.max[0]).hypot(out(z, p.min[2], p.max[2])))
            .fold(f32::MAX, f32::min)
    }

    /// Whether (x, z) lies over the warren (or its site).
    pub fn covers(&self, x: f32, z: f32) -> bool {
        (x >= self.min[0] && x <= self.max[0] && z >= self.min[2] && z <= self.max[2])
            || self.realm().is_some_and(|r| r.holds(x, z))
    }

    /// How far inside the carved air `p` is (metres; negative in the rock).
    /// Only the pieces: the open air above the ground is the land's.
    pub fn open(&self, p: [f32; 3]) -> f32 {
        self.air_without(p, &[])
    }

    /// [`Self::open`] as if the pieces `left_out` had never been carved.
    fn air_without(&self, p: [f32; 3], left_out: &[usize]) -> f32 {
        if p[0] < self.min[0] || p[0] > self.max[0] || p[2] < self.min[2] || p[2] > self.max[2] {
            return -100.0;
        }
        if p[1] < self.min[1] || p[1] > self.max[1] {
            return -100.0;
        }
        let mut best = self.piece_air(p, left_out);
        for entry in self.town_entries() {
            best = best.max(entry.air(p));
        }
        for run in &self.lava {
            best = best.max(run.air(p));
        }
        // At a gate's ends the rock is cut to the doorway's own outline.
        for g in &self.file.gates {
            for end in [&g.outside, &g.inside] {
                if let Some(c) = gate_collar(g, end, p) {
                    best = match c {
                        Collar::Exact(o) => o,
                        Collar::AtLeast(o) => best.max(o),
                    };
                }
            }
        }
        best
    }

    /// The density with the warren carved out: `ground_density` is the
    /// land's (positive in the ground). The rock before a false wall nobody has opened is there.
    pub fn carve(&self, p: [f32; 3], ground_density: f32) -> f32 {
        ground_density.min(-self.carved(p))
    }

    /// The deepest carved floor under the rectangle (x, z), for Engine's
    /// `carved_below`: `None` when the warren does not reach it.
    pub fn carved_below(&self, min: [f32; 2], max: [f32; 2]) -> Option<f32> {
        let mut lo: Option<f32> = None;
        for pc in &self.pieces {
            if pc.max[0] < min[0] || pc.min[0] > max[0] || pc.max[2] < min[1] || pc.min[2] > max[1]
            {
                continue;
            }
            let y = pc.min[1] - 2.0;
            lo = Some(lo.map_or(y, |l: f32| l.min(y)));
        }
        for (from, to) in self.lava.iter().map(melt::Lava::bounds) {
            if to[0] >= min[0] && from[0] <= max[0] && to[2] >= min[1] && from[2] <= max[1] {
                lo = Some(lo.map_or(from[1], |l| l.min(from[1])));
            }
        }
        lo
    }

    /// [`Self::open`] as the land draws it and walkers feel it: voxels
    /// [`VOXEL_M`] apart with straight lines between them.
    pub fn drawn_open(&self, p: [f32; 3]) -> f32 {
        between_voxels(p, |corner| self.open(corner))
    }

    /// [`Self::drawn_open`] for many places close together: each voxel is
    /// worked out once and remembered as long as the reader lives.
    pub fn drawn_reader(&self) -> impl Fn([f32; 3]) -> f32 + '_ {
        let drawn = self.drawn();
        move |p| drawn.open(p)
    }

    /// The land as drawn, for many questions close together.
    pub(crate) fn drawn(&self) -> Drawn<'_> {
        Drawn {
            warren: self,
            known: RefCell::default(),
        }
    }

    /// Where the rock's surface near the carve's floor `y` really is. In a
    /// hollow or at the foot of a wall the voxels cut the corner and it lies
    /// up to half a metre off the carve's own shape: stones, bones and
    /// torches set on that shape hung in the air. `None` where the voxels
    /// hold no surface near it (a shelf thinner than they can show).
    pub fn drawn_floor(&self, x: f32, y: f32, z: f32) -> Option<f32> {
        self.drawn().floor(x, y, z)
    }

    /// The roof over the floor `[x, y, z]` as it is drawn, for a body that reaches `round` to
    /// every side: the lowest it finds there, and how much higher the highest is. `None` where
    /// there is no roof within 60 m.
    pub fn drawn_roof(&self, [x, y, z]: [f32; 3], round: f32) -> Option<[f32; 2]> {
        const STEP_M: f32 = 0.25;
        const MOST_M: f32 = 60.0;
        let drawn = self.drawn();
        let over = |x: f32, z: f32| {
            let mut up = y + 1.0;
            while drawn.open([x, up, z]) > 0.0 {
                up += STEP_M;
                if up > y + MOST_M {
                    return None;
                }
            }
            let (mut lo, mut hi) = (up - STEP_M, up);
            for _ in 0..6 {
                let mid = (lo + hi) * 0.5;
                if drawn.open([x, mid, z]) > 0.0 { lo = mid } else { hi = mid }
            }
            Some(lo)
        };
        let d = round * std::f32::consts::FRAC_1_SQRT_2;
        let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
        for [dx, dz] in [[0.0, 0.0], [d, d], [d, -d], [-d, d], [-d, -d]] {
            let roof = over(x + dx, z + dz)?;
            (low, high) = (low.min(roof), high.max(roof));
        }
        Some([low, high - low])
    }

    /// The floor under `q` (as [`Self::floor_below`]) where no pool's water
    /// stands on it and no lava runs: a brazier or a fire is never set in
    /// the water, nor on the kerb of a canal.
    pub fn dry_floor_below(&self, q: [f32; 3], reach: f32) -> Option<f32> {
        let f = self.floor_below(q, reach)?;
        if self.by_lava(q[0], f, q[2], 0.6) {
            return None;
        }
        // No pool stands that high: no water to ask about.
        if self.file.pools.iter().all(|p| p.level <= f - 0.05) {
            return Some(f);
        }
        (!self.wet_floor([q[0], f, q[2]])).then_some(f)
    }

    /// Whether a pool stands on this floor. A pool of a storey above does not: its own bed lies
    /// between them.
    pub fn wet_floor(&self, [x, f, z]: [f32; 3]) -> bool {
        const STOREY_M: f32 = 3.0;
        (self.file.pools.iter().zip(&self.floods))
            .filter(|(pool, water)| pool.level > f - 0.05 && water.wet_at(self, pool, x, z))
            .any(|(pool, _)| pool.level < f + STOREY_M || self.floor_below([x, pool.level - 0.05, z], pool.level - f - 1.0).is_none())
    }

    /// The water's surface at (x, z) inside the warren's pools: wherever
    /// a pool's flood stands (see [`Flood`]).
    ///
    /// A pool is filled only when the questions need it: a spot in the
    /// rock or in a hollow of its own is answered from the spot, the same
    /// answer, until such answers have cost a fraction of a fill
    /// (`flood::Water`).
    pub fn water_level(&self, x: f32, z: f32) -> Option<f32> {
        (self.file.pools.iter().zip(&self.floods))
            .find(|(pool, water)| water.wet_at(self, pool, x, z))
            .map(|(pool, _)| pool.level)
    }

    /// Pools whose water finds no hollow at their middle, or runs on out of
    /// an open one.
    fn pool_problems(&self) -> Vec<String> {
        let risen = self.high_floods().map(|(i, flood)| (&self.file.pools[i], flood));
        let pools = self.file.pools.iter().zip(self.floods()).chain(risen);
        pools
            .filter_map(|(pool, flood)| {
                if flood.is_empty() {
                    Some(format!(
                        "pool {}: no carved air under its level near its middle",
                        pool.id
                    ))
                } else if flood.spilled {
                    Some(format!(
                        "pool {}: its water runs on {FLOOD_REACH_M} m past its radius \
                         (the hollow is open under the level)",
                        pool.id
                    ))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Each pool's water, in the order of the file's pools: the carved
    /// hollow under its level joined to its middle.
    pub fn floods(&self) -> impl Iterator<Item = &Flood> {
        (0..self.file.pools.len()).map(|i| self.flood(i))
    }

    /// The water of the file's pool `index` (see [`Self::floods`]), filled
    /// on the first call.
    pub fn flood(&self, index: usize) -> &Flood {
        self.floods[index].flood(self, &self.file.pools[index])
    }

    /// The site's shaping of the ground height (gorge and yard), applied
    /// after the roads.
    pub fn shape_height(&self, x: f32, z: f32, h: f32) -> f32 {
        let h = (self.file.raises.iter())
            .fold(h, |ground, rock| rock.height(self.file.seed, x, z, ground));
        if let Some(t) = &self.file.terraces {
            return t.height(x, z, h);
        }
        if let Some(p) = &self.file.pit {
            return p.height(x, z, h);
        }
        if self.is_walk_in() {
            let h = self.mouths().fold(h, |ground, m| self.brow(m, x, z, ground));
            return self.open_air_height(x, z, h);
        }
        let s = &self.file.site;
        let (y0, g0) = (s.yard.at, s.gorge.from);
        if flat::dist([x, z], y0) > SITE_REACH_M && flat::dist([x, z], g0) > SITE_REACH_M {
            return h;
        }
        let g = &s.gorge;
        let mut out = h;
        // The gorge: a floor along from..to, walls rising off its sides.
        let (a, b) = ([g.from[0], g.from[2]], [g.to[0], g.to[2]]);
        let (d, t) = flat::to_line([x, z], a, b);
        if d < 160.0 {
            let floor = g.from[1] + (g.to[1] - g.from[1]) * t;
            let half = 0.5 * (g.width_m[0] + (g.width_m[1] - g.width_m[0]) * t);
            // Crags: the wall line wanders and the faces step.
            let wander = fbm2(self.file.seed ^ 0x6a, x * 0.04, z * 0.04, 3) * half * 0.35;
            let over = (d - half - wander).max(0.0);
            let ledges = fbm2(self.file.seed ^ 0x6b, x * 0.09, z * 0.09, 2) * 3.0;
            let wall = floor + over * g.wall_steep + ledges * smoothstep(0.0, 6.0, over);
            // Only inside the gorge's length (eased at the mouth end).
            let along = smoothstep(-0.08, 0.04, t) * (1.0 - smoothstep(1.0, 1.0, t));
            if along > 0.0 && wall < out {
                out = out + (wall - out) * along;
            }
            // A road that ends a little lower than the yard is lifted to the gorge's floor, else it stops at a
            // bank. Ground that lies deep below is left as it is: a gorge fills nothing.
            let lane = 1.0 - smoothstep(half * 0.6, half, d);
            if out < floor {
                let near = 1.0 - smoothstep(3.0, 5.0, floor - out);
                out += (floor - out) * smoothstep(0.0, 0.2, t) * lane * near;
            }
        }
        // The yard: level, with walls round it.
        let y = &s.yard;
        let r = flat::dist([x, z], y.at);
        let wander = fbm2(self.file.seed ^ 0x6c, x * 0.05, z * 0.05, 3) * y.radius_m * 0.25;
        let over = (r - y.radius_m - wander).max(0.0);
        let ledges = fbm2(self.file.seed ^ 0x6d, x * 0.08, z * 0.08, 2) * 3.0;
        let wall = y.at[1] + over * y.wall_steep + ledges * smoothstep(0.0, 6.0, over);
        out.min(wall)
    }

    /// Keep loose rock out of a generated entrance even if no gate is fitted.
    /// The flat core of the apron follows the actual cut for both walk-in types.
    pub fn entrance_lane(&self, x: f32, z: f32) -> bool {
        if self.bare_court(x, z) {
            return true;
        }
        if let Some(p) = &self.file.pit {
            return p.lane(x, z);
        }
        if self.is_walk_in() {
            return self.shaft_floor(x, z) >= 0.99 || self.mouths().any(|m| self.apron(m, x, z) >= 0.99);
        }
        self.covers(x, z)
            && self.file.gates.iter().any(|g| {
                (g.outside.at[0] - x).hypot(g.outside.at[2] - z) < 16.0
            })
    }

    /// How much of the site's trodden floor (the gorge's and the yard's) is
    /// at (x, z): 1 on it, easing to 0 a few metres up its walls. Keep trees
    /// and grass off it, lay trodden earth on it.
    pub fn site_floor(&self, x: f32, z: f32) -> f32 {
        if self.bare_court(x, z) {
            return 1.;
        }
        if let Some(p) = &self.file.pit {
            return if p.covers(x, z, 0.) || p.lane(x, z) { 1. } else { 0. };
        }
        if self.is_walk_in() {
            return self.mouths().map(|m| self.apron(m, x, z)).fold(self.shaft_floor(x, z), f32::max);
        }
        let s = &self.file.site;
        let (y0, g0) = (s.yard.at, s.gorge.from);
        if flat::dist([x, z], y0) > SITE_REACH_M && flat::dist([x, z], g0) > SITE_REACH_M {
            return 0.0;
        }
        let g = &s.gorge;
        let (d, t) = flat::to_line([x, z], g.from, g.to);
        let half = 0.5 * (g.width_m[0] + (g.width_m[1] - g.width_m[0]) * t);
        let wander = fbm2(self.file.seed ^ 0x6a, x * 0.04, z * 0.04, 3) * half * 0.35;
        let gorge = (1.0 - smoothstep(half + wander - 1.0, half + wander + 4.0, d))
            * smoothstep(-0.08, 0.04, t);
        let r = flat::dist([x, z], y0);
        let wy = fbm2(self.file.seed ^ 0x6c, x * 0.05, z * 0.05, 3) * s.yard.radius_m * 0.25;
        let yard = 1.0 - smoothstep(s.yard.radius_m + wy - 1.0, s.yard.radius_m + wy + 4.0, r);
        gorge.max(yard)
    }

    /// Whether `p` stands on a raised crossing.
    pub fn on_raised_deck(&self, p: [f32; 3]) -> bool {
        self.file
            .crossings
            .iter()
            .any(|s| s.below([p[0], p[1] + 0.01, p[2]], p[1] - 0.01).is_some())
    }

    /// The floor under `p` inside the carved air (rock or a raised deck),
    /// `None` if `p` is in rock or no floor is found within `reach`. Rock
    /// lies where it is drawn and walked on: see [`Self::drawn_floor`].
    pub fn floor_below(&self, p: [f32; 3], reach: f32) -> Option<f32> {
        self.floor_below_by(&self.drawn(), p, reach)
    }

    /// Where feet come to rest under `p`: [`Self::floor_below`], or the steps of a built stair.
    pub fn tread_below(&self, p: [f32; 3], reach: f32) -> Option<f32> {
        [self.floor_below(p, reach), self.stair_below(p, reach)].into_iter().flatten().reduce(f32::max)
    }

    /// The bank a swimmer with its feet at `p` pulls itself up onto there: it stands up to
    /// [`Self::QUAY_M`] out of the water.
    pub fn bank_over(&self, [x, y, z]: [f32; 3]) -> Option<f32> {
        const UNDER_M: f32 = 2.5;
        let level = self.water_beside(x, z).filter(|l| (l - UNDER_M..*l).contains(&y))?;
        let top = level + Self::QUAY_M;
        self.tread_below([x, top, z], top - y)
    }

    const QUAY_M: f32 = 0.9;

    /// The water one on `ground` is in, or beside by less than a step. A passage may run deep
    /// under a pool: that water is another room's.
    pub fn water_on(&self, [x, ground, z]: [f32; 3]) -> Option<f32> {
        const SHALLOW_M: f32 = 3.0;
        const SAME_M: f32 = 1.0;
        let level = self.water_beside(x, z)?;
        // (Under an overhang its top is rock right here, but not beside.)
        let falls_here = |[i, j]: &[f32; 2]| {
            let floor = self.floor_below([x + i, level - 0.1, z + j], level - ground + SAME_M);
            floor.is_some_and(|floor| (floor - ground).abs() < SAME_M)
        };
        (level < ground + SHALLOW_M || Self::NEXT.iter().any(falls_here)).then_some(level)
    }

    /// Here, and a step away on each side.
    const NEXT: [[f32; 2]; 5] = [[0.0, 0.0], [0.6, 0.0], [-0.6, 0.0], [0.0, 0.6], [0.0, -0.6]];

    /// How high the water stands here at this moment, or less than a step away: its edge is known by the metre only.
    pub fn water_beside(&self, x: f32, z: f32) -> Option<f32> {
        Self::NEXT.iter().find_map(|[i, j]| self.water_now(x + i, z + j))
    }

    /// [`Self::tread_below`] for many places close together (a place, and how
    /// far down to look): each voxel is worked out once.
    pub fn floor_reader(&self) -> impl Fn([f32; 3], f32) -> Option<f32> + '_ {
        let drawn = self.drawn();
        move |p, reach| [self.floor_below_by(&drawn, p, reach), self.stair_below(p, reach)].into_iter().flatten().reduce(f32::max)
    }

    /// [`Self::floor_below`] with a reader that is asked for places near by too.
    pub(crate) fn floor_below_by(&self, drawn: &Drawn, p: [f32; 3], reach: f32) -> Option<f32> {
        if self.open(p) <= 0.0 {
            return None;
        }
        let mut y = p[1];
        let end = p[1] - reach;
        let deck = self
            .file
            .crossings
            .iter()
            .filter_map(|s| s.below(p, end))
            .chain(
                (self.lava.iter())
                    .filter_map(|l| l.bridge(p[0], p[2]))
                    .filter(|y| (end..=p[1]).contains(y)),
            )
            .reduce(f32::max);
        let end = deck.unwrap_or(end);
        // (Where a deck lies on the rock's edge, the rock may be drawn half a metre lower.)
        let on_deck = |floor: f32| Some(deck.map_or(floor, |d| floor.max(d)));
        while y > end {
            let next = (y - 0.25).max(deck.unwrap_or(f32::NEG_INFINITY));
            if self.open([p[0], next, p[2]]) <= 0.0 {
                // The land draws one surface between two voxel levels. If it
                // has one here, where the carve's own lies does not matter.
                let level = (next / VOXEL_M).floor();
                if level == (y / VOXEL_M).floor() {
                    let [under, over] = [level, level + 1.0].map(|l| drawn.level(p[0], l, p[2]));
                    if let Some(floor) = surface_between(under, over) {
                        return on_deck(floor);
                    }
                }
                // Refine between next and y.
                let (mut lo, mut hi) = (next, y);
                for _ in 0..8 {
                    let m = 0.5 * (lo + hi);
                    if self.open([p[0], m, p[2]]) > 0.0 {
                        hi = m;
                    } else {
                        lo = m;
                    }
                }
                return on_deck(drawn.floor(p[0], hi, p[2]).unwrap_or(hi));
            }
            y = next;
        }
        deck
    }

    /// Whether the straight line a..b stays in the carved air (eyes to eyes:
    /// the caller adds eye height).
    pub fn clear_line(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        if self.file.crossings.iter().any(|s| s.blocks(a, b)) {
            return false;
        }
        let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
        let steps = (len / 0.5).ceil().max(1.0) as usize;
        (0..=steps).all(|i| {
            let t = i as f32 / steps as f32;
            self.open([
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]) > 0.05
        })
    }

    /// Where the warren's own lights go, by rule: torches on the tunnel walls
    /// every [`TORCH_EVERY_M`] (sides taking turns), braziers round each
    /// chamber, fires on the shaft ramp's landings (where side burrows
    /// open). Each spot is (point, the way it faces as a yaw, kind).
    pub fn light_spots(&self) -> Vec<LightSpot> {
        self.light_spots_filtered(None)
    }

    /// Like [`Self::light_spots`], but without the braziers of the chambers and the torches of
    /// the passages named in `skip` (a dark way, a room that a wonder lights).
    pub fn light_spots_without_braziers(
        &self,
        skip: &std::collections::BTreeSet<String>,
    ) -> Vec<LightSpot> {
        self.light_spots_filtered(Some(skip))
    }

    /// A spot on the rock wall for a fitting a player works by hand (a lever,
    /// a wheel): walk from `from` along the floor direction `dir` until the
    /// rock, then step back until the air is `clear` metres deep at the
    /// fitting's working `height` above the floor (`clear` < `height`). The
    /// fitting faces back along `-dir`; `gap` says how far the rock face is
    /// behind it, so a bracket can be built into the wall. `None` when no
    /// rock is met within `max` metres, or no dry floor stands there.
    pub fn wall_mount(
        &self,
        from: [f32; 3],
        [sx, sz]: [f32; 2],
        height: f32,
        clear: f32,
        max: f32,
    ) -> Option<WallMount> {
        let len = (sx * sx + sz * sz).sqrt();
        if len <= f32::EPSILON || clear <= 0.0 {
            return None;
        }
        let (sx, sz) = (sx / len, sz / len);
        // Heights count from the floor where the walk starts (the middle of a
        // passage), not the curve of the floor up into the wall.
        let floor_y = self.dry_floor_below([from[0], from[1] + height, from[2]], height + 1.0)?;
        let at = |r: f32, h: f32| [from[0] + sx * r, floor_y + h, from[2] + sz * r];
        let mut wall = None;
        let mut r = 0.0;
        while r <= max {
            if self.open(at(r, height)) <= 0.0 {
                wall = Some(r);
                break;
            }
            r += 0.1;
        }
        let wall = wall?;
        let mut r = wall;
        while r > 0.0 {
            r -= 0.05;
            let base = [from[0] + sx * r, floor_y, from[2] + sz * r];
            // `open` also counts the floor, so test only at working height
            // and a hand above it.
            let ok = [height, height + 0.4]
                .iter()
                .all(|&h| self.open([base[0], floor_y + h, base[2]]) >= clear);
            // A recess can be open at hand height while the rock below it
            // rises above the base. Pull the bracket forward to supported floor.
            if ok
                && self.open(at(r, 1.4)) > 0.2
                && self
                    .dry_floor_below(at(r, 1.6), 3.5)
                    .is_some_and(|y| (y - floor_y).abs() <= 0.45)
            {
                return Some(WallMount {
                    at: base,
                    gap: wall - r,
                    yaw_deg: flat::yaw_of([-sx, -sz]),
                });
            }
        }
        None
    }

    fn tunnel_torch(&self, c: [f32; 3], [sx, sz]: [f32; 2], width: f32) -> Option<LightSpot> {
        let probe = |r: f32| [c[0] + sx * r, c[1] + TORCH_HIGH_M, c[2] + sz * r];
        let mut r = 0.0;
        while r < width * 0.5 + 3.0 && self.open(probe(r)) > 0.25 {
            r += 0.2;
        }
        // No wall on this side (the passage opens into a chamber here): a
        // torch would stand alone in the open, so try the other side.
        if self.open(probe(r)) > 0.25 {
            return None;
        }
        // Try the wall first, then move in just enough to clear rough rock.
        // Leave the middle of the passage free and never anchor across a drop.
        for inset in [0.35, 0.65, 0.95] {
            if r - inset < width * 0.25 {
                break;
            }
            let at = probe(r - inset);
            let Some(floor_y) = self.dry_floor_below(at, TORCH_HIGH_M + 0.65) else {
                continue;
            };
            if (floor_y - c[1]).abs() <= 0.65 {
                return Some(LightSpot {
                    at,
                    floor_y,
                    yaw_deg: flat::yaw_of([-sx, -sz]),
                    kind: LightKind::Torch,
                    size: 1.0,
                });
            }
        }
        None
    }

    fn interior_pieces(&self) -> impl Iterator<Item = &PieceDef> {
        self.file.pieces.iter().filter(|piece| {
            !self.outdoors(&piece.id) && !self.breaks_out(&piece.id)
        })
    }

    fn light_spots_filtered(
        &self,
        skip: Option<&std::collections::BTreeSet<String>>,
    ) -> Vec<LightSpot> {
        let mut out = vec![];
        let seed = self.file.seed;
        for d in self.interior_pieces() {
            if skip.is_some_and(|s| s.contains(&d.id)) {
                continue;
            }
            match &d.kind {
                PieceKind::Tunnel {
                    points,
                    width_m,
                    widths,
                    ..
                } => {
                    let mut walked = 0.0f32;
                    let mut side = 1.0f32;
                    let mut next = TORCH_EVERY_M * 0.5;
                    for (i, w) in points.windows(2).enumerate() {
                        let (dx, dz) = (w[1][0] - w[0][0], w[1][2] - w[0][2]);
                        let len = dx.hypot(dz);
                        if len < 0.01 {
                            continue;
                        }
                        let (ux, uz) = (dx / len, dz / len);
                        while next <= walked + len {
                            let t = (next - walked) / len;
                            let c = lerp3(w[0], w[1], t);
                            let width = tunnel_profile(widths, *width_m, i, t);
                            // At a shaft or gallery the wall may belong to a lower floor.
                            // Try the opposite wall, then leave this interval unlit.
                            if let Some(spot) = [side, -side]
                                .into_iter()
                                .find_map(|s| self.tunnel_torch(c, [-uz * s, ux * s], width))
                            {
                                out.push(spot);
                            }
                            side = -side;
                            next += TORCH_EVERY_M;
                        }
                        walked += len;
                    }
                }
                PieceKind::Chamber {
                    at, size, yaw_deg, ..
                } => {
                    let n = if size[0].max(size[2]) > 12.0 { 4 } else { 2 };
                    for k in 0..n {
                        let a = (k as f32 + 0.5) / n as f32 * TAU
                            + (unit(hash3(seed, k as i64, (at[0] * 10.0) as i64)) - 0.5) * 0.6;
                        // (Round the chamber in its own, turned frame.)
                        let (dx, dz) = chamber_to_map(
                            *yaw_deg,
                            [a.sin() * size[0] * 0.62, a.cos() * size[2] * 0.62],
                        );
                        let q = [at[0] + dx, at[1] + 2.0, at[2] + dz];
                        if let Some(f) = self.dry_floor_below(q, 4.0) {
                            out.push(LightSpot {
                                floor_y: f,
                                at: [q[0], f, q[2]],
                                yaw_deg: flat::yaw_of([-dx, -dz]),
                                kind: LightKind::Brazier,
                                size: (size[0].max(size[2]) / BRAZIER_ROOM_M).clamp(1.0, 1.8),
                            });
                        }
                    }
                }
                PieceKind::Shaft {
                    at,
                    radius_m,
                    ramp_m,
                    ramp_from_y,
                    ramp_to_y,
                    turns,
                    start_deg,
                    ..
                } => {
                    let halves = (turns.abs() * 2.0).floor() as i32;
                    let drop = (ramp_from_y - ramp_to_y) / turns.abs();
                    for k in 0..=halves {
                        let f = k as f32 * 0.5;
                        let a = (start_deg + f * 360.0 * turns.signum() + 14.0).to_radians();
                        let r = radius_m - ramp_m * 0.3;
                        let q = [
                            at[0] + a.sin() * r,
                            ramp_from_y - (f + 14.0 / 360.0) * drop + 1.0,
                            at[2] + a.cos() * r,
                        ];
                        if let Some(fl) = self.dry_floor_below(q, 3.0) {
                            out.push(LightSpot {
                                floor_y: fl,
                                at: [q[0], fl, q[2]],
                                yaw_deg: 0.0,
                                kind: LightKind::Fire,
                                size: 1.0,
                            });
                        }
                    }
                }
                PieceKind::Cut { .. } => {}
            }
        }
        out
    }

    /// Where timber frames stand in the tunnels, by rule: one near each end
    /// and more about every [`FRAME_EVERY_M`] between, where both posts
    /// meet rock (not where a narrow tunnel runs on inside a wider one) and
    /// not at a gate's end.
    pub fn frame_spots(&self) -> Vec<FrameSpot> {
        let pieces: Vec<&PieceDef> = self.interior_pieces().collect();
        crate::spread::map(&pieces, |d| self.frames_of(d)).concat()
    }

    /// Those of one tunnel.
    fn frames_of(&self, d: &PieceDef) -> Vec<FrameSpot> {
        let mut out = vec![];
        let PieceKind::Tunnel {
            points,
            width_m,
            height_m,
            widths,
            heights,
            ..
        } = &d.kind
        else {
            return out;
        };
        // Masons' work carries itself: timbers belong to dug passages.
        if d.rock.as_ref().is_some_and(|r| r.kind == RockKind::Dressed) {
            return out;
        }
        for (c, ux, uz, i, t) in frame_stops(points) {
            let width_m = tunnel_profile(widths, *width_m, i, t);
            let height_m = tunnel_profile(heights, *height_m, i, t);
            let near_gate = self.file.gates.iter().any(|g| {
                [&g.outside, &g.inside].iter().any(|e| {
                    flat::dist(e.at, c) < FRAME_OFF_GATE_M && (e.at[1] - c[1]).abs() < 4.0
                })
            });
            if near_gate {
                continue;
            }
            // Both posts in rock a little outside the tunnel's width.
            let r = width_m * 0.5 + 0.6;
            let posts_in_rock = [-1.0f32, 1.0].iter().all(|side| {
                self.open([c[0] - uz * side * r, c[1] + 1.2, c[2] + ux * side * r]) <= 0.0
            });
            // Reject openings before the much costlier vertical search.
            if !posts_in_rock {
                continue;
            }
            if let Some(floor) = self.floor_below([c[0], c[1] + 1.5, c[2]], 4.0) {
                out.push(FrameSpot {
                    at: [c[0], floor, c[2]],
                    yaw_deg: flat::yaw_of([ux, uz]),
                    width_m,
                    height_m,
                });
            }
        }
        out
    }

    /// The place one arrives at (named on the minimap and charted): its
    /// yard and every piece of it, underground too.
    pub fn arrival_site(&self) -> crate::Site {
        let yard = self
            .town_entries()
            .first()
            .map_or(self.file.site.yard.at, |e| e.at);
        // A 2D site must not announce an entire underground district to
        // people crossing the hills above it. Actual wings use 3D queries.
        let points = if !self.approaches.is_empty() || !self.town_entries().is_empty() {
            self.discovery_pins().map(|m| [m.at[0], m.at[2]]).collect()
        } else {
            let mut points = vec![[yard[0], yard[2]]];
            for d in &self.file.pieces {
                match &d.kind {
                    PieceKind::Tunnel { points: p, .. } | PieceKind::Cut { points: p, .. } => {
                        points.extend(p.iter().map(|q| [q[0], q[2]]));
                    }
                    PieceKind::Chamber { at, .. } | PieceKind::Shaft { at, .. } => {
                        points.push([at[0], at[2]]);
                    }
                }
            }
            points
        };
        crate::Site {
            name: self.file.name.clone(),
            kind: crate::SiteKind::Spot,
            at: [yard[0], yard[2]],
            // The broad outdoor radius would announce the dungeon from
            // the next street. Limit town arrivals to the opening itself.
            radius_m: self
                .town_entries()
                .iter()
                .map(|e| 0.5 * e.width_m.min(e.depth_m))
                .fold(ARRIVAL_M, f32::min),
            points,
        }
    }

    /// The pillars of rock left standing in the chambers: centre on the
    /// floor and the radius they are drawn round (their faces reach out to
    /// [`PILLAR_REACH`] times it plus [`PILLAR_FLARE_M`] at the foot).
    pub fn pillars(&self) -> Vec<([f32; 3], f32)> {
        self.pieces
            .iter()
            .flat_map(|p| p.dig.pillars.iter().copied())
            .collect()
    }

    /// A spot on a chamber's floor, for its dressing: `at` in the chamber's
    /// own frame as fractions of its half width and half depth (-1..1; +z
    /// is the way its `yaw_deg` points). Gives the point on the floor and
    /// the chamber's yaw. An error names what is wrong (no such chamber, a
    /// spot in the rock).
    pub fn chamber_spot(&self, piece: &str, at: [f32; 2]) -> Result<([f32; 3], f32), String> {
        let d = (self.file.pieces.iter())
            .find(|d| d.id == piece)
            .ok_or_else(|| format!("{}: no piece {piece:?}", self.file.id))?;
        let PieceKind::Chamber {
            at: mid,
            size,
            yaw_deg,
            ..
        } = &d.kind
        else {
            return Err(format!("{}: {piece:?} is not a chamber", self.file.id));
        };
        let (dx, dz) = chamber_to_map(*yaw_deg, [at[0] * size[0], at[1] * size[2]]);
        let q = [mid[0] + dx, mid[1] + 2.0, mid[2] + dz];
        // Where the room's floor is rock, a ledge along its wall may lie over it.
        let ledges = d.form.iter().flat_map(|f| &f.ledges).map(|l| self.floor_below([q[0], q[1] + l.y_m, q[2]], 3.0));
        let floor = self.floor_below(q, 5.0).or_else(|| ledges.flatten().next()).ok_or_else(|| {
            format!(
                "{}: the spot {at:?} of {piece:?} is in the rock",
                self.file.id
            )
        })?;
        Ok(([q[0], floor, q[2]], *yaw_deg))
    }

    /// What is wrong with the file, given the land's height before the
    /// warren: rock cover over closed pieces, headroom, floor grades, gate
    /// ends in the air on a floor, wings naming real pieces.
    pub fn problems(&self, height: impl Fn(f32, f32) -> f32) -> Vec<String> {
        let mut out = vec![];
        // What a pit takes away covers nothing.
        let height = |x: f32, z: f32| {
            let land = height(x, z);
            self.file.pit.as_ref().map_or(land, |p| p.height(x, z, land))
        };
        // Under the sky a crossing carries as the land does.
        let deck = |x: f32, z: f32| {
            let over = |s: &Crossing| s.below([x, f32::MAX, z], f32::MIN);
            self.file.crossings.iter().filter_map(over).fold(height(x, z), f32::max)
        };
        let ids: Vec<&str> = self.file.pieces.iter().map(|p| p.id.as_str()).collect();
        for (d, pc) in self.file.pieces.iter().zip(&self.pieces) {
            let (open, exit) = (self.outdoors(&d.id), self.breaks_out(&d.id));
            match &d.kind {
                PieceKind::Tunnel { .. } if open => tunnel_problems(d, open, exit, &deck, &mut out),
                PieceKind::Tunnel { .. } => tunnel_problems(d, open, exit, &height, &mut out),
                PieceKind::Chamber {
                    at,
                    size,
                    yaw_deg,
                    lobes,
                    ..
                } if open => {
                    if size[1] < MIN_HEADROOM_M
                        || !lobes.is_empty()
                        || *yaw_deg != 0.
                        || [(0., 0.), (1., 0.), (-1., 0.), (0., 1.), (0., -1.)]
                            .iter()
                            .any(|(u, v)| {
                                (height(at[0] + u * size[0], at[2] + v * size[2]) - at[1]).abs()
                                    > 0.25
                            })
                    {
                        out.push(format!("{}: unsupported open court", d.id));
                    }
                }
                PieceKind::Chamber { .. } if pc.open_top => {}
                PieceKind::Chamber {
                    at,
                    size,
                    yaw_deg,
                    lobes,
                    ..
                } => {
                    let form = (&d.id[..], pc.form.plan);
                    chamber_problems(form, *at, *size, *yaw_deg, lobes, &height, &mut out)
                }
                PieceKind::Shaft {
                    at,
                    radius_m,
                    ramp_m,
                    ramp_from_y,
                    ramp_to_y,
                    turns,
                    ..
                } => {
                    let run = TAU * (radius_m - ramp_m * 0.5) * turns.abs();
                    let grade = (ramp_from_y - ramp_to_y) / run.max(0.01);
                    if grade > MAX_FLOOR_GRADE {
                        out.push(format!("{}: ramp grade {grade:.2}", d.id));
                    }
                    let top = height(at[0], at[2]);
                    if top < ramp_from_y + MIN_HEADROOM_M {
                        out.push(format!(
                            "{}: the ground ({top:.0}) is below the ramp's top",
                            d.id
                        ));
                    }
                }
                PieceKind::Cut { .. } => {}
            }
        }
        for g in &self.file.gates {
            for (name, end) in [("outside", g.outside), ("inside", g.inside)] {
                let [sin, cos] = flat::toward(end.yaw_deg);
                // A step in front of the opening, at chest height.
                let p = [
                    end.at[0] + sin * 1.5,
                    end.at[1] + 1.2,
                    end.at[2] + cos * 1.5,
                ];
                let ground = height(p[0], p[2]);
                let in_air = self.open(p) > 0.0 || p[1] > ground + 0.5;
                if !in_air {
                    out.push(format!("gate {} {name}: in front of it is rock", g.id));
                }
            }
        }
        // A bridge's ends stand on the ground (the land, or a carved floor),
        // with room to walk above them.
        for b in &self.file.bridges {
            let solid = |x: f32, y: f32, z: f32| y < height(x, z) && self.open([x, y, z]) <= 0.0;
            // The ground under the deck: the first rock below it, in the
            // land or on a carved floor.
            let top = b.from[1].max(b.to[1]) + 1.0;
            let ground = |x: f32, z: f32| {
                let mut y = top;
                while y > top - 8.0 && !solid(x, y, z) {
                    y -= 0.05;
                }
                y
            };
            if let Some(why) = crate::bridges::ends_grounded([b.from, b.to], b.width_m, &ground) {
                out.push(format!("bridge {}: {why}", b.id));
            }
            for (name, e) in [("from", b.from), ("to", b.to)] {
                if (1..8).any(|k| solid(e[0], e[1] + 0.3 * k as f32, e[2])) {
                    out.push(format!("bridge {} {name}: rock over its end", b.id));
                }
            }
            if b.width_m < 1.6 || b.sag_m < 0.0 || b.sag_m > b.length_m() * 0.1 {
                out.push(format!(
                    "bridge {}: {} m wide (at least 1.6), sag {} m (at most a tenth of its length)",
                    b.id, b.width_m, b.sag_m
                ));
            }
        }
        out.extend(self.pool_problems());
        for w in &self.file.wings {
            for id in &w.pieces {
                if !ids.contains(&id.as_str()) {
                    out.push(format!("wing {}: no piece {id}", w.name));
                }
            }
        }
        out
    }
}

const TAU: f32 = std::f32::consts::TAU;

/// The route must have either a covered roof, a clear exterior floor, or
/// a breach that starts under rock and emerges onto an open terrace.
fn tunnel_problems(
    d: &PieceDef,
    open: bool,
    exit: bool,
    height: &impl Fn(f32, f32) -> f32,
    out: &mut Vec<String>,
) {
    let PieceKind::Tunnel {
        points,
        width_m,
        height_m,
        daylight,
        widths,
        heights,
    } = &d.kind
    else {
        unreachable!()
    };
    let low = heights.iter().copied().fold(*height_m, f32::min);
    if low < MIN_HEADROOM_M {
        out.push(format!("{}: {low} m high, at least {MIN_HEADROOM_M}", d.id));
    }
    let narrow = widths.iter().copied().fold(*width_m, f32::min);
    if narrow < 4.0 {
        out.push(format!("{}: {narrow} m wide, at least 4", d.id));
    }
    let widest = |given: &[f32], base: f32| given.iter().all(|v| *v <= base + 1e-3);
    if !widest(widths, *width_m) || !widest(heights, *height_m) {
        out.push(format!(
            "{}: width_m and height_m must be the widest and highest",
            d.id
        ));
    }
    for w in points.windows(2) {
        let run = flat::dist(w[1], w[0]);
        let grade = (w[1][1] - w[0][1]).abs() / run.max(0.01);
        if grade > MAX_FLOOR_GRADE {
            out.push(format!("{}: floor grade {grade:.2} at {:?}", d.id, w[0]));
        }
    }
    let mut along = 0.0;
    for (i, w) in points.windows(2).enumerate() {
        let run = flat::dist(w[1], w[0]);
        for k in 0..=4 {
            let t = k as f32 / 4.0;
            // A daylight tunnel's first metres are cut into
            // the cliff foot, open to the sky.
            if *daylight && along + t * run < DAYLIGHT_M {
                continue;
            }
            let q = lerp3(w[0], w[1], t);
            let roof = q[1] + tunnel_profile(heights, *height_m, i, t);
            let ground = height(q[0], q[2]);
            if open || exit {
                if ground + 0.25 < q[1] || (open && ground > q[1] + 0.25) {
                    out.push(format!("{}: terrace at {ground} misses route {q:?}", d.id));
                    break;
                }
            } else if ground - roof < MIN_COVER_M {
                out.push(format!(
                    "{}: {:.1} m of rock over the roof at ({:.0}, {:.0}), at least {MIN_COVER_M}",
                    d.id,
                    ground - roof,
                    q[0],
                    q[2]
                ));
                break;
            }
        }
        along += run;
    }
}

/// A chamber's headroom and rock cover, for its main dome and each lobe.
fn chamber_problems(
    (id, plan): (&str, Plan),
    at: [f32; 3],
    size: [f32; 3],
    yaw_deg: f32,
    lobes: &[Lobe],
    height: &impl Fn(f32, f32) -> f32,
    out: &mut Vec<String>,
) {
    let domes = std::iter::once(([0.0, 0.0], size)).chain(lobes.iter().map(|l| (l.at, l.size)));
    for (mid, size) in domes {
        if size[1] < MIN_HEADROOM_M {
            out.push(format!("{id}: {} m high, at least {MIN_HEADROOM_M}", size[1]));
        }
        let (dx, dz) = chamber_to_map(yaw_deg, mid);
        // A square room's roof goes on into its corners.
        let far = plan.reach(size[0], size[2]) / size[0].max(size[2]) * 0.7;
        let ground = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
            .iter()
            .map(|(u, v)| height(at[0] + dx + u * size[0] * far, at[2] + dz + v * size[2] * far))
            .fold(f32::MAX, f32::min);
        if ground - (at[1] + size[1]) < MIN_COVER_M {
            out.push(format!(
                "{id}: {:.1} m of rock over the roof, at least {MIN_COVER_M}",
                ground - (at[1] + size[1])
            ));
        }
    }
}

/// A chamber's own (x, z) offset on the map (the other way round from
/// what `open_in` does to a point).
pub(crate) fn chamber_to_map(yaw_deg: f32, l: [f32; 2]) -> (f32, f32) {
    let [x, z] = Turn::deg(yaw_deg).to_world(l);
    (x, z)
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The form a room is built to: its own as it says, or the place's as far as
/// its size takes it.
fn form_of(d: &PieceDef, build: &Build) -> RoomForm {
    match (&d.form, &d.kind) {
        (Some(own), _) => own.clone(),
        (None, PieceKind::Chamber { size, .. }) => build.room.fitting(*size),
        (None, _) => build.room.clone(),
    }
}

/// The box a piece carves (with room for its noise) and whether it opens to the sky.
pub(crate) fn bounds(
    d: &PieceDef,
    build: &Build,
) -> Result<([f32; 3], [f32; 3], bool), String> {
    let form = form_of(d, build);
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    let mut grow = |p: [f32; 3], r: [f32; 3]| {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i] - r[i]);
            hi[i] = hi[i].max(p[i] + r[i]);
        }
    };
    let open_top = match &d.kind {
        PieceKind::Tunnel {
            points,
            width_m,
            height_m,
            widths,
            heights,
            ..
        } => {
            if points.len() < 2 {
                return Err("a tunnel needs two points".into());
            }
            for (given, name) in [(widths, "widths"), (heights, "heights")] {
                if !given.is_empty() && given.len() != points.len() {
                    return Err(format!(
                        "{} {name} for {} points",
                        given.len(),
                        points.len()
                    ));
                }
            }
            for p in points {
                grow(
                    [p[0], p[1] + height_m * 0.5, p[2]],
                    [
                        width_m * 0.5 + PAD_M,
                        height_m * 0.5 + PAD_M,
                        width_m * 0.5 + PAD_M,
                    ],
                );
            }
            false
        }
        PieceKind::Chamber {
            at,
            size,
            yaw_deg,
            lobes,
            ..
        } => {
            if let Some(why) = form.problem(*size) {
                return Err(why);
            }
            let sky = form.roof == Roof::Sky;
            // Up to well above any ground: the land caps it.
            let high = if sky { 800.0 } else { size[1] };
            let r = form.plan.reach(size[0], size[2]);
            // A long oval is boxed as narrow as it is, so that a neighbour beside it keeps its land.
            let [wide, long] = if form.plan == Plan::Oval {
                let ((ax, az), (bx, bz)) = (chamber_to_map(*yaw_deg, [size[0], 0.]), chamber_to_map(*yaw_deg, [0., size[2]]));
                [ax.hypot(bx), az.hypot(bz)] // seam-ok: the box round a turned ellipse
            } else {
                [r, r]
            };
            grow(
                [at[0], at[1] + high * 0.5, at[2]],
                [wide + PAD_M, high * 0.5 + PAD_M, long + PAD_M],
            );
            for l in lobes {
                let (dx, dz) = chamber_to_map(*yaw_deg, l.at);
                let r = form.plan.reach(l.size[0], l.size[2]) + PAD_M;
                grow(
                    [at[0] + dx, at[1] + l.size[1] * 0.5, at[2] + dz],
                    [r, l.size[1] * 0.5 + PAD_M, r],
                );
            }
            sky
        }
        PieceKind::Shaft { at, radius_m, .. } => {
            // Up to well above any ground: the land caps it.
            grow(
                [at[0], at[1] + 400.0, at[2]],
                [radius_m + PAD_M, 400.0 + PAD_M, radius_m + PAD_M],
            );
            true
        }
        PieceKind::Cut { points, width_m } => {
            if points.len() < 2 {
                return Err("a cut needs two points".into());
            }
            for p in points {
                grow(
                    [p[0], p[1] + 200.0, p[2]],
                    [width_m * 0.5 + PAD_M, 200.0 + PAD_M, width_m * 0.5 + PAD_M],
                );
            }
            true
        }
    };
    Ok((lo, hi, open_top))
}

/// What a gate's end does to the carved air at a point: inside the collar
/// (a slab [`GATE_COLLAR_M`] thick at the opening) the hole is exactly the
/// doorway's outline, less [`GATE_OVERLAP_M`] all round, so the rock covers
/// the opening's edge everywhere; for [`GATE_THROAT_M`] in front and behind,
/// the same outline is kept clear (no rough rock juts into the way).
enum Collar {
    Exact(f32),
    AtLeast(f32),
}

fn gate_collar(g: &Gate, end: &GateEnd, p: [f32; 3]) -> Option<Collar> {
    // Of the opening's own axes: across it, and out along its face.
    let [across, along] = flat::Frame::new(end.at, end.yaw_deg).to_own(p);
    if along.abs() > GATE_THROAT_M {
        return None;
    }
    let (a, b) = (
        g.width_m * 0.5 - GATE_OVERLAP_M,
        g.height_m * 0.5 - GATE_OVERLAP_M,
    );
    if across.abs() > a + 3.0 {
        return None;
    }
    let up = p[1] - end.at[1];
    if up < -3.0 || up > g.height_m + 3.0 {
        return None;
    }
    // The superellipse of the opening (Engine's doorway), centred where the
    // game puts it: half its height up, less the sill it is sunk by.
    let mid = g.height_m * 0.5 - GATE_SUNK_M;
    let f = (across.abs() / a).powf(DOOR_SQUARENESS) + ((up - mid).abs() / b).powf(DOOR_SQUARENESS);
    let inside = (1.0 - f.powf(1.0 / DOOR_SQUARENESS)) * a.min(b);
    // The floor runs level through it at the sill.
    let o = inside.min(up);
    Some(if along.abs() <= GATE_COLLAR_M * 0.5 {
        Collar::Exact(o)
    } else {
        Collar::AtLeast(o)
    })
}

/// How many lattice cells of [`noise3`] a thread keeps.
const CELLS: usize = 256;

/// A lattice cell of [`noise3`]: its seed, its place, its corners' values.
type Cell3 = (u64, [i64; 3], [f32; 8]);

thread_local! {
    /// (No point lies in the cell the empty slots name.)
    static KEPT3: [Cell<Cell3>; CELLS] =
        const { [const { Cell::new((0, [i64::MIN; 3], [0.0; 8])) }; CELLS] };
}

/// The values at a lattice cell's corners, x fastest, then y, then z. A dug
/// wall asks a dozen noises at every point, most of them metres wide, and
/// the points come in columns and rows: nearly every one falls into a cell
/// that was asked for just before.
fn cell3(seed: u64, at: [i64; 3]) -> [f32; 8] {
    let [ix, iy, iz] = at;
    let mix = seed
        .wrapping_add(ix as u64)
        .wrapping_add((iy as u64).wrapping_mul(0x9e37_79b9))
        .wrapping_add((iz as u64).wrapping_mul(0x85eb_ca6b))
        .wrapping_mul(0x9e37_79b9_7f4a_7c15);
    KEPT3.with(|kept| {
        let slot = &kept[(mix >> 56) as usize % CELLS];
        let known = slot.get();
        if known.0 == seed && known.1 == at {
            return known.2;
        }
        let h = |a: i64, b: i64, c: i64| {
            unit(hash3(
                seed ^ (c as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15),
                a,
                b,
            )) * 2.0
                - 1.0
        };
        let corners = std::array::from_fn(|i| {
            let i = i as i64;
            h(ix + (i & 1), iy + (i >> 1 & 1), iz + (i >> 2))
        });
        slot.set((seed, at, corners));
        corners
    })
}

/// Value noise in 3D, about -1..1.
fn noise3(seed: u64, x: f32, y: f32, z: f32) -> f32 {
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
    let (dx, dy, dz) = (x - fx, y - fy, z - fz);
    let (u, v, w) = (s_curve(dx), s_curve(dy), s_curve(dz));
    let c = cell3(seed, [fx as i64, fy as i64, fz as i64]);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let (x00, x10) = (l(c[0], c[1], u), l(c[2], c[3], u));
    let (x01, x11) = (l(c[4], c[5], u), l(c[6], c[7], u));
    l(l(x00, x10, v), l(x01, x11, v), w)
}

/// Rough limestone: big lumps, strata (flatter in y), fine grain (metres).
fn rough(seed: u64, p: [f32; 3]) -> f32 {
    let big = noise3(seed, p[0] * 0.13, p[1] * 0.13, p[2] * 0.13);
    let strata = noise3(seed ^ 0x51, p[0] * 0.05, p[1] * 0.7, p[2] * 0.05);
    let fine = noise3(seed ^ 0x77, p[0] * 0.6, p[1] * 0.6, p[2] * 0.6);
    WALL_ROUGH_M * (0.6 * big + 0.3 * strata + 0.12 * fine)
}

/// How far inside a chamber's domes the point is (its own frame `l`, `v`
/// over the floor): a dome whose roof height falls off towards the walls,
/// the walls fairly straight for the lowest third, the outline bulging and
/// baying where the diggers followed the rock; lobes run in with a rounded
/// join.
fn chamber_room(
    l: [f32; 2],
    v: f32,
    at: [f32; 3],
    size: &[f32; 3],
    lobes: &[Lobe],
    seed: u64,
) -> f32 {
    let dome = |lx: f32, lz: f32, size: &[f32; 3], key: f32| {
        let q = ((lx / size[0]).powi(2) + (lz / size[2]).powi(2)).sqrt();
        let dir = [lx / (q * size[0]).max(0.01), lz / (q * size[2]).max(0.01)];
        let q = q / (1.0 + noise3(seed ^ 0x130, dir[0] * 1.3 + key, 0.0, dir[1] * 1.3) * 0.16);
        let roof = size[1] * (1.0 - q.powf(3.0)).max(0.0).powf(0.42);
        let wall_in = (1.0 - q) * size[0].min(size[2]);
        (roof - v).min(wall_in)
    };
    let mut room = dome(l[0], l[1], size, at[0] * 0.01);
    for (k, lobe) in lobes.iter().enumerate() {
        // Far outside the lobe its dome cannot reach the join (the bulge
        // widens it by less than 1/0.8): skip the noise there.
        let (ox, oz) = (l[0] - lobe.at[0], l[1] - lobe.at[1]);
        let q = ((ox / lobe.size[0]).powi(2) + (oz / lobe.size[2]).powi(2)).sqrt();
        if (1.0 - q * 0.8) * lobe.size[0].min(lobe.size[2]) < room - LOBE_JOIN_M {
            continue;
        }
        let key = at[0] * 0.01 + 3.7 * (k + 1) as f32;
        room = smax(room, dome(ox, oz, &lobe.size, key), LOBE_JOIN_M);
    }
    room
}

/// How far inside one piece's air `p` is (metres; negative outside).
fn open_in(pc: &Piece, p: [f32; 3], seed: u64) -> f32 {
    let dig = &pc.dig;
    match &pc.kind {
        PieceKind::Tunnel {
            points,
            width_m,
            height_m,
            widths,
            heights,
            ..
        } => {
            // The nearest segment in plan, the floor height there, the
            // side the point is on and how far along the tunnel it is.
            let (mut best, mut walked) = ((f32::MAX, 0.0f32, 0.0f32, 0.0f32), 0.0f32);
            let mut at = (0usize, 0.0f32);
            for (i, w) in points.windows(2).enumerate() {
                let (d, t) = flat::to_line(p, w[0], w[1]);
                let (dx, dz) = (w[1][0] - w[0][0], w[1][2] - w[0][2]);
                let len = dx.hypot(dz);
                if d < best.0 {
                    let side = (dx * (p[2] - w[0][2]) - dz * (p[0] - w[0][0])).signum();
                    best = (d, w[0][1] + (w[1][1] - w[0][1]) * t, side, walked + t * len);
                    at = (i, t);
                }
                walked += len;
            }
            let (d, floor, side, s) = best;
            let width_m = tunnel_profile(widths, *width_m, at.0, at.1);
            let height_m = tunnel_profile(heights, *height_m, at.0, at.1);
            // Dug by hand: the line wanders, the width and height swell and
            // pinch (not at the ends, where it meets the next piece, nor at
            // its timber frames).
            let ends = smoothstep(0.0, 4.0, s) * smoothstep(0.0, 4.0, walked - s);
            let shore = dig
                .shores
                .iter()
                .map(|q| smoothstep(0.8, 3.0, flat::dist(p, q)))
                .fold(1.0, f32::min);
            // (Built to a line, it does not.)
            let built = pc.way.section != Section::Vault || dig.cut_in.kind == RockKind::Dressed;
            let free = if built { 0.0 } else { ends * shore };
            let half = width_m * 0.5;
            let room = (half - LANE_HALF_M).max(0.0);
            let wander =
                noise3(seed ^ 0x120, s * 0.07, 0.0, 0.0) * (half * 0.15).min(room * 0.3) * free;
            let u = (d * side - wander).abs();
            let swell = 1.0 + (noise3(seed ^ 0x121, s * 0.12, 0.0, 0.0) * 0.16).max(-0.05) * free;
            let tall = 1.0 + noise3(seed ^ 0x122, s * 0.1, 0.0, 0.0) * 0.1 * free;
            let v = p[1] - floor;
            let (half, high) = (half * swell, height_m * tall);
            if built {
                return built_way(pc.way, [u, v], half, high, seed, p, dig);
            }
            vault(u, v, half, high, seed, p, dig)
        }
        PieceKind::Chamber {
            at,
            size,
            yaw_deg,
            lobes,
            ..
        } => {
            let [sin, cos] = flat::toward(*yaw_deg);
            let (dx, dz) = (p[0] - at[0], p[2] - at[2]);
            // Into the chamber's own frame.
            let lx = dx * cos - dz * sin;
            let lz = dx * sin + dz * cos;
            let v = p[1] - at[1];
            if pc.form.built() {
                return built_room(pc, [lx, lz], v, *size, lobes, seed, p);
            }
            let q_plan = ((lx / size[0]).powi(2) + (lz / size[2]).powi(2)).sqrt();
            let small = size[0].min(size[2]);
            let floor_n = noise3(seed ^ 0x13, p[0] * 0.3, 0.0, p[2] * 0.3) * FLOOR_ROUGH_M;
            let above = v - floor_n;
            let room = chamber_room([lx, lz], v, *at, size, lobes, seed);
            let o = above.min(room);
            let mut o = o
                + dug(&dig.rock, p, o, above, dig)
                + 0.3 * dig.cut_in.roughness() * rough(seed, p) * smoothstep(0.0, 1.5, above);
            // The furnished floor: within CORE_Q of the planned outline the
            // floor stays clear up to CORE_H_M, so the bays and hard lumps
            // never take a place the dressing stands on.
            let core = (CORE_Q - q_plan) * small.min(6.0) * 0.5;
            let core = core.min(CORE_H_M - v).min(above);
            o = smax(o, core, 0.6);
            left_standing(dig, p, o, above, seed)
        }
        PieceKind::Shaft {
            at,
            radius_m,
            ramp_m,
            ramp_from_y,
            ramp_to_y,
            turns,
            start_deg,
            ramp_thick_m,
        } => {
            let (dx, dz) = (p[0] - at[0], p[2] - at[2]);
            let r = dx.hypot(dz);
            let above = p[1] - at[1];
            let wall = (radius_m - r).min(above);
            let mut o = wall
                + dug(&dig.rock, p, wall, above, dig)
                + 0.4 * rough(seed, p) * smoothstep(0.0, 1.5, above);
            // The ramp: a shelf along the wall, solid below its walking face.
            let inner = radius_m - ramp_m;
            if r > inner - 0.5 && *turns != 0.0 {
                // Angle round from the start, in the ramp's direction.
                let a = flat::yaw_of([dx, dz]);
                let dir = turns.signum();
                let mut from_start = ((a - start_deg) * dir).rem_euclid(360.0) / 360.0;
                let drop_per_turn = (ramp_from_y - ramp_to_y) / turns.abs();
                // Each turn of the ramp passing this angle.
                let mut best = f32::MAX;
                while from_start <= turns.abs() + 1e-3 {
                    let face = ramp_from_y - from_start * drop_per_turn;
                    // Inside the shelf: below its face, above its underside.
                    let inside = (face - p[1])
                        .min(p[1] - (face - ramp_thick_m))
                        .min(r - inner);
                    best = best.min(-inside);
                    from_start += 1.0;
                }
                o = o.min(best.max(-ramp_thick_m));
                let _ = best;
            }
            o
        }
        PieceKind::Cut { points, width_m } => {
            let mut best = (f32::MAX, 0.0f32);
            for w in points.windows(2) {
                let (d, t) = flat::to_line(p, w[0], w[1]);
                if d < best.0 {
                    best = (d, w[0][1] + (w[1][1] - w[0][1]) * t);
                }
            }
            let (u, floor) = best;
            let above = p[1] - floor;
            // Walls flaring a little towards the top.
            let half = width_m * 0.5 + above.max(0.0) * 0.05;
            let o = (half - u).min(above);
            o + dug(&dig.rock, p, o, above, dig)
                + 0.4 * rough(seed ^ 0x3c, p) * smoothstep(0.0, 1.5, above)
        }
    }
}

/// Pillars of rock too hard to dig, floor to roof, flaring at the foot.
/// Their faces are the same bedded, jointed rock as the walls.
fn left_standing(dig: &Dig, p: [f32; 3], mut o: f32, above: f32, seed: u64) -> f32 {
    for (c, r) in &dig.pillars {
        let (dx, dz) = (p[0] - c[0], p[2] - c[2]);
        let a = dz.atan2(dx);
        let rr = r
            * (1.0
                + (PILLAR_REACH - 1.0)
                    * noise3(
                        seed ^ 0x131,
                        a.cos() * 1.2 + c[0],
                        p[1] * 0.12,
                        a.sin() * 1.2,
                    ))
            + (1.6 - above).max(0.0) * (PILLAR_FLARE_M / 1.6);
        let face = dx.hypot(dz) - rr;
        o = o.min(face + dug(&dig.pillar_rock, p, face.max(0.0), above, dig).max(-0.4));
    }
    o
}

/// Where a tunnel's timber frames may stand: one near each end and more
/// about every [`FRAME_EVERY_M`] between. Each: the point on its floor line
/// and the way the tunnel runs there (x, z).
fn frame_stops(points: &[[f32; 3]]) -> Vec<([f32; 3], f32, f32, usize, f32)> {
    let lens: Vec<f32> = points.windows(2).map(|w| flat::dist(w[1], w[0])).collect();
    let total: f32 = lens.iter().sum();
    let span = total - 2.0 * FRAME_FROM_END_M;
    let stops: Vec<f32> = if span < 2.0 {
        vec![total * 0.5]
    } else {
        let n = (span / FRAME_EVERY_M).round().max(1.0) as usize;
        (0..=n)
            .map(|i| FRAME_FROM_END_M + span * i as f32 / n as f32)
            .collect()
    };
    let mut out = vec![];
    for s in stops {
        let mut walked = 0.0f32;
        for (i, (w, len)) in points.windows(2).zip(&lens).enumerate() {
            if *len > 0.01 && s <= walked + len + 1e-3 {
                let t = ((s - walked) / len).clamp(0.0, 1.0);
                let c = lerp3(w[0], w[1], t);
                out.push((
                    c,
                    (w[1][0] - w[0][0]) / len,
                    (w[1][2] - w[0][2]) / len,
                    i,
                    t,
                ));
                break;
            }
            walked += len;
        }
    }
    out
}

/// The furthest the rock juts into a piece (metres): a share of its half
/// width, between these.
const JUT_SHARE: f32 = 0.24;
/// Half the lane every way keeps clear of jutting rock (metres).
pub const LANE_HALF_M: f32 = 1.5;
const JUT_MAX_M: f32 = 1.4;
/// The furthest a soft bed or a plucked block reaches back into the rock.
const RECESS_MAX_M: f32 = 1.9;
/// Within this share of a chamber's planned outline its floor stays clear.
const CORE_Q: f32 = 0.8;
/// ... up to this height above the floor.
const CORE_H_M: f32 = 3.0;

/// How round the join of a chamber's lobes is (metres).
const LOBE_JOIN_M: f32 = 2.0;

/// Smooth maximum (the round join of two carved spaces).
fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (a - b) / k).clamp(0.0, 1.0);
    b + (a - b) * h + k * h * (1.0 - h)
}

/// A pillar's face reaches out to this times its radius ...
pub const PILLAR_REACH: f32 = 1.35;
/// ... plus this at its flared foot.
pub const PILLAR_FLARE_M: f32 = 1.12;

/// A big chamber (smaller half size at least this) keeps pillars of hard rock.
const PILLAR_ROOM_M: f32 = 9.0;

/// The digging facts of one piece (see [`Dig`]).
fn dig_for(
    k: &PieceKind,
    form: &RoomForm,
    seed: u64,
    id: &str,
    ends: &[[f32; 3]],
) -> Dig {
    let key = id.bytes().fold(seed, |h, b| hash3(h, b as i64, 7));
    match k {
        PieceKind::Tunnel {
            points,
            width_m,
            widths,
            ..
        } => Dig {
            max_in: ((widths.iter().copied().fold(*width_m, f32::min) * 0.5 - LANE_HALF_M) * 0.45)
                .clamp(0.25, JUT_MAX_M),
            shores: frame_stops(points).into_iter().map(|s| s.0).collect(),
            pillars: vec![],
            ..Dig::default()
        },
        PieceKind::Chamber {
            at,
            size,
            yaw_deg,
            pillars: given,
            ..
        } => {
            let small = size[0].min(size[2]);
            let mut pillars = vec![];
            let mut taken: Vec<f32> = vec![];
            if let Some(given) = given {
                for g in given {
                    let (dx, dz) = chamber_to_map(*yaw_deg, [g[0] * size[0], g[1] * size[2]]);
                    pillars.push(([at[0] + dx, at[1], at[2] + dz], g[2]));
                }
            } else if small >= PILLAR_ROOM_M && !form.built() {
                // The ways in, as angles in the chamber's own frame.
                let way_ends: Vec<[f32; 3]> = ends
                    .iter()
                    .filter(|e| {
                        let (dx, dz) = (e[0] - at[0], e[2] - at[2]);
                        dx.hypot(dz) < size[0].max(size[2]) * 1.4 && (e[1] - at[1]).abs() < size[1]
                    })
                    .copied()
                    .collect();
                let ways: Vec<f32> = ends
                    .iter()
                    .filter_map(|e| {
                        let (dx, dz) = (e[0] - at[0], e[2] - at[2]);
                        let [sin, cos] = flat::toward(*yaw_deg);
                        let lx = dx * cos - dz * sin;
                        let lz = dx * sin + dz * cos;
                        let q = ((lx / size[0]).powi(2) + (lz / size[2]).powi(2)).sqrt();
                        (q < 1.4 && (e[1] - at[1]).abs() < size[1]).then(|| lx.atan2(lz))
                    })
                    .collect();
                let n = if small >= 14.0 { 3 } else { 2 };
                for i in 0..n * 4 {
                    if pillars.len() >= n {
                        break;
                    }
                    let h = hash3(key, i as i64, 11);
                    let a = unit(h) * TAU;
                    let clear = ways.iter().all(|w| {
                        let d = (a - w).rem_euclid(TAU);
                        d.min(TAU - d) > 0.75
                    }) && taken.iter().all(|pa| {
                        let d = (a - pa).rem_euclid(TAU);
                        d.min(TAU - d) > 1.0
                    });
                    if !clear {
                        continue;
                    }
                    let r = 0.58 + 0.14 * unit(hash3(key, i as i64, 12));
                    let (dx, dz) =
                        chamber_to_map(*yaw_deg, [a.sin() * size[0] * r, a.cos() * size[2] * r]);
                    let radius = (small * 0.16).clamp(1.6, 2.6)
                        * (0.8 + 0.4 * unit(hash3(key, i as i64, 13)));
                    let c = [at[0] + dx, at[1], at[2] + dz];
                    // Well clear of the walk from every way in to the middle.
                    let off_ways = way_ends.iter().all(|e| {
                        flat::to_line(c, e, at).0
                            > radius * 1.5 + LANE_HALF_M + 1.0
                    });
                    if !off_ways {
                        continue;
                    }
                    pillars.push((c, radius));
                    taken.push(a);
                }
            }
            Dig {
                max_in: (small * JUT_SHARE).clamp(0.3, JUT_MAX_M),
                shores: vec![],
                pillars,
                ..Dig::default()
            }
        }
        PieceKind::Shaft { ramp_m, .. } => Dig {
            max_in: (ramp_m * 0.12).clamp(0.3, 0.8),
            shores: vec![],
            pillars: vec![],
            ..Dig::default()
        },
        PieceKind::Cut { width_m, .. } => Dig {
            max_in: (width_m * 0.5 * JUT_SHARE).clamp(0.3, JUT_MAX_M),
            shores: vec![],
            pillars: vec![],
            ..Dig::default()
        },
    }
}

/// How the diggers met the rock near a wall (metres to add to the open
/// distance `o`; `above` is the height over the floor): they followed soft
/// beds and open joints and left hard beds, hard blocks and lumps standing.
/// Soft beds give ledges and undercuts along the walls and slab steps in
/// the roof, joints give straight clefts and blocky facets, lumps stay as
/// bulges. Only near the walls; never on the floor; never more than
/// `max_in` into the piece; not where timber shores the wall.
fn dug(rock: &Rock, p: [f32; 3], o: f32, above: f32, dig: &Dig) -> f32 {
    let seed = rock.seed;
    let band = 1.0 - smoothstep(1.4, 3.4, o);
    if band <= 0.0 {
        return 0.0;
    }
    // Recesses may reach the floor; jutting rock only higher up, so the
    // floor along a wall stays as wide as it was cut.
    let (out_fade, in_fade) = (smoothstep(-0.2, 0.8, above), smoothstep(0.6, 2.2, above));
    let shore = dig
        .shores
        .iter()
        .map(|s| smoothstep(0.7, 2.2, flat::dist(p, s)))
        .fold(1.0, f32::min);
    let k = band * shore;
    if k <= 0.0 {
        return 0.0;
    }
    let faded = |d: f32| {
        let d = d * k * if d > 0.0 { out_fade } else { in_fade };
        d.clamp(-dig.max_in, RECESS_MAX_M)
    };
    let RockForm {
        kind,
        bed_m,
        joint_m,
        jut,
        ..
    } = dig.cut_in;
    if kind != RockKind::Bedded {
        return faded(dig.cut_in.breaks(seed, p));
    }
    // Beds: gently warped, each with its own hardness (varying along strike).
    let warp = noise3(seed ^ 0x101, p[0] * 0.015, 0.0, p[2] * 0.015) * 3.0
        + noise3(seed ^ 0x102, p[0] * 0.07, 0.0, p[2] * 0.07) * 0.5;
    let yb = (p[1] + warp) / bed_m;
    let bed_i = yb.floor();
    let f = yb - bed_i;
    let hard = (unit(hash3(seed ^ 0x103, bed_i as i64, 1))
        + 0.4 * noise3(seed ^ 0x104, p[0] * 0.06, bed_i * 0.37, p[2] * 0.06))
    .clamp(0.0, 1.0);
    let parting = 1.0 - smoothstep(0.0, 0.09, f.min(1.0 - f));
    let bed = (0.5 - hard) * 2.0 + 0.35 * parting;
    // Two sets of upright joints; each block between them its own height.
    let mut cells = [0i64; 2];
    let mut joints = 0.0;
    for (j, (cos, sin)) in rock.joints.into_iter().enumerate() {
        let s = p[0] * cos
            + p[2] * sin
            + noise3(
                seed ^ (0x106 + j as u64),
                p[0] * 0.05,
                p[1] * 0.02,
                p[2] * 0.05,
            ) * 1.6;
        let c = (s / joint_m).floor();
        let g = s / joint_m - c;
        cells[j] = c as i64;
        let open = unit(hash3(
            seed ^ (0x108 + j as u64),
            c as i64,
            bed_i as i64 >> 1,
        ));
        if open > 0.45 {
            joints += (1.0 - smoothstep(0.0, 0.07, g.min(1.0 - g))) * (open - 0.45) * 2.4;
        }
    }
    let block = unit(hash3(
        hash3(seed ^ 0x10a, cells[0], cells[1]),
        bed_i as i64,
        3,
    )) - 0.5;
    // Lumps of rock too hard to dig.
    let lump = smoothstep(
        0.25,
        0.6,
        noise3(seed ^ 0x10b, p[0] * 0.08, p[1] * 0.08, p[2] * 0.08),
    );
    let fine = noise3(seed ^ 0x77, p[0] * 0.7, p[1] * 0.7, p[2] * 0.7) * 0.18;
    let d = 0.75 * bed + 1.5 * block + joints - 1.6 * lump + fine;
    faded(d * jut)
}

/// How far inside a room cut to a shape the point is: `l` in its own frame,
/// `v` over its floor. Its lobes are bays of the same form.
fn built_room(
    pc: &Piece,
    l: [f32; 2],
    v: f32,
    size: [f32; 3],
    lobes: &[Lobe],
    seed: u64,
    p: [f32; 3],
) -> f32 {
    let dig = &pc.dig;
    let swell = if pc.form.even { 0.0 } else { noise3(seed ^ 0x13, p[0] * 0.3, 0.0, p[2] * 0.3) * FLOOR_ROUGH_M };
    let v = v - swell;
    let (mut air, mut above) = pc.form.air(l, v, size);
    for bay in lobes {
        let own = [l[0] - bay.at[0], l[1] - bay.at[1]];
        // One bay is built like its room; a row of them was dug where a seam
        // ran, and is rounded.
        let form = RoomForm {
            aisles: None,
            ledges: vec![],
            ribs: 0,
            ..if lobes.len() > 1 { RoomForm { plan: Plan::Oval, ..Default::default() } } else { pc.form.clone() }
        };
        let (more, over) = form.air(own, v, bay.size);
        if more > air {
            (air, above) = (more, over);
        }
    }
    let mut o = air
        + dug(&dig.rock, p, air, above, dig)
        + 0.3 * dig.cut_in.roughness() * rough(seed, p) * smoothstep(0.0, 1.5, above);
    // Pillars left standing: square where the walls are dressed.
    for (c, r) in &dig.pillars {
        let (dx, dz) = (p[0] - c[0], p[2] - c[2]);
        let off = if dig.cut_in.kind == RockKind::Dressed {
            let PieceKind::Chamber { yaw_deg, .. } = &pc.kind else {
                unreachable!("only chambers have pillars")
            };
            let [sin, cos] = flat::toward(*yaw_deg);
            (dx * cos - dz * sin).abs().max((dx * sin + dz * cos).abs())
        } else {
            // seam-ok: the distance is wanted beside the square one above
            dx.hypot(dz)
        };
        o = o.min(off - r - (1.2 - above).max(0.0) * 0.35);
    }
    o
}

/// How far inside a passage of a shape of its own the point is.
fn built_way(
    way: WayForm,
    [u, v]: [f32; 2],
    half: f32,
    height: f32,
    seed: u64,
    p: [f32; 3],
    dig: &Dig,
) -> f32 {
    let above = v - noise3(seed ^ 0x13, p[0] * 0.3, 0.0, p[2] * 0.3) * FLOOR_ROUGH_M;
    let o = way.air(u, above, half, height);
    let rough = 0.3 * dig.cut_in.roughness() * rough(seed, p) * smoothstep(0.0, 1.5, above);
    let lane = (LANE_HALF_M.min(half) - u).min(CORE_H_M - v).min(above);
    (o + rough + dug(&dig.rock, p, o, above, dig)).max(lane)
}

/// Inside a tunnel's cross-section: `u` across from the middle, `v` up from
/// the floor; a flat floor, straight lower walls and a rounded roof.
fn vault(u: f32, v: f32, half: f32, height: f32, seed: u64, p: [f32; 3], dig: &Dig) -> f32 {
    let floor_n = noise3(seed ^ 0x13, p[0] * 0.3, 0.0, p[2] * 0.3) * FLOOR_ROUGH_M;
    let above = v - floor_n;
    let wall_h = height * 0.45;
    let side = half - u;
    let roof = if v < wall_h {
        side
    } else {
        // An ellipse from the top of the walls to the crown.
        let ry = height - wall_h;
        let e = ((u / half).powi(2) + ((v - wall_h) / ry).powi(2)).sqrt();
        (1.0 - e) * half.min(ry)
    };
    let o = above.min(roof)
        + 0.3 * dig.cut_in.roughness() * rough(seed, p) * smoothstep(0.0, 1.5, above);
    // Wall noise can leave a floating shelf above a perfectly good ramp.
    // Keep the walking lane open down to its own uneven floor.
    let lane = (LANE_HALF_M.min(half) - u).min(CORE_H_M - v).min(above);
    (o + dug(&dig.rock, p, o, v, dig)).max(lane)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tunnel() -> Warren {
        let file: WarrenFile = serde_json::from_value(serde_json::json!({
            "id": "t", "name": "T", "place": "t", "seed": 7,
            "site": {
                "gorge": { "from": [0, 0, -100], "to": [0, 0, -60], "width_m": [10, 20], "wall_steep": 2.5 },
                "yard": { "at": [0, 0, -60], "radius_m": 15, "wall_steep": 2.5 }
            },
            "pieces": [
                { "id": "a", "kind": "tunnel", "points": [[0, -30, 0], [0, -30, 40]], "width_m": 6, "height_m": 5 },
                { "id": "s", "kind": "shaft", "at": [0, -60, 60], "radius_m": 12, "ramp_m": 5,
                  "ramp_from_y": -32, "ramp_to_y": -58, "turns": 1.5, "start_deg": 180, "ramp_thick_m": 1.5 }
            ]
        }))
        .unwrap();
        Warren::new(file).unwrap()
    }

    /// A kept cell answers for its own seed and place only: the noise is the
    /// same whatever was asked before.
    #[test]
    fn a_kept_cell_of_noise_changes_no_answer() {
        let points: Vec<(u64, [f32; 3])> = (0..3000)
            .map(|i| {
                let h = |k| unit(hash3(9, i, k)) * 24.0 - 12.0;
                (0x100 + (i % 7) as u64, [h(1), h(2), h(3)])
            })
            .collect();
        let ask = |&(seed, [x, y, z]): &(u64, [f32; 3])| noise3(seed, x, y, z).to_bits();
        let one_after_another: Vec<u32> = points.iter().map(ask).collect();
        // Each on a thread of its own memory: nothing kept.
        for (at, known) in points.iter().zip(&one_after_another).step_by(100) {
            let fresh = std::thread::scope(|s| s.spawn(|| ask(at)).join().unwrap());
            assert_eq!(fresh, *known, "{at:?}");
        }
        let again: Vec<u32> = points.iter().rev().map(ask).collect();
        assert!(again.iter().rev().eq(&one_after_another));
    }

    /// A room with a pool in its middle and a smaller one beside it behind
    /// rock, both floors under the pool's level.
    fn pool_rooms() -> Warren {
        let file: WarrenFile = serde_json::from_value(serde_json::json!({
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
        Warren::new(file).unwrap()
    }

    /// A place built to forms of its own: the hall is square, one passage and
    /// one room differ, each can be walked, and a room has its own stone.
    #[test]
    fn a_place_is_built_to_its_forms_and_can_be_walked() {
        let file: WarrenFile = serde_json::from_value(serde_json::json!({
            "id": "t", "name": "T", "place": "x", "seed": 5, "lining": "brick",
            "site": {
                "gorge": { "from": [0, 0, -100], "to": [0, 0, -60], "width_m": [10, 20], "wall_steep": 2.5 },
                "yard": { "at": [0, 0, -60], "radius_m": 15, "wall_steep": 2.5 }
            },
            "build": {
                "room": { "plan": "box", "roof": "barrel" },
                "way": { "section": "square" },
                "rock": { "kind": "dressed", "wear": 0 }
            },
            "pieces": [
                { "id": "hall", "kind": "chamber", "at": [0, 0, 0], "size": [9, 9, 14], "yaw_deg": 90,
                  "pillars": [[0.5, 0.5, 1.5]] },
                { "id": "way", "kind": "tunnel", "points": [[0, 0, 0], [40, 0, 0]],
                  "width_m": 5, "height_m": 4.6 },
                { "id": "well", "kind": "chamber", "at": [40, 0, 0], "size": [8, 12, 8], "pillars": [],
                  "form": { "plan": "octagon", "roof": "sky" }, "lining": "tile" }
            ]
        }))
        .unwrap();
        let w = Warren::new(file).unwrap();
        // The hall runs along x (yaw 90): its corner is open, past it is rock.
        assert!(w.open([12.5, 2.0, 7.5]) > 0.5 && w.open([12.5, 2.0, 10.0]) < 0.0);
        assert!(w.open([7.0, 2.0, -4.5]).min(w.open([7.0, 2.0, 4.5])) < 0.0, "a pillar");
        // Square to the top of the passage, the well open far up.
        assert!(w.open([26.0, 4.0, 2.0]) > 0.0 && w.open([26.0, 5.2, 0.0]) < 0.0);
        assert!(w.open([40.0, 90.0, 0.0]) > 0.0);
        for x in -10..45 {
            let floor = w.floor_below([x as f32, 1.5, 0.0], 3.0).expect("a floor all the way");
            assert!(floor.abs() < 0.5 && w.open([x as f32, floor + 2.0, 0.0]) > 0.5, "at {x}");
        }
        let named = w.linings();
        assert_eq!(named.iter().map(|l| l.0).collect::<Vec<_>>(), ["brick", "tile"]);
        assert!(named[1].1[0] > 25.0 && named[1].2[1] < 20.0);
    }

    /// A pool fills its hollow to the walls, not a circle of its radius
    /// (which ended in the air over a dry floor under its surface), and a
    /// hollow behind dry rock stays dry. Everyone reads the same water.
    #[test]
    fn a_pool_fills_its_hollow_to_the_walls() {
        let w = pool_rooms();
        let flood = w.flood(0);
        assert!(!flood.is_empty() && !flood.spilled);
        assert_eq!(w.water_level(0.0, 0.0), Some(1.2));
        assert_eq!(w.water_level(3.5, 0.0), Some(1.2), "past its radius, still the room");
        assert_eq!(w.water_level(0.0, -3.5), Some(1.2));
        assert_eq!(w.water_level(12.0, 0.0), None, "the room beside it floods");
        assert_eq!(w.water_level(0.0, 8.0), None, "water in the rock");
        assert_eq!(w.dry_floor_below([3.5, 2.0, 0.0], 4.0), None);
        // The sheet's floor: rock at the level is bank, over the level.
        assert_eq!(flood.sheet_floor(&w, 0.0, 7.0), Some(2.2));
        assert!(flood.sheet_floor(&w, 0.0, 0.0).is_some_and(|f| f < 0.3));
        assert!(w.problems(|_, _| 50.0).iter().all(|p| !p.starts_with("pool")));
    }

    /// Asked from the spot before any fill (a dungeon's chests are set on
    /// dry floor while it loads), the water stands where the fill puts it.
    #[test]
    fn water_asked_from_the_spot_is_the_water_of_the_fill() {
        let mut w = pool_rooms();
        let pool = &w.file().pools[0].clone();
        let spots = [
            (0.0, 0.0),
            (3.5, 0.0),
            (0.0, -3.5),
            (-4.75, 4.25),
            (12.0, 0.0),
            (13.5, 1.25),
            (0.0, 8.0),
            (7.0, 0.0),
            (0.25, 0.75),
        ];
        for &(x, z) in &spots {
            let near = Flood::wet_near(&w, pool, x, z, usize::MAX).0;
            assert!(!w.floods[0].filled(), "asked from the spot, no fill");
            let fresh = pool_rooms().water_level(x, z);
            assert_eq!(near, Some(w.flood(0).wet_at(x, z)), "at {x}, {z}");
            assert_eq!(fresh, near.unwrap().then_some(pool.level), "at {x}, {z}");
            w.floods[0] = Default::default();
        }
        // A search past its budget leaves the question to the fill.
        assert_eq!(Flood::wet_near(&w, pool, 3.5, 0.0, 3).0, None);
    }

    #[test]
    fn a_tunnel_is_air_inside_and_rock_round_it() {
        let w = tunnel();
        assert!(w.open([0.0, -28.0, 20.0]) > 1.0, "middle of the tunnel");
        assert!(w.open([0.0, -40.0, 20.0]) < 0.0, "under the floor");
        assert!(w.open([8.0, -28.0, 20.0]) < 0.0, "beside the walls");
        assert!(w.open([0.0, -23.0, 20.0]) < 0.0, "over the roof");
        let f = w.floor_below([0.0, -27.0, 20.0], 10.0).unwrap();
        assert!((f + 30.0).abs() < 0.3, "floor at {f}");
    }

    #[test]
    fn the_ramp_is_solid_under_its_face_and_the_well_is_open() {
        let w = tunnel();
        // The middle of the well, between ramps: air.
        assert!(w.open([0.0, -45.0, 60.0]) > 1.0);
        // On the ramp's start (south side, compass 180 = -z): its face is at -32.
        let at_start = [0.0, 0.0, 60.0 - 9.5];
        assert!(
            w.open([at_start[0], -32.5, at_start[2]]) < 0.0,
            "inside the shelf"
        );
        assert!(
            w.open([at_start[0], -30.0, at_start[2]]) > 0.0,
            "above the shelf"
        );
        let f = w
            .floor_below([at_start[0], -29.0, at_start[2]], 6.0)
            .unwrap();
        assert!((f + 32.0).abs() < 0.6, "ramp face at {f}");
    }

    #[test]
    fn the_site_cuts_a_level_yard() {
        let w = tunnel();
        assert!((w.shape_height(0.0, -60.0, 50.0) - 0.0).abs() < 0.5);
        assert!(
            w.shape_height(0.0, -60.0, -5.0) <= -5.0,
            "never raises the ground"
        );
        assert!(w.shape_height(60.0, -60.0, 50.0) > 20.0, "walls round it");
    }
}

mod fittings;
pub use crate::vents::VentOf;
pub use fittings::{ChestLook, Fitting, Fittings, Hides, Way, SWOOP_LASTS_S, SWOOP_WARNS_S};
