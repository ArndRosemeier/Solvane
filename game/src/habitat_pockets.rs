//! Streamed rendering of the 17 open-land habitat pocket kinds + `den` overlay
//! (`areas::places::HabitatPocketPlan`).
//!
//! Architecture (hitch-free):
//! - [`PreparedHabitatModels::prepare`] runs strictly on `LandLoader`'s
//!   background thread alongside `Models` and `PocketAssets`, reusing
//!   `Looks` and `PocketAssets` without double-decoding textures or `.glb`s,
//!   and pre-baking the weathered rubble barrow trilithon doorways and
//!   Concord ashlar wall-stub LOD variants (with `IvyGrowth` and `LedgeGrowth`).
//! - [`HabitatModels::register`] registers the prepared LOD chains into `World`
//!   once during loading.
//! - [`populate_tile`] runs inside `Land::populate` on stream worker tiles:
//!   it queries only `HabitatPocketPlan::in_tile`, clips every piece strictly
//!   to the tile bounds, and emits `tile.place(lod_id, place)` +
//!   `tile.add_solid(...)` (Engine `MegaInstances`, zero main-thread work).

use solvane_base::flat;
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};

use engine::glam::Mat4;
use engine::prelude::*;
use engine::stream::Tile;
use solvane_areas::continent::Continent;
use solvane_areas::noise::Rng;
use solvane_areas::places::{HabitatPocketPlan, ResolvedHabitatPocket, ResolvedHabitatTerrain};
use solvane_areas::Piece;

use crate::land::{add_box, Footing, Looks, Models, WallSet};
use crate::pockets::PocketAssets;

pub use perch_rocks::{rock_top, settle_perches};

mod perch_rocks;
mod rocks;
mod ruins;
mod water;
mod woods;

/// The habitat and camp `.glb` props, the 3 gnoll camp-stage `.glb`s and the
/// caravan camp's own (paths relative to
/// `game/assets/props`).
pub const HABITAT_PROP_FILES: &[(&str, &str)] = &[
    ("campfire_ring", "pockets/prop_campfire_ring.glb"),
    ("tent_canvas", "pockets/prop_tent_canvas.glb"),
    ("camp_banner", "pockets/prop_camp_banner.glb"),
    ("termite_mound", "pockets/prop_termite_mound.glb"),
    ("den_mouth", "pockets/prop_den_mouth.glb"),
    ("root_plate", "pockets/prop_root_plate.glb"),
    ("rag_stake", "pockets/prop_rag_stake.glb"),
    ("meadow_wildflowers", "pockets/plant_meadow_wildflowers.glb"),
    ("fallen_giant_trunk", "pockets/prop_fallen_giant_trunk.glb"),
    ("gnoll_scaffold", "gnoll/scaffold.glb"),
    ("gnoll_brazier", "gnoll/brazier.glb"),
    ("gnoll_banner", "gnoll/banner.glb"),
    // The caravan camp of the Nomad Caravan Oasis (encampment.rs).
    ("orc_yurt", "camps/prop_orc_yurt.glb"),
    ("hide_rug", "camps/prop_hide_rug.glb"),
    ("pelt", "camps/prop_pelt.glb"),
    ("firewood_heap", "camps/prop_firewood_heap.glb"),
    ("cook_spit", "camps/prop_cook_spit.glb"),
    ("caravan_cart", "camps/prop_caravan_cart.glb"),
    // The Dawnwarden watch-camp of Hanging-Tree Crossroads (encampment.rs).
    ("hanging_oak", "camps/prop_hanging_oak.glb"),
    ("wall_tent", "camps/prop_wall_tent.glb"),
    ("gibbet_cage", "camps/prop_gibbet_cage.glb"),
    ("watchtower", "camps/prop_watchtower.glb"),
    ("sun_banner", "camps/prop_sun_banner.glb"),
    ("stake_palisade", "camps/prop_stake_palisade.glb"),
    ("supply_crates", "camps/prop_supply_crates.glb"),
    ("boardwalk", "camps/prop_boardwalk.glb"),
    ("drowned_cottage", "camps/prop_drowned_cottage.glb"),
    ("drowned_cottage_fallen", "camps/prop_drowned_cottage_fallen.glb"),
    ("drowned_stone_house", "camps/prop_drowned_stone_house.glb"),
    ("chapel_tower_ruin", "camps/prop_chapel_tower_ruin.glb"),
    ("stone_well", "camps/prop_stone_well.glb"),
    ("fallen_cross", "camps/prop_fallen_cross.glb"),
    ("broken_fence", "camps/prop_broken_fence.glb"),
    ("cypress_knees", "camps/prop_cypress_knees.glb"),
    ("drowned_stump", "camps/prop_drowned_stump.glb"),
    ("lily_pads", "camps/prop_lily_pads.glb"),
    ("floating_debris", "camps/prop_floating_debris.glb"),
    // The camps of a war front and the ground between them (camps/war_camp.rs).
    ("war_drum", "camps/prop_war_drum.glb"),
    ("bone_pile", "pockets/prop_bone_pile.glb"),
    ("felled_abatis", "pockets/prop_felled_abatis.glb"),
    ("burned_cart_wreck", "pockets/prop_burned_cart_wreck.glb"),
    ("goblin_scrap_pile", "pockets/prop_goblin_scrap_pile.glb"),
    ("antler_totem", "pockets/prop_antler_totem.glb"),
    ("war_banner", "camps/prop_war_banner.glb"),
    ("spear_litter", "camps/prop_war_spears.glb"),
    ("shield_litter", "camps/prop_war_shield.glb"),
    ("water_trough", "pockets/prop_water_trough.glb"),
    ("wheelbarrow", "pockets/prop_wheelbarrow.glb"),
    ("log_bench", "pockets/prop_half_log_bench.glb"),
    ("cordwood", "pockets/prop_log_stack_skids.glb"),
    ("flour_sacks", "pockets/prop_flour_sacks.glb"),
    ("barrel", "pockets/prop_barrel.glb"),
    ("crate", "pockets/prop_crate.glb"),
    ("bedroll", "pockets/prop_bedroll.glb"),
    ("stone_cairn", "pockets/prop_stone_cairn.glb"),
    ("headstone", "thornwall/prop_thornwall_headstone_shoulder.glb"),
    ("headstone_round", "thornwall/prop_thornwall_headstone_round.glb"),
    ("pyre", "marches/prop_marches_pyre.glb"),
    ("coffin", "marches/prop_marches_coffin.glb"),
    ("coffin_open", "marches/prop_marches_coffin_open.glb"),
    ("ash_jars", "marches/prop_marches_jars.glb"),
    ("ledger", "marches/prop_marches_ledger.glb"),
    ("linen_rack", "marches/prop_marches_linen.glb"),
    ("field_bell", "marches/prop_marches_bell.glb"),
    ("sun_awning", "coast/prop_coast_awning.glb"),
    ("shield_rack", "coast/prop_coast_shield_rack.glb"),
    ("sun_shield", "coast/prop_coast_shield_fallen.glb"),
    ("serpent_idol", "coast/prop_coast_serpent_idol.glb"),
    ("fang_stone", "coast/prop_coast_fang.glb"),
    ("scale_hut", "coast/prop_coast_scale_hut.glb"),
    ("terrace_wall", "coast/prop_coast_terrace_wall.glb"),
    ("slab_wall", "frost/prop_frost_slab_wall.glb"),
    ("mammoth_tusk", "frost/prop_frost_tusk.glb"),
    ("mammoth_bones", "frost/prop_frost_bones.glb"),
    ("hide_tent", "frost/prop_frost_hide_tent.glb"),
    ("war_horn", "frost/prop_frost_horn.glb"),
    ("giant_hammer", "frost/prop_frost_hammer.glb"),
    ("nest_sail", "frost/prop_frost_sail.glb"),
    ("ice_spire", "frost/prop_frost_ice_spire.glb"),
    ("claw_furrow", "frost/prop_frost_furrow.glb"),
    ("egg_shell", "frost/prop_frost_shell.glb"),
    ("egg_nest", "crown/prop_dragon_egg_nest.glb"),
    ("dragon_skull", "crown/prop_dragon_skull.glb"),
    ("rune_anvil", "crown/prop_giant_rune_anvil.glb"),
    ("giant_bowl", "lights/prop_light_giant_fire_bowl.glb"),
    ("sun_bowl", "lights/prop_light_sun_bowl.glb"),
    ("serpent_bowl", "lights/prop_light_serpent_bowl.glb"),
    ("fallen_column", "pockets/prop_concord_column_drum.glb"),
    ("column_base", "pockets/prop_concord_column_base.glb"),
];

