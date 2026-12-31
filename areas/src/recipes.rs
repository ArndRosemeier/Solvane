//! Region recipes (world plan W2): how each region of a continent looks,
//! keyed by the region's biome id. One file per biome in
//! `data/world/<continent>/biomes/<biome>.json`; a region without one keeps
//! the continent's placeholder look (the Suncoast's roles and the map's
//! `look`).
//!
//! A recipe names the region's ground texture sets by role (floor, scrub,
//! flat rock tops, cliffs with their strata, talus, road, verge, bank) and,
//! where the land is canyon country, its mesas: flat tops, sheer cliffs and
//! talus aprons. The mesas' shape comes from a [`Landform`] the game makes
//! (Engine's `landform::Mesas`); this crate stays free of Engine, so it
//! only knows the trait.

use solvane_base::srgb::Srgb;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use serde::Deserialize;

use crate::data::{GpuScatterSpec, PaintSet};
use crate::AreaError;

/// One region's recipe.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct RegionRecipe {
    /// The biome id it is for (the region's `biome`).
    pub id: String,
    #[serde(default)]
    pub note: Option<String>,
    pub ground: GroundRecipe,
    #[serde(default)]
    pub mesas: Option<MesaSpec>,
    /// Small mesas and buttes standing alone on its gentle land (flats and
    /// rolling hills), so open country is not only heightmap swells: the
    /// same landform at a small scale, kept off ground steeper than
    /// [`MesaSpec::max_slope`] and clear of every placed thing.
    #[serde(default)]
    pub mini_mesas: Option<MesaSpec>,
    #[serde(default)]
    pub scatter: Option<ScatterRecipe>,
    /// GPU-driven biome ground clutter (Engine's `GroundLayers::with_scatter`).
    #[serde(default)]
    pub gpu_scatter: Vec<GpuScatterSpec>,
    /// Road cuts through high ground stand as rock walls over a talus
    /// apron instead of laying back (crags, canyon and granite country).
    #[serde(default)]
    pub cuts: Option<CutSpec>,
    /// Steep ground (gorges, road cuts, cliffs) as rock in beds and
    /// jointed blocks standing out of the face, instead of a smooth wall.
    #[serde(default)]
    pub cliffs: Option<CliffSpec>,
    /// Fields on its gentle land near the roads, edged by dry-stone walls
    /// and hedgerows (the Suncoast patch's farmland, over the whole region).
    #[serde(default)]
    pub farmland: Option<FarmSpec>,
    /// Shape on its open land: rolling swells, low knolls and soft terrace
    /// banks, so no flat lies dead level.
    #[serde(default)]
    pub relief: Option<ReliefSpec>,
    /// How its land meets the sea, instead of the map's shore widths.
    #[serde(default)]
    pub coast: Option<CoastSpec>,
    /// A country of fault blocks standing out of its land: tilted plateaus
    /// with sheer scarps, clefts, benches and detached remnants
    /// ([`crate::continent::District`]).
    #[serde(default)]
    pub district: Option<DistrictSpec>,
}

/// How a cavity opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, engine_shelf::Keep)]
pub enum Formation {
    Solution,
    DryRiver,
    Sinkhole,
    Fracture,
    Collapse,
    Shelter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, engine_shelf::Keep)]
pub enum RoadUse {
    Maintained,
    Abandoned,
    Forgotten,
    Repurposed,
}

/// A region's district of fault blocks ([`RegionRecipe::district`]): one
/// bedding and two joint families for the whole country, so every scarp,
/// cleft and ledge in it reads as cut from the same rock. Bearings are
/// degrees from +x (east) towards +z (south).
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct DistrictSpec {
    #[serde(default)]
    pub note: Option<String>,
    pub seed: u32,
    /// The beds' strike: the long joints run this way and the beds fall at
    /// right angles to it (a quarter turn on, towards +z at strike 0).
    pub strike_deg: f32,
    /// The cross joints' bearing.
    pub joint_deg: f32,
    /// How steeply the beds fall, rise per metre: a block's top is a ramp
    /// down-dip and a scarp up-dip.
    pub dip: f32,
    /// Typical joint spacing across the strike and along it, metres: the
    /// size of the slabs a scarp breaks into.
    pub slab_m: [f32; 2],
    /// A parent block: this many slab rows across the strike, about this
    /// long along it, metres.
    pub block_rows: u32,
    pub block_m: f32,
    /// Share of the parent blocks left standing.
    pub cover: f32,
    /// Chance that two standing neighbours are one plateau (the rest are
    /// split by a cleft): along the strike (one long scarp), and down the
    /// dip (one long ramp; split, a second scarp stands behind the first).
    pub fuse: [f32; 2],
    /// The least scarp worth standing, and the height where the tops level
    /// off, metres.
    pub rise_m: [f32; 2],
    /// Where a block's top meets the land at its down-dip end, metres above
    /// it: below zero the ramp runs out into the land before the block ends.
    pub toe_m: [f32; 2],
    /// How far a bench lies below the top, metres (the fallen and lowered
    /// slabs at a block's edge stand at it).
    pub bench_m: f32,
    /// The beds from the top down: [thickness in metres, 1 for a hard bed
    /// that stands sheer or 0 for a weak one that weathers back to a
    /// ledge]. The column repeats below the last.
    pub beds: Vec<[f32; 2]>,
    /// Share of a scarp that is rock face (the rest is the talus below).
    pub cliff: f32,
    /// How steep the talus lies, rise per metre.
    pub talus: f32,
    /// Width of the clefts between split blocks, metres (half each side of
    /// the joint). A joint's own lot widens or narrows it; none comes out
    /// under 7 m, the level floor a cleft keeps.
    pub cleft_m: [f32; 2],
    /// Of the slabs on a block's rim: the shares that fell, that stand
    /// lower as a bench, and that stand detached behind a narrow cleft.
    pub fall: f32,
    pub lower: f32,
    pub detach: f32,
    /// Chance of a detached remnant on a free slab beside a block.
    #[serde(default)]
    pub outlier: f32,
    /// Dry valleys down the dip slopes, this deep, metres: they notch the
    /// scarps' skyline where they meet it.
    #[serde(default)]
    pub combe_m: f32,
    /// How far a thick hard bed juts out over the softer bed under it,
    /// metres (0: no overhangs). Over a cleft only the top bed juts, as
    /// lips here and there that stop short of its middle: the sky stays
    /// open over every gorge.
    #[serde(default)]
    pub overhang_m: f32,
    /// How many passages run through the blocks from one cleft to the
    /// next (tunnels at the level of the land), and the least and most a
    /// passage may be long, metres.
    #[serde(default)]
    pub passages: u32,
    #[serde(default = "district_passage_m")]
    pub passage_m: [f32; 2],
    /// Upper bound on engineered crossings. Only used where an actual
    /// road and destination are separated by a substantial barrier.
    #[serde(default)]
    pub passages_made: u32,
    /// How many ravines climb from a wall's foot to the top of its block:
    /// the ways onto the plateaus for a walker and a horse.
    #[serde(default)]
    pub ways_up: u32,
    /// The least rock over a passage worth the name, metres (the middle
    /// one of its roofed stretch): thinner, it is a slab over a gully.
    #[serde(default = "district_roof_m")]
    pub roof_m: f32,
    /// Clear ground each side of a road, metres: the least (a defile) and
    /// the most (a vale); it wanders between them along the road.
    pub road_clear_m: [f32; 2],
    /// Clear ground round a settlement beyond its farmland, round any other
    /// place or placed thing, and beside rivers and lakes, metres.
    pub place_clear_m: f32,
    /// Clear ground round the hand-built map, metres.
    #[serde(default = "district_patch_clear")]
    pub patch_clear_m: f32,
    /// Clear ground between the shore and a scarp's foot, metres. Small
    /// (the usual): the blocks stand in the sea as sea cliffs. Large: they
    /// keep to the level land behind the coast's fall.
    #[serde(default = "district_shore_clear")]
    pub shore_clear_m: f32,
}

