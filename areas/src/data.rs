//! The files in `data/areas/`, as types. Unknown fields such as `note` are
//! ignored; every number the code uses must be in the file.

use solvane_base::srgb::Srgb;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct PartsFile {
    pub parts: BTreeMap<String, PartDef>,
    /// Age on each material: moss, lichen and rain stains, 0 to 1 each
    /// (Engine's `Growth`).
    #[serde(default)]
    pub age: BTreeMap<String, [f32; 3]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum PartShape {
    Box,
    Cylinder,
    Rock,
    Arch,
    Tree,
    /// A dry-stone wall built stone by stone (Engine `drystone_wall`):
    /// size x = length, y = height to the top of the coping, z = thickness at the foot.
    Wall,
}

/// One piece of the vocabulary: its shape and size (metres) and look.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct PartDef {
    pub shape: PartShape,
    pub size: [f32; 3],
    #[serde(default)]
    pub material: Option<String>,
    /// Rock shape name for `rock` (boulder, block, slab, spire).
    #[serde(default)]
    pub rock: Option<String>,
    /// Tree kind for `tree` (cypress, oak, shrub).
    #[serde(default)]
    pub tree: Option<String>,
    /// A small warm lamp at the top, this many metres up.
    #[serde(default)]
    pub light: Option<f32>,
    /// A fire on top, this big.
    #[serde(default)]
    pub fire: Option<f32>,
    /// Colour the texture is multiplied by (sRGB bytes); none keeps the texture's own.
    #[serde(default)]
    pub tint: Option<[u8; 3]>,
    /// Built of cut blocks in relief near by (Engine masonry), in this look;
    /// `material` stays the look from afar.
    #[serde(default)]
    pub masonry: Option<String>,
    /// Ivy on a masonry piece: the chance that each standing face is climbed
    /// from its foot, and that each top edge (a box's) or arch ring has
    /// strands hanging from it.
    #[serde(default)]
    pub ivy: Option<[f32; 2]>,
    /// A masonry piece's ruined top, 0 to 1: the share of its top blocks
    /// fallen (Engine `Masonry::ruin`).
    #[serde(default)]
    pub ruin: Option<f32>,
    /// What grows on a masonry box's top edges, 0 to 1: the share of each
    /// edge with moss over its lip and grass tufts (Engine `LedgeGrowth`).
    /// With `ledge_depth`, how far the top runs back from the lip before
    /// something stands on it (an impost ledge round its pier); none: the
    /// whole top is open.
    #[serde(default)]
    pub ledge: Option<f32>,
    #[serde(default)]
    pub ledge_depth: Option<f32>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Octaves {
    pub amp_m: f32,
    pub scale_m: f32,
    pub octaves: u32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Terrain {
    pub base_m: f32,
    pub swell: Octaves,
    pub roll: Octaves,
    /// Little hills between the swell and the roll: knolls, spurs and dry
    /// valleys a few hundred metres across.
    #[serde(default)]
    pub hills: Option<Octaves>,
    /// Out to this distance from a road's edge the land is levelled across it.
    pub road_flatten_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Fields {
    pub cell_m: [f32; 2],
    pub share: f32,
    pub max_slope: f32,
    pub green: f32,
    pub turn_deg: f32,
    /// Field edges wander by up to this much, so the grid does not show.
    pub warp_m: f32,
    /// Farms keep near the roads: the full share within this distance,
    /// falling to `far_share` of it further out.
    pub near_road_m: f32,
    pub far_share: f32,
    /// Fields lie where someone lives to work them: in full within the first
    /// distance of a home's edge (`MapFile::homes`), none past the second,
    /// metres. The same numbers as the continent's recipe for this land.
    pub home_m: [f32; 2],
    /// How thick the ripe grain stands in a field (0 none .. 1 full).
    #[serde(default = "full")]
    pub grain: f32,
}

fn full() -> f32 {
    1.0
}

/// What edges the fields: dry-stone walls and hedgerows, and walls along
/// the roads.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Bounds {
    pub wall_part: String,
    pub wall_height_m: [f32; 2],
    pub segment_m: f32,
    pub hedge_part: String,
    pub hedge_spacing_m: f32,
    pub hedge_scale: [f32; 2],
    /// Share of field edges that are walls; the rest are hedgerows.
    pub wall_share: f32,
    pub gate_chance: f32,
    pub gate_m: f32,
    pub road: Option<RoadWalls>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct RoadWalls {
    /// From the road's centre line.
    pub offset_m: f32,
    /// Share of the road's length walled, on each side.
    pub share: f32,
    pub run_m: [f32; 2],
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Verge {
    pub width_m: f32,
    pub green: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Ground {
    pub flowers: f32,
    pub dry_ground: Srgb,
    /// The rock that shows on steep banks.
    #[serde(default)]
    pub chalk: Option<Srgb>,
    pub fields: Fields,
    pub verge: Verge,
    #[serde(default)]
    pub bounds: Option<Bounds>,
    /// Texture sets painted on the ground (see [`Paint`]).
    #[serde(default)]
    pub paint: Option<Paint>,
}

/// The ground painted with texture sets instead of flat colours: one set
/// per role, which [`crate::Area::paint`] lays where the role belongs.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Paint {
    pub turf: PaintSet,
    /// Bare, trodden ground with tufts along a road's edge.
    pub verge: PaintSet,
    /// Worn soil showing through the turf in patches.
    pub soil: PaintSet,
    /// The ground of a barley field.
    pub field: PaintSet,
    pub road: PaintSet,
    /// Steep banks.
    pub bank: PaintSet,
    /// How wide the bare verge runs beside a road, metres.
    pub verge_m: f32,
    /// Share of the turf worn down to soil, 0..1.
    pub worn: f32,
    /// Slope (rise per metre) where banks start and where they are all bank.
    pub bank_slope: [f32; 2],
    /// The rock of caves and dug passages under the land: their walls and
    /// floors wear these sets, not the paint of the land above.
    #[serde(default)]
    pub under_land: Option<UnderLandSpec>,
    /// Finishes selected by built dungeons on this land.
    #[serde(default)]
    pub linings: BTreeMap<String, Lining>,
    #[serde(default)]
    pub note: Option<String>,
}

/// A named pair of texture sets.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Lining {
    pub walls: PaintSet,
    pub floors: PaintSet,
    /// What the sets' colours are multiplied by (linear light), so that one set
    /// makes several stones: Engine's `ground_paint::UnderTint`.
    #[serde(default)]
    pub tint: LiningTint,
    /// Its share of the caves' damp (`under_land_damp`): 0 for a dry burrow,
    /// without puddles or a wet sheen.
    #[serde(default = "all_the_damp")]
    pub damp: f32,
}

fn all_the_damp() -> f32 {
    1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(default, deny_unknown_fields)]
pub struct LiningTint {
    pub walls: [f32; 3],
    pub floors: [f32; 3],
}

impl Default for LiningTint {
    fn default() -> Self {
        LiningTint {
            walls: [1.0; 3],
            floors: [1.0; 3],
        }
    }
}

/// Cave walls and floors under the land: Engine's `ground_paint::UnderLand`.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct UnderLandSpec {
    /// The walls and roofs (give it strata for bedded rock).
    pub walls: PaintSet,
    /// The floors.
    pub floors: PaintSet,
    /// How damp the caves are, 0..1: wet patches that shine in the torchlight and
    /// puddles in the floors' hollows (Engine `GroundLayers::with_damp_under_land`).
    #[serde(default)]
    pub damp: f32,
}

/// The widest a texture set of 1024 pixels may be laid: past this a pixel is
/// wider than a centimetre, and a wall one stands at is a smear.
const WIDEST_TILE_M: f32 = 10.0;

fn tile_m<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
    let m = f32::deserialize(d)?;
    if m > 0.0 && m <= WIDEST_TILE_M {
        return Ok(m);
    }
    Err(serde::de::Error::custom(format!(
        "tile_m {m}: a texture set is laid over 0 to {WIDEST_TILE_M} m, or it smears up close"
    )))
}

/// One texture set: its folder under `calibration/assets/textures` and how
/// many metres one tile covers.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct PaintSet {
    pub set: String,
    #[serde(deserialize_with = "tile_m")]
    pub tile_m: f32,
    /// What stands on this ground and hides it from afar (sRGB bytes): the
    /// colour it reads as past the grass distance, where no blades are drawn.
    #[serde(default)]
    pub crop: Option<[u8; 3]>,
    /// How thickly grass and weeds grow in the joints of this set (0..1):
    /// between a road's flags, a yard's cobbles. 0 for none.
    #[serde(default)]
    pub joints: f32,
    /// Level beds of rock on this set's steep faces (a mesa's cliffs).
    #[serde(default)]
    pub strata: Option<StrataSpec>,
    /// Loose stones lying on this set near the camera.
    #[serde(default)]
    pub stones: Option<StonesSpec>,
    /// Molten rock glowing in this set's cracks (lava rock). A set with a
    /// glow is a layer of its own: the same set elsewhere stays cold.
    #[serde(default)]
    pub glow: Option<GlowSpec>,
}