/// Any habitat/camp `.glb` prop missing under `game_root/assets/props`.
pub fn missing_files(game_root: &Path) -> Vec<PathBuf> {
    let dir = game_root.join("assets/props");
    HABITAT_PROP_FILES
        .iter()
        .map(|(_, rel)| dir.join(rel))
        .filter(|p| !p.is_file())
        .collect()
}

/// Pre-baked architectural masonry + companion vegetation LODs (prepared off
/// the main thread).
#[derive(engine_shelf::Keep)]
struct PreparedStructure {
    stone: Vec<(PreparedMesh, f32)>,
    ivy: Option<Vec<(PreparedMesh, f32)>>,
    ledge: Option<Vec<(PreparedMesh, f32)>>,
    half_extents: Vec3,
}

/// Background-prepared habitat pocket & camp stage meshes ready for
/// `World::spawn_lod_prepared` without main-thread decoding or mesh generation.
#[derive(engine_shelf::Keep)]
pub struct PreparedHabitatModels {
    /// The bodies of props that are read off their parts.
    prop_bodies: BTreeMap<&'static str, Vec<Footing>>,
    /// Loaded multi-material `.glb` props by key, kept here so `camps::dress`
    /// can reuse them without re-reading disk on the main thread.
    pub(crate) props: BTreeMap<&'static str, Vec<PreparedMesh>>,
    mossy_boulder: Vec<Rock>,
    mossy_slab: Vec<Rock>,
    granite_block: Vec<Rock>,
    granite_slab: Vec<Rock>,
    granite_boulder: Vec<Rock>,
    limestone_block: Vec<Rock>,
    limestone_slab: Vec<Rock>,
    limestone_boulder: Vec<Rock>,
    sandstone_block: Vec<Rock>,
    sandstone_slab: Vec<Rock>,
    sandstone_boulder: Vec<Rock>,
    limestone_monolith: Vec<Rock>,
    barrow_doors: Vec<PreparedStructure>,
    concord_stubs: Vec<PreparedStructure>,
}

/// Registered `LodId`s for a pre-baked architectural structure.
#[derive(Clone, Copy)]
struct BakedStructure {
    stone: LodId,
    ivy: Option<LodId>,
    ledge: Option<LodId>,
    half_extents: Vec3,
}

/// Registered `LodId`s for streamed habitat pocket placement inside `Land`.
#[derive(Clone)]
pub struct HabitatModels {
    termite_mound: Vec<LodId>,
    den_mouth: Vec<LodId>,
    root_plate: Vec<LodId>,
    rag_stake: Vec<LodId>,
    meadow_wildflowers: Vec<LodId>,
    fallen_giant_trunk: Vec<LodId>,
    spider_web_funnel: Vec<LodId>,
    spider_cocoon: Vec<LodId>,
    roost_nest: Vec<LodId>,
    stone_cairn: Vec<LodId>,
    bone_pile: Vec<LodId>,
    shelf_fungi: Vec<LodId>,
    concord_column_base: Vec<LodId>,
    concord_column_drum: Vec<LodId>,
    mossy_boulder: Vec<LodId>,
    mossy_slab: Vec<LodId>,
    granite_block: Vec<LodId>,
    granite_slab: Vec<LodId>,
    granite_boulder: Vec<LodId>,
    limestone_block: Vec<LodId>,
    limestone_slab: Vec<LodId>,
    limestone_boulder: Vec<LodId>,
    sandstone_block: Vec<LodId>,
    sandstone_slab: Vec<LodId>,
    sandstone_boulder: Vec<LodId>,
    limestone_monolith: Vec<LodId>,
    barrow_doors: Vec<BakedStructure>,
    concord_stubs: Vec<BakedStructure>,
    /// What of each rock stops a walker, read off its own shape.
    bodies: BTreeMap<LodId, Footing>,
}

/// Props one walks through on purpose: flowers, webs, bones, fungi.
const SOFT_PROPS: [&str; 6] =
    ["meadow_wildflowers", "spider_web_funnel", "spider_cocoon", "roost_nest", "bone_pile", "shelf_fungi"];