fn district_shore_clear() -> f32 {
    8.0
}

fn district_passage_m() -> [f32; 2] {
    [40.0, 260.0]
}

fn district_roof_m() -> f32 {
    10.0
}

fn district_patch_clear() -> f32 {
    140.0
}

/// A region's own coast ([`RegionRecipe::coast`]).
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
pub struct CoastSpec {
    /// How wide the land falls to the sea, metres: a few metres is a sheer
    /// sea-cliff (the Sundered Coast), the map's `cliff_shore_m` (40) a
    /// steep one, its `shore_m` (250) a gentle shore.
    pub shore_m: f32,
    /// How far the coastline wanders off the map's line, metres: headlands
    /// and bays of about that depth, and sea stacks standing off them. 0
    /// keeps the map's line.
    #[serde(default)]
    pub ragged_m: f32,
}

/// A region's own relief ([`RegionRecipe::relief`]) on top of the map's
/// broad heights. Arnd (2026-12-10): no big, completely flat regions; flats
/// stay, but with structure. Faded out round lakes; blended across borders
/// like the map's heights.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct ReliefSpec {
    #[serde(default)]
    pub note: Option<String>,
    /// [Height where crags start, vertical relief, fracture spacing], metres.
    /// Mutate only via the relief recipe, sampled by continent::relieve.
    #[serde(default)]
    pub(crate) crags_m: Option<[f32; 3]>,
    /// Rock breaking through the land: crags and ledges where it is steep
    /// or on a ridge's crest (Arnd, 2026-12-20: round heightmap hills are
    /// the exception; rock is real shape, never paint on a round hill).
    #[serde(default)]
    pub rugged: Option<RuggedSpec>,
    /// Rolling swells: their height either way of the mean, metres.
    #[serde(default)]
    pub swell_m: f32,
    /// Their size, metres (a swell and its hollow).
    #[serde(default = "swell_scale")]
    pub swell_scale_m: f32,
    /// Low knolls and hummocks standing out of the flat, metres high.
    #[serde(default)]
    pub knoll_m: f32,
    /// Their size, metres.
    #[serde(default = "knoll_scale")]
    pub knoll_scale_m: f32,
    /// Share of the land the knolls stand on, 0..1.
    #[serde(default = "knoll_cover")]
    pub knoll_cover: f32,
    /// Soft terraces: the land rises in steps this high, metres (river
    /// terraces, old shore lines); 0 for none.
    #[serde(default)]
    pub terrace_m: f32,
    /// How much of each step its bank takes, 0..1 (small: sharp banks
    /// between broad flats).
    #[serde(default = "terrace_bank")]
    pub terrace_bank: f32,
    /// Wet hollows between the knolls (a fen's pools): 0..1, the share of
    /// the low ground they take. They lie in the bank set, without grass.
    #[serde(default)]
    pub hollows: f32,
    /// How deep the hollows dip, metres.
    #[serde(default)]
    pub hollow_m: f32,
    /// The hollows' own size, metres: small for a bog of many little
    /// pools. Left out: they lie between the knolls, at the knolls' size.
    /// With a size of their own they keep off the knolls' tops.
    #[serde(default)]
    pub hollow_scale_m: Option<f32>,
    /// How far into a hollow (0..1, 1 its deepest) still water starts:
    /// lower gives more and wider pools.
    #[serde(default = "pool_from")]
    pub pool_from: f32,
    /// Share of the land, 0..1, where the pools join into a maze of water
    /// with narrow winding ridges between (needs `hollow_scale_m`).
    #[serde(default)]
    pub maze: f32,
}

/// Where and how rock breaks through a region's land
/// ([`ReliefSpec::rugged`]), sampled by `continent::rugged`. The steeper the
/// land (before the rock), the more of it is rock: broken into planes along
/// joints (crags) and stepped into beds that stand out as ledges.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct RuggedSpec {
    #[serde(default)]
    pub note: Option<String>,
    /// Slope of the land (rise per metre) where rock starts to break
    /// through, and where it is all rock.
    pub slope: [f32; 2],
    /// Share of the hillsides where rock may show, 0..1 (soil elsewhere).
    #[serde(default = "rugged_share")]
    pub share: f32,
    /// Size of the rocky and the soil-covered stretches, metres.
    #[serde(default = "rugged_patch")]
    pub patch_m: f32,
    /// Broken rock: [how far its planes stand out and cut in, metres; how
    /// far apart its joints lie, metres].
    pub crag_m: [f32; 2],
    /// Thickness of the beds that stand out as ledges, metres (0: none).
    #[serde(default)]
    pub bed_m: f32,
    /// Share of the beds hard enough to stand as a ledge, 0..1.
    #[serde(default = "rugged_hard")]
    pub hard: f32,
    /// Bearing of the beds' strike, degrees from +X.
    #[serde(default)]
    pub strike_deg: f32,
    /// How steeply the beds dip across their strike (rise per metre).
    #[serde(default)]
    pub dip: f32,
    /// How much of a map ridge's crest breaks as rock, 0..1.
    #[serde(default)]
    pub ridges: f32,
    /// Share of the ledges' lips, 0..1, where a slab of the hard bed juts
    /// out over the riser below (solid rock, drawn as meshes).
    #[serde(default)]
    pub slabs: f32,
}

/// The darkest a rock's tint may be (linear light): under it the rock's own
/// dark picture comes out as a black hole in the snow, whatever the light.
const DARKEST_ROCK_TINT: f32 = 0.15;

fn rock_tint<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Srgb>, D::Error> {
    let tint = Option::<Srgb>::deserialize(d)?;
    if let Some(t) = tint {
        let light = t.linear().iter().sum::<f32>() / 3.0;
        if light < DARKEST_ROCK_TINT {
            return Err(serde::de::Error::custom(format!(
                "rock_tint: {light:.2} in linear light; it multiplies the rock's own picture, so under \
                 {DARKEST_ROCK_TINT} the rocks are black"
            )));
        }
    }
    Ok(tint)
}

fn rugged_share() -> f32 {
    1.0
}
fn rugged_patch() -> f32 {
    240.0
}
fn rugged_hard() -> f32 {
    0.55
}

impl ReliefSpec {
    /// Lower limit for exposed bedrock, shared by terrain and streamed outcrops.
    pub fn crag_foot(&self) -> Option<f32> {
        self.crags_m.filter(|r| r[1] > 0.).map(|r| r[0])
    }
}

fn swell_scale() -> f32 {
    280.0
}
fn knoll_scale() -> f32 {
    120.0
}
fn knoll_cover() -> f32 {
    0.3
}
fn terrace_bank() -> f32 {
    0.35
}
fn pool_from() -> f32 {
    0.6
}

/// A region's farmland ([`RegionRecipe::farmland`]): a turned, wandering
/// grid of field cells, some of them fields, on gentle land near the roads.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct FarmSpec {
    #[serde(default)]
    pub note: Option<String>,
    /// A cell's size across and along the grid, metres.
    pub cell_m: [f32; 2],
    /// Share of the cells near a road that are fields, 0..1.
    pub share: f32,
    /// Steepest a field's middle may be (rise per metre).
    pub max_slope: f32,
    /// How far the grid is turned, degrees.
    pub turn_deg: f32,
    /// How far field edges wander, metres.
    pub warp_m: f32,
    /// Full `share` within this distance of a road ...
    pub near_road_m: f32,
    /// ... and this part of it further out.
    pub far_share: f32,
    /// Fields lie where someone lives to work them: in full within the first
    /// distance of a farming settlement's edge, none past the second, metres.
    /// A road alone grows no field.
    pub home_m: [f32; 2],
    /// How thick the ripe grain stands in a field, 0..1 (0: a hay meadow
    /// or pasture: the field set with grass).
    #[serde(default)]
    pub grain: f32,
    /// How green a field's own ground is, 0..1.
    #[serde(default)]
    pub green: f32,
    /// Walls and hedgerows on the edges between a field and what is not.
    #[serde(default)]
    pub bounds: Option<FarmBounds>,
    /// Share of the fields that are orchards: fruit trees in rows on the
    /// floor's grass instead of the field set, 0..1.
    #[serde(default)]
    pub orchard: f32,
    /// An orchard's tree spacing along and across its rows, metres.
    #[serde(default = "orchard_rows")]
    pub orchard_row_m: [f32; 2],
    /// The tree model kind of an orchard and its size against the model.
    #[serde(default = "orchard_tree")]
    pub orchard_tree: String,
    #[serde(default = "orchard_scale")]
    pub orchard_scale: [f32; 2],
}