/// Molten rock in a set's cracks: Engine's `ground_paint::Glow`. Every field
/// left out keeps Engine's `Glow::lava()`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, engine_shelf::Keep)]
pub struct GlowSpec {
    /// The hottest rock's colour, "#rrggbb" (sRGB).
    #[serde(default)]
    pub color: Option<Srgb>,
    /// Emission at the brightest (2 to 3: warm rock by day, a glow at night).
    #[serde(default)]
    pub strength: Option<f32>,
    /// How far apart the cracks are, metres.
    #[serde(default)]
    pub spacing_m: Option<f32>,
    /// How much of the set has hot veins, 0..1.
    #[serde(default)]
    pub cover: Option<f32>,
    /// How fast the heat crawls downhill, metres a second.
    #[serde(default)]
    pub crawl: Option<f32>,
    /// Breaths a second (0: steady).
    #[serde(default)]
    pub pulse_hz: Option<f32>,
}

impl GlowSpec {
    /// A key that tells glows apart (sets with different glows are
    /// different layers).
    pub fn key(&self) -> String {
        format!("{self:?}")
    }
}

/// Loose stones on a set near the camera: Engine's `ground_paint::Stones`.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct StonesSpec {
    /// How many, 0..1 (0.15 a scatter, 0.5 a stony floor, 1 a scree).
    pub amount: f32,
    /// The largest stones' size across, metres.
    pub size: f32,
    /// Their colour, "#rrggbb" (sRGB).
    pub color: Srgb,
}