/// The bodies of what has ways into it or lies about at any turn. The other
/// props are given a post or a box where they are put.
fn prop_bodies(props: &BTreeMap<&'static str, Vec<PreparedMesh>>) -> BTreeMap<&'static str, Vec<Footing>> {
    [("den_mouth", 0.3), ("fallen_giant_trunk", 0.4), ("concord_column_base", 0.3), ("concord_column_drum", 0.3)]
        .into_iter()
        .map(|(key, cell)| {
            let parts = props.get(key).map_or(&[][..], |p| p);
            (key, parts.iter().map(|m| crate::land::made_body(m.built(), cell)).collect())
        })
        .collect()
}

/// A rock as the loading thread makes it: its levels of detail and its body.
#[derive(engine_shelf::Keep)]
struct Rock {
    levels: Vec<(PreparedMesh, f32)>,
    body: Footing,
}

impl Rock {
    fn new(r: &RockModel, k: f32) -> Self {
        let levels = vec![
            (r.near.clone().prepare(), 38.0 * k),
            (r.mid.clone().prepare(), 115.0 * k),
            (r.far.clone().prepare(), 420.0 * k),
        ];
        Self { levels, body: crate::land::rock_body(&r.far) }
    }
}

/// Build sharp-faceted jointed Engine rock LODs textured with a real PBR
/// `TextureLayer` (`granite`, `bedded_limestone`, `sandstone_boulder`, `limestone`),
/// clearing dark grey vertex colors first so the texture renders crisp and true.
/// The model seeds of the jointed habitat rocks: granite, limestone and
/// sandstone (by [`RockFamily`]), each as block, slab and boulder.
const ROCK_SEEDS: [[&[u32]; 3]; 3] = [
    [&[641, 642, 643], &[644, 645], &[646, 647]],
    [&[651, 652, 653], &[654, 655], &[656, 657]],
    [&[671, 672, 673], &[674, 675], &[676, 677]],
];

fn build_textured_rocks(
    looks: &Looks,
    shape: RockShape,
    seeds: &[u32],
    tex: &str,
    growth: Option<Growth>,
    dist_k: f32,
) -> EngineResult<Vec<Rock>> {
    let raw = build_all(seeds, |&s| rock_model_with(shape, s, None))?;
    let mut out = Vec::with_capacity(raw.len());
    for mut r in raw {
        r.near.paint_all(rgb(255, 255, 255));
        r.mid.paint_all(rgb(255, 255, 255));
        r.far.paint_all(rgb(255, 255, 255));
        r.near = looks.finish(r.near, tex)?;
        r.mid = looks.finish(r.mid, tex)?;
        r.far = looks.finish(r.far, tex)?;
        if let Some(g) = growth {
            r.near.set_growth(g)?;
            r.mid.set_growth(g)?;
            r.far.set_growth(g)?;
        }
        out.push(Rock::new(&r, dist_k));
    }
    Ok(out)
}

fn prepare_ivy_levels(m: &IvyModel) -> Vec<(PreparedMesh, f32)> {
    m.lod_levels()
        .into_iter()
        .map(|l| (l.mesh.prepare(), l.max_distance))
        .collect()
}

fn prepare_ledge_levels(m: &LedgeModel) -> Vec<(PreparedMesh, f32)> {
    m.lod_levels()
        .into_iter()
        .map(|l| (l.mesh.prepare(), l.max_distance))
        .collect()
}

/// Pre-bake one weathered rubble-stone barrow trilithon doorway (2 upright
/// jamb slabs + massive capstone lintel + deeply recessed dark stone passage
/// shadow backing), plus turf/moss `LedgeGrowth` and trailing `IvyGrowth`.
fn build_barrow_door(looks: &Looks, variant: u32) -> EngineResult<PreparedStructure> {
    let seed = 0xBA40_0001u32.wrapping_add(variant.wrapping_mul(97));
    let spec = Masonry {
        missing: 0.006,
        ruin: 0.16,
        ..Masonry::default()
    };
    let jamb_s = Vec3::new(0.68, 2.55, 1.45);
    let lintel_s = Vec3::new(3.25, 0.64, 1.65);

    let mut near = Mesh::new();
    let left_jamb = masonry_box(jamb_s, &spec, seed)?;
    let right_jamb = masonry_box(jamb_s, &spec, seed + 1)?;
    let lintel = masonry_box(lintel_s, &spec, seed + 2)?;
    near.append_translated(&left_jamb, Vec3::new(-1.08, -0.35, 0.0))?;
    near.append_translated(&right_jamb, Vec3::new(1.08, -0.35, 0.0))?;
    near.append_translated(&lintel, Vec3::new(0.0, 2.08, 0.0))?;
    let mut near = looks.finish(near, "rubble")?;
    near.set_growth(Growth {
        moss: 0.68,
        lichen: 0.55,
        stains: 0.45,
    })?;

    // Recessed dark stone passage shadow backing so the barrow mouth reads
    // unmistakably as a deep dark entrance into the burial mound.
    let mut backing = Mesh::new();
    add_box(
        &mut backing,
        &Mat4::from_translation(Vec3::new(0.0, -0.25, -0.68)),
        Vec3::new(1.85, 2.40, 0.36),
        rgb(6, 8, 7),
    )?;
    near.append_translated(&backing, Vec3::ZERO)?;

    // Far LOD silhouette.
    let mut far = Mesh::new();
    let stone_col = rgb(165, 162, 152);
    add_box(
        &mut far,
        &Mat4::from_translation(Vec3::new(-1.08, -0.35, 0.0)),
        jamb_s,
        stone_col,
    )?;
    add_box(
        &mut far,
        &Mat4::from_translation(Vec3::new(1.08, -0.35, 0.0)),
        jamb_s,
        stone_col,
    )?;
    add_box(
        &mut far,
        &Mat4::from_translation(Vec3::new(0.0, 2.08, 0.0)),
        lintel_s,
        stone_col,
    )?;
    let mut far = looks.finish(far, "rubble")?;
    far.set_growth(Growth {
        moss: 0.65,
        lichen: 0.50,
        stains: 0.45,
    })?;
    far.append_translated(&backing, Vec3::ZERO)?;

    // Turf & moss ledge cap across the capstone top.
    let ledge = {
        let mut g = LedgeGrowth::new(
            Ledge {
                cover: 0.88,
                tuft_height: 0.42,
                tufts_per_m: 4.5,
                ..Ledge::default()
            },
            seed ^ 0x1ED6E,
        );
        let y = 2.72;
        let hw = lintel_s.x * 0.48;
        let hd = lintel_s.z * 0.46;
        g.edge(&[Vec3::new(-hw, y, hd), Vec3::new(hw, y, hd)], Vec3::Z, hd);
        g.edge(
            &[Vec3::new(hw, y, -hd), Vec3::new(-hw, y, -hd)],
            -Vec3::Z,
            hd,
        );
        g.settle_on(&near);
        g.build().ok().map(|l| prepare_ledge_levels(&l))
    };

    // Climbing ivy on one jamb & draped over the lintel edge.
    let ivy = {
        let mut iv = IvyGrowth::new(Ivy::default(), seed ^ 0x1A7);
        let side = if variant % 2 == 0 { -1.0f32 } else { 1.0 };
        iv.climb(
            Vec3::new(side * 1.08, 0.0, 0.75),
            Vec3::X,
            Vec3::Z,
            0.65,
            2.15,
        );
        iv.hang(
            &[Vec3::new(-1.3, 2.68, 0.84), Vec3::new(1.3, 2.68, 0.84)],
            Vec3::Z,
        );
        iv.build().ok().map(|i| prepare_ivy_levels(&i))
    };

    Ok(PreparedStructure {
        stone: vec![(near.prepare(), 95.0), (far.prepare(), 420.0)],
        ivy,
        ledge,
        half_extents: Vec3::new(1.65, 1.35, 0.90),
    })
}

/// Pre-bake one weathered Concord ashlar wall-stub variant (`0`: straight
/// broken wall, `1`: stepped wall + tall end pier, `2`: L-shaped ruined
/// corner) with `IvyGrowth` and `LedgeGrowth`.
fn build_concord_wall_stub(looks: &Looks, variant: u32) -> EngineResult<PreparedStructure> {
    let seed = 0xC0CC_0010u32.wrapping_add(variant.wrapping_mul(131));
    let mut near = Mesh::new();
    let mut far = Mesh::new();
    let mut ledge_edges: Vec<([Vec3; 2], Vec3, f32)> = Vec::new();
    let mut ivy = IvyGrowth::new(Ivy::default(), seed ^ 0x1A7);
    let col = rgb(196, 188, 174);
    let solid_spec = Masonry {
        variation: 0.45,
        joint: 0.022,
        chamfer: 0.035,
        proud: 0.026,
        chipped: 0.45,
        missing: 0.10,
        ruin: 0.45,
        ..Masonry::default()
    };

    let half_extents = match variant {
        0 => {
            // Stepped broken Concord ashlar wall: tall left section + mid step + low right stub.
            let parts = [
                (Vec3::new(3.2, 2.65, 0.92), Vec3::new(-2.1, -0.25, 0.0)),
                (Vec3::new(2.8, 1.95, 0.90), Vec3::new(0.75, -0.25, 0.0)),
                (Vec3::new(2.0, 1.20, 0.88), Vec3::new(2.85, -0.25, 0.0)),
            ];
            for (i, (s, off)) in parts.into_iter().enumerate() {
                near.append_translated(&masonry_box(s, &solid_spec, seed + i as u32)?, off)?;
                add_box(&mut far, &Mat4::from_translation(off), s, col)?;
            }
            ledge_edges.push((
                [Vec3::new(-3.6, 2.40, 0.46), Vec3::new(-0.5, 2.40, 0.46)],
                Vec3::Z,
                0.46,
            ));
            ledge_edges.push((
                [Vec3::new(-0.6, 1.70, 0.45), Vec3::new(2.1, 1.70, 0.45)],
                Vec3::Z,
                0.45,
            ));
            ivy.climb(Vec3::new(-1.8, 0.0, 0.48), Vec3::X, Vec3::Z, 2.4, 2.2);
            ivy.climb(Vec3::new(1.1, 0.0, -0.47), -Vec3::X, -Vec3::Z, 2.2, 1.65);
            Vec3::new(3.8, 1.35, 0.48)
        }
        1 => {
            // Tall standing end pier + stepped broken ashlar curtain wall (zero flat backing slabs!).
            let parts = [
                (Vec3::new(1.30, 3.15, 1.15), Vec3::new(-2.85, -0.25, 0.0)),
                (Vec3::new(2.45, 2.15, 0.90), Vec3::new(-1.10, -0.25, 0.0)),
                (Vec3::new(2.35, 1.55, 0.88), Vec3::new(1.15, -0.25, 0.0)),
                (Vec3::new(1.35, 2.25, 0.92), Vec3::new(2.75, -0.25, 0.0)),
            ];
            for (i, (s, off)) in parts.into_iter().enumerate() {
                near.append_translated(&masonry_box(s, &solid_spec, seed + i as u32)?, off)?;
                add_box(&mut far, &Mat4::from_translation(off), s, col)?;
            }
            ledge_edges.push((
                [Vec3::new(-2.3, 1.90, 0.45), Vec3::new(0.1, 1.90, 0.45)],
                Vec3::Z,
                0.45,
            ));
            ledge_edges.push((
                [Vec3::new(0.0, 1.30, 0.44), Vec3::new(2.2, 1.30, 0.44)],
                Vec3::Z,
                0.44,
            ));
            ivy.climb(Vec3::new(-2.85, 0.0, 0.59), Vec3::X, Vec3::Z, 1.15, 2.5);
            ivy.climb(Vec3::new(0.6, 0.0, -0.46), -Vec3::X, -Vec3::Z, 2.4, 1.55);
            Vec3::new(3.4, 1.55, 0.60)
        }
        _ => {
            // Ruined L-corner: two perpendicular stepped broken ashlar walls.
            let parts = [
                (Vec3::new(3.3, 2.65, 0.92), Vec3::new(-1.35, -0.25, -1.8)),
                (Vec3::new(2.9, 1.85, 0.90), Vec3::new(1.55, -0.25, -1.8)),
                (Vec3::new(0.92, 2.35, 2.5), Vec3::new(-2.55, -0.25, -0.3)),
                (Vec3::new(0.90, 1.50, 2.1), Vec3::new(-2.55, -0.25, 1.8)),
            ];
            for (i, (s, off)) in parts.into_iter().enumerate() {
                near.append_translated(&masonry_box(s, &solid_spec, seed + i as u32)?, off)?;
                add_box(&mut far, &Mat4::from_translation(off), s, col)?;
            }
            ledge_edges.push((
                [Vec3::new(-2.8, 2.40, -1.34), Vec3::new(0.2, 2.40, -1.34)],
                Vec3::Z,
                0.46,
            ));
            ledge_edges.push((
                [Vec3::new(0.2, 1.60, -1.35), Vec3::new(2.9, 1.60, -1.35)],
                Vec3::Z,
                0.45,
            ));
            ivy.climb(Vec3::new(-0.2, 0.0, -1.32), Vec3::X, Vec3::Z, 2.6, 2.1);
            ivy.climb(Vec3::new(-2.08, 0.0, 0.4), Vec3::Z, Vec3::X, 2.4, 1.9);
            Vec3::new(3.0, 1.35, 2.3)
        }
    };

    // Preserve masonry_box's per-block stone variation and dark recessed mortar
    // joints (NEVER call `near.paint_all`, which wipes them to pale wood planks!).
    let mut near = looks.finish(near, "concord_block")?;
    let mut far = looks.finish(far, "concord_ashlar")?;
    let g = Growth {
        moss: 0.58,
        lichen: 0.48,
        stains: 0.38,
    };
    near.set_growth(g)?;
    far.set_growth(g)?;

    let ledge = {
        let mut lg = LedgeGrowth::new(
            Ledge {
                cover: 0.78,
                tuft_height: 0.55,
                tufts_per_m: 5.5,
                ..Ledge::default()
            },
            seed ^ 0x1ED6E,
        );
        for (edge, out, depth) in &ledge_edges {
            lg.edge(edge, *out, *depth);
        }
        lg.settle_on(&near);
        lg.build().ok().map(|l| prepare_ledge_levels(&l))
    };
    let ivy = ivy.build().ok().map(|i| prepare_ivy_levels(&i));

    Ok(PreparedStructure {
        stone: vec![(near.prepare(), 95.0), (far.prepare(), 420.0)],
        ivy,
        ledge,
        half_extents,
    })
}

impl PreparedHabitatModels {
    /// Load the 9 habitat/camp `.glb`s + 3 gnoll stage `.glb`s via
    /// `Model::load_scene_with` (preserving every material's PBR maps &
    /// translucency), reuse shared assets from `pocket_assets` when present,
    /// and pre-bake PBR-textured jointed rocks, mossy deadwood logs, barrow
    /// doorways, and Concord wall-stub LODs on the calling (background) thread.
    pub fn prepare(
        looks: &Looks,
        props_root: &Path,
        pocket_assets: Option<&PocketAssets>,
    ) -> EngineResult<Self> {
        let mut props = crate::pockets::load_scene_props(HABITAT_PROP_FILES, props_root)?;
        // Reuse already-decoded multi-material props from PocketAssets when
        // available; load directly only if running without PocketAssets.
        for &(key, rel) in &[
            ("stone_cairn", "pockets/prop_stone_cairn.glb"),
            ("bone_pile", "pockets/prop_bone_pile.glb"),
            ("shelf_fungi", "pockets/prop_shelf_fungi.glb"),
            (
                "concord_column_base",
                "pockets/prop_concord_column_base.glb",
            ),
            (
                "concord_column_drum",
                "pockets/prop_concord_column_drum.glb",
            ),
            ("crate_prop", "pockets/prop_crate.glb"),
            ("barrel", "pockets/prop_barrel.glb"),
            ("waypost_lantern", "pockets/prop_waypost_lantern.glb"),
            (
                "timber_warning_post",
                "pockets/prop_timber_warning_post.glb",
            ),
            ("spider_web_funnel", "pockets/prop_spider_web_funnel.glb"),
            ("spider_cocoon", "pockets/prop_spider_cocoon.glb"),
            ("roost_nest", "pockets/prop_roost_nest.glb"),
            ("drake_nest", "pockets/prop_drake_nest.glb"),
        ] {
            if let Some(m) = pocket_assets.and_then(|pa| pa.prop_prepared(key)) {
                props.insert(key, m);
            } else {
                props.insert(
                    key,
                    crate::pockets::load_scene_prop(&props_root.join(rel), props_root, key)?,
                );
            }
        }

        // Sharp-faceted PBR-textured jointed rocks per geological family:
        // granite (highlands/fen/ashen/coast), bedded limestone (downs/vale/valenport/riverlands),
        // and red sandstone (crags/bloodsteppe), plus mossy granite blocks for springs/ponds.
        let granite_g = Some(Growth {
            moss: 0.26,
            lichen: 0.45,
            stains: 0.30,
        });
        let limestone_g = Some(Growth {
            moss: 0.22,
            lichen: 0.42,
            stains: 0.25,
        });
        let sandstone_g = Some(Growth {
            moss: 0.0,
            lichen: 0.16,
            stains: 0.28,
        });
        let mossy_g = Some(crate::land::wet_rock::GROWTH);
        let monolith_g = Some(Growth {
            moss: 0.32,
            lichen: 0.55,
            stains: 0.34,
        });

        let mossy_boulder = build_textured_rocks(
            looks,
            RockShape::Block,
            &[631, 632],
            "granite",
            mossy_g,
            1.25,
        )?;
        let mossy_slab = build_textured_rocks(
            looks,
            RockShape::Slab,
            &[633, 634],
            "granite",
            mossy_g,
            1.25,
        )?;

        let granite_block = build_textured_rocks(
            looks,
            RockShape::Block,
            ROCK_SEEDS[0][0],
            "granite",
            granite_g,
            1.25,
        )?;
        let granite_slab = build_textured_rocks(
            looks,
            RockShape::Slab,
            ROCK_SEEDS[0][1],
            "granite",
            granite_g,
            1.25,
        )?;
        let granite_boulder = build_textured_rocks(
            looks,
            RockShape::Boulder,
            ROCK_SEEDS[0][2],
            "granite",
            granite_g,
            1.2,
        )?;

        let limestone_block = build_textured_rocks(
            looks,
            RockShape::Block,
            ROCK_SEEDS[1][0],
            "bedded_limestone",
            limestone_g,
            1.25,
        )?;
        let limestone_slab = build_textured_rocks(
            looks,
            RockShape::Slab,
            ROCK_SEEDS[1][1],
            "bedded_limestone",
            limestone_g,
            1.25,
        )?;
        let limestone_boulder = build_textured_rocks(
            looks,
            RockShape::Boulder,
            ROCK_SEEDS[1][2],
            "bedded_limestone",
            limestone_g,
            1.2,
        )?;

        let sandstone_block = build_textured_rocks(
            looks,
            RockShape::Block,
            ROCK_SEEDS[2][0],
            "sandstone_boulder",
            sandstone_g,
            1.25,
        )?;
        let sandstone_slab = build_textured_rocks(
            looks,
            RockShape::Slab,
            ROCK_SEEDS[2][1],
            "sandstone_boulder",
            sandstone_g,
            1.25,
        )?;
        let sandstone_boulder = build_textured_rocks(
            looks,
            RockShape::Boulder,
            ROCK_SEEDS[2][2],
            "sandstone_boulder",
            sandstone_g,
            1.2,
        )?;

        // Weathered grey limestone monoliths for barrow standing-stone rings.
        let mut limestone_monolith = build_textured_rocks(
            looks,
            RockShape::Block,
            &[681, 682],
            "bedded_limestone",
            monolith_g,
            1.35,
        )?;
        limestone_monolith.extend(build_textured_rocks(
            looks,
            RockShape::Spire,
            &[683],
            "bedded_limestone",
            monolith_g,
            1.35,
        )?);

        let barrow_doors = vec![build_barrow_door(looks, 0)?, build_barrow_door(looks, 1)?];
        let concord_stubs = (0..3).map(|v| build_concord_wall_stub(looks, v)).collect::<EngineResult<_>>()?;

        Ok(Self {
            prop_bodies: prop_bodies(&props),
            props,
            mossy_boulder,
            mossy_slab,
            granite_block,
            granite_slab,
            granite_boulder,
            limestone_block,
            limestone_slab,
            limestone_boulder,
            sandstone_block,
            sandstone_slab,
            sandstone_boulder,
            limestone_monolith,
            barrow_doors,
            concord_stubs,
        })
    }

    /// Take the prepared multi-material `.glb` props map for camp stages
    /// (`camps::dress`), cloning only the lightweight handles needed.
    pub(crate) fn clone_props(&self) -> BTreeMap<&'static str, Vec<PreparedMesh>> {
        self.props.clone()
    }
}