fn orchard_tree() -> String {
    "oak".into()
}

fn orchard_scale() -> [f32; 2] {
    [0.34, 0.46]
}

fn orchard_rows() -> [f32; 2] {
    [6.0, 5.5]
}

/// What edges a region's fields ([`FarmSpec::bounds`]).
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct FarmBounds {
    /// Share of edges that are dry-stone walls; the rest are hedgerows.
    pub wall_share: f32,
    /// Length of one wall piece, metres.
    pub segment_m: f32,
    /// Lowest and highest a wall stands, metres.
    pub wall_height_m: [f32; 2],
    /// A hedge bush every this many metres (with `hedge`: a hedgerow
    /// section, about 4 m).
    pub hedge_spacing_m: f32,
    pub hedge_scale: [f32; 2],
    /// Continuous hedgerows (Engine hedge sections) instead of shrubs.
    #[serde(default)]
    pub hedge: Option<HedgeSpec>,
    /// Chance an edge has a gateway, and how wide one is, metres.
    pub gate_chance: f32,
    pub gate_m: f32,
}

/// Hedgerows on field edges ([`FarmBounds::hedge`]): Engine hedge sections
/// set end to end along each edge.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct HedgeSpec {
    /// Kinds of hedge sections, picked per edge: `hedge_trimmed`,
    /// `hedge_wild`, `hedge_bank` (grown out on an earth bank) or
    /// `hedge_bloom` (grown out, hawthorn in flower).
    pub kinds: Vec<String>,
    /// Lowest and highest a hedge stands (its bank included), metres.
    pub height_m: [f32; 2],
}

/// How a region's steep faces stand out in rock ([`RegionRecipe::cliffs`]):
/// Engine's `CliffFace`.
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct CliffSpec {
    /// How fully the faces are rock, 0..1.
    pub amount: f32,
    /// Thickness of one bed (course), metres.
    pub bed_m: f32,
    /// How far the blocks stand out at most, metres.
    pub depth_m: f32,
    /// Usual block length along a bed, metres.
    pub joint_m: f32,
    /// Knobs and hollows on the blocks, metres.
    pub rough_m: f32,
}

/// How a road cut stands in a region with [`RegionRecipe::cuts`].
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
pub struct CutSpec {
    /// Share of the cut's depth the talus apron at the wall's foot rises, 0..1.
    pub talus: f32,
    /// Widest the talus apron gets, metres.
    pub talus_m: f32,
    /// Horizontal reach of the wall per metre of depth (0.15: nearly sheer).
    pub batter: f32,
}

/// What stands on a region's open ground, beyond the map's `look` amounts.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct ScatterRecipe {
    /// The tree kind of its groves and lone trees (a model kind the game
    /// makes: oak, pine, cypress, juniper, acacia), instead of `look.tree`.
    #[serde(default)]
    pub tree: Option<String>,
    /// The kinds its woods are mixed of, where it has more than one: stands
    /// of one kind with others strewn in; a kind named twice gets twice the
    /// stands. `tree` stays the one its deadwood and small copses are of.
    #[serde(default)]
    pub tree_mix: Vec<String>,
    /// How wooded it is (groves, forest, lone trees), instead of the map's
    /// `look.trees` (0.3 a few groves, 1 woods, 3 forest).
    #[serde(default)]
    pub trees: Option<f32>,
    /// A few giant trees far apart instead of the woods `trees` tells of
    /// (which still says where they grow, and shapes land and ground).
    #[serde(default)]
    pub giants: Option<GiantsRecipe>,
    /// The shrub kind (shrub, dry_shrub).
    #[serde(default)]
    pub shrub: Option<String>,
    /// Colour laid on the region's rocks, "#rrggbb" (sRGB). Only for regions
    /// whose walls are earth (their rocks stay granite): elsewhere the loose
    /// rocks wear the rock of the region's own cliffs and need none. It
    /// multiplies the rock's own picture, so it is no colour of a rock: near
    /// white leaves the granite as it is.
    #[serde(default, deserialize_with = "rock_tint")]
    pub rock_tint: Option<Srgb>,
    /// The stone of its loose rocks.
    #[serde(default)]
    pub stone: Stone,
    /// Fallen blocks on the talus at the foot of cliffs, 0..1.
    #[serde(default)]
    pub talus_rocks: f32,
    /// Woods in the shelter of the district's scarps (hangers), 0..1.
    #[serde(default)]
    pub hanger: f32,
    /// The hanger's trees: it grows in stands of one kind each, a kind
    /// named twice gets twice the stands. None: the region's tree.
    #[serde(default)]
    pub hanger_trees: Vec<String>,
    /// Blocks and slabs where bare rock breaks through the floor
    /// (`ground.outcrops`), so an outcrop stands up out of the soil, 0..1.
    #[serde(default)]
    pub outcrop_rocks: f32,
    /// Close-set shrubs (the `shrub` kind) in the scrub patches, 0..1.
    #[serde(default)]
    pub brush: f32,
    /// Lone standing stones (tall weathered monoliths) in loose groups, 0..1.
    #[serde(default)]
    pub monoliths: f32,
    /// Low shrubs (the `shrub` kind, small) spread over all the open ground,
    /// not only the scrub patches, 0..1.
    #[serde(default)]
    pub sprigs: f32,
    /// Broken white marble of the Silver Concord lying about in the turf:
    /// column stumps standing half sunk and drums fallen on their side, in
    /// loose spreads, 0..1.
    #[serde(default)]
    pub ruins: f32,
    /// Ferns (bracken) on the floor of the woods, thinner in the open, 0..1.
    #[serde(default)]
    pub ferns: f32,
    /// Wild plants under the trees, in the open and at the water.
    #[serde(default)]
    pub understory: Option<UnderstoryRecipe>,
    /// Ferns on the dark floors of a district's gorges, where no tree
    /// gets enough sun, 0..1.
    #[serde(default)]
    pub gorge_ferns: f32,
    /// Stumps and fallen logs among the trees (of the region's tree kind), 0..1.
    #[serde(default)]
    pub deadwood: f32,
    /// Dead trees standing among the living (the `snag` kind), in loose
    /// groups, 0..1.
    #[serde(default)]
    pub snags: f32,
    /// The kind of the snags (default fen_snag).
    #[serde(default)]
    pub snag: Option<String>,
    /// Trees on the banks of rivers and lakes (the `bank_tree` kind), 0..1.
    #[serde(default)]
    pub bank_trees: f32,
    /// The kind of the bank trees (default willow).
    #[serde(default)]
    pub bank_tree: Option<String>,
    /// The share of the region's roads lined with trees on both sides, 0..1.
    #[serde(default)]
    pub avenues: f32,
    /// The kind of the avenue trees (default poplar).
    #[serde(default)]
    pub avenue_tree: Option<String>,
    /// Metres between the trees of an avenue (default 12).
    #[serde(default)]
    pub avenue_m: Option<f32>,
}

/// A wood of giants ([`crate::continent::giants`]).
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct GiantsRecipe {
    /// Their kind (gold_giant, deep_giant: `KINDS` in the game's `land/giants.rs`).
    pub tree: String,
    /// Metres from trunk to trunk.
    pub apart_m: f32,
    /// The share of the common trees that still stands between them, 0..1:
    /// young ones, that show how large the giants are.
    pub small_trees: f32,
}