/// Level beds of rock on a set's steep faces: Engine's `ground_paint::Strata`.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct StrataSpec {
    /// Four bed colours, "#rrggbb" (sRGB); repeat one to make it commoner.
    pub beds: [Srgb; 4],
    /// Mean thickness of a bed, metres.
    pub bed_m: f32,
    /// How fully the beds colour the face, 0..1.
    #[serde(default = "strata_strength")]
    pub strength: f32,
    /// How much they show on gentle slopes too, 0..1.
    #[serde(default = "strata_on_slopes")]
    pub on_slopes: f32,
}

fn strata_strength() -> f32 {
    0.85
}

fn strata_on_slopes() -> f32 {
    0.35
}

/// One kind of thing scattered over the biome.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct ScatterRule {
    pub id: String,
    pub part: String,
    pub spacing_m: f32,
    pub density: f32,
    /// Size of the clumps (0: no clumping).
    pub patch_m: f32,
    /// Share of the land the clumps cover (1: everywhere).
    pub coverage: f32,
    pub scale: [f32; 2],
    #[serde(default)]
    pub max_slope: Option<f32>,
    #[serde(default)]
    pub min_slope: Option<f32>,
    #[serde(default)]
    pub not_in_fields: bool,
    /// Keep this far from roads, POIs and hand spots.
    pub clear_m: f32,
}

/// Procedural GPU biome ground-clutter archetype (Engine's `ScatterKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum GpuScatterKind {
    Pebble,
    Twig,
    Leaf,
    Mushroom,
    Fern,
    Reed,
    /// A fen tussock: a moss cushion under a tuft of sedge.
    Tussock,
    /// Broken, flat-faced stone (dry land, screes; a `pebble` is worn by water).
    Shard,
}