impl HabitatModels {
    /// Register every prepared habitat LOD chain into `world` once during load.
    pub fn register(world: &mut World, prepared: PreparedHabitatModels) -> EngineResult<Self> {
        let mut bodies = BTreeMap::new();
        let mut reg_prop = |key: &'static str, dist: f32| -> EngineResult<Vec<LodId>> {
            let soft = SOFT_PROPS.contains(&key);
            let parts = prepared.props.get(key).cloned().ok_or_else(|| {
                EngineError::InvalidValue(format!("missing prepared habitat prop '{key}'"))
            })?;
            let mut lods = Vec::with_capacity(parts.len());
            for mesh in parts {
                let id = world.spawn_lod_prepared(vec![(mesh, dist)])?;
                for level in world.lod_levels(id)? {
                    world.set_name(level, key);
                    world.set_passable(level, soft)?;
                }
                if let Some(body) = prepared.prop_bodies.get(key).and_then(|b| b.get(lods.len())) {
                    bodies.insert(id, body.clone());
                }
                lods.push(id);
            }
            Ok(lods)
        };
        let termite_mound = reg_prop("termite_mound", 240.0)?;
        let den_mouth = reg_prop("den_mouth", 170.0)?;
        let root_plate = reg_prop("root_plate", 280.0)?;
        let rag_stake = reg_prop("rag_stake", 180.0)?;
        let meadow_wildflowers = reg_prop("meadow_wildflowers", 160.0)?;
        let fallen_giant_trunk = reg_prop("fallen_giant_trunk", 280.0)?;
        let spider_web_funnel = reg_prop("spider_web_funnel", 120.0)?;
        let spider_cocoon = reg_prop("spider_cocoon", 110.0)?;
        let roost_nest = reg_prop("roost_nest", 190.0)?;
        let stone_cairn = reg_prop("stone_cairn", 220.0)?;
        let bone_pile = reg_prop("bone_pile", 130.0)?;
        let shelf_fungi = reg_prop("shelf_fungi", 110.0)?;
        let concord_column_base = reg_prop("concord_column_base", 240.0)?;
        let concord_column_drum = reg_prop("concord_column_drum", 220.0)?;