/// The wild plants of a region (the game's `land/understory.rs`). In every
/// list a kind named twice gets twice the beds.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct UnderstoryRecipe {
    /// How thick `kinds` stand under the trees, 0..1; fewer in the open.
    #[serde(default)]
    pub amount: f32,
    /// On the floor of the woods, in beds of one kind each with others
    /// strewn in. Without `open` they thin out over the open land too.
    #[serde(default)]
    pub kinds: Vec<String>,
    /// How thick `open` stand, 0..1.
    #[serde(default)]
    pub open_amount: f32,
    /// Over the open land, in the sun.
    #[serde(default)]
    pub open: Vec<String>,
    /// How thick `shore` stand, 0..1.
    #[serde(default)]
    pub shore_amount: f32,
    /// In the shallows and on the wet edge of fresh water.
    #[serde(default)]
    pub shore: Vec<String>,
    /// How thick `trees` stand, 0..1.
    #[serde(default)]
    pub trees_amount: f32,
    /// Small trees, alone and in loose groups.
    #[serde(default)]
    pub trees: Vec<String>,
}

/// Low growth on rocky slopes. Mutate only via the biome recipe.
/// Continent::slope_cover shares its footprint between terrain and brush.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlopeCover {
    pub mat: PaintSet,
    pub spread_m: f32,
    pub share: f32,
}

/// The texture sets of a region's ground, by role.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct GroundRecipe {
    /// The open ground between everything else.
    pub floor: PaintSet,
    /// A second open ground in patches (scrub, grass tufts).
    pub scrub: PaintSet,
    /// Optional moss mats on ledges, using an existing ground material.
    #[serde(default)]
    pub(crate) slope_cover: Option<SlopeCover>,
    /// Share of the open ground under `scrub`, 0..1.
    pub scrub_share: f32,
    /// Size of the scrub patches, metres.
    pub scrub_m: f32,
    /// How softly the scrub patches fade into the floor, 0..0.5 (default
    /// 0.08; wider reads as burnt or worn ground, not cut-out shapes).
    #[serde(default)]
    pub scrub_edge: Option<f32>,
    /// Tall dry grass in the scrub patches, gathered into tussocks, 0..1
    /// (0: the region's `look.wild` everywhere instead).
    #[serde(default)]
    pub tufts: f32,
    /// How green and grassy its open ground is, 0..1, instead of the map's
    /// `look.green` (a fen's peat shows through thin grass).
    #[serde(default)]
    pub green: Option<f32>,
    /// How much its ground keeps its own painted colour between thin grass
    /// (1), rather than Engine's one straw colour (0): a bog's dark peat.
    #[serde(default)]
    pub soil: f32,
    /// Bare flat rock: mesa tops, and outcrops breaking through the floor.
    pub top: PaintSet,
    /// Share of the open floor where rock breaks through, 0..1.
    #[serde(default)]
    pub outcrops: f32,
    /// Cliffs and any steep face (with `strata` for layered rock).
    pub cliff: PaintSet,
    /// Fallen rock at the foot of cliffs and on steep slopes.
    pub talus: PaintSet,
    pub road: PaintSet,
    pub verge: PaintSet,
    /// River and lake banks.
    pub bank: PaintSet,
    /// The sea's beach and its bed (none: pale sand, `beach_sand`). Cold and
    /// burnt coasts name shingle or cinders.
    #[serde(default)]
    pub beach: Option<PaintSet>,
    /// The ground of its fields (`farmland`; none: the floor's set).
    #[serde(default)]
    pub field: Option<PaintSet>,
    /// Two wheel ruts along its roads, in this set (none: plain road).
    #[serde(default)]
    pub ruts: Option<PaintSet>,
    /// A town's trodden lanes and yards in this region (none: the towns'
    /// own grey `trodden_earth`). With it, a town's muddy wheel lines take
    /// the region's ruts too: a desert town is dust and ruts, not mud.
    #[serde(default)]
    pub town_earth: Option<PaintSet>,
    /// A town's paved streets in this region (none: its `road` set). Never
    /// with loose stones: the palette lays town streets on a copy of the set
    /// without them, so no town street is strewn with pebbles.
    #[serde(default)]
    pub town_street: Option<PaintSet>,
    /// Slope (rise per metre) where talus starts and where cliffs start,
    /// for steep ground that is not a mesa (valley sides, road cuts).
    pub steep: [f32; 2],
}

/// A region's mesas: the numbers for Engine's `landform::Mesas`.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
pub struct MesaSpec {
    #[serde(default)]
    pub note: Option<String>,
    pub seed: u32,
    /// Typical size of a mesa and the gaps between them, metres.
    pub scale_m: f32,
    /// Share of the region's land on a first-tier top.
    pub cover: f32,
    /// Rise of the first tier, metres.
    pub height_m: f32,
    pub tiers: u32,
    /// Share of a tier's rise that is sheer cliff, and the cliff's width.
    pub cliff: f32,
    pub cliff_m: f32,
    /// Reach of the talus apron, metres.
    pub talus_m: f32,
    /// How notched the outlines are, 0..1.
    pub ragged: f32,
    /// Clear ground kept round roads, rivers, lakes, places and the coast,
    /// metres (the mesas stand back that far, then rise).
    pub clear_m: f32,
    /// Within this of where a road leaves a town, the cliffs and walled
    /// road cuts lie back into slopes one walks up (fully within 60% of
    /// it), so the land round the gate reads as open to the player:
    /// metres, 0 for none.
    #[serde(default)]
    pub gate_ease_m: f32,
    /// How steep those slopes are, rise per metre: the cliffs are cut back
    /// into the tops until no slope is steeper (their feet stay put).
    #[serde(default = "default_ease_slope")]
    pub ease_slope: f32,
    /// Mini mesas only: none rise where the land under them is steeper than
    /// this over ~60 m (rise per metre), so they stand on flats and gentle
    /// hills, never on a valley side or another mesa.
    #[serde(default = "default_max_slope")]
    pub max_slope: f32,
}

fn default_max_slope() -> f32 {
    0.12
}

fn default_ease_slope() -> f32 {
    0.4
}

/// What a landform makes at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandformSample {
    /// Height added to the ground.
    pub rise: f32,
    /// 1 on a cliff face.
    pub cliff: f32,
    /// 1 at the top of a talus apron, 0 where it runs out.
    pub talus: f32,
    /// 1 on a flat top.
    pub top: f32,
    /// Signed distance to the nearest cliff top, metres (positive on a top).
    pub edge_m: f32,
}

impl Default for LandformSample {
    /// Open land: nothing risen, far from any edge.
    fn default() -> Self {
        LandformSample {
            rise: 0.0,
            cliff: 0.0,
            talus: 0.0,
            top: 0.0,
            edge_m: -1.0e6,
        }
    }
}

/// A shape laid on a region's land (the game gives Engine's mesas).
/// `bias(x, z)` is added to the landform's mass: negative keeps it away.
pub trait Landform: Send + Sync {
    fn sample(&self, x: f32, z: f32, bias: &dyn Fn(f32, f32) -> f32) -> LandformSample;
}

/// Level land where a recipe has mesas: only the game has Engine's.
struct NoMesas;
impl Landform for NoMesas {
    fn sample(&self, _: f32, _: f32, _: &dyn Fn(f32, f32) -> f32) -> LandformSample {
        LandformSample::default()
    }
}

/// The land of the game for a tool that has no Engine: the same heights
/// everywhere but where mesas stand.
pub fn land_without_mesas(data: &std::path::Path, name: &str) -> crate::continent::Continent {
    let map = crate::world::WorldMap::load(data, name).expect("map");
    let patch = crate::Area::load(&data.join("areas"), "suncoast_patch").expect("patch");
    let recipes = RegionRecipes::load(data, name, &map, |_| Arc::new(NoMesas)).expect("recipes");
    crate::continent::Continent::with_recipes(map, Some(Arc::new(patch)), 8., recipes)
}