/// One data-driven rule for GPU biome scatter (Engine's `ScatterRule`).
/// Omitted tuning fields fall back to Engine's `ScatterRule::new(kind)` defaults.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct GpuScatterSpec {
    pub kind: GpuScatterKind,
    /// Painted ground role names this rule appears on (e.g. `["floor", "scrub"]`).
    pub roles: Vec<String>,
    #[serde(default)]
    pub min_layer_weight: Option<f32>,
    #[serde(default)]
    pub density: Option<f32>,
    #[serde(default)]
    pub spacing_m: Option<f32>,
    #[serde(default)]
    pub scale: Option<[f32; 2]>,
    #[serde(default)]
    pub reach_m: Option<f32>,
    #[serde(default)]
    pub max_slope: Option<f32>,
    #[serde(default)]
    pub altitude: Option<[f32; 2]>,
    #[serde(default)]
    pub clump_m: Option<f32>,
    #[serde(default)]
    pub clump_strength: Option<f32>,
    /// Primary and secondary sRGB colours, `["#rrggbb", "#rrggbb"]`.
    #[serde(default)]
    pub colors: Option<[Srgb; 2]>,
    #[serde(default)]
    pub roughness: Option<f32>,
    #[serde(default)]
    pub wind: Option<f32>,
    #[serde(default)]
    pub seed: Option<u32>,
    /// How far it takes the colour of the ground it lies on (0 to 1), for
    /// loose stone on a texture set several regions share.
    #[serde(default)]
    pub like_ground: Option<f32>,
    /// Only inside this biome's own region. A rule goes by the ground's
    /// texture set, and regions share sets: without this the fen's sedge
    /// stands on every mossy town green of the continent.
    #[serde(default)]
    pub only_here: bool,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Biome {
    pub id: String,
    /// The name players read (on the HUD as they come near); the id when missing.
    #[serde(default)]
    pub name: Option<String>,
    pub terrain: Terrain,
    pub ground: Ground,
    pub scatter: Vec<ScatterRule>,
    /// GPU-driven biome ground clutter (Engine's `GroundLayers::with_scatter`).
    #[serde(default)]
    pub gpu_scatter: Vec<GpuScatterSpec>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Where {
    /// `road_side` or `open`.
    pub on: String,
    #[serde(default)]
    pub every_m: Option<[f32; 2]>,
    #[serde(default)]
    pub offset_m: Option<[f32; 2]>,
    #[serde(default)]
    pub max_slope: Option<f32>,
    #[serde(default)]
    pub away_from_road_m: Option<f32>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Stamp {
    #[serde(default)]
    pub mound_radius_m: Option<[f32; 2]>,
    #[serde(default)]
    pub mound_height_m: Option<[f32; 2]>,
    #[serde(default)]
    pub flatten_radius_m: Option<[f32; 2]>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Spread {
    pub count: [u32; 2],
    pub radius_m: [f32; 2],
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Row {
    pub count: [u32; 2],
    pub step_m: [f32; 2],
}

/// How one part of a recipe (or hand spot) is placed, and how it varies.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct PartRule {
    pub part: String,
    #[serde(default)]
    pub at: Option<[f32; 2]>,
    #[serde(default)]
    pub centre: Option<[f32; 2]>,
    #[serde(default)]
    pub jitter_m: f32,
    #[serde(default)]
    pub yaw_deg: Option<f32>,
    #[serde(default)]
    pub yaw_jitter_deg: f32,
    #[serde(default)]
    pub tilt_deg: Option<[f32; 2]>,
    #[serde(default)]
    pub height_scale: Option<[f32; 2]>,
    #[serde(default)]
    pub scale: Option<[f32; 2]>,
    #[serde(default)]
    pub chance: Option<f32>,
    #[serde(default)]
    pub scatter: Option<Spread>,
    #[serde(default)]
    pub ring: Option<Spread>,
    #[serde(default)]
    pub row: Option<Row>,
    /// Stand on the pieces of an earlier `row` rule with this part.
    #[serde(default)]
    pub on_row: Option<String>,
    #[serde(default)]
    pub lift_m: f32,
    /// Lies on its side (a toppled standing stone).
    #[serde(default)]
    pub fallen: bool,
    /// Lies along the ground (a column drum).
    #[serde(default)]
    pub lying: bool,
    /// Stands at the mouth of the recipe's mound.
    #[serde(default)]
    pub mound_edge: bool,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Recipe {
    pub id: String,
    /// The name players read (on the HUD as they come near); the id when missing.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(rename = "where")]
    pub where_: Where,
    pub clear_m: f32,
    #[serde(default)]
    pub stamp: Option<Stamp>,
    pub parts: Vec<PartRule>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Road {
    pub id: String,
    pub width_m: f32,
    pub material: String,
    pub points: Vec<[f32; 2]>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Landmark {
    pub id: String,
    /// The name players read (on the HUD as they come near); the id when missing.
    #[serde(default)]
    pub name: Option<String>,
    pub at: [f32; 2],
    pub raise_m: f32,
    pub raise_radius_m: f32,
    pub parts: Vec<PartRule>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Aqueduct {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub spans: u32,
    pub deck_clear_m: f32,
    #[serde(default)]
    pub broken_spans: Vec<u32>,
    /// Pier number to the share of its height still standing.
    #[serde(default)]
    pub short_piers: BTreeMap<String, f32>,
    /// The valley it strides across: the land under it is lowered, most in
    /// the middle, so the piers grow towards the middle.
    #[serde(default)]
    pub valley: Option<Valley>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Valley {
    pub depth_m: f32,
    /// Half width across, to where the valley side meets the land.
    pub half_width_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct View {
    pub eye: [f32; 2],
    pub eye_height_m: f32,
    pub look_at: [f32; 2],
    pub look_height_m: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct HandSpot {
    pub id: String,
    /// The name players read (on the HUD as they come near); the id when missing.
    #[serde(default)]
    pub name: Option<String>,
    pub clear_m: f32,
    #[serde(default)]
    pub aqueduct: Option<Aqueduct>,
    pub parts: Vec<PartRule>,
    #[serde(default)]
    pub view: Option<View>,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct PoiRules {
    pub recipes: Vec<String>,
    pub open_share: BTreeMap<String, f32>,
    pub sight_m: f32,
    pub min_gap_m: f32,
    pub coverage: f32,
}

#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct MapFile {
    pub id: String,
    pub biome: String,
    pub seed: u64,
    pub bounds: [f32; 4],
    pub roads: Vec<Road>,
    pub landmarks: Vec<Landmark>,
    pub hand_spots: Vec<HandSpot>,
    pub pois: PoiRules,
    /// The continent the map lies on (for the HUD).
    #[serde(default)]
    pub continent: Option<String>,
    /// Where a new game puts the player.
    #[serde(default)]
    pub start: Option<Start>,
    /// Hand touches: the field cells under these points (x, z) are barley,
    /// whatever the dice and the slope say.
    #[serde(default)]
    pub fields_at: Vec<[f32; 2]>,
    /// The settlements whose people work this map's fields: farming places
    /// of the continent's map, by id, with where they stand. No home in
    /// reach, no field, a hand touch included.
    #[serde(default)]
    pub homes: Vec<Home>,
}

/// A settlement of the continent that farms land on a map ([`MapFile::homes`]).
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Home {
    /// The place's id on the continent's map.
    pub place: String,
    pub at: [f32; 2],
    pub footprint_m: f32,
}

/// A player's starting spot: x and z (on the ground), and the facing.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct Start {
    pub at: [f32; 2],
    pub yaw_deg: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_texture_set_laid_too_wide_is_refused() {
        let laid = |m: f32| serde_json::from_value::<PaintSet>(serde_json::json!({ "set": "granite", "tile_m": m }));
        assert_eq!(laid(9.0).unwrap().tile_m, 9.0);
        for m in [20.0, 0.0, -1.0] {
            assert!(laid(m).is_err(), "{m}");
        }
    }
}