        let mut reg_vec = |sets: Vec<Rock>| -> EngineResult<Vec<LodId>> {
            let mut reg = |rock: Rock| {
                let id = world.spawn_lod_prepared(rock.levels)?;
                bodies.insert(id, rock.body);
                Ok(id)
            };
            sets.into_iter().map(&mut reg).collect()
        };
        let mossy_boulder = reg_vec(prepared.mossy_boulder)?;
        let mossy_slab = reg_vec(prepared.mossy_slab)?;
        let granite_block = reg_vec(prepared.granite_block)?;
        let granite_slab = reg_vec(prepared.granite_slab)?;
        let granite_boulder = reg_vec(prepared.granite_boulder)?;
        let limestone_block = reg_vec(prepared.limestone_block)?;
        let limestone_slab = reg_vec(prepared.limestone_slab)?;
        let limestone_boulder = reg_vec(prepared.limestone_boulder)?;
        let sandstone_block = reg_vec(prepared.sandstone_block)?;
        let sandstone_slab = reg_vec(prepared.sandstone_slab)?;
        let sandstone_boulder = reg_vec(prepared.sandstone_boulder)?;
        let limestone_monolith = reg_vec(prepared.limestone_monolith)?;

        let mut reg_struct = |items: Vec<PreparedStructure>| -> EngineResult<Vec<BakedStructure>> {
            items
                .into_iter()
                .map(|s| {
                    let stone = world.spawn_lod_prepared(s.stone)?;
                    let ivy = s.ivy.map(|lv| world.spawn_lod_prepared(lv)).transpose()?;
                    let ledge = s.ledge.map(|lv| world.spawn_lod_prepared(lv)).transpose()?;
                    Ok(BakedStructure {
                        stone,
                        ivy,
                        ledge,
                        half_extents: s.half_extents,
                    })
                })
                .collect()
        };
        let barrow_doors = reg_struct(prepared.barrow_doors)?;
        let concord_stubs = reg_struct(prepared.concord_stubs)?;