/// Every region's recipe and landform, in the map's region order.
#[derive(Clone, Default)]
pub struct RegionRecipes {
    pub recipes: Vec<Option<RegionRecipe>>,
    pub landforms: Vec<Option<Arc<dyn Landform>>>,
    /// The landform of each region's [`RegionRecipe::mini_mesas`].
    pub minis: Vec<Option<Arc<dyn Landform>>>,
    /// Things placed by coordinates in the continent's data (pockets,
    /// monuments, delves, hollows, destinations): centre and radius,
    /// metres. Mini mesas stand clear of them.
    pub placed: Vec<([f32; 2], f32)>,
    /// The box round each region's outline: least and most x and z, metres.
    pub homes: Vec<[[f32; 2]; 2]>,
}

/// Without the landforms, which are made from the recipes in no time:
/// [`Self::raise`] whoever reads it back
/// ([`crate::continent::KeptContinent::raise`]).
impl engine_shelf::Keep for RegionRecipes {
    fn put(&self, out: &mut engine_shelf::Out) {
        let RegionRecipes { recipes, landforms: _, minis: _, placed, homes } = self;
        recipes.put(out);
        placed.put(out);
        homes.put(out);
    }
    fn take(from: &mut engine_shelf::In<'_>) -> Result<Self, engine_shelf::Damaged> {
        let recipes = Vec::take(from)?;
        let (placed, homes) = (Vec::take(from)?, Vec::take(from)?);
        Ok(RegionRecipes { placed, homes, ..RegionRecipes::flat(recipes) })
    }
}

/// The continent's data files that place things by coordinates, the list
/// in each that holds them, and the radius kept clear round one without
/// its own `radius_m`, metres.
const PLACED: [(&str, &str, f32); 7] = [
    ("pockets.json", "pockets", 40.0),
    ("monuments.json", "monuments", 45.0),
    ("delves.json", "sites", 60.0),
    ("hollows.json", "sites", 60.0),
    // Those with a dungeon file of their own.
    ("delves.json", "own", 60.0),
    ("hollows.json", "own", 60.0),
    ("destinations.json", "destinations", 30.0),
];

/// Everything [`PLACED`] lists in a continent's data folder.
pub fn placed_things(dir: &Path) -> Result<Vec<([f32; 2], f32)>, AreaError> {
    let mut out = vec![];
    for (file, list, radius) in PLACED {
        let path = dir.join(file);
        if !path.exists() {
            continue;
        }
        let v: serde_json::Value = crate::read(&path)?;
        for item in v.get(list).and_then(|l| l.as_array()).into_iter().flatten() {
            let at = item
                .get("at")
                .or_else(|| item.get("where").and_then(|w| w.get("at")))
                .and_then(|a| a.as_array());
            let xz =
                at.and_then(|a| Some([a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32]));
            // One without coordinates names something placed elsewhere (a
            // map place, a dungeon's camp), which is kept clear as itself.
            let Some(xz) = xz else {
                continue;
            };
            let own = item
                .get("radius_m")
                .and_then(|r| r.as_f64())
                .map(|r| r as f32);
            let aspect = item.get("aspect").and_then(|r| r.as_f64()).unwrap_or(1.0) as f32;
            out.push((xz, own.map_or(radius, |r| r * aspect.max(1.0)).max(radius)));
        }
    }
    Ok(out)
}

/// The box round a region's outline. Its edge winds up to this far out of
/// the outline (`Continent::regions_at`).
fn home(r: &crate::world::Region) -> [[f32; 2]; 2] {
    const WINDS_M: f32 = 70.0;
    let mut home = [[f32::MAX; 2], [f32::MIN; 2]];
    for p in r.outline.iter().flatten() {
        for k in 0..2 {
            home[0][k] = home[0][k].min(p[k] - WINDS_M);
            home[1][k] = home[1][k].max(p[k] + WINDS_M);
        }
    }
    home
}

impl RegionRecipes {
    /// Does region `ri`'s recipe raise the land in forms of its own (mesas,
    /// mini mesas, a district)?
    pub fn shaped(&self, ri: usize) -> bool {
        self.landforms.get(ri).is_some_and(|l| l.is_some())
            || self.minis.get(ri).is_some_and(|l| l.is_some())
            || self
                .recipes
                .get(ri)
                .and_then(Option::as_ref)
                .is_some_and(|r| r.district.is_some())
    }

    /// The recipes in `data/world/<continent>/biomes/` for the map's
    /// regions (by biome id), with the landform `make` builds for each
    /// recipe that has mesas or mini mesas.
    pub fn load(
        data: &Path,
        continent: &str,
        map: &crate::world::WorldMap,
        make: impl Fn(&MesaSpec) -> Arc<dyn Landform>,
    ) -> Result<RegionRecipes, AreaError> {
        let world = data.join("world").join(continent.to_lowercase());
        let dir = world.join("biomes");
        let mut recipes = vec![];
        for r in &map.regions {
            let path = dir.join(format!("{}.json", r.biome));
            let recipe: Option<RegionRecipe> = if path.exists() {
                Some(crate::read(&path)?)
            } else {
                None
            };
            if let Some(rc) = &recipe {
                if rc.id != r.biome {
                    return Err(AreaError(format!(
                        "{}: id {} is not the biome {}",
                        path.display(),
                        rc.id,
                        r.biome
                    )));
                }
            }
            recipes.push(recipe);
        }
        let placed = placed_things(&world)?;
        let homes = map.regions.iter().map(home).collect();
        let mut all = RegionRecipes { placed, homes, ..RegionRecipes::flat(recipes) };
        all.raise(make);
        Ok(all)
    }

    /// Whether every recipe that has a landform is raised.
    pub fn stands(&self) -> bool {
        let recipes = self.recipes.iter().flatten();
        let want = recipes.map(|r| usize::from(r.mesas.is_some()) + usize::from(r.mini_mesas.is_some()));
        want.sum::<usize>() == self.landforms.iter().chain(&self.minis).flatten().count()
    }

    /// The landform `make` builds for each recipe with mesas or mini mesas.
    pub fn raise(&mut self, make: impl Fn(&MesaSpec) -> Arc<dyn Landform>) {
        let of = |spec: fn(&RegionRecipe) -> Option<&MesaSpec>| {
            let recipes = self.recipes.iter().map(Option::as_ref);
            recipes.map(|r| r.and_then(spec).map(&make)).collect()
        };
        self.landforms = of(|r| r.mesas.as_ref());
        self.minis = of(|r| r.mini_mesas.as_ref());
    }

    /// Recipes without landforms (tools and tests that need no Engine).
    pub fn flat(recipes: Vec<Option<RegionRecipe>>) -> RegionRecipes {
        let landforms = vec![None; recipes.len()];
        let minis = landforms.clone();
        RegionRecipes {
            recipes,
            landforms,
            minis,
            placed: vec![],
            homes: vec![],
        }
    }
}

/// The roles of a region's ground, in the order [`GroundRecipe::sets`]
/// lists them.
pub const ROLES: usize = 14;
pub const FLOOR: usize = 0;
pub const SCRUB: usize = 1;
pub const TOP: usize = 2;
pub const CLIFF: usize = 3;
pub const TALUS: usize = 4;
pub const ROAD: usize = 5;
pub const VERGE: usize = 6;
pub const BANK: usize = 7;
pub const RUTS: usize = 8;
pub const FIELD: usize = 9;
pub const TOWN_EARTH: usize = 10;
/// The stone a region's loose rocks are of (recipe `scatter.stone`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Stone {
    /// Grey rock face.
    #[default]
    Granite,
    /// Warm banded beds, like the region's cliffs.
    Sandstone,
    /// White flat-faced blocks broken along the beds, never worn round.
    Chalk,
}

/// A town's paved streets: always a set without loose stones.
pub const TOWN_STREET: usize = 11;
pub const SLOPE_COVER: usize = 12;
pub const BEACH: usize = 13;

/// Shared by the palette allocator and GPU scatter mask compiler.
pub fn region_role_slot(role: &str) -> Option<usize> {
    match role {
        "floor" => Some(FLOOR),
        "scrub" => Some(SCRUB),
        "top" => Some(TOP),
        "cliff" => Some(CLIFF),
        "talus" => Some(TALUS),
        "road" => Some(ROAD),
        "verge" => Some(VERGE),
        "bank" => Some(BANK),
        "beach" => Some(BEACH),
        "ruts" => Some(RUTS),
        "field" => Some(FIELD),
        "town_earth" => Some(TOWN_EARTH),
        _ => None,
    }
}

