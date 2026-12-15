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

use crate::land::{add_box, Looks, Models, WallSet};
use crate::pockets::PocketAssets;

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
    ("signpost", "camps/prop_signpost.glb"),
    ("supply_crates", "camps/prop_supply_crates.glb"),
    ("boardwalk", "camps/prop_boardwalk.glb"),
    ("drowned_cottage", "camps/prop_drowned_cottage.glb"),
    ("drowned_cottage_fallen", "camps/prop_drowned_cottage_fallen.glb"),
    ("drowned_stone_house", "camps/prop_drowned_stone_house.glb"),
    ("chapel_tower_ruin", "camps/prop_chapel_tower_ruin.glb"),
    ("stone_well", "camps/prop_stone_well.glb"),
    ("fallen_cross", "camps/prop_fallen_cross.glb"),
    ("broken_fence", "camps/prop_broken_fence.glb"),
    ("bald_cypress", "camps/prop_bald_cypress.glb"),
    ("cypress_knees", "camps/prop_cypress_knees.glb"),
    ("drowned_stump", "camps/prop_drowned_stump.glb"),
    ("lily_pads", "camps/prop_lily_pads.glb"),
    ("floating_debris", "camps/prop_floating_debris.glb"),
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
struct PreparedStructure {
    stone: Vec<(PreparedMesh, f32)>,
    ivy: Option<Vec<(PreparedMesh, f32)>>,
    ledge: Option<Vec<(PreparedMesh, f32)>>,
    half_extents: Vec3,
}

/// Background-prepared habitat pocket & camp stage meshes ready for
/// `World::spawn_lod_prepared` without main-thread decoding or mesh generation.
pub struct PreparedHabitatModels {
    /// Loaded multi-material `.glb` props by key, kept here so `camps::dress`
    /// can reuse them without re-reading disk on the main thread.
    pub(crate) props: BTreeMap<&'static str, Vec<PreparedMesh>>,
    mossy_boulder: Vec<Vec<(PreparedMesh, f32)>>,
    mossy_slab: Vec<Vec<(PreparedMesh, f32)>>,
    granite_block: Vec<Vec<(PreparedMesh, f32)>>,
    granite_slab: Vec<Vec<(PreparedMesh, f32)>>,
    granite_boulder: Vec<Vec<(PreparedMesh, f32)>>,
    limestone_block: Vec<Vec<(PreparedMesh, f32)>>,
    limestone_slab: Vec<Vec<(PreparedMesh, f32)>>,
    limestone_boulder: Vec<Vec<(PreparedMesh, f32)>>,
    sandstone_block: Vec<Vec<(PreparedMesh, f32)>>,
    sandstone_slab: Vec<Vec<(PreparedMesh, f32)>>,
    sandstone_boulder: Vec<Vec<(PreparedMesh, f32)>>,
    limestone_monolith: Vec<Vec<(PreparedMesh, f32)>>,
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
}

fn prepare_rock_levels(r: &RockModel, k: f32) -> Vec<(PreparedMesh, f32)> {
    vec![
        (r.near.clone().prepare(), 38.0 * k),
        (r.mid.clone().prepare(), 115.0 * k),
        (r.far.clone().prepare(), 420.0 * k),
    ]
}