        Ok(Self {
            termite_mound,
            den_mouth,
            root_plate,
            rag_stake,
            meadow_wildflowers,
            fallen_giant_trunk,
            spider_web_funnel,
            spider_cocoon,
            roost_nest,
            stone_cairn,
            bone_pile,
            shelf_fungi,
            concord_column_base,
            concord_column_drum,
            mossy_boulder,
            mossy_slab,
            granite_block,
            granite_slab,
            granite_boulder,
            limestone_block,
            limestone_slab,
            limestone_boulder,
            sandstone_block,
            sandstone_slab,
            sandstone_boulder,
            limestone_monolith,
            barrow_doors,
            concord_stubs,
            bodies,
        })
    }
}

// ------------------------------------------------------------ per-tile streaming

#[derive(Clone, Copy, PartialEq, Eq)]
enum RockFamily {
    Granite,
    Limestone,
    Sandstone,
}

/// Region-aware species, shrub, rock family, and deadwood helpers.
struct RegionLook<'a> {
    tree: &'a str,
    shrub: &'a str,
    sprig: &'static str,
    log: &'static str,
    stump: &'static str,
    rock_family: RockFamily,
}

/// The look of the pocket's own map region (`pk.region`), so a pocket near a
/// border keeps the stone and trees of the region it belongs to.
fn region_look<'a>(c: &'a Continent, pk: &ResolvedHabitatPocket) -> RegionLook<'a> {
    let ri = c
        .map
        .regions
        .iter()
        .position(|r| r.id == pk.region)
        .expect("a pocket's region is one of the map's regions");
    let region_id = c.map.regions[ri].id.as_str();
    let look = &c.map.regions[ri].look;
    let recipe = c
        .recipes
        .recipes
        .get(ri)
        .and_then(|r| r.as_ref())
        .and_then(|r| r.scatter.as_ref());
    let tree = recipe
        .and_then(|r| r.tree.as_deref())
        .unwrap_or(look.tree.as_str());
    let shrub = recipe.and_then(|r| r.shrub.as_deref()).unwrap_or("shrub");
    let sprig = crate::land::sprig_kind(shrub);
    let [stump, log] = [9, 10].map(|salt| crate::land::deadwood_kind(salt, tree));
    let rock_family = if recipe.map(|r| r.stone) == Some(solvane_areas::recipes::Stone::Sandstone)
        || matches!(
            region_id,
            "grom_vash_the_red_crags" | "the_eastern_bloodsteppe"
        ) {
        RockFamily::Sandstone
    } else if matches!(
        region_id,
        "suncoast_downs"
            | "valenport_the_harbor_wards"
            | "brambleford_vale"
            | "the_amber_riverlands"
    ) {
        RockFamily::Limestone
    } else {
        RockFamily::Granite
    };
    RegionLook {
        tree,
        shrub,
        sprig,
        log,
        stump,
        rock_family,
    }
}

#[inline]
fn tile_contains(tile: &Tile, x: f32, z: f32) -> bool {
    let (min, max) = (tile.min(), tile.max());
    x >= min.x && x < max.x && z >= min.y && z < max.y
}

/// A rock where it lies, with the body of its own shape. One that stands
/// low is stepped over.
fn place_if_in_tile(tile: &mut Tile, hab: &HabitatModels, lod: LodId, place: Place, want_solid: bool) {
    if !tile_contains(tile, place.position.x, place.position.z) {
        return;
    }
    tile.place(lod, place);
    if want_solid {
        let boxes = hab.bodies.get(&lod).map_or(vec![], |b| b.solids(&place));
        for solid in boxes {
            tile.add_solid(solid);
        }
    }
}

/// Place all submeshes of a multi-material `.glb` prop at `place` (adding the
/// `solid` it is given, or else the body read off its own shape).
fn place_prop_in_tile(
    tile: &mut Tile,
    hab: &HabitatModels,
    lods: &[LodId],
    place: Place,
    solid: Option<Solid>,
    want_solid: bool,
) {
    if lods.is_empty() || !tile_contains(tile, place.position.x, place.position.z) {
        return;
    }
    for &lod in lods {
        tile.place(lod, place);
    }
    if want_solid {
        let read = lods.iter().filter_map(|l| hab.bodies.get(l)).flat_map(|b| b.solids(&place));
        for solid in solid.map_or_else(|| read.collect(), |s| vec![s]) {
            tile.add_solid(solid);
        }
    }
}