impl GroundRecipe {
    /// The sets by role: floor, scrub, top, cliff, talus, road, verge,
    /// bank, ruts (the road's own set where it has none), field (the
    /// floor's where it has none), town earth (the towns' `trodden_earth`,
    /// [`EARTH`], where it has none), town street (the road's where it has
    /// none; the palette drops its stones), then slope cover, then the sea's
    /// beach ([`BEACH_SAND`] where it has none).
    pub fn sets(&self) -> [&PaintSet; ROLES] {
        [
            &self.floor,
            &self.scrub,
            &self.top,
            &self.cliff,
            &self.talus,
            &self.road,
            &self.verge,
            &self.bank,
            self.ruts.as_ref().unwrap_or(&self.road),
            self.field.as_ref().unwrap_or(&self.floor),
            self.town_earth.as_ref().unwrap_or(&TRODDEN),
            self.town_street.as_ref().unwrap_or(&self.road),
            self.slope_cover.as_ref().map_or(&self.scrub, |c| &c.mat),
            self.beach.as_ref().unwrap_or(&BEACH_SAND),
        ]
    }

    /// Whether this is ground of lava rock, with molten rock in its cracks.
    pub fn glows(&self) -> bool {
        self.sets().iter().any(|s| s.glow.is_some())
    }
}

/// The ground sets a continent paints with: the Suncoast roles first (turf,
/// verge, soil, field, road, bank: what an authored map paints), then the
/// towns' trodden earth and mud and the crust of the great reefs, then every
/// set a region recipe names that is not there yet. A set is one folder at one tile size.
#[derive(Debug, Clone)]
pub struct Palette {
    pub sets: Vec<PaintSet>,
    /// Per region with a recipe: its roles' places in `sets`.
    pub roles: Vec<Option<[usize; ROLES]>>,
    /// The sets of cave walls and floors under the land, as places in
    /// `sets` ([`Palette::with_under_land`]).
    pub under_land: Option<[usize; 2]>,
    /// How damp the caves are, 0..1 (`UnderLandSpec::damp`).
    pub under_land_damp: f32,
    pub linings: Vec<DungeonLining>,
}

/// Surface layers within the bounds of one loaded dungeon.
#[derive(Debug, Clone)]
pub struct DungeonLining {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub walls: usize,
    pub floors: usize,
    pub tint: crate::data::LiningTint,
    pub damp: f32,
}

/// The towns' trodden earth: the set at [`EARTH`].
static TRODDEN: std::sync::LazyLock<PaintSet> = std::sync::LazyLock::new(|| PaintSet {
    set: "trodden_earth".into(),
    tile_m: 3.0,
    crop: None,
    joints: 0.0,
    strata: None,
    stones: None,
    glow: None,
});

/// The sand of every sea beach whose region names no other.
static BEACH_SAND: std::sync::LazyLock<PaintSet> = std::sync::LazyLock::new(|| PaintSet {
    set: "beach_sand".into(),
    tile_m: 2.6,
    crop: None,
    joints: 0.0,
    strata: None,
    stones: None,
    glow: None,
});

/// Places in [`Palette::sets`] fixed for everyone.
pub const EARTH: usize = 6;
pub const MUD: usize = 7;
/// The living crust on the rock of the great coral reefs.
pub const CORAL: usize = 8;

impl Palette {
    /// Build the complete palette before loading any textures, including cave rock.
    pub fn from_paint(p: &crate::data::Paint, recipes: &RegionRecipes) -> Result<Self, AreaError> {
        let first = [
            p.turf.clone(),
            p.verge.clone(),
            p.soil.clone(),
            p.field.clone(),
            p.road.clone(),
            p.bank.clone(),
        ];
        let surface = Self::new(first, recipes)?;
        match &p.under_land {
            Some(under) => surface.with_under_land(under),
            None => Ok(surface),
        }
    }

    /// `first` are the authored map's six roles; `recipes` the regions'.
    pub fn new(first: [PaintSet; 6], recipes: &RegionRecipes) -> Result<Palette, AreaError> {
        let mut sets: Vec<PaintSet> = first.into();
        for (set, tile_m) in [(TRODDEN.set.as_str(), TRODDEN.tile_m), ("mud", 2.5), ("coral_crust", 3.4)] {
            sets.push(PaintSet {
                set: set.into(),
                tile_m,
                crop: None,
                joints: 0.0,
                strata: None,
                stones: None,
                glow: None,
            });
        }
        // A set with a glow is a layer of its own: the same set elsewhere stays cold.
        let glow_key = |s: &PaintSet| s.glow.as_ref().map(|g| g.key()).unwrap_or_default();
        let mut index: BTreeMap<(String, u32, String), usize> = BTreeMap::new();
        for (i, s) in sets.iter().enumerate() {
            index
                .entry((s.set.clone(), s.tile_m.to_bits(), glow_key(s)))
                .or_insert(i);
        }
        let mut roles = vec![];
        for r in &recipes.recipes {
            roles.push(match r {
                None => None,
                Some(r) => {
                    let mut out = [0; ROLES];
                    for (k, s) in r.ground.sets().iter().enumerate() {
                        if matches!(k, TOWN_STREET | TOWN_EARTH) {
                            continue; // below, once every role's stones are in
                        }
                        let key = (s.set.clone(), s.tile_m.to_bits(), glow_key(s));
                        out[k] = match index.get(&key) {
                            Some(&i) => {
                                if sets[i].strata.is_none() && s.strata.is_some() {
                                    sets[i].strata = s.strata.clone();
                                }
                                if sets[i].stones.is_none() && s.stones.is_some() {
                                    sets[i].stones = s.stones.clone();
                                }
                                i
                            }
                            None => {
                                sets.push((*s).clone());
                                index.insert(key, sets.len() - 1);
                                sets.len() - 1
                            }
                        };
                    }
                    Some(out)
                }
            });
        }
        // The GPU scatters by layer even where no CPU stones were authored.
        let mut scattered = vec![false; sets.len()];
        for (r, slots) in recipes.recipes.iter().zip(&roles) {
            let (Some(r), Some(slots)) = (r, slots) else {
                continue;
            };
            for role in r.gpu_scatter.iter().flat_map(|spec| &spec.roles) {
                if let Some(slot) = region_role_slot(role).filter(|&i| i != TOWN_EARTH) {
                    scattered[slots[slot]] = true;
                }
            }
        }
        for (r, out) in recipes.recipes.iter().zip(roles.iter_mut()) {
            let (Some(r), Some(out)) = (r, out.as_mut()) else {
                continue;
            };
            // The GPU uses a global mask by layer. A town floor cannot
            // inherit a biome's pebble scatter just because the art matches.
            for slot in [TOWN_STREET, TOWN_EARTH] {
                let want = r.ground.sets()[slot];
                out[slot] = match sets.iter().enumerate().position(|(i, s)| {
                    s.set == want.set
                        && s.tile_m == want.tile_m
                        && s.stones.is_none()
                        && s.glow.is_none()
                        && !scattered.get(i).copied().unwrap_or(false)
                }) {
                    Some(i) => i,
                    None => {
                        sets.push(PaintSet {
                            stones: None,
                            glow: None,
                            ..want.clone()
                        });
                        sets.len() - 1
                    }
                };
            }
        }
        // Dedicated micro-recipe pocket ground sets, registered once by name
        // (resolved via `Palette::index_of`, never hardcoded indices).
        for (set, tile_m) in [
            ("scorched_earth", 3.5f32),
            ("wildfire_ash", 6.8),
            ("pocket_ash_soft", 4.2),
            ("travertine", 3.5),
            ("moss_hollow", 3.2),
            ("alkali_crust", 3.5),
            ("gravel", 3.0),
            ("reef_rock", 3.4),
        ] {
            if !sets.iter().any(|s| s.set == set) {
                let key = (set.to_string(), tile_m.to_bits(), String::new());
                sets.push(PaintSet {
                    set: set.into(),
                    tile_m,
                    crop: None,
                    joints: 0.0,
                    strata: None,
                    stones: None,
                    glow: None,
                });
                index.insert(key, sets.len() - 1);
            }
        }
        if sets.len() > MAX_SETS {
            return Err(AreaError(format!(
                "the regions need {} ground texture sets, but Engine supports at most {MAX_SETS}",
                sets.len()
            )));
        }
        let palette = Palette {
            sets,
            roles,
            under_land: None,
            under_land_damp: 0.0,
            linings: vec![],
        };
        palette.streets_without_stones()?;
        Ok(palette)
    }