/// Build sharp-faceted jointed Engine rock LODs textured with a real PBR
/// `TextureLayer` (`granite`, `bedded_limestone`, `sandstone_boulder`, `limestone`),
/// clearing dark grey vertex colors first so the texture renders crisp and true.
fn build_textured_rocks(
    looks: &Looks,
    shape: RockShape,
    seeds: &[u32],
    tex: &str,
    growth: Option<Growth>,
    dist_k: f32,
) -> EngineResult<Vec<Vec<(PreparedMesh, f32)>>> {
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
        out.push(prepare_rock_levels(&r, dist_k));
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
        let mut props = BTreeMap::new();
        for &(key, rel) in HABITAT_PROP_FILES {
            props.insert(
                key,
                crate::pockets::load_scene_prop(&props_root.join(rel), props_root, key)?,
            );
        }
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
        let mossy_g = Some(Growth {
            moss: 0.34,
            lichen: 0.38,
            stains: 0.36,
        });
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
            &[641, 642, 643],
            "granite",
            granite_g,
            1.25,
        )?;
        let granite_slab = build_textured_rocks(
            looks,
            RockShape::Slab,
            &[644, 645],
            "granite",
            granite_g,
            1.25,
        )?;
        let granite_boulder = build_textured_rocks(
            looks,
            RockShape::Boulder,
            &[646, 647],
            "granite",
            granite_g,
            1.2,
        )?;

        let limestone_block = build_textured_rocks(
            looks,
            RockShape::Block,
            &[651, 652, 653],
            "bedded_limestone",
            limestone_g,
            1.25,
        )?;
        let limestone_slab = build_textured_rocks(
            looks,
            RockShape::Slab,
            &[654, 655],
            "bedded_limestone",
            limestone_g,
            1.25,
        )?;
        let limestone_boulder = build_textured_rocks(
            looks,
            RockShape::Boulder,
            &[656, 657],
            "bedded_limestone",
            limestone_g,
            1.2,
        )?;

        let sandstone_block = build_textured_rocks(
            looks,
            RockShape::Block,
            &[671, 672, 673],
            "sandstone_boulder",
            sandstone_g,
            1.25,
        )?;
        let sandstone_slab = build_textured_rocks(
            looks,
            RockShape::Slab,
            &[674, 675],
            "sandstone_boulder",
            sandstone_g,
            1.25,
        )?;
        let sandstone_boulder = build_textured_rocks(
            looks,
            RockShape::Boulder,
            &[676, 677],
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
        let concord_stubs = vec![
            build_concord_wall_stub(looks, 0)?,
            build_concord_wall_stub(looks, 1)?,
            build_concord_wall_stub(looks, 2)?,
        ];

        Ok(Self {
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
        let mut reg_prop = |key: &'static str, dist: f32| -> EngineResult<Vec<LodId>> {
            let parts = prepared.props.get(key).cloned().ok_or_else(|| {
                EngineError::InvalidValue(format!("missing prepared habitat prop '{key}'"))
            })?;
            let mut lods = Vec::with_capacity(parts.len());
            for mesh in parts {
                lods.push(world.spawn_lod_prepared(vec![(mesh, dist)])?);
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

        let mut reg_vec = |sets: Vec<Vec<(PreparedMesh, f32)>>| -> EngineResult<Vec<LodId>> {
            sets.into_iter()
                .map(|levels| world.spawn_lod_prepared(levels))
                .collect()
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
    let oak = tree.ends_with("oak") || tree == "olive";
    let mossy = tree.starts_with("fen_");
    let log = match (oak, mossy) {
        (true, true) => "mossy_oak_log",
        (true, false) => "oak_log",
        (false, _) => "pine_log",
    };
    let stump = match (oak, mossy) {
        (true, true) => "mossy_oak_stump",
        (true, false) => "oak_stump",
        (false, _) => "pine_stump",
    };
    let rock_family = if recipe.and_then(|r| r.stone.as_deref()) == Some("sandstone")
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

fn place_if_in_tile(
    tile: &mut Tile,
    lod: LodId,
    place: Place,
    solid: Option<Solid>,
    want_solid: bool,
) {
    if !tile_contains(tile, place.position.x, place.position.z) {
        return;
    }
    tile.place(lod, place);
    if want_solid {
        if let Some(s) = solid {
            tile.add_solid(s);
        }
    }
}

/// Place all submeshes of a multi-material `.glb` prop at `place` (adding the
/// collider solid at most once).
fn place_prop_in_tile(
    tile: &mut Tile,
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
        if let Some(s) = solid {
            tile.add_solid(s);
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
        if let Some(s) = models.solid(lod, &place) {
            tile.add_solid(s);
        }
    }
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
    let place = Place::new(x, y_ground - stretch.y * sink_frac, z)
        .with_yaw_deg(yaw)
        .with_pitch_deg(pitch)
        .with_roll_deg(roll)
        .with_stretch(stretch);
    let solid_shape = (want_solid && stretch.y >= 0.55).then(|| {
        Solid::post(
            Vec3::new(x, y_ground, z),
            stretch.x.max(stretch.z) * 0.78,
            stretch.y * 0.85,
        )
    });
    place_if_in_tile(tile, lod, place, solid_shape, want_solid);
}

/// Place a real Engine `log_model` (which spans local `+X`, ~4.4 m long)
/// hugging the ground slope flush between world endpoints `a` and `b`.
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
) {
    let mx = (a[0] + b[0]) * 0.5;
    let mz = (a[1] + b[1]) * 0.5;
    if !tile_contains(tile, mx, mz) {
        return;
    }
    let ya = c.height(a[0], a[1]) - 0.05 * thickness;
    let yb = c.height(b[0], b[1]) - 0.05 * thickness;
    let pa = Vec3::new(a[0], ya, a[1]);
    let pb = Vec3::new(b[0], yb, b[1]);
    let mut mid = (pa + pb) * 0.5;
    mid.y = mid.y.min(c.height(mx, mz) - 0.02 * thickness);
    let d = pb - pa;
    let len = d.length().max(1.2);
    let horiz = d.x.hypot(d.z).max(1e-3);
    let yaw = (-d.z).atan2(d.x).to_degrees();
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
    let mut rng = Rng::new(pk.seed as u64 ^ 0x5EED_4AB1);
    let rl = region_look(c, pk);
    let r = pk.radius_m.max(3.0);
    let camp_blocked = |x: f32, z: f32| camps.is_some_and(|cg| cg.clear(x, z));
    let camp_blocked_r = |x: f32, z: f32, pad: f32| {
        camps.is_some_and(|cg| {
            cg.clear(x, z)
                || cg.clear(x + pad, z)
                || cg.clear(x - pad, z)
                || cg.clear(x, z + pad)
                || cg.clear(x, z - pad)
        })
    };
    let den_pos = pk.den_anchor().map(|(dp, _)| dp);

    match pk.kind.as_str() {
        // 1. COPSE: 5-15 clustered biome trees + shrub & fern undergrowth + logs/stump + shelf fungi.
        "copse" => {
            let tree_n = (5 + ((r - 10.0).max(0.0) * 0.65) as usize).clamp(5, 15);
            for i in 0..tree_n {
                let ring = (i as f32 + rng.f32() * 0.6) / tree_n as f32;
                let a = i as f32 * 2.399_96 + rng.range([-0.3, 0.3]);
                let d = r * (0.12 + 0.72 * ring.sqrt());
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = rng.range([0.78, 1.26]);
                let yaw = rng.range([0.0, 360.0]);
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.12, p[1])
                    .with_yaw_deg(yaw)
                    .with_scale(sc);
                place_model_in_tile(
                    tile,
                    models,
                    rl.tree,
                    pk.seed as u64 + i as u64,
                    place,
                    solid,
                );
            }
            // Shrub & fern undergrowth ring.
            let shrub_n = (tree_n * 2).clamp(8, 22);
            for i in 0..shrub_n {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.35, 0.96]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i % 3 == 0 { "fern" } else { rl.shrub };
                let sc = if kind == "fern" {
                    rng.range([0.75, 1.35])
                } else {
                    rng.range([0.65, 1.25])
                };
                let yaw = rng.range([0.0, 360.0]);
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                    .with_yaw_deg(yaw)
                    .with_scale(sc);
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 100 + i as u64,
                    place,
                    false,
                );
            }
            // 1-3 biome logs + 1 stump + occasional shelf fungi on the first log.
            let log_n = rng.count([1, 3]) as usize;
            for i in 0..log_n {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.2, 0.68]);
                let cx = pk.at[0] + d * a.cos();
                let cz = pk.at[1] + d * a.sin();
                let dir = rng.range([0.0, TAU]);
                let half = rng.range([1.8, 3.0]);
                let thick = rng.range([0.85, 1.15]);
                let has_fungi = i == 0 && rng.chance(0.65);
                let fsc = rng.range([0.85, 1.25]);
                if camp_blocked(cx, cz) {
                    continue;
                }
                let pa = [cx - dir.cos() * half, cz - dir.sin() * half];
                let pb = [cx + dir.cos() * half, cz + dir.sin() * half];
                place_log_between(
                    tile,
                    c,
                    models,
                    rl.log,
                    pk.seed as u64 + 200 + i as u64,
                    pa,
                    pb,
                    thick,
                    false,
                );
                if has_fungi {
                    let fp = Place::new(cx, c.height(cx, cz) + 0.12, cz)
                        .with_yaw_deg(dir.to_degrees() + 90.0)
                        .with_scale(fsc);
                    place_prop_in_tile(tile, &hab.shelf_fungi, fp, None, false);
                }
            }
            let sa = rng.range([0.0, TAU]);
            let sd = r * rng.range([0.25, 0.7]);
            let sp = [pk.at[0] + sd * sa.cos(), pk.at[1] + sd * sa.sin()];
            let syaw = rng.range([0.0, 360.0]);
            let ssc = rng.range([0.9, 1.35]);
            if !camp_blocked(sp[0], sp[1]) {
                place_model_in_tile(
                    tile,
                    models,
                    rl.stump,
                    pk.seed as u64 + 250,
                    Place::new(sp[0], c.height(sp[0], sp[1]) - 0.08, sp[1])
                        .with_yaw_deg(syaw)
                        .with_scale(ssc),
                    solid,
                );
            }
        }

        // 2. THICKET: Taller, denser double-staggered 2-3 m wall of hedge_wild +
        // tall shrubs with 1-2 walkable entry gaps around a trodden inner hollow.
        "thicket" => {
            let gaps = if rng.chance(0.55) { 2 } else { 1 };
            let gap0 = pk.yaw_deg.to_radians();
            let gap1 = gap0 + rng.range([2.2, 3.6]);
            let in_gap = |a: f32| {
                let da0 = ((a - gap0 + PI).rem_euclid(TAU) - PI).abs();
                let da1 = ((a - gap1 + PI).rem_euclid(TAU) - PI).abs();
                da0 < 0.44 || (gaps == 2 && da1 < 0.40)
            };
            // Dense double-staggered enclosure of wild hedges & tall 2-3 m shrubs.
            let ring_n = ((r * 2.1) as usize).clamp(16, 34);
            for i in 0..ring_n {
                let a = (i as f32 + rng.range([-0.22, 0.22])) / ring_n as f32 * TAU;
                if in_gap(a) {
                    continue;
                }
                let band = if i % 2 == 0 {
                    rng.range([0.56, 0.78])
                } else {
                    rng.range([0.76, 0.98])
                };
                let d = r * band;
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                if i % 2 == 0 {
                    let tang = a.to_degrees() + 90.0;
                    let h_sc = rng.range([1.25, 1.85]);
                    let place = Place::new(p[0], c.height(p[0], p[1]) - 0.14, p[1])
                        .with_yaw_deg(tang)
                        .with_stretch(Vec3::new(0.88, h_sc, 1.08));
                    place_model_in_tile(
                        tile,
                        models,
                        "hedge_wild",
                        pk.seed as u64 + i as u64,
                        place,
                        solid,
                    );
                } else {
                    let sx = rng.range([1.35, 1.95]);
                    let sy = rng.range([1.65, 2.55]);
                    let place = Place::new(p[0], c.height(p[0], p[1]) - 0.12, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_stretch(Vec3::new(sx, sy, sx));
                    place_model_in_tile(
                        tile,
                        models,
                        rl.shrub,
                        pk.seed as u64 + i as u64,
                        place,
                        false,
                    );
                }
            }
            // Inner & outer fern/sprig skirt.
            for i in 0..18 {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.42, 1.12]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i % 2 == 0 { "fern" } else { rl.sprig };
                let sc = if kind == "fern" {
                    rng.range([0.85, 1.35])
                } else {
                    rng.range([0.38, 0.72])
                };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 60 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(sc),
                    false,
                );
            }
        }

        // 3. HEDGE_ISLAND: Lone gnarled oak (hawthorn scale 0.62-0.82) ringed by
        // hedge_bloom / hedge_wild arc + shrubs.
        "hedge_island" => {
            let tree_sc = rng.range([0.62, 0.82]);
            let center = pk.to_world(rng.range([-0.8, 0.8]), rng.range([-0.8, 0.8]));
            if !camp_blocked(center[0], center[1]) {
                place_model_in_tile(
                    tile,
                    models,
                    "oak",
                    pk.seed as u64,
                    Place::new(center[0], c.height(center[0], center[1]) - 0.10, center[1])
                        .with_yaw_deg(pk.yaw_deg)
                        .with_scale(tree_sc),
                    solid,
                );
            }
            // 4-6 flowering/wild hedge arcs curving around the hawthorn.
            let segs = rng.count([4, 6]) as usize;
            let span = rng.range([3.4, 4.9]);
            let start = pk.yaw_deg.to_radians();
            for i in 0..segs {
                let a = start + (i as f32 / segs as f32) * span;
                let d = r * rng.range([0.52, 0.78]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i % 2 == 0 {
                    "hedge_bloom"
                } else {
                    "hedge_wild"
                };
                let hsc = rng.range([1.05, 1.45]);
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 10 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.10, p[1])
                        .with_yaw_deg(a.to_degrees() + 90.0)
                        .with_stretch(Vec3::new(0.82, hsc, 0.96)),
                    solid,
                );
            }
            for i in 0..9 {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.35, 0.92]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                place_model_in_tile(
                    tile,
                    models,
                    rl.shrub,
                    pk.seed as u64 + 40 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.85, 1.4])),
                    false,
                );
            }
        }

        // 4. TOR: Multi-tier stacked rock crown (`pk.tor_crown_rocks()`: Tier-1
        // broad interlocking base blocks + Tier-2 overhanging tabular capstones
        // rising 3.5–5.0 m above the grassy summit) + stepped flanks of
        // sharp-faceted PBR jointed blocks/slabs, clearing >= 3.2 m around any
        // `den_mouth` and any overlapping camp stage (`watch_post`).
        "tor" => {
            let near_den = |p: [f32; 2], pad: f32| {
                den_pos.is_some_and(|dp| (p[0] - dp[0]).hypot(p[1] - dp[1]) < 3.2 + pad)
            };
            let crown_rocks = pk.tor_crown_rocks();
            let mut best_cap: Option<([f32; 2], f32, f32)> = None;
            for rock in &crown_rocks {
                let p = rock.at;
                let stretch = Vec3::from_array(rock.stretch);
                if camp_blocked_r(p[0], p[1], stretch.x * 1.4 + 3.0) || near_den(p, stretch.x * 0.6)
                {
                    continue;
                }
                let crest_y = c.height(p[0], p[1]);
                place_rock_in_tile(
                    tile,
                    hab,
                    &rl,
                    rock.shape,
                    pk.seed as u64 + rock.seed_offset,
                    p[0],
                    p[1],
                    crest_y + rock.lift_y,
                    rock.yaw_deg,
                    rock.pitch_deg,
                    rock.roll_deg,
                    stretch,
                    rock.sink_frac,
                    solid,
                );
                if rock.capstone {
                    let top_y = crest_y + rock.top_offset_y;
                    if best_cap.is_none_or(|(_, by, _)| top_y > by) {
                        best_cap = Some((p, top_y, rock.yaw_deg));
                    }
                }
            }
            // Place a weathered raptor/roost nest on half of tall tor crowns
            // matching the canonical PerchPoint elevation.
            if pk.seed % 2 == 0 {
                if let Some((np, top_y, nyaw)) = best_cap {
                    let nplace = Place::new(np[0], top_y - 0.10, np[1])
                        .with_yaw_deg(nyaw)
                        .with_scale(0.88);
                    place_prop_in_tile(tile, &hab.roost_nest, nplace, None, false);
                }
            }
            // Stepped flanks: 12-18 angular jointed blocks & thick slabs seated
            // deep into the turf slope so zero edges overhang air.
            let rock_n = (12 + (r * 0.55) as usize).clamp(12, 20);
            for i in 0..rock_n {
                let a = i as f32 * 2.399_96 + rng.range([-0.24, 0.24]);
                let tier = (i as f32 / rock_n as f32).sqrt();
                let d = r * (0.34 + 0.56 * tier);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let base_s = (1.0 - tier * 0.35) * rng.range([0.85, 1.55]);
                let shape = if i % 3 == 2 { "slab" } else { "block" };
                let stretch = if shape == "slab" {
                    Vec3::new(base_s * 1.12, base_s * 1.18, base_s * 0.96)
                } else {
                    Vec3::new(base_s * 1.05, base_s * 0.95, base_s * 0.92)
                };
                let yaw = rng.range([0.0, 360.0]);
                let pitch = rng.range([-6.0, 6.0]);
                let roll = rng.range([-6.0, 6.0]);
                if camp_blocked_r(p[0], p[1], stretch.x * 1.3 + 2.5) || near_den(p, stretch.x * 0.5)
                {
                    continue;
                }
                place_rock_in_tile(
                    tile,
                    hab,
                    &rl,
                    shape,
                    pk.seed as u64 + 10 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    yaw,
                    pitch,
                    roll,
                    stretch,
                    0.52,
                    solid,
                );
            }
            // Crevice sprig tufts & low shrubs tucked between the weathered stones.
            for i in 0..10 {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.35, 0.92]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let yaw = rng.range([0.0, 360.0]);
                let sc = rng.range([0.35, 0.65]);
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                place_model_in_tile(
                    tile,
                    models,
                    rl.sprig,
                    pk.seed as u64 + 90 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.05, p[1])
                        .with_yaw_deg(yaw)
                        .with_scale(sc),
                    false,
                );
            }
        }

        // 5. OUTCROP: 3-6 large jointed slabs/blocks leaning inward (16-28 deg)
        // forming a shaded walk-in shelter gap + angular rubble blocks at feet.
        "outcrop" => {
            let main_n = rng.count([3, 6]) as usize;
            let open_arc = 1.15; // leave +Z walk-in shelter mouth open
            for i in 0..main_n {
                let frac = if main_n <= 1 {
                    0.5
                } else {
                    i as f32 / (main_n - 1) as f32
                };
                let ang = open_arc * 0.5 + frac * (TAU - open_arc);
                let dist = r * rng.range([0.30, 0.46]);
                let p = pk.to_world(dist * ang.sin(), dist * ang.cos());
                let face_in = (pk.yaw_deg + ang.to_degrees() + 180.0).rem_euclid(360.0);
                let lean = rng.range([16.0, 28.0]);
                let sc = rng.range([1.45, 2.35]);
                let shape = if i % 2 == 0 { "block" } else { "slab" };
                let stretch = if shape == "slab" {
                    Vec3::new(sc * 1.10, sc * 1.55, sc * 0.85)
                } else {
                    Vec3::new(sc * 1.05, sc * 1.25, sc * 0.88)
                };
                let roll = rng.range([-6.0, 6.0]);
                if camp_blocked(p[0], p[1])
                    || den_pos.is_some_and(|dp| (p[0] - dp[0]).hypot(p[1] - dp[1]) < 2.6)
                {
                    continue;
                }
                place_rock_in_tile(
                    tile,
                    hab,
                    &rl,
                    shape,
                    pk.seed as u64 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    face_in,
                    lean,
                    roll,
                    stretch,
                    0.36,
                    solid,
                );
            }
            // Rubble blocks & sprigs around feet.
            for i in 0..8 {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.48, 0.92]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = rng.range([0.65, 1.35]);
                let yaw = rng.range([0.0, 360.0]);
                if camp_blocked(p[0], p[1])
                    || den_pos.is_some_and(|dp| (p[0] - dp[0]).hypot(p[1] - dp[1]) < 2.6)
                {
                    continue;
                }
                place_rock_in_tile(
                    tile,
                    hab,
                    &rl,
                    if i % 2 == 0 { "block" } else { "boulder" },
                    pk.seed as u64 + 30 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    yaw,
                    0.0,
                    0.0,
                    Vec3::new(sc, sc * 0.78, sc * 0.95),
                    0.34,
                    solid,
                );
            }
            for i in 0..6 {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.52, 0.96]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                place_model_in_tile(
                    tile,
                    models,
                    rl.sprig,
                    pk.seed as u64 + 70 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.05, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.3, 0.55])),
                    false,
                );
            }
        }

        // 6. BOULDER_FIELD: Dense, unmistakable field of 40-56 varied angular
        // jointed PBR Block/Slab/Boulder clusters (0.75-2.65 m) + leafy ferns.
        "boulder_field" => {
            let count = (40 + ((r - 14.0).max(0.0) * 1.15) as usize).clamp(40, 56);
            let hero_n = (count * 2 / 5).max(16);
            for i in 0..count {
                let a = i as f32 * 2.399_96 + rng.range([-0.26, 0.26]);
                let d = if i < hero_n {
                    r * rng.range([0.04, 0.66]).sqrt()
                } else {
                    r * rng.range([0.12, 0.94]).sqrt()
                };
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = if i < hero_n {
                    rng.range([1.65, 2.65])
                } else {
                    rng.range([0.78, 1.65])
                };
                let shape = ["block", "slab", "boulder", "block"][i % 4];
                let stretch = match shape {
                    "slab" => Vec3::new(sc * 1.15, sc * 1.00, sc * 0.98),
                    "block" => Vec3::new(sc * 1.08, sc * 1.08, sc * 0.96),
                    _ => Vec3::new(sc, sc * 0.92, sc * 0.96),
                };
                let yaw = rng.range([0.0, 360.0]);
                let pitch = rng.range([-7.0, 7.0]);
                let roll = rng.range([-7.0, 7.0]);
                if camp_blocked_r(p[0], p[1], stretch.x + 2.0)
                    || den_pos.is_some_and(|dp| (p[0] - dp[0]).hypot(p[1] - dp[1]) < 3.0)
                {
                    continue;
                }
                place_rock_in_tile(
                    tile,
                    hab,
                    &rl,
                    shape,
                    pk.seed as u64 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    yaw,
                    pitch,
                    roll,
                    stretch,
                    0.24,
                    solid,
                );
                if i % 4 == 0 {
                    let sp = [p[0] + rng.range([-1.3, 1.3]), p[1] + rng.range([-1.3, 1.3])];
                    let kind = if i % 8 == 0 { "fern" } else { rl.sprig };
                    let s_sc = if kind == "fern" {
                        rng.range([0.75, 1.25])
                    } else {
                        rng.range([0.32, 0.58])
                    };
                    place_model_in_tile(
                        tile,
                        models,
                        kind,
                        pk.seed as u64 + 100 + i as u64,
                        Place::new(sp[0], c.height(sp[0], sp[1]) - 0.06, sp[1])
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_scale(s_sc),
                        false,
                    );
                }
            }
        }

        // 7. GULLY: Textured angular bed & embedded inner-bank rock slabs along
        // the winding trough + leafy foliage-card hedge_wild & fern rims.
        "gully" => {
            let half_len = pk.radius_m * 0.5;
            let hw = pk.width_m.unwrap_or(8.0) * 0.5;
            let bed_n = ((pk.radius_m * 0.48) as usize).clamp(14, 30);
            for i in 0..bed_n {
                let lz = rng.range([-half_len * 0.86, half_len * 0.86]);
                let cx = pk.cut_centerline_x(lz);
                let lx = cx + rng.range([-hw * 0.44, hw * 0.44]);
                let p = pk.to_world(lx, lz);
                let sc = rng.range([0.55, 1.25]);
                let shape = if i % 2 == 0 { "block" } else { "boulder" };
                let yaw = rng.range([0.0, 360.0]);
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                place_rock_in_tile(
                    tile,
                    hab,
                    &rl,
                    shape,
                    pk.seed as u64 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    yaw,
                    0.0,
                    0.0,
                    Vec3::new(sc, sc * 0.70, sc * 0.92),
                    0.36,
                    solid,
                );
            }
            // Embedded inner-bank & upper-rim slabs anchoring the cut walls so
            // hillside banks read as rocky eroded earth without stretched streaks.
            let rim_rock_n = ((pk.radius_m * 0.42) as usize).clamp(16, 26);
            for i in 0..rim_rock_n {
                let lz = rng.range([-half_len * 0.84, half_len * 0.84]);
                let cx = pk.cut_centerline_x(lz);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = cx + side * rng.range([hw * 0.54, hw * 1.15]);
                let p = pk.to_world(lx, lz);
                let sc = rng.range([0.80, 1.55]);
                let yaw = rng.range([0.0, 360.0]);
                if camp_blocked(p[0], p[1])
                    || den_pos.is_some_and(|dp| (p[0] - dp[0]).hypot(p[1] - dp[1]) < 2.8)
                {
                    continue;
                }
                place_rock_in_tile(
                    tile,
                    hab,
                    &rl,
                    if i % 2 == 0 { "block" } else { "slab" },
                    pk.seed as u64 + 50 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    yaw,
                    rng.range([-8.0, 8.0]),
                    rng.range([-8.0, 8.0]),
                    Vec3::new(sc * 1.08, sc * 0.88, sc * 0.96),
                    0.46,
                    solid,
                );
            }
            // Leafy foliage-card hedge_wild bushes & ferns clinging to both upper rims
            // (replaces legacy smooth sphere-cluster shrubs).
            let rim_n = ((pk.radius_m * 0.60) as usize).clamp(18, 34);
            for i in 0..rim_n {
                let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
                let cx = pk.cut_centerline_x(lz);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = cx + side * rng.range([hw * 0.95, hw * 1.42]);
                let p = pk.to_world(lx, lz);
                if i % 3 == 0 {
                    let sx = rng.range([0.48, 0.78]);
                    let sy = rng.range([0.55, 0.95]);
                    place_model_in_tile(
                        tile,
                        models,
                        "hedge_wild",
                        pk.seed as u64 + 100 + i as u64,
                        Place::new(p[0], c.height(p[0], p[1]) - 0.10, p[1])
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_stretch(Vec3::new(sx, sy, sx)),
                        false,
                    );
                } else {
                    let kind = if i % 3 == 1 { "fern" } else { rl.sprig };
                    let sc = if kind == "fern" {
                        rng.range([0.80, 1.30])
                    } else {
                        rng.range([0.38, 0.68])
                    };
                    place_model_in_tile(
                        tile,
                        models,
                        kind,
                        pk.seed as u64 + 100 + i as u64,
                        Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_scale(sc),
                        false,
                    );
                }
            }
        }

        // 8. DRY_WASH: Open cobble-and-gravel desert channel framed by dry un-mossed
        // sandstone boulders/cobble bars, driftwood logs, and outer-rim dry scrub.
        "dry_wash" => {
            let half_len = pk.radius_m * 0.5;
            let hw = pk.width_m.unwrap_or(11.0) * 0.5;
            let stone_n = ((pk.radius_m * 0.65) as usize).clamp(28, 42);
            for i in 0..stone_n {
                let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
                let cx = pk.cut_centerline_x(lz);
                let on_bank = i % 3 == 0;
                let lx = if on_bank {
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    cx + side * rng.range([hw * 0.78, hw * 1.16])
                } else {
                    cx + rng.range([-hw * 0.66, hw * 0.66])
                };
                let p = pk.to_world(lx, lz);
                let sc = if on_bank {
                    rng.range([0.80, 1.48])
                } else {
                    rng.range([0.38, 0.92])
                };
                let yaw = rng.range([0.0, 360.0]);
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                // Always use angular dry un-mossed sandstone blocks & slabs with
                // granular `sandstone_boulder` PBR texture (ZERO smooth blobs!).
                let pool = if i % 2 == 0 {
                    &hab.sandstone_block
                } else {
                    &hab.sandstone_slab
                };
                let lod = pool[(pk.seed as usize + i) % pool.len()];
                let gh = c.height(p[0], p[1]);
                let stretch = if i % 2 == 0 {
                    Vec3::new(sc * 1.10, sc * 0.78, sc * 0.96)
                } else {
                    Vec3::new(sc * 1.18, sc * 0.62, sc * 1.02)
                };
                let tint = [
                    rgb(245, 232, 214),
                    rgb(232, 212, 192),
                    rgb(220, 198, 178),
                    rgb(238, 224, 206),
                ][(pk.seed as usize + i) % 4];
                let place = Place::new(p[0], gh - stretch.y * 0.38, p[1])
                    .with_yaw_deg(yaw)
                    .with_pitch_deg(rng.range([-7.0, 7.0]))
                    .with_roll_deg(rng.range([-7.0, 7.0]))
                    .with_stretch(stretch)
                    .with_tint(tint);
                place_if_in_tile(tile, lod, place, None, false);
            }
            // Dry scrub strictly on the OUTER rims (hw * 1.08..1.55) so the entire
            // wash channel sightline stays completely unobstructed at 2.5 m eye height.
            let brush_n = ((pk.radius_m * 0.44) as usize).clamp(16, 26);
            let wash_shrub = if pk.region == "the_eastern_bloodsteppe" {
                "rust_shrub"
            } else {
                "dry_shrub"
            };
            for i in 0..brush_n {
                let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
                let cx = pk.cut_centerline_x(lz);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = cx + side * rng.range([hw * 1.08, hw * 1.55]);
                let p = pk.to_world(lx, lz);
                place_model_in_tile(
                    tile,
                    models,
                    wash_shrub,
                    pk.seed as u64 + 100 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.70, 1.30])),
                    false,
                );
            }
            // 3-5 sun-bleached driftwood/deadwood logs caught along the cut banks.
            let log_n = rng.count([3, 5]) as usize;
            for i in 0..log_n {
                let lz = rng.range([-half_len * 0.72, half_len * 0.72]);
                let cx = pk.cut_centerline_x(lz);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let a = pk.to_world(cx + side * hw * 0.52, lz - 2.0);
                let b = pk.to_world(cx + side * hw * 0.82, lz + 2.0);
                place_log_between(
                    tile,
                    c,
                    models,
                    "pine_log",
                    pk.seed as u64 + 200 + i as u64,
                    a,
                    b,
                    rng.range([0.72, 1.08]),
                    false,
                );
            }
        }

        // 9. POND: Ring of Engine reeds in the shallows, ferns & 1-2 willows/shrubs
        // on one bank, textured mossy granite rim rocks, leaving 1-2 muddy access edges.
        "pond" => {
            let br = pk.bowl_radius();
            let water_y = match pk.terrain {
                ResolvedHabitatTerrain::Bowl { water_y, .. } => water_y.unwrap_or(pk.center_y),
                _ => pk.center_y,
            };
            let gap0 = pk.yaw_deg.to_radians();
            let gap1 = gap0 + rng.range([2.3, 3.5]);
            let is_access = |a: f32| {
                let d0 = ((a - gap0 + PI).rem_euclid(TAU) - PI).abs();
                let d1 = ((a - gap1 + PI).rem_euclid(TAU) - PI).abs();
                d0 < 0.48 || d1 < 0.40
            };
            // Reeds in the shallows around the waterline.
            let reed_n = ((br * 3.0) as usize).clamp(18, 42);
            for i in 0..reed_n {
                let a = (i as f32 + rng.range([-0.35, 0.35])) / reed_n as f32 * TAU;
                if is_access(a) {
                    continue;
                }
                let d = br * rng.range([0.52, 0.88]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let gh = c.height(p[0], p[1]);
                if gh > water_y - 0.55 && gh < water_y + 0.25 {
                    place_model_in_tile(
                        tile,
                        models,
                        "reed",
                        pk.seed as u64 + i as u64,
                        Place::new(p[0], gh - 0.05, p[1])
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_scale(rng.range([0.8, 1.35])),
                        false,
                    );
                }
            }
            // Bank ferns & 1-2 willows / shrubs on the opposite bank from access gap0.
            let bank_a = gap0 + PI;
            let tree_n = rng.count([1, 2]) as usize;
            let bank_tree = if pk.region == "duskhollow_fen" {
                "fen_willow"
            } else {
                "willow"
            };
            for i in 0..tree_n {
                let a = bank_a + (i as f32 - 0.5) * 0.75 + rng.range([-0.2, 0.2]);
                let d = br * rng.range([1.05, 1.24]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                place_model_in_tile(
                    tile,
                    models,
                    bank_tree,
                    pk.seed as u64 + 100 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.12, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.75, 1.05])),
                    solid,
                );
            }
            for i in 0..10 {
                let a = bank_a + rng.range([-1.8, 1.8]);
                let d = br * rng.range([0.92, 1.22]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i % 3 == 0 { rl.shrub } else { "fern" };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 120 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.75, 1.3])),
                    false,
                );
            }
            // 3-5 textured mossy granite blocks at the rim.
            for i in 0..rng.count([3, 5]) as usize {
                let a = rng.range([0.0, TAU]);
                if is_access(a) {
                    continue;
                }
                let d = br * rng.range([0.84, 1.12]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = rng.range([0.70, 1.25]);
                let lod = hab.mossy_boulder[(pk.seed as usize + i) % hab.mossy_boulder.len()];
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.34 * sc, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sc, sc * 0.78, sc * 0.92));
                place_if_in_tile(tile, lod, place, None, false);
            }
        }

        // 10. SPRING: Smooth round watertight spring pool backed by an uphill
        // arc of angular mossy granite/limestone blocks, shoreline reeds, and a
        // lush wet mossy 12-25 m downhill seep (purely ground paint + ferns +
        // mossy stones — zero narrow square-celled runnel water planes!).
        "spring" => {
            let br = pk.bowl_radius();
            let water_y = match pk.terrain {
                ResolvedHabitatTerrain::Bowl { water_y, .. } => water_y.unwrap_or(pk.center_y),
                _ => pk.center_y,
            };
            let runnel_m = match pk.terrain {
                ResolvedHabitatTerrain::Bowl { runnel_m, .. } => runnel_m.max(12.0),
                _ => 16.0,
            };
            // Uphill rock arc (local -Z behind the round spring pool): textured
            // angular mossy blocks & thick slabs seated deeply into the bank.
            let rock_n = rng.count([4, 6]) as usize;
            for i in 0..rock_n {
                let frac = if rock_n <= 1 {
                    0.5
                } else {
                    i as f32 / (rock_n - 1) as f32
                };
                let ang = PI * (0.64 + 0.72 * frac); // arc behind (-Z)
                let d = br * rng.range([0.74, 1.04]);
                let p = pk.to_world(d * ang.sin(), d * ang.cos());
                let sc = rng.range([0.85, 1.45]);
                let set = if i % 2 == 0 {
                    &hab.mossy_boulder
                } else {
                    &hab.mossy_slab
                };
                let lod = set[(pk.seed as usize + i) % set.len()];
                let stretch = if i % 2 == 0 {
                    Vec3::new(sc * 1.05, sc * 0.90, sc * 0.95)
                } else {
                    Vec3::new(sc * 1.15, sc * 1.10, sc * 0.95)
                };
                let gh = c.height(p[0], p[1]);
                let place = Place::new(p[0], gh - stretch.y * 0.42, p[1])
                    .with_yaw_deg(pk.yaw_deg + rng.range([-40.0, 40.0]))
                    .with_pitch_deg(rng.range([-6.0, 8.0]))
                    .with_stretch(stretch);
                let s = solid.then(|| Solid::post(Vec3::new(p[0], gh, p[1]), sc * 0.72, sc * 0.78));
                place_if_in_tile(tile, lod, place, s, solid);
            }
            // Shoreline reeds & ferns framing the round pool (leaving front +Z
            // seep lip open so the clear pool reflects the sky).
            for i in 0..14 {
                let a = pk.yaw_deg.to_radians() + 0.55 + (i as f32 / 14.0) * (TAU - 1.10);
                let d = br * rng.range([0.60, 0.95]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let gh = c.height(p[0], p[1]);
                let kind = if gh < water_y + 0.18 && i % 2 == 0 {
                    "reed"
                } else {
                    "fern"
                };
                let sc = if kind == "reed" {
                    rng.range([0.65, 1.10])
                } else {
                    rng.range([0.85, 1.35])
                };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 30 + i as u64,
                    Place::new(p[0], gh - 0.05, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(sc),
                    false,
                );
            }
            // Mossy angular stepping stones & lush ferns down the wet downhill seep.
            let seep_stones = rng.count([4, 7]) as usize;
            for i in 0..seep_stones {
                let lz = rng.range([br * 0.92, runnel_m * 0.85]);
                let cx = pk.spring_runnel_x(lz);
                let lx = cx + rng.range([-1.15, 1.15]);
                let p = pk.to_world(lx, lz);
                let sc = rng.range([0.42, 0.78]);
                let lod = hab.mossy_boulder[(pk.seed as usize + 5 + i) % hab.mossy_boulder.len()];
                let place = Place::new(p[0], c.height(p[0], p[1]) - sc * 0.42, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sc * 1.1, sc * 0.65, sc * 0.95));
                place_if_in_tile(tile, lod, place, None, false);
            }
            let veg_n = ((runnel_m * 1.45) as usize).clamp(16, 34);
            for i in 0..veg_n {
                let lz = rng.range([br * 1.05, runnel_m * 0.94]);
                let cx = pk.spring_runnel_x(lz);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = cx + side * rng.range([0.95, 2.3]);
                let p = pk.to_world(lx, lz);
                let kind = if i % 4 == 0 { "reed" } else { "fern" };
                let sc = if kind == "reed" {
                    rng.range([0.60, 1.05])
                } else {
                    rng.range([0.85, 1.40])
                };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 60 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(sc),
                    false,
                );
            }
        }

        // 11. WATERHOLE: Wide bare trampled mud/dust ring, 1-2 sparse reed tufts,
        // 2-3 textured sandstone blocks, 1-2 bone piles near rim, 1-2 acacias/shrubs.
        "waterhole" => {
            let br = pk.bowl_radius();
            let water_y = match pk.terrain {
                ResolvedHabitatTerrain::Bowl { water_y, .. } => water_y.unwrap_or(pk.center_y),
                _ => pk.center_y,
            };
            for i in 0..rng.count([3, 5]) as usize {
                let a = pk.yaw_deg.to_radians() + (i / 2) as f32 * 2.4 + rng.range([-0.22, 0.22]);
                let d = br * rng.range([0.58, 0.82]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let gh = c.height(p[0], p[1]);
                if gh > water_y - 0.5 && gh < water_y + 0.25 {
                    place_model_in_tile(
                        tile,
                        models,
                        "reed",
                        pk.seed as u64 + i as u64,
                        Place::new(p[0], gh - 0.05, p[1])
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_scale(rng.range([0.7, 1.1])),
                        false,
                    );
                }
            }
            for i in 0..rng.count([2, 3]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = br * rng.range([0.84, 1.12]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = rng.range([0.8, 1.4]);
                let lod =
                    hab.sandstone_boulder[(pk.seed as usize + i) % hab.sandstone_boulder.len()];
                let gh = c.height(p[0], p[1]);
                let place = Place::new(p[0], gh - 0.34 * sc, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sc * 1.15, sc * 0.68, sc));
                let s = solid.then(|| Solid::post(Vec3::new(p[0], gh, p[1]), sc * 0.78, sc * 0.6));
                place_if_in_tile(tile, lod, place, s, solid);
            }
            for _ in 0..rng.count([1, 2]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = br * rng.range([0.92, 1.18]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.03, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([1.0, 1.45]));
                place_prop_in_tile(tile, &hab.bone_pile, place, None, false);
            }
            for i in 0..rng.count([1, 2]) as usize {
                let a = pk.yaw_deg.to_radians() + 1.1 + i as f32 * 2.1;
                let d = br * rng.range([1.22, 1.42]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i == 0 && pk.region == "the_eastern_bloodsteppe" {
                    "acacia"
                } else {
                    "dry_shrub"
                };
                let sc = if kind == "acacia" {
                    rng.range([0.95, 1.25])
                } else {
                    rng.range([0.9, 1.4])
                };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 50 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.1, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(sc),
                    solid,
                );
            }
        }

        // 12. FALLEN_GIANT: Colossal 2 m-diameter mossy `prop_fallen_giant_trunk.glb`
        // (bark + moss + split heartwood) + multi-material `prop_root_plate.glb`
        // (4 PBR materials: soil, bark, stone, wood — ZERO flat brown tint!) at
        // 3.6–4.5 m height overlooking the 1.15 m torn-up root crater pit + mossy
        // crater stones + spider funnel web & cocoon in shaded root alcoves +
        // shelf fungi & ferns.
        "fallen_giant" => {
            let half = pk.fallen_trunk_half();
            let z0 = -half;
            let z3 = half;
            let pa_xz = pk.to_world(0.0, z0 + 0.45);
            let pb_xz = pk.to_world(0.0, z3);
            let ya = c.height(pa_xz[0], pa_xz[1]);
            let yb = c.height(pb_xz[0], pb_xz[1]);
            let mid_xz = [(pa_xz[0] + pb_xz[0]) * 0.5, (pa_xz[1] + pb_xz[1]) * 0.5];
            let d = Vec3::new(pb_xz[0] - pa_xz[0], yb - ya, pb_xz[1] - pa_xz[1]);
            let len = d.length().max(10.0);
            let horiz = d.x.hypot(d.z).max(1e-3);
            // `prop_fallen_giant_trunk.glb` spans 10.26 m along local +X, height 2.49 m, min.y = 0.
            let trunk_yaw = (-d.z).atan2(d.x).to_degrees();
            let trunk_roll = d.y.atan2(horiz).to_degrees().clamp(-14.0, 14.0);
            let sx = (len / 10.26).clamp(1.12, 1.85);
            let syz = rng.range([0.96, 1.18]);
            let ymid = ((ya + yb) * 0.5).min(c.height(mid_xz[0], mid_xz[1])) - 0.14;
            let trunk_place = Place::new(mid_xz[0], ymid, mid_xz[1])
                .with_yaw_deg(trunk_yaw)
                .with_roll_deg(trunk_roll)
                .with_stretch(Vec3::new(sx, syz, syz));
            let trunk_solid = solid.then(|| {
                Solid::cuboid(
                    Vec3::new(mid_xz[0], ymid + 1.05 * syz, mid_xz[1]),
                    Vec3::new(len * 0.47, 1.05 * syz, 1.10 * syz),
                    trunk_yaw,
                )
            });
            place_prop_in_tile(tile, &hab.fallen_giant_trunk, trunk_place, trunk_solid, solid);

            // 1-2 sturdy forked crown boughs at the far crown end using scaled trunk segments.
            let stub_n = rng.count([1, 2]) as usize;
            for i in 0..stub_n {
                let lz = half * rng.range([0.46, 0.78]);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let base_w = pk.to_world(side * 0.55, lz);
                let limb_len = rng.range([3.2, 4.8]);
                let tip_w = pk.to_world(
                    side * limb_len * rng.range([0.62, 0.88]),
                    lz + limb_len * rng.range([0.42, 0.72]),
                );
                let l_mid = [(base_w[0] + tip_w[0]) * 0.5, (base_w[1] + tip_w[1]) * 0.5];
                let ld = Vec3::new(
                    tip_w[0] - base_w[0],
                    c.height(tip_w[0], tip_w[1]) - c.height(base_w[0], base_w[1]),
                    tip_w[1] - base_w[1],
                );
                let l_len = ld.length().max(2.0);
                let l_yaw = (-ld.z).atan2(ld.x).to_degrees();
                let l_roll = ld.y.atan2(ld.x.hypot(ld.z).max(1e-3)).to_degrees().clamp(-14.0, 14.0);
                let bsc = rng.range([0.32, 0.44]);
                let bplace = Place::new(l_mid[0], c.height(l_mid[0], l_mid[1]) - 0.08, l_mid[1])
                    .with_yaw_deg(l_yaw)
                    .with_roll_deg(l_roll)
                    .with_stretch(Vec3::new(l_len / 10.26, bsc, bsc));
                place_prop_in_tile(tile, &hab.fallen_giant_trunk, bplace, None, false);
            }

            // Dramatic multi-material `prop_root_plate.glb` (3.35 m tall at scale 1.0 ->
            // 3.9-4.5 m tall at scale 1.16-1.35) showing soil, bark, stones, and heartwood!
            let butt = pk.to_world(0.0, z0);
            let rp_sc = rng.range([1.16, 1.35]);
            let rp_y = c.height(butt[0], butt[1]) - 0.16;
            let rp_place = Place::new(butt[0], rp_y, butt[1])
                .with_yaw_deg(pk.yaw_deg)
                .with_pitch_deg(-8.0)
                .with_scale(rp_sc);
            let rp_solid = solid.then(|| {
                Solid::cuboid(
                    Vec3::new(butt[0], rp_y + 1.65 * rp_sc, butt[1]),
                    Vec3::new(1.65 * rp_sc, 1.65 * rp_sc, 1.05 * rp_sc),
                    pk.yaw_deg,
                )
            });
            place_prop_in_tile(tile, &hab.root_plate, rp_place, rp_solid, solid);

            // Exposed mossy boulders & stones tumbled inside and around the root crater pit.
            for (k, (ox, oz, s_mul)) in [
                (-1.55f32, -0.35f32, 0.85f32),
                (1.55, -0.25, 0.80),
                (-0.65, -1.65, 0.72),
                (0.75, -1.55, 0.68),
            ]
            .into_iter()
            .enumerate()
            {
                let sp = pk.to_world(ox, z0 + oz);
                let lod = hab.mossy_boulder[(pk.seed as usize + k) % hab.mossy_boulder.len()];
                let sc = rng.range([0.55, 0.85]) * s_mul;
                let gh = c.height(sp[0], sp[1]);
                let place = Place::new(sp[0], gh - sc * 0.30, sp[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sc * 1.15, sc * 0.78, sc));
                place_if_in_tile(tile, lod, place, None, false);
            }

            // Spider funnel web & silk cocoon tucked under the shaded root-plate
            // hollow when occupied / web-prone (`pk.den || pk.seed % 2 == 0`).
            if pk.den || pk.seed % 2 == 0 {
                let web_side = if (pk.seed >> 2) & 1 == 0 { -1.0 } else { 1.0 };
                let wp = pk.to_world(web_side * 1.35, z0 - 0.55);
                let wy = c.height(wp[0], wp[1]) - 0.04;
                let wplace = Place::new(wp[0], wy, wp[1])
                    .with_yaw_deg(pk.yaw_deg + 180.0 + web_side * 28.0)
                    .with_scale(rng.range([0.85, 1.15]));
                place_prop_in_tile(tile, &hab.spider_web_funnel, wplace, None, false);

                let cp = pk.to_world(web_side * 0.85, z0 - 1.05);
                let cplace = Place::new(cp[0], c.height(cp[0], cp[1]) - 0.02, cp[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.75, 1.05]));
                place_prop_in_tile(tile, &hab.spider_cocoon, cplace, None, false);
            }

            // Realistically scaled shelf fungi brackets clinging along the lower bark flank.
            for i in 0..rng.count([4, 6]) as usize {
                let lz = rng.range([-half * 0.68, half * 0.58]);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let fp = pk.to_world(side * (1.12 * syz), lz);
                let place = Place::new(
                    fp[0],
                    c.height(fp[0], fp[1]) + rng.range([0.55, 1.05]),
                    fp[1],
                )
                .with_yaw_deg(pk.yaw_deg + if side > 0.0 { 90.0 } else { 270.0 })
                .with_scale(rng.range([0.55, 0.85]));
                place_prop_in_tile(tile, &hab.shelf_fungi, place, None, false);
            }

            // Sparse low ferns tucked along the trunk base & root pit rim.
            for i in 0..9 {
                let lz = rng.range([-half - 2.4, half * 0.85]);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = side * rng.range([1.75, 3.2]);
                let p = pk.to_world(lx, lz);
                place_model_in_tile(
                    tile,
                    models,
                    "fern",
                    pk.seed as u64 + 40 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.65, 1.05])),
                    false,
                );
            }
        }

        // 13. GLADE: Lush sunlit open wildflower clearing inside woods (wild trees
        // cleared), dense clumped drifts of `plant_meadow_wildflowers.glb`, 4–6
        // young slender saplings along the sunny margin, 3–4 weathered stumps,
        // 2 prominent mossy fallen logs with shelf fungi & ferns, and volumetric
        // `LocalFog::haze` sunbeams managed by [`GladeFogFollow`].
        "glade" => {
            let stump_n = rng.count([3, 4]) as usize;
            for i in 0..stump_n {
                let a = pk.yaw_deg.to_radians()
                    + i as f32 * (TAU / stump_n as f32)
                    + rng.range([-0.35, 0.35]);
                let d = r * rng.range([0.34, 0.64]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                place_model_in_tile(
                    tile,
                    models,
                    rl.stump,
                    pk.seed as u64 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([1.28, 1.68])),
                    solid,
                );
            }
            // 2 prominent mossy fallen logs with shelf fungi brackets & ferns.
            for i in 0..2 {
                let la = pk.yaw_deg.to_radians() + i as f32 * 2.4 + rng.range([-0.35, 0.35]);
                let lc = [
                    pk.at[0] + r * rng.range([0.36, 0.62]) * la.cos(),
                    pk.at[1] + r * rng.range([0.36, 0.62]) * la.sin(),
                ];
                let tang = la + PI * 0.5 + rng.range([-0.25, 0.25]);
                let half_l = rng.range([2.8, 3.8]);
                place_log_between(
                    tile,
                    c,
                    models,
                    "mossy_oak_log",
                    pk.seed as u64 + 20 + i as u64,
                    [lc[0] - tang.cos() * half_l, lc[1] - tang.sin() * half_l],
                    [lc[0] + tang.cos() * half_l, lc[1] + tang.sin() * half_l],
                    rng.range([1.25, 1.60]),
                    false,
                );
                let fp = Place::new(lc[0], c.height(lc[0], lc[1]) + 0.16, lc[1])
                    .with_yaw_deg(tang.to_degrees() + 90.0)
                    .with_scale(rng.range([0.80, 1.15]));
                place_prop_in_tile(tile, &hab.shelf_fungi, fp, None, false);
                for f in 0..3 {
                    let off = (f as f32 - 1.0) * 1.45;
                    let fx = lc[0] + tang.cos() * off + (-tang.sin()) * rng.range([0.65, 1.25]);
                    let fz = lc[1] + tang.sin() * off + tang.cos() * rng.range([0.65, 1.25]);
                    place_model_in_tile(
                        tile,
                        models,
                        "fern",
                        pk.seed as u64 + 26 + (i * 4 + f) as u64,
                        Place::new(fx, c.height(fx, fz) - 0.06, fz)
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_scale(rng.range([0.85, 1.30])),
                        false,
                    );
                }
            }
            // Dense sunlit drifts of `plant_meadow_wildflowers.glb` (buttercups,
            // daisies, and lupines — the glade's signature sunlit color!).
            let drift_n = rng.count([5, 7]) as usize;
            for d_idx in 0..drift_n {
                let da = pk.yaw_deg.to_radians()
                    + d_idx as f32 * (TAU / drift_n as f32)
                    + rng.range([-0.32, 0.32]);
                let dd = r * rng.range([0.10, 0.64]);
                let dcx = pk.at[0] + dd * da.cos();
                let dcz = pk.at[1] + dd * da.sin();
                let clumps = rng.count([5, 7]) as usize;
                for _ in 0..clumps {
                    let ca = rng.range([0.0, TAU]);
                    let cr = rng.range([0.2, 2.8]);
                    let fx = dcx + cr * ca.cos();
                    let fz = dcz + cr * ca.sin();
                    if camp_blocked(fx, fz) {
                        continue;
                    }
                    let fplace = Place::new(fx, c.height(fx, fz) - 0.04, fz)
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.88, 1.48]));
                    place_prop_in_tile(tile, &hab.meadow_wildflowers, fplace, None, false);
                }
            }
            // 4-6 young slender saplings regenerating inside the sunny clearing margin.
            let sapling_n = rng.count([4, 6]) as usize;
            for i in 0..sapling_n {
                let a = pk.yaw_deg.to_radians()
                    + (i as f32 + 0.35) * (TAU / sapling_n as f32)
                    + rng.range([-0.28, 0.28]);
                let d = r * rng.range([0.58, 0.86]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                let sc = rng.range([0.32, 0.48]);
                place_model_in_tile(
                    tile,
                    models,
                    rl.tree,
                    pk.seed as u64 + 140 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(sc),
                    false,
                );
            }
            // Compact leafy foliage-card hedge_wild bushes & lush ferns tucked strictly
            // around the clearing perimeter (zero legacy smooth green sphere blobs!).
            let edge_n = ((r * 0.85) as usize).clamp(12, 22);
            for i in 0..edge_n {
                let a = (i as f32 + rng.range([-0.3, 0.3])) / edge_n as f32 * TAU;
                let d = r * rng.range([0.76, 1.00]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                if i % 3 == 0 {
                    let sx = rng.range([0.45, 0.72]);
                    let sy = rng.range([0.55, 0.88]);
                    place_model_in_tile(
                        tile,
                        models,
                        "hedge_wild",
                        pk.seed as u64 + 60 + i as u64,
                        Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_stretch(Vec3::new(sx, sy, sx)),
                        false,
                    );
                } else {
                    place_model_in_tile(
                        tile,
                        models,
                        "fern",
                        pk.seed as u64 + 60 + i as u64,
                        Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_scale(rng.range([0.85, 1.35])),
                        false,
                    );
                }
            }
        }

        // 14. WALL_STUB: Crisp, taller ivy-draped weathered Concord ashlar wall-stub
        // (primary look, readable from 25+ m) or taller drystone sheep-fold corner
        // + fallen Concord column drum/base + cut-stone rubble blocks + weeds.
        "wall_stub" => {
            let use_sheep_fold = field_walls.is_some() && pk.seed % 3 == 0;
            if use_sheep_fold {
                if let Some((walls, size)) = field_walls {
                    let len1 = rng.range([6.5, 9.0]);
                    let len2 = rng.range([5.0, 7.2]);
                    let tall = rng.range([1.55, 1.95]);
                    let segs = [
                        (pk.to_world(0.0, -len2 * 0.45), len1, pk.yaw_deg),
                        (
                            pk.to_world(-len1 * 0.48, 0.2),
                            len2,
                            (pk.yaw_deg + 90.0).rem_euclid(360.0),
                        ),
                    ];
                    for (si, (mid, len, yaw)) in segs.into_iter().enumerate() {
                        if !tile_contains(tile, mid[0], mid[1]) {
                            continue;
                        }
                        let piece = Piece {
                            part: "drystone_wall".into(),
                            pos: [mid[0], c.height(mid[0], mid[1]) - 0.18, mid[1]],
                            yaw_deg: yaw,
                            pitch_deg: 0.0,
                            roll_deg: 0.0,
                            scale: [len / size.x, tall / size.y, 1.12],
                        };
                        let (lod, place) = walls.place(&piece, *size, pk.seed as u64 + si as u64);
                        tile.place(lod, place);
                        if solid {
                            let s = Vec3::from(piece.scale) * *size;
                            tile.add_solid(Solid::cuboid(
                                Vec3::new(mid[0], piece.pos[1] + s.y * 0.5, mid[1]),
                                s * Vec3::new(0.5, 0.5, 0.45),
                                yaw,
                            ));
                        }
                    }
                }
            } else {
                let stub = hab.concord_stubs[pk.seed as usize % hab.concord_stubs.len()];
                // Weathered grey-brown: the bare Concord face reads as pale planks
                // in open meadow (issue 223 §6; reference wall_stub_den_ref.jpg).
                let place = Place::new(pk.at[0], c.height(pk.at[0], pk.at[1]), pk.at[1])
                    .with_yaw_deg(pk.yaw_deg)
                    .with_tint(rgb(150, 142, 128));
                place_baked_structure(tile, stub, place, solid);
            }
            let near_den_cone = |p: [f32; 2], pad: f32| {
                pk.den_anchor().is_some_and(|(dp, dyaw)| {
                    let (sn, cs) = dyaw.to_radians().sin_cos();
                    let front = [dp[0] + sn * 1.8, dp[1] + cs * 1.8];
                    (p[0] - dp[0]).hypot(p[1] - dp[1]) < pad
                        || (p[0] - front[0]).hypot(p[1] - front[1]) < pad
                })
            };
            // Fallen Concord column drum or base beside the ruined wall (clear of den mouth).
            let cp_side = if (pk.seed >> 3) & 1 == 0 { -1.0 } else { 1.0 };
            let cp = pk.to_world(cp_side * rng.range([2.2, 3.8]), rng.range([1.2, 2.6]));
            if !near_den_cone(cp, 2.4) {
                let is_base = rng.chance(0.40);
                let lods = if is_base {
                    &hab.concord_column_base
                } else {
                    &hab.concord_column_drum
                };
                let sc = rng.range([0.85, 1.15]);
                let roll = if is_base { 0.0 } else { 84.0 };
                let cplace = Place::new(
                    cp[0],
                    c.height(cp[0], cp[1]) + if roll > 45.0 { 0.34 * sc } else { -0.08 },
                    cp[1],
                )
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_roll_deg(roll)
                .with_scale(sc);
                place_prop_in_tile(tile, lods, cplace, None, false);
            }

            // Sharp angular weathered limestone rubble blocks along the foot (NEVER
            // smooth blown-out cream blobs, and strictly clear of the den mouth!).
            for i in 0..rng.count([8, 11]) as usize {
                let p = pk.to_world(rng.range([-4.8, 4.8]), rng.range([-2.8, 2.8]));
                if near_den_cone(p, 2.5) {
                    continue;
                }
                let sc = rng.range([0.62, 1.05]);
                let pool = if i % 2 == 0 {
                    &hab.limestone_block
                } else {
                    &hab.limestone_slab
                };
                let lod = pool[(pk.seed as usize + i) % pool.len()];
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.22 * sc, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sc * 1.05, sc * 0.85, sc * 0.92));
                place_if_in_tile(tile, lod, place, None, false);
            }
            // Leafy hedge_wild & ferns crowding the wall base (kept strictly off den sightline).
            for i in 0..10 {
                let p = pk.to_world(rng.range([-4.6, 4.6]), rng.range([-3.0, 2.2]));
                let yaw = rng.range([0.0, 360.0]);
                if near_den_cone(p, 2.8) {
                    continue;
                }
                if i % 3 == 0 {
                    let sx = rng.range([0.45, 0.72]);
                    let sy = rng.range([0.52, 0.85]);
                    place_model_in_tile(
                        tile,
                        models,
                        "hedge_wild",
                        pk.seed as u64 + 60 + i as u64,
                        Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                            .with_yaw_deg(yaw)
                            .with_stretch(Vec3::new(sx, sy, sx)),
                        false,
                    );
                } else {
                    place_model_in_tile(
                        tile,
                        models,
                        "fern",
                        pk.seed as u64 + 60 + i as u64,
                        Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                            .with_yaw_deg(yaw)
                            .with_scale(rng.range([0.75, 1.20])),
                        false,
                    );
                }
            }
        }

        // 15. BARROW: Prominent grassed mound + pre-baked weathered rubble trilithon
        // doorway flush into the mound flank + ring of 5-8 weathered PBR limestone
        // standing-stone monoliths (some leaning/fallen) + 0-2 cypress in Downs/Vale.
        "barrow" => {
            let door = hab.barrow_doors[pk.seed as usize % hab.barrow_doors.len()];
            let dp = pk.to_world(0.0, r * 0.54);
            let dy = c.height(dp[0], dp[1]) - 0.30;
            let door_place = Place::new(dp[0], dy, dp[1]).with_yaw_deg(pk.yaw_deg);
            place_baked_structure(tile, door, door_place, solid);

            // Ring of 5-8 weathered grey limestone standing stones (2.5-3.8 m tall,
            // crisp bedded_limestone PBR texture + moss/lichen), leaving an approach
            // gap in front of the doorway (+Z).
            let stone_n = rng.count([5, 8]) as usize;
            for i in 0..stone_n {
                let frac = (i as f32 + 0.5) / stone_n as f32;
                let ang = 0.58 + frac * (TAU - 1.16);
                let d = r * rng.range([0.90, 1.14]);
                let p = pk.to_world(d * ang.sin(), d * ang.cos());
                let fallen = i == stone_n - 1 && rng.chance(0.40);
                let sc = rng.range([0.85, 1.22]);
                let lod =
                    hab.limestone_monolith[(pk.seed as usize + i) % hab.limestone_monolith.len()];
                let (pitch, roll, stretch, sink) = if fallen {
                    (0.0, 84.0, Vec3::new(sc * 0.95, sc * 2.55, sc * 0.65), -0.12)
                } else {
                    (
                        rng.range([-6.0, 6.0]),
                        rng.range([-8.0, 8.0]),
                        Vec3::new(sc * 1.05, sc * 3.05, sc * 0.68),
                        0.28,
                    )
                };
                let gh = c.height(p[0], p[1]);
                let place = Place::new(p[0], gh - stretch.y * sink, p[1])
                    .with_yaw_deg(pk.yaw_deg + ang.to_degrees())
                    .with_pitch_deg(pitch)
                    .with_roll_deg(roll)
                    .with_stretch(stretch);
                let s = (solid && !fallen)
                    .then(|| Solid::post(Vec3::new(p[0], gh, p[1]), sc * 0.65, stretch.y * 0.72));
                place_if_in_tile(tile, lod, place, s, solid && !fallen);
            }
            // 0-2 sentinel cypresses at perimeter in Downs / Vale.
            if pk.region == "suncoast_downs" || pk.region == "brambleford_vale" {
                for i in 0..rng.count([0, 2]) as usize {
                    let ang = rng.range([1.4, TAU - 1.4]);
                    let d = r * rng.range([1.22, 1.45]);
                    let p = pk.to_world(d * ang.sin(), d * ang.cos());
                    place_model_in_tile(
                        tile,
                        models,
                        "cypress",
                        pk.seed as u64 + 40 + i as u64,
                        Place::new(p[0], c.height(p[0], p[1]) - 0.10, p[1])
                            .with_yaw_deg(rng.range([0.0, 360.0]))
                            .with_scale(rng.range([0.85, 1.18])),
                        solid,
                    );
                }
            }
        }

        // 16. CAIRN: Prominent `prop_stone_cairn.glb` (~1.25x taller) +
        // `prop_rag_stake.glb` + `prop_bone_pile.glb` + 5-8 angular base stones.
        "cairn" => {
            let sc = rng.range([1.75, 2.25]);
            let cy = c.height(pk.at[0], pk.at[1]) - 0.06;
            let cplace = Place::new(pk.at[0], cy, pk.at[1])
                .with_yaw_deg(pk.yaw_deg)
                .with_scale(sc);
            let csolid =
                solid.then(|| Solid::post(Vec3::new(pk.at[0], cy, pk.at[1]), 0.45 * sc, 1.0 * sc));
            place_prop_in_tile(tile, &hab.stone_cairn, cplace, csolid, solid);

            // Rag-tied marker stake beside the stacked stones.
            let sp = pk.to_world(rng.range([0.95, 1.55]), rng.range([-0.5, 0.5]));
            let sy = c.height(sp[0], sp[1]) - 0.06;
            let stake_sc = rng.range([1.15, 1.45]);
            let splace = Place::new(sp[0], sy, sp[1])
                .with_yaw_deg(pk.yaw_deg + rng.range([-25.0, 25.0]))
                .with_scale(stake_sc);
            let ssolid =
                solid.then(|| Solid::post(Vec3::new(sp[0], sy, sp[1]), 0.14, 1.7 * stake_sc));
            place_prop_in_tile(tile, &hab.rag_stake, splace, ssolid, solid);

            // Bleached bones at the foot of the cairn.
            let bp = pk.to_world(rng.range([-1.45, -0.75]), rng.range([0.55, 1.25]));
            let bplace = Place::new(bp[0], c.height(bp[0], bp[1]) - 0.03, bp[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([1.05, 1.45]));
            place_prop_in_tile(tile, &hab.bone_pile, bplace, None, false);

            // 5-8 angular textured base stones around the cairn.
            for i in 0..rng.count([5, 8]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = rng.range([1.25, r * 0.78]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let rsc = rng.range([0.48, 0.95]);
                place_rock_in_tile(
                    tile,
                    hab,
                    &rl,
                    if i % 2 == 0 { "block" } else { "slab" },
                    pk.seed as u64 + 10 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    rng.range([0.0, 360.0]),
                    0.0,
                    0.0,
                    Vec3::new(rsc, rsc * 0.65, rsc * 0.92),
                    0.50,
                    false,
                );
            }
        }

        // 17. ACACIA_ISLAND: 5-8 unmistakable tall flat-crowned steppe acacias
        // clustered tightly for shade + prominent `prop_termite_mound.glb` on a
        // bare red-dust patch + textured sandstone boulders & sparse rust shrubs.
        "acacia_island" => {
            // Prominent termite mound at local (0.0, 2.2) clearly visible in front
            // of the shaded canopy cluster (trees keep >= 2.8 m clear of it).
            let tp = pk.to_world(0.0, 2.2);
            let ty = c.height(tp[0], tp[1]) - 0.08;
            let tsc = rng.range([1.25, 1.55]);
            let tplace = Place::new(tp[0], ty, tp[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(tsc);
            let tsolid =
                solid.then(|| Solid::post(Vec3::new(tp[0], ty, tp[1]), 0.85 * tsc, 2.0 * tsc));
            place_prop_in_tile(tile, &hab.termite_mound, tplace, tsolid, solid);

            let tree_n = (5 + ((r - 14.0).max(0.0) * 0.25) as usize).clamp(5, 8);
            for i in 0..tree_n {
                let a = i as f32 * 2.399_96 + rng.range([-0.28, 0.28]);
                let d = r * (0.14 + 0.42 * ((i as f32 + 0.5) / tree_n as f32).sqrt());
                let mut p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                // Keep trunks clear of the termite mound so it reads clearly in foreground.
                let tdx = p[0] - tp[0];
                let tdz = p[1] - tp[1];
                let td = tdx.hypot(tdz);
                if td < 2.8 {
                    let push = 2.8 - td;
                    let (nx, nz) = if td > 0.1 {
                        (tdx / td, tdz / td)
                    } else {
                        (a.cos(), a.sin())
                    };
                    p = [p[0] + nx * push, p[1] + nz * push];
                }
                let yaw = rng.range([0.0, 360.0]);
                let sc = rng.range([1.05, 1.48]);
                if camp_blocked(p[0], p[1]) {
                    continue;
                }
                place_model_in_tile(
                    tile,
                    models,
                    "acacia",
                    pk.seed as u64 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.12, p[1])
                        .with_yaw_deg(yaw)
                        .with_scale(sc),
                    solid,
                );
            }

            // 2-3 rust/dry shrubs + 2-4 low textured red sandstone boulders.
            for i in 0..rng.count([2, 3]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.38, 0.82]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                if (p[0] - tp[0]).hypot(p[1] - tp[1]) < 3.2 {
                    continue;
                }
                let kind = if i % 2 == 0 {
                    "rust_shrub"
                } else {
                    "dry_shrub"
                };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 30 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.75, 1.25])),
                    false,
                );
            }
            for i in 0..rng.count([2, 4]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.32, 0.85]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let bsc = rng.range([0.65, 1.25]);
                let lod =
                    hab.sandstone_boulder[(pk.seed as usize + i) % hab.sandstone_boulder.len()];
                let gh = c.height(p[0], p[1]);
                let place = Place::new(p[0], gh - 0.34 * bsc, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(bsc * 1.1, bsc * 0.65, bsc));
                let s =
                    solid.then(|| Solid::post(Vec3::new(p[0], gh, p[1]), bsc * 0.72, bsc * 0.55));
                place_if_in_tile(tile, lod, place, s, solid);
            }
        }

        _ => {}
    }

    // 18. DEN OVERLAY: Whenever `pk.den == true`, seat `prop_den_mouth.glb`
    // cleanly into the natural earth slope (`y = height - 0.18`) facing outward
    // + `prop_bone_pile.glb` outside the mouth.
    if let Some((dp, dyaw)) = pk.den_anchor() {
        if !camp_blocked(dp[0], dp[1]) {
            let sc = rng.range([0.92, 1.18]);
            let dy = c.height(dp[0], dp[1]) - 0.18;
            let place = Place::new(dp[0], dy, dp[1])
                .with_yaw_deg(dyaw)
                .with_scale(sc);
            let (sn, cs) = dyaw.to_radians().sin_cos();
            let dsolid = solid.then(|| {
                Solid::post(
                    Vec3::new(dp[0] - sn * 0.55 * sc, dy, dp[1] - cs * 0.55 * sc),
                    0.78 * sc,
                    1.05 * sc,
                )
            });
            place_prop_in_tile(tile, &hab.den_mouth, place, dsolid, solid);

            // Gnawed bones scattered just outside the den apron.
            let bx = dp[0] + sn * (1.45 * sc) + cs * rng.range([-0.7, 0.7]);
            let bz = dp[1] + cs * (1.45 * sc) - sn * rng.range([-0.7, 0.7]);
            let bplace = Place::new(bx, c.height(bx, bz) - 0.03, bz)
                .with_yaw_deg(dyaw + rng.range([-50.0, 50.0]))
                .with_scale(rng.range([0.9, 1.3]));
            place_prop_in_tile(tile, &hab.bone_pile, bplace, None, false);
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
            let gy = c.height(g.at[0], g.at[1]);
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