fn place_model_in_tile(
    tile: &mut Tile,
    models: &Models,
    kind: &str,
    k: u64,
    place: Place,
    want_solid: bool,
) {
    if !tile_contains(tile, place.position.x, place.position.z) {
        return;
    }
    let Some(lod) = models.by_kind(kind, k) else {
        return;
    };
    tile.place(lod, place);
    if want_solid {
        for s in models.solids(lod, &place) {
            tile.add_solid(s);
        }
    }
}

/// One rock of a pocket: where and how it lies. The dressing places it and
/// perches are settled on its top ([`perch_rocks`]), so both use one list.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RockPiece {
    /// `"block"`, `"slab"` or anything else for a boulder.
    pub shape: &'static str,
    /// Picks the model of its family and shape (`k % models`).
    pub k: u64,
    pub at: [f32; 2],
    /// The ground it is seated in (before `sink`).
    pub ground_y: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub stretch: Vec3,
    /// The share of its stretched height sunk into the ground.
    pub sink: f32,
}

impl RockPiece {
    pub fn place(&self) -> Place {
        Place::new(self.at[0], self.ground_y - self.stretch.y * self.sink, self.at[1])
            .with_yaw_deg(self.yaw)
            .with_pitch_deg(self.pitch)
            .with_roll_deg(self.roll)
            .with_stretch(self.stretch)
    }
}

fn place_piece(tile: &mut Tile, hab: &HabitatModels, rl: &RegionLook<'_>, p: &RockPiece, solid: bool) {
    place_rock_in_tile(
        tile, hab, rl, p.shape, p.k, p.at[0], p.at[1], p.ground_y, p.yaw, p.pitch, p.roll, p.stretch,
        p.sink, solid,
    );
}

/// Place a sharp-faceted PBR-textured jointed rock (`granite`, `bedded_limestone`,
/// or `red_sandstone`) seated cleanly into terrain at `(x, z)`.
#[allow(clippy::too_many_arguments)]
fn place_rock_in_tile(
    tile: &mut Tile,
    hab: &HabitatModels,
    rl: &RegionLook<'_>,
    shape: &str,
    k: u64,
    x: f32,
    z: f32,
    y_ground: f32,
    yaw: f32,
    pitch: f32,
    roll: f32,
    stretch: Vec3,
    sink_frac: f32,
    want_solid: bool,
) {
    if !tile_contains(tile, x, z) {
        return;
    }
    let set = match (rl.rock_family, shape) {
        (RockFamily::Sandstone, "block") => &hab.sandstone_block,
        (RockFamily::Sandstone, "slab") => &hab.sandstone_slab,
        (RockFamily::Sandstone, _) => &hab.sandstone_boulder,
        (RockFamily::Limestone, "block") => &hab.limestone_block,
        (RockFamily::Limestone, "slab") => &hab.limestone_slab,
        (RockFamily::Limestone, _) => &hab.limestone_boulder,
        (RockFamily::Granite, "block") => &hab.granite_block,
        (RockFamily::Granite, "slab") => &hab.granite_slab,
        (RockFamily::Granite, _) => &hab.granite_boulder,
    };
    let lod = set[(k as usize) % set.len()];
    let place = RockPiece {
        shape: "",
        k,
        at: [x, z],
        ground_y: y_ground,
        yaw,
        pitch,
        roll,
        stretch,
        sink: sink_frac,
    }
    .place();
    place_if_in_tile(tile, hab, lod, place, want_solid);
}

/// Place a real Engine `log_model` (which spans local `+X`, ~4.4 m long)
/// hugging the ground slope flush between world endpoints `a` and `b`. Gives the
/// place on its flank where shelf fungi grow, when the log lies on this tile.
fn place_log_between(
    tile: &mut Tile,
    c: &Continent,
    models: &Models,
    log_kind: &str,
    k: u64,
    a: [f32; 2],
    b: [f32; 2],
    thickness: f32,
    want_solid: bool,
) -> Option<Place> {
    let mx = (a[0] + b[0]) * 0.5;
    let mz = (a[1] + b[1]) * 0.5;
    if !tile_contains(tile, mx, mz) {
        return None;
    }
    let ya = c.drawn_height(a[0], a[1]) - 0.05 * thickness;
    let yb = c.drawn_height(b[0], b[1]) - 0.05 * thickness;
    let pa = Vec3::new(a[0], ya, a[1]);
    let pb = Vec3::new(b[0], yb, b[1]);
    let mut mid = (pa + pb) * 0.5;
    mid.y = mid.y.min(c.drawn_height(mx, mz) - 0.02 * thickness);
    let d = pb - pa;
    let len = d.length().max(1.2);
    let horiz = d.x.hypot(d.z).max(1e-3);
    let yaw = flat::yaw_along_x(d);
    let roll = d.y.atan2(horiz).to_degrees();
    let sx = (len / 4.4).clamp(0.45, 2.4);
    let place = Place::new(mid.x, mid.y, mid.z)
        .with_yaw_deg(yaw)
        .with_roll_deg(roll)
        .with_stretch(Vec3::new(sx, thickness, thickness));
    place_model_in_tile(tile, models, log_kind, k, place, false);
    if want_solid && thickness >= 1.25 {
        tile.add_solid(Solid::cuboid(
            mid + Vec3::Y * (0.35 * thickness),
            Vec3::new(len * 0.48, 0.35 * thickness, 0.36 * thickness),
            yaw,
        ));
    }
    // A bracket of shelf fungi holds on to the bark there, not to the ground:
    // a log on a hump lies with its middle under it. (Bedded in by a hand's
    // breadth: the bark is uneven, and a log is seldom as thick all along.)
    let radius = models.log_radius(models.by_kind(log_kind, k)?)?;
    let bark = Vec3::new(0.3, radius, radius * 0.65);
    let at = place.to_matrix().transform_point3(bark);
    Some(Place::new(at.x, at.y - 0.2, at.z).with_yaw_deg(yaw))
}

fn place_baked_structure(tile: &mut Tile, s: BakedStructure, place: Place, want_solid: bool) {
    if !tile_contains(tile, place.position.x, place.position.z) {
        return;
    }
    tile.place(s.stone, place);
    // Ivy and ledge grass keep their own colour: a stone tint is for the stone.
    let place = place.with_tint(rgb(255, 255, 255));
    if let Some(ivy) = s.ivy {
        tile.place(ivy, place);
    }
    if let Some(ledge) = s.ledge {
        tile.place(ledge, place);
    }
    if want_solid {
        let he = s.half_extents * place.scale * place.stretch;
        tile.add_solid(Solid::cuboid(
            place.position + Vec3::Y * he.y,
            he,
            place.yaw_degrees,
        ));
    }
}