    /// Every town street lies on a set without loose stones (the authored
    /// map's road, place 4, included).
    pub fn streets_without_stones(&self) -> Result<(), AreaError> {
        let streets = self
            .roles
            .iter()
            .flatten()
            .flat_map(|r| [r[TOWN_STREET], r[TOWN_EARTH]]);
        for i in streets.chain([4]) {
            if let Some(st) = self.sets.get(i).filter(|s| s.stones.is_some()) {
                return Err(AreaError(format!(
                    "town streets lie on `{}`, which has loose stones",
                    st.set
                )));
            }
        }
        Ok(())
    }

    /// Add the sets of cave walls and floors (`spec`), each once.
    pub fn with_under_land(
        mut self,
        spec: &crate::data::UnderLandSpec,
    ) -> Result<Palette, AreaError> {
        let layers = self.cave_layers(&spec.walls, &spec.floors)?;
        if !(0.0..=1.0).contains(&spec.damp) {
            return Err(AreaError(format!("cave damp {} must be 0..1", spec.damp)));
        }
        self.under_land = Some(layers);
        self.under_land_damp = spec.damp;
        Ok(self)
    }

    /// Add only finishes in use. The bounds come from the same dungeon
    /// that carves the terrain, including its access shafts.
    pub fn with_linings(
        mut self,
        paint: &crate::data::Paint,
        dungeons: &[Arc<crate::dungeon::Warren>],
    ) -> Result<Self, AreaError> {
        // An open pit lies under the sky, so its stone is painted like the land's, and only the
        // first sets can be painted: they come before the stone of all the rooms.
        for w in dungeons.iter().filter(|w| w.file().pit.is_some()) {
            let Some(finish) = w.file().lining.as_deref().and_then(|l| paint.linings.get(l)) else {
                continue;
            };
            if self.cave_layers(&finish.walls, &finish.floors)?.into_iter().any(|i| i >= MAX_SETS) {
                return Err(AreaError(format!("{}: no ground set is left to paint its open pit with (at most {MAX_SETS})", w.id())));
            }
        }
        let places = dungeons
            .iter()
            .flat_map(|w| w.linings().into_iter().map(move |l| (w.id(), l)));
        for (id, (name, min, max)) in places {
            let finish = paint.linings.get(name).ok_or_else(|| {
                AreaError(format!("{id}: unknown dungeon lining '{name}'"))
            })?;
            let [walls, floors] = self.cave_layers(&finish.walls, &finish.floors)?;
            self.linings.push(DungeonLining {
                min,
                max,
                walls,
                floors,
                tint: finish.tint,
                damp: finish.damp,
            });
        }
        Ok(self)
    }

    fn cave_layers(&mut self, walls: &PaintSet, floors: &PaintSet) -> Result<[usize; 2], AreaError> {
        let mut place = |want: &PaintSet| -> usize {
            if let Some(i) = self
                .sets
                .iter()
                .position(|s| s.set == want.set && s.tile_m == want.tile_m)
            {
                if self.sets[i].strata.is_none() {
                    self.sets[i].strata = want.strata.clone();
                }
                if self.sets[i].stones.is_none() {
                    self.sets[i].stones = want.stones.clone();
                }
                return i;
            }
            self.sets.push(want.clone());
            self.sets.len() - 1
        };
        let walls = place(walls);
        let floors = place(floors);
        if self.sets.len() > MAX_SETS_WITH_CAVES {
            return Err(AreaError(format!(
                "the ground and caves need {} texture sets, but Engine supports at most {MAX_SETS_WITH_CAVES}",
                self.sets.len()
            )));
        }
        self.streets_without_stones()?;
        Ok([walls, floors])
    }

    /// The sets that lie on ground one can stand on and never up a wall:
    /// meadows, fields, roads, streets, shores. A set a region also clads
    /// its slopes or rock with is none of them.
    pub fn level_only(&self) -> Vec<usize> {
        const STEEP: [usize; 4] = [TOP, CLIFF, TALUS, SLOPE_COVER];
        let roles = || self.roles.iter().flatten();
        // (A region without a slope cover names its scrub there: `GroundRecipe::sets`.)
        let steep: Vec<usize> = roles()
            .flat_map(|r| STEEP.into_iter().filter(|&k| k != SLOPE_COVER || r[k] != r[SCRUB]).map(|k| r[k]))
            .collect();
        let level = roles().flat_map(|r| (0..ROLES).filter(|k| !STEEP.contains(k)).map(|k| r[k]));
        let mut out: Vec<usize> = level.chain([EARTH, MUD]).filter(|i| !steep.contains(i)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Look up a ground texture set's layer index by its folder name.
    pub fn index_of(&self, set: &str) -> Option<usize> {
        self.sets.iter().position(|s| s.set == set)
    }
}

/// Use the same capacity as Engine's renderer, including for offline maps.
/// So many sets the land can be painted with, and so many there can be with
/// the stone of the caves and dungeons, which is never painted.
pub use engine_procgen::{MAX_GROUND_LAYERS as MAX_SETS, MAX_GROUND_SETS as MAX_SETS_WITH_CAVES};

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(biome: &str) -> RegionRecipe {
        let path = solvane_base::repo::data().join("world/veridia/biomes")
            .join(format!("{biome}.json"));
        crate::read(&path).expect("recipe")
    }

    fn set(name: &str, tile_m: f32) -> PaintSet {
        PaintSet {
            set: name.into(),
            tile_m,
            crop: None,
            joints: 0.0,
            strata: None,
            stones: None,
            glow: None,
        }
    }

    #[test]
    fn a_tint_that_makes_rocks_black_is_refused() {
        let laid = |tint: &str| {
            let mut own = serde_json::json!({ "tree": "spruce" });
            own["rock_tint"] = tint.into();
            serde_json::from_value::<ScatterRecipe>(own).map(|s| s.rock_tint)
        };
        assert!(laid("#BDB7DC").unwrap().is_some());
        // The Sundered Fjord's rocks stood in the snow as black holes.
        assert!(laid("#625F73").is_err());
    }

    #[test]
    fn veridia_surface_and_caves_fit_together() {
        let data = solvane_base::repo::data();
        let map = crate::world::WorldMap::load(&data, "veridia").unwrap();
        let recipes =
            RegionRecipes::flat(map.regions.iter().map(|r| Some(recipe(&r.biome))).collect());
        let biome: crate::data::Biome =
            crate::read(&data.join("areas/biomes/suncoast_downs.json")).unwrap();
        let paint = biome.ground.paint.unwrap();
        let mut pal = Palette::from_paint(&paint, &recipes).unwrap();
        let [walls, floors] = pal.under_land.unwrap();
        let caves = paint.under_land.as_ref().unwrap();
        assert_eq!(pal.sets[walls].set, caves.walls.set);
        assert_eq!(pal.sets[floors].set, caves.floors.set);
        assert!(pal.sets.len() <= MAX_SETS);
        // The stone of every dungeon with them, as the game lays them all at
        // once: with one set too many it does not start (0.829).
        for (name, finish) in &paint.linings {
            if let Err(e) = pal.cave_layers(&finish.walls, &finish.floors) {
                panic!("lining {name}: {e:?}");
            }
        }
        // Straw ran up the rock of Solkara: it is a meadow's, and no wall's.
        let level = pal.level_only();
        let is_level = |set: &str| level.contains(&pal.index_of(set).unwrap());
        assert!(is_level("hay_meadow") && is_level("red_track") && is_level("basalt_setts"));
        assert!(!is_level("basalt_face") && !is_level("pine_moss") && !is_level("basalt_scree"));
        println!("{} of {MAX_SETS_WITH_CAVES} texture sets", pal.sets.len());
    }

    /// Basalt lies under walls of basalt and under no others. (The Veil of Flame came with
    /// grey granite under black basalt, and only a slow test asked.)
    #[test]
    fn basalt_scree_lies_under_basalt_walls_only() {
        let map = crate::world::WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
        let mut basalt = 0;
        for r in map.regions.iter().map(|r| recipe(&r.biome)) {
            let is_basalt = r.ground.cliff.set == "basalt_face";
            assert_eq!(r.ground.talus.set == "basalt_scree", is_basalt, "{}", r.id);
            basalt += usize::from(is_basalt);
        }
        assert!(basalt > 5, "only {basalt} regions of basalt");
    }

    #[test]
    fn sewer_linings_share_layers_and_leave_natural_caves_alone() {
        let data = solvane_base::repo::data();
        let biome: crate::data::Biome =
            crate::read(&data.join("areas/biomes/suncoast_downs.json")).unwrap();
        let mut paint = biome.ground.paint.unwrap();
        let sites = ["underways", "gnollcrag_warrens", "cinderwick_under_vaults"].map(|id| {
            Arc::new(crate::dungeon::Warren::load(&data.join("dungeons"), id).unwrap())
        });
        let base = Palette::from_paint(&paint, &RegionRecipes::default()).unwrap();
        let pal = base.clone().with_linings(&paint, &sites).unwrap();
        assert_eq!(pal.under_land, base.under_land);
        // Each site's own stone comes first, over its whole box. Its wings and
        // rooms follow, so they win over it where they lie.
        let boxes: Vec<_> = sites.iter().flat_map(|s| s.linings()).collect();
        assert_eq!(pal.linings.len(), boxes.len());
        for (lining, (name, min, max)) in pal.linings.iter().zip(&boxes) {
            let pair = &paint.linings[*name];
            assert_eq!((lining.min, lining.max), (*min, *max));
            assert_eq!(pal.sets[lining.walls].set, pair.walls.set, "{name}");
            assert_eq!(pal.sets[lining.floors].set, pair.floors.set, "{name}");
        }
        for site in [&sites[0], &sites[2]] {
            let whole = site.linings().remove(0);
            assert_eq!(whole.0, "cinderwick_drains");
            assert_eq!((whole.1, whole.2), site.bounds());
        }
        // The warren is dug earth, but for the rooms the garrison built there.
        let dug = sites[1].linings();
        assert!(!dug.is_empty() && dug.iter().all(|(name, min, max)| *name == "concord_ashlar" && (*min, *max) != sites[1].bounds()));
        paint.linings.clear();
        let error = base.with_linings(&paint, &sites).unwrap_err();
        assert!(error.0.contains("cinderwick_drains"));
    }

    /// The game stopped at the Quarry of Ur-Korrath once the rooms of other places had taken
    /// the sets that the land can be painted with (1.172).
    #[test]
    fn the_stone_of_an_open_pit_comes_before_that_of_the_rooms() {
        let data = solvane_base::repo::data();
        let biome: crate::data::Biome = crate::read(&data.join("areas/biomes/suncoast_downs.json")).unwrap();
        let paint = biome.ground.paint.unwrap();
        let sites = ["underways", "quarry_of_ur_korrath"].map(|id| Arc::new(crate::dungeon::Warren::load(&data.join("dungeons"), id).unwrap()));
        let with = |sets: usize| {
            let mut pal = Palette::from_paint(&paint, &RegionRecipes::default()).unwrap();
            pal.sets.extend((pal.sets.len()..sets).map(|i| set(&format!("surface_{i}"), 3.0)));
            pal.with_linings(&paint, &sites)
        };
        let pal = with(MAX_SETS - 2).unwrap();
        let stone = &paint.linings["ur_korrath"];
        assert!([&stone.walls, &stone.floors].iter().all(|s| pal.index_of(&s.set).unwrap() < MAX_SETS));
        assert!(with(MAX_SETS).is_err());
    }

    #[test]
    fn cave_sets_can_go_past_the_painted_ones_and_fill_the_palette() {
        let caves = crate::data::UnderLandSpec {
            walls: set("cave_walls", 2.0),
            floors: set("cave_floors", 2.0),
            damp: 0.3,
        };
        let first = ["turf", "verge", "soil", "field", "road_flags", "bank"].map(|s| set(s, 3.0));
        let surface = |count| {
            let mut pal = Palette::new(first.clone(), &RegionRecipes::default()).unwrap();
            pal.sets
                .extend((pal.sets.len()..count).map(|i| set(&format!("surface_{i}"), 3.0)));
            pal
        };
        for n in [63, 126, 127, MAX_SETS_WITH_CAVES - 2] {
            let pal = surface(n).with_under_land(&caves).unwrap();
            assert_eq!(pal.under_land, Some([n, n + 1]));
            assert_eq!(pal.with_under_land(&caves).unwrap().sets.len(), n + 2);
        }
        assert!(surface(MAX_SETS_WITH_CAVES - 1).with_under_land(&caves).is_err());
    }

    #[test]
    fn red_earth_pads_do_not_share_the_bloodsteppe_pebble_layer() {
        for swap in [false, true] {
            let mut list = vec![
                Some(recipe("the_eastern_bloodsteppe")),
                Some(recipe("grom_vash_the_red_crags")),
            ];
            if swap {
                list.reverse();
            }
            let first =
                ["turf", "verge", "soil", "field", "road_flags", "bank"].map(|s| set(s, 3.0));
            let pal = Palette::new(first, &RegionRecipes::flat(list)).unwrap();
            let floor = pal.roles[usize::from(swap)].unwrap()[FLOOR];
            let pad = pal.roles[usize::from(!swap)].unwrap()[TOWN_EARTH];
            assert_eq!(pal.sets[pad].set, "red_trampled");
            assert_ne!(floor, pad);
            assert!(pal.sets[floor].stones.is_some() && pal.sets[pad].stones.is_none());
        }
    }

    /// No town street is strewn with loose stones: a region's road keeps its
    /// stones, its towns' streets lie on the same set without them, or on
    /// the region's own `town_street` (Valenport's limestone setts).
    #[test]
    fn town_streets_have_no_loose_stones() {
        let crags = recipe("grom_vash_the_red_crags");
        let valen = recipe("valenport_the_harbor_wards");
        let first = ["turf", "verge", "soil", "field", "road_flags", "bank"].map(|s| set(s, 3.0));
        let recipes = RegionRecipes::flat(vec![Some(crags), Some(valen)]);
        let pal = Palette::new(first, &recipes).expect("palette");
        for r in pal.roles.iter().flatten() {
            assert!(
                pal.sets[r[ROAD]].stones.is_some(),
                "the road keeps its stones"
            );
            assert!(
                pal.sets[r[TOWN_STREET]].stones.is_none(),
                "the street has none"
            );
        }
        let crags = pal.roles[0].unwrap();
        assert_eq!(pal.sets[crags[TOWN_STREET]].set, pal.sets[crags[ROAD]].set);
        assert_eq!(
            pal.sets[pal.roles[1].unwrap()[TOWN_STREET]].set,
            "limestone_setts"
        );
        // An authored map whose road has stones is refused.
        let mut stony = first_with_stony_road();
        stony[4].stones = Some(crate::data::StonesSpec {
            amount: 0.3,
            size: 0.1,
            color: Srgb([255; 3]),
        });
        assert!(Palette::new(stony, &RegionRecipes::flat(vec![])).is_err());
    }

    fn first_with_stony_road() -> [PaintSet; 6] {
        ["turf", "verge", "soil", "field", "road_flags", "bank"].map(|s| set(s, 3.0))
    }
}