/// Populate all habitat pockets overlapping `tile` using streamed
/// `tile.place` + `tile.add_solid` (zero main-thread hitches).
#[allow(clippy::too_many_arguments)]
pub fn populate_tile(
    plan: &HabitatPocketPlan,
    c: &Continent,
    models: &Models,
    hab: &HabitatModels,
    field_walls: Option<&(WallSet, Vec3)>,
    camps: Option<&crate::camps::CampGrounds>,
    solid: bool,
    tile: &mut Tile,
) -> EngineResult<()> {
    let (min, max) = (tile.min(), tile.max());
    let indices = plan.in_tile([min.x, min.y], [max.x, max.y]);
    for idx in indices {
        let pk = &plan.pockets[idx];
        populate_one(pk, c, models, hab, field_walls, camps, solid, tile);
    }
    Ok(())
}

/// Place all visual pieces for one resolved habitat pocket (clipped to `tile`).
#[allow(clippy::too_many_arguments)]
fn populate_one(
    pk: &ResolvedHabitatPocket,
    c: &Continent,
    models: &Models,
    hab: &HabitatModels,
    field_walls: Option<&(WallSet, Vec3)>,
    camps: Option<&crate::camps::CampGrounds>,
    solid: bool,
    tile: &mut Tile,
) {
    let mut d = Dress {
        pk,
        c,
        models,
        hab,
        field_walls,
        camps,
        solid,
        tile,
        rng: Rng::new(pk.seed as u64 ^ 0x5EED_4AB1),
        rl: region_look(c, pk),
        r: pk.radius_m.max(3.0),
        den_pos: pk.den_anchor().map(|(dp, _)| dp),
    };
    match pk.kind.as_str() {
        "copse" => woods::copse(&mut d),
        "thicket" => woods::thicket(&mut d),
        "hedge_island" => woods::hedge_island(&mut d),
        "tor" => rocks::tor(&mut d),
        "outcrop" => rocks::outcrop(&mut d),
        "boulder_field" => rocks::boulder_field(&mut d),
        "gully" => water::gully(&mut d),
        "dry_wash" => water::dry_wash(&mut d),
        "pond" => water::pond(&mut d),
        "spring" => water::spring(&mut d),
        "waterhole" => water::waterhole(&mut d),
        "fallen_giant" => woods::fallen_giant(&mut d),
        "glade" => woods::glade(&mut d),
        "wall_stub" => ruins::wall_stub(&mut d),
        "barrow" => ruins::barrow(&mut d),
        "cairn" => rocks::cairn(&mut d),
        "acacia_island" => woods::acacia_island(&mut d),
        _ => {}
    }
    den_overlay(&mut d);
}

/// What every kind of pocket is placed with: the pocket, its land and models,
/// one seeded random stream shared by all its pieces, and the tile.
struct Dress<'a, 't> {
    pk: &'a ResolvedHabitatPocket,
    c: &'a Continent,
    models: &'a Models,
    hab: &'a HabitatModels,
    field_walls: Option<&'a (WallSet, Vec3)>,
    camps: Option<&'a crate::camps::CampGrounds>,
    solid: bool,
    tile: &'t mut Tile,
    rng: Rng,
    rl: RegionLook<'a>,
    r: f32,
    den_pos: Option<[f32; 2]>,
}

/// Whether a camp keeps this spot (or any spot `pad` metres to a side) clear.
fn camp_clear(camps: Option<&crate::camps::CampGrounds>, x: f32, z: f32, pad: f32) -> bool {
    camps.is_some_and(|cg| {
        if pad == 0.0 {
            return cg.clear(x, z);
        }
        cg.clear(x, z)
            || cg.clear(x + pad, z)
            || cg.clear(x - pad, z)
            || cg.clear(x, z + pad)
            || cg.clear(x, z - pad)
    })
}

/// 18. DEN OVERLAY: Whenever `pk.den == true`, seat `prop_den_mouth.glb`
/// cleanly into the natural earth slope (`y = height - 0.18`) facing outward
/// + `prop_bone_pile.glb` outside the mouth.
fn den_overlay(d: &mut Dress) {
    let Dress { camps, pk, c, hab, solid, ref mut rng, ref mut tile, .. } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
if let Some((dp, dyaw)) = pk.den_anchor() {
    if !camp_blocked(dp[0], dp[1]) {
        let sc = rng.range([0.92, 1.18]);
        let dy = c.drawn_height(dp[0], dp[1]) - 0.18;
        let place = Place::new(dp[0], dy, dp[1])
            .with_yaw_deg(dyaw)
            .with_scale(sc);
        let [sn, cs] = flat::toward(dyaw);
        place_prop_in_tile(tile, hab, &hab.den_mouth, place, None, solid);

        // Gnawed bones scattered just outside the den apron.
        let bx = dp[0] + sn * (1.45 * sc) + cs * rng.range([-0.7, 0.7]);
        let bz = dp[1] + cs * (1.45 * sc) - sn * rng.range([-0.7, 0.7]);
        let bplace = Place::new(bx, c.drawn_height(bx, bz) - 0.03, bz)
            .with_yaw_deg(dyaw + rng.range([-50.0, 50.0]))
            .with_scale(rng.range([0.9, 1.3]));
        place_prop_in_tile(tile, hab, &hab.bone_pile, bplace, None, false);
    }
}
}

/// Camera-tracked volumetric `LocalFog::haze` sunbeam volumes for the nearest
/// `glade` habitat pockets (at most 2 active within 140 m) so surrounding
/// forest crowns cast real shadow-marched light shafts across the clearing.
#[derive(Debug, Default)]
pub struct GladeFogFollow {
    active_seeds: Vec<u32>,
    fogs: Vec<engine::local_fog::LocalFogId>,
}

impl GladeFogFollow {
    pub fn follow(
        &mut self,
        world: &mut World,
        c: &Continent,
        eye: Vec3,
    ) -> EngineResult<()> {
        let Some(plan) = c.habitat_pockets.as_deref() else {
            return Ok(());
        };
        let near = plan.nearest_glades([eye.x, eye.z], 140.0);
        let want: Vec<u32> = near.iter().take(2).map(|g| g.seed).collect();
        if self.active_seeds == want {
            return Ok(());
        }
        self.active_seeds = want;
        for id in self.fogs.drain(..) {
            world.local_fog_mut().remove(id);
        }
        for g in near.into_iter().take(2) {
            let gy = c.drawn_height(g.at[0], g.at[1]);
            let w = (g.radius_m * 2.15).clamp(24.0, 48.0);
            let fog = engine::local_fog::LocalFog::haze(
                (g.at[0], gy + 7.0, g.at[1]),
                (w, 14.0, w),
            )
            // Thin: light shafts want a trace of haze. 0.056 filled the glade
            // with a yellow sandstorm whenever the camera stood inside it.
            .density(0.012)
            .forward(0.7)
            .edge(3.5)
            .patchiness(0.30)
            .patch_size(14.0)
            .color(rgb(238, 224, 192))
            .seed(g.seed);
            self.fogs.push(world.local_fog_mut().spawn(fog)?);
        }
        Ok(())
    }
}
