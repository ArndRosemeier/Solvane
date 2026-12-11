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
use solvane_areas::places::{
    HabitatPocketPlan, ResolvedHabitatPocket, ResolvedHabitatTerrain,
};
use solvane_areas::Piece;

use crate::land::{add_box, Looks, Models, WallSet};
use crate::pockets::PocketAssets;

/// All 7 newly staged habitat/camp `.glb` props plus the 3 gnoll camp-stage
/// `.glb`s reused by watch posts and waycamps (paths relative to
/// `game/assets/props`).
pub const HABITAT_PROP_FILES: &[(&str, &str)] = &[
    ("campfire_ring", "pockets/prop_campfire_ring.glb"),
    ("tent_canvas", "pockets/prop_tent_canvas.glb"),
    ("camp_banner", "pockets/prop_camp_banner.glb"),
    ("termite_mound", "pockets/prop_termite_mound.glb"),
    ("den_mouth", "pockets/prop_den_mouth.glb"),
    ("root_plate", "pockets/prop_root_plate.glb"),
    ("rag_stake", "pockets/prop_rag_stake.glb"),
    ("gnoll_scaffold", "gnoll/scaffold.glb"),
    ("gnoll_brazier", "gnoll/brazier.glb"),
    ("gnoll_banner", "gnoll/banner.glb"),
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
    /// Loaded `.glb` props by key, kept here so `camps::dress` can reuse them
    /// without re-reading disk on the main thread.
    pub(crate) props: BTreeMap<&'static str, PreparedMesh>,
    mossy_boulder: Vec<Vec<(PreparedMesh, f32)>>,
    concord_block_rock: Vec<Vec<(PreparedMesh, f32)>>,
    fireweed: Vec<Vec<(PreparedMesh, f32)>>,
    gold_tuft: Vec<Vec<(PreparedMesh, f32)>>,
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
    termite_mound: LodId,
    den_mouth: LodId,
    root_plate: LodId,
    rag_stake: LodId,
    stone_cairn: LodId,
    bone_pile: LodId,
    shelf_fungi: LodId,
    concord_column_base: LodId,
    concord_column_drum: LodId,
    mossy_boulder: Vec<LodId>,
    concord_block_rock: Vec<LodId>,
    fireweed: Vec<LodId>,
    gold_tuft: Vec<LodId>,
    barrow_doors: Vec<BakedStructure>,
    concord_stubs: Vec<BakedStructure>,
}

fn prepare_tree_levels(t: &TreeModel, near: f32, mid: f32, far: f32) -> Vec<(PreparedMesh, f32)> {
    vec![
        (t.near.clone().prepare(), near),
        (t.mid.clone().prepare(), mid),
        (t.far.clone().prepare(), far),
    ]
}

fn prepare_rock_levels(r: &RockModel, k: f32) -> Vec<(PreparedMesh, f32)> {
    vec![
        (r.near.clone().prepare(), 35.0 * k),
        (r.mid.clone().prepare(), 110.0 * k),
        (r.far.clone().prepare(), 420.0 * k),
    ]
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
        rgb(8, 10, 9),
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
/// broken wall, `1`: shorter stepped wall + end pier, `2`: L-shaped ruined
/// corner) with `IvyGrowth` and `LedgeGrowth`.
fn build_concord_wall_stub(looks: &Looks, variant: u32) -> EngineResult<PreparedStructure> {
    let seed = 0xC0CC_0010u32.wrapping_add(variant.wrapping_mul(131));
    let mut near = Mesh::new();
    let mut far = Mesh::new();
    let mut ledge_edges: Vec<([Vec3; 2], Vec3, f32)> = Vec::new();
    let mut ivy = IvyGrowth::new(Ivy::default(), seed ^ 0x1A7);
    let col = rgb(232, 228, 220);

    let half_extents = match variant {
        0 => {
            // Straight broken Concord ashlar wall (6.8 m x 2.3 m x 0.85 m).
            let s = Vec3::new(6.8, 2.3, 0.85);
            let spec = Masonry {
                missing: 0.012,
                ruin: 0.45,
                ..Masonry::default()
            };
            let m = masonry_box(s, &spec, seed)?;
            near.append_translated(&m, Vec3::new(0.0, -0.25, 0.0))?;
            add_box(&mut far, &Mat4::from_translation(Vec3::new(0.0, -0.25, 0.0)), s, col)?;
            let (hw, hd, y) = (s.x * 0.48, s.z * 0.5, s.y - 0.25);
            ledge_edges.push(([Vec3::new(-hw, y, hd), Vec3::new(hw, y, hd)], Vec3::Z, hd));
            ledge_edges.push(([Vec3::new(hw, y, -hd), Vec3::new(-hw, y, -hd)], -Vec3::Z, hd));
            ivy.climb(Vec3::new(-1.4, 0.0, hd + 0.02), Vec3::X, Vec3::Z, 2.4, y * 0.85);
            ivy.climb(Vec3::new(1.2, 0.0, -hd - 0.02), -Vec3::X, -Vec3::Z, 2.0, y * 0.8);
            Vec3::new(3.4, 1.15, 0.45)
        }
        1 => {
            // Shorter stepped broken wall + standing end pier.
            let s1 = Vec3::new(5.0, 1.75, 0.82);
            let s2 = Vec3::new(1.15, 2.65, 1.05);
            let spec1 = Masonry {
                missing: 0.015,
                ruin: 0.55,
                ..Masonry::default()
            };
            let spec2 = Masonry {
                missing: 0.008,
                ruin: 0.28,
                ..Masonry::default()
            };
            near.append_translated(&masonry_box(s1, &spec1, seed)?, Vec3::new(0.4, -0.25, 0.0))?;
            near.append_translated(&masonry_box(s2, &spec2, seed + 1)?, Vec3::new(-2.45, -0.25, 0.0))?;
            add_box(&mut far, &Mat4::from_translation(Vec3::new(0.4, -0.25, 0.0)), s1, col)?;
            add_box(&mut far, &Mat4::from_translation(Vec3::new(-2.45, -0.25, 0.0)), s2, col)?;
            let y1 = s1.y - 0.25;
            ledge_edges.push((
                [Vec3::new(-1.9, y1, 0.41), Vec3::new(2.8, y1, 0.41)],
                Vec3::Z,
                0.41,
            ));
            ivy.climb(Vec3::new(-2.45, 0.0, 0.54), Vec3::X, Vec3::Z, 1.0, 2.1);
            ivy.climb(Vec3::new(0.6, 0.0, -0.43), -Vec3::X, -Vec3::Z, 2.2, 1.4);
            Vec3::new(3.0, 1.3, 0.55)
        }
        _ => {
            // Ruined L-corner: two perpendicular broken walls.
            let s1 = Vec3::new(5.2, 2.15, 0.85);
            let s2 = Vec3::new(0.85, 1.95, 3.8);
            let spec = Masonry {
                missing: 0.014,
                ruin: 0.48,
                ..Masonry::default()
            };
            near.append_translated(&masonry_box(s1, &spec, seed)?, Vec3::new(0.0, -0.25, -1.6))?;
            near.append_translated(&masonry_box(s2, &spec, seed + 1)?, Vec3::new(-2.2, -0.25, 0.5))?;
            add_box(
                &mut far,
                &Mat4::from_translation(Vec3::new(0.0, -0.25, -1.6)),
                s1,
                col,
            )?;
            add_box(
                &mut far,
                &Mat4::from_translation(Vec3::new(-2.2, -0.25, 0.5)),
                s2,
                col,
            )?;
            let y1 = s1.y - 0.25;
            ledge_edges.push((
                [Vec3::new(-2.4, y1, -1.18), Vec3::new(2.4, y1, -1.18)],
                Vec3::Z,
                0.42,
            ));
            ivy.climb(Vec3::new(-0.2, 0.0, -1.16), Vec3::X, Vec3::Z, 2.5, 1.75);
            ivy.climb(Vec3::new(-1.75, 0.0, 0.6), Vec3::Z, Vec3::X, 2.0, 1.55);
            Vec3::new(2.6, 1.1, 2.0)
        }
    };

    let mut near = looks.finish(near, "concord_block")?;
    let mut far = looks.finish(far, "concord_ashlar")?;
    let g = Growth {
        moss: 0.55,
        lichen: 0.45,
        stains: 0.35,
    };
    near.set_growth(g)?;
    far.set_growth(g)?;

    let ledge = {
        let mut lg = LedgeGrowth::new(
            Ledge {
                cover: 0.72,
                tuft_height: 0.55,
                tufts_per_m: 4.5,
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
    /// Load the 7 habitat/camp `.glb`s + 3 gnoll stage `.glb`s, reuse shared
    /// assets from `pocket_assets` when present, and pre-bake barrow doorways
    /// and Concord wall-stub LODs on the calling (background) thread.
    pub fn prepare(
        looks: &Looks,
        props_root: &Path,
        pocket_assets: Option<&PocketAssets>,
    ) -> EngineResult<Self> {
        let mut props = BTreeMap::new();
        for &(key, rel) in HABITAT_PROP_FILES {
            let mesh = Model::load_with(props_root.join(rel), props_root, &EngineLimits::default())?;
            props.insert(key, mesh.prepare());
        }
        // Reuse already-decoded props from PocketAssets when available; load
        // directly only if running without PocketAssets.
        for &(key, rel) in &[
            ("stone_cairn", "pockets/prop_stone_cairn.glb"),
            ("bone_pile", "pockets/prop_bone_pile.glb"),
            ("shelf_fungi", "pockets/prop_shelf_fungi.glb"),
            ("concord_column_base", "pockets/prop_concord_column_base.glb"),
            ("concord_column_drum", "pockets/prop_concord_column_drum.glb"),
            ("crate_prop", "pockets/prop_crate.glb"),
            ("barrel", "pockets/prop_barrel.glb"),
            ("waypost_lantern", "pockets/prop_waypost_lantern.glb"),
            ("timber_warning_post", "pockets/prop_timber_warning_post.glb"),
        ] {
            if let Some(m) = pocket_assets.and_then(|pa| pa.prop_prepared(key)) {
                props.insert(key, m);
            } else {
                let mesh =
                    Model::load_with(props_root.join(rel), props_root, &EngineLimits::default())?;
                props.insert(key, mesh.prepare());
            }
        }

        let mossy_boulder = match pocket_assets {
            Some(pa) => pa.mossy_boulder_lods(),
            None => {
                let mut raw = build_all(&[631u32, 632], |&s| {
                    rock_model_with(RockShape::Boulder, s, Some(NaturalLayer::RockFace))
                })?;
                let g = Growth {
                    moss: 0.88,
                    lichen: 0.35,
                    stains: 0.45,
                };
                for r in &mut raw {
                    r.near.set_growth(g)?;
                    r.mid.set_growth(g)?;
                    r.far.set_growth(g)?;
                }
                raw.iter().map(|r| prepare_rock_levels(r, 1.3)).collect()
            }
        };

        let concord_block_rock = match pocket_assets {
            Some(pa) => pa.concord_block_lods(),
            None => {
                let raw = build_all(&[661u32, 662], |&s| {
                    rock_model_with(RockShape::Block, s, Some(NaturalLayer::RockFace))
                })?;
                raw.iter().map(|r| prepare_rock_levels(r, 1.1)).collect()
            }
        };

        let fireweed = match pocket_assets {
            Some(pa) => pa.fireweed_lods(),
            None => build_all(&[30u32, 31], |&k| {
                shrub_model_in_bloom(k + 12, Bloom::new(rgb(218, 88, 152), 0.72))
            })?
            .iter()
            .map(|t| prepare_tree_levels(t, 20.0, 55.0, 120.0))
            .collect(),
        };

        let gold_tuft = match pocket_assets {
            Some(pa) => pa.gold_tuft_lods(),
            None => build_all(&[40u32, 41], |&k| {
                shrub_model_in_bloom(k + 22, Bloom::new(rgb(232, 194, 62), 0.68))
            })?
            .iter()
            .map(|t| prepare_tree_levels(t, 20.0, 55.0, 120.0))
            .collect(),
        };

        let barrow_doors = vec![build_barrow_door(looks, 0)?, build_barrow_door(looks, 1)?];
        let concord_stubs = vec![
            build_concord_wall_stub(looks, 0)?,
            build_concord_wall_stub(looks, 1)?,
            build_concord_wall_stub(looks, 2)?,
        ];

        Ok(Self {
            props,
            mossy_boulder,
            concord_block_rock,
            fireweed,
            gold_tuft,
            barrow_doors,
            concord_stubs,
        })
    }

    /// Take the prepared `.glb` props map for camp stages (`camps::dress`),
    /// cloning only the lightweight handles needed.
    pub(crate) fn clone_props(&self) -> BTreeMap<&'static str, PreparedMesh> {
        self.props.clone()
    }
}

impl HabitatModels {
    /// Register every prepared habitat LOD chain into `world` once during load.
    pub fn register(world: &mut World, prepared: PreparedHabitatModels) -> EngineResult<Self> {
        let mut reg_prop = |key: &'static str, dist: f32| -> EngineResult<LodId> {
            let mesh = prepared.props.get(key).cloned().ok_or_else(|| {
                EngineError::InvalidValue(format!("missing prepared habitat prop '{key}'"))
            })?;
            world.spawn_lod_prepared(vec![(mesh, dist)])
        };
        let termite_mound = reg_prop("termite_mound", 240.0)?;
        let den_mouth = reg_prop("den_mouth", 170.0)?;
        let root_plate = reg_prop("root_plate", 280.0)?;
        let rag_stake = reg_prop("rag_stake", 180.0)?;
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
        let concord_block_rock = reg_vec(prepared.concord_block_rock)?;
        let fireweed = reg_vec(prepared.fireweed)?;
        let gold_tuft = reg_vec(prepared.gold_tuft)?;

        let mut reg_struct = |items: Vec<PreparedStructure>| -> EngineResult<Vec<BakedStructure>> {
            items
                .into_iter()
                .map(|s| {
                    let stone = world.spawn_lod_prepared(s.stone)?;
                    let ivy = s
                        .ivy
                        .map(|lv| world.spawn_lod_prepared(lv))
                        .transpose()?;
                    let ledge = s
                        .ledge
                        .map(|lv| world.spawn_lod_prepared(lv))
                        .transpose()?;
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
            stone_cairn,
            bone_pile,
            shelf_fungi,
            concord_column_base,
            concord_column_drum,
            mossy_boulder,
            concord_block_rock,
            fireweed,
            gold_tuft,
            barrow_doors,
            concord_stubs,
        })
    }
}

// ------------------------------------------------------------ per-tile streaming

/// Region-aware species, shrub, rock family, deadwood, and rock tint helpers.
struct RegionLook<'a> {
    tree: &'a str,
    shrub: &'a str,
    sprig: &'static str,
    log: &'static str,
    stump: &'static str,
    sandstone: bool,
    rock_tint: Option<Color>,
}

fn region_look<'a>(c: &'a Continent, x: f32, z: f32) -> RegionLook<'a> {
    let ri = c.scatter_region(x, z);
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
    let sandstone = recipe.and_then(|r| r.stone.as_deref()) == Some("sandstone");
    let rock_tint = recipe
        .and_then(|r| r.rock_tint.as_deref())
        .and_then(parse_hex);
    RegionLook {
        tree,
        shrub,
        sprig,
        log,
        stump,
        sandstone,
        rock_tint,
    }
}

fn parse_hex(hex: &str) -> Option<Color> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(rgb(r, g, b))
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

fn place_rock_in_tile(
    tile: &mut Tile,
    models: &Models,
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
    let kind = match (rl.sandstone, shape) {
        (true, "boulder") => "sand_boulder",
        (true, "block") => "sand_block",
        (true, "slab") => "sand_slab",
        (true, "spire") => "sand_spire",
        (false, "boulder") => "boulder",
        (false, "block") => "block",
        (false, "slab") => "slab",
        (false, "spire") => "spire",
        _ => "boulder",
    };
    let mut place = Place::new(x, y_ground - stretch.y * sink_frac, z)
        .with_yaw_deg(yaw)
        .with_pitch_deg(pitch)
        .with_roll_deg(roll)
        .with_stretch(stretch);
    if let Some(t) = rl.rock_tint {
        place = place.with_tint(t);
    }
    place_model_in_tile(tile, models, kind, k, place, want_solid);
}

/// Place a real Engine `log_model` (which spans local `+X`, ~4.4 m long)
/// hugging the ground slope between world endpoints `a` and `b`.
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
    let ya = c.height(a[0], a[1]) + 0.12 * thickness;
    let yb = c.height(b[0], b[1]) + 0.12 * thickness;
    let pa = Vec3::new(a[0], ya, a[1]);
    let pb = Vec3::new(b[0], yb, b[1]);
    let mid = (pa + pb) * 0.5;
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
        // Massive fallen-giant trunk acts as a low solid barrier.
        tile.add_solid(Solid::cuboid(
            mid + Vec3::Y * (0.35 * thickness),
            Vec3::new(len * 0.48, 0.35 * thickness, 0.36 * thickness),
            yaw,
        ));
    }
}

fn place_baked_structure(
    tile: &mut Tile,
    s: BakedStructure,
    place: Place,
    want_solid: bool,
) {
    if !tile_contains(tile, place.position.x, place.position.z) {
        return;
    }
    tile.place(s.stone, place);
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
    solid: bool,
    tile: &mut Tile,
) -> EngineResult<()> {
    let (min, max) = (tile.min(), tile.max());
    let indices = plan.in_tile([min.x, min.y], [max.x, max.y]);
    for idx in indices {
        let pk = &plan.pockets[idx];
        populate_one(pk, c, models, hab, field_walls, solid, tile);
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
    solid: bool,
    tile: &mut Tile,
) {
    let mut rng = Rng::new(pk.seed as u64 ^ 0x5EED_4AB1);
    let rl = region_look(c, pk.at[0], pk.at[1]);
    let r = pk.radius_m.max(3.0);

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
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.12, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(sc);
                place_model_in_tile(tile, models, rl.tree, pk.seed as u64 + i as u64, place, solid);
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
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(sc);
                place_model_in_tile(tile, models, kind, pk.seed as u64 + 100 + i as u64, place, false);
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
                    rng.range([0.85, 1.15]),
                    false,
                );
                if i == 0 && rng.chance(0.65) {
                    let fp = Place::new(cx, c.height(cx, cz) + 0.12, cz)
                        .with_yaw_deg(dir.to_degrees() + 90.0)
                        .with_scale(rng.range([0.85, 1.25]));
                    place_if_in_tile(tile, hab.shelf_fungi, fp, None, false);
                }
            }
            let sa = rng.range([0.0, TAU]);
            let sd = r * rng.range([0.25, 0.7]);
            let sp = [pk.at[0] + sd * sa.cos(), pk.at[1] + sd * sa.sin()];
            place_model_in_tile(
                tile,
                models,
                rl.stump,
                pk.seed as u64 + 250,
                Place::new(sp[0], c.height(sp[0], sp[1]) - 0.08, sp[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.9, 1.35])),
                solid,
            );
        }

        // 2. THICKET: Dense ring of shrub + hedge_wild (1.5-3 m) with 1-2 entry gaps
        // around a trodden hollow + fern/sprig skirt.
        "thicket" => {
            let gaps = if rng.chance(0.55) { 2 } else { 1 };
            let gap0 = pk.yaw_deg.to_radians();
            let gap1 = gap0 + rng.range([2.2, 3.6]);
            let in_gap = |a: f32| {
                let da0 = ((a - gap0 + PI).rem_euclid(TAU) - PI).abs();
                let da1 = ((a - gap1 + PI).rem_euclid(TAU) - PI).abs();
                da0 < 0.42 || (gaps == 2 && da1 < 0.38)
            };
            // Outer dense ring of wild hedges & tall shrubs.
            let ring_n = ((r * 1.45) as usize).clamp(10, 24);
            for i in 0..ring_n {
                let a = (i as f32 + rng.range([-0.25, 0.25])) / ring_n as f32 * TAU;
                if in_gap(a) {
                    continue;
                }
                let d = r * rng.range([0.62, 0.92]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                if i % 3 == 0 {
                    let tang = a.to_degrees() + 90.0;
                    let h_sc = rng.range([0.85, 1.45]);
                    let place = Place::new(p[0], c.height(p[0], p[1]) - 0.12, p[1])
                        .with_yaw_deg(tang)
                        .with_stretch(Vec3::new(0.75, h_sc, 0.95));
                    place_model_in_tile(
                        tile,
                        models,
                        "hedge_wild",
                        pk.seed as u64 + i as u64,
                        place,
                        solid,
                    );
                } else {
                    let sx = rng.range([1.15, 1.75]);
                    let sy = rng.range([1.3, 2.2]);
                    let place = Place::new(p[0], c.height(p[0], p[1]) - 0.10, p[1])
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
            for i in 0..14 {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.45, 1.1]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i % 2 == 0 { "fern" } else { rl.sprig };
                let sc = if kind == "fern" {
                    rng.range([0.8, 1.25])
                } else {
                    rng.range([0.35, 0.65])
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

        // 3. HEDGE_ISLAND: Lone gnarled oak (hawthorn scale 0.55-0.72) ringed by
        // hedge_bloom / hedge_wild arc + shrubs.
        "hedge_island" => {
            let tree_sc = rng.range([0.55, 0.72]);
            let center = pk.to_world(rng.range([-0.8, 0.8]), rng.range([-0.8, 0.8]));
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
            // 3-5 flowering/wild hedge arcs curving around the hawthorn.
            let segs = rng.count([3, 5]) as usize;
            let span = rng.range([3.2, 4.7]);
            let start = pk.yaw_deg.to_radians();
            for i in 0..segs {
                let a = start + (i as f32 / segs as f32) * span;
                let d = r * rng.range([0.55, 0.78]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i % 2 == 0 {
                    "hedge_bloom"
                } else {
                    "hedge_wild"
                };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 10 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.10, p[1])
                        .with_yaw_deg(a.to_degrees() + 90.0)
                        .with_stretch(Vec3::new(0.72, rng.range([0.85, 1.2]), 0.88)),
                    solid,
                );
            }
            for i in 0..7 {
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
                        .with_scale(rng.range([0.65, 1.2])),
                    false,
                );
            }
        }

        // 4. TOR: Clustered weathered slab & block rocks stepping up the flat-topped
        // mound + 1 wide flat capstone slab on the plateau crest + sprig tufts.
        "tor" => {
            // Hero flat capstone slab crowning the plateau.
            let cap_y = c.height(pk.at[0], pk.at[1]);
            let cap_s = Vec3::new(
                (r * 0.34).clamp(3.2, 6.2),
                rng.range([1.2, 2.0]),
                (r * 0.28).clamp(2.8, 5.2),
            );
            place_rock_in_tile(
                tile,
                models,
                &rl,
                "slab",
                pk.seed as u64,
                pk.at[0],
                pk.at[1],
                cap_y,
                pk.yaw_deg,
                rng.range([-3.0, 3.0]),
                rng.range([-3.0, 3.0]),
                cap_s,
                0.28,
                solid,
            );
            // Stepped tiers of blocks & slabs around the flanks.
            let rock_n = (10 + (r * 0.65) as usize).clamp(10, 24);
            for i in 0..rock_n {
                let a = i as f32 * 2.399_96 + rng.range([-0.25, 0.25]);
                let tier = (i as f32 / rock_n as f32).sqrt();
                let d = r * (0.26 + 0.66 * tier);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let base_s = (1.0 - tier * 0.45) * rng.range([1.6, 3.4]);
                let shape = if i % 2 == 0 { "block" } else { "slab" };
                let stretch = if shape == "slab" {
                    Vec3::new(base_s * 1.15, base_s * 0.82, base_s * 1.0)
                } else {
                    Vec3::new(base_s, base_s * 0.88, base_s * 0.92)
                };
                place_rock_in_tile(
                    tile,
                    models,
                    &rl,
                    shape,
                    pk.seed as u64 + 1 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    rng.range([0.0, 360.0]),
                    rng.range([-8.0, 8.0]),
                    rng.range([-8.0, 8.0]),
                    stretch,
                    0.46,
                    solid,
                );
            }
            // Crevice sprig tufts tucked between the weathered stones.
            for i in 0..10 {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.35, 0.95]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                place_model_in_tile(
                    tile,
                    models,
                    rl.sprig,
                    pk.seed as u64 + 90 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.05, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.32, 0.62])),
                    false,
                );
            }
        }

        // 5. OUTCROP: 3-6 large slabs/blocks leaning inward (18-32 deg) forming a
        // shaded walk-in shelter gap + smaller rubble boulders at their feet.
        "outcrop" => {
            let main_n = rng.count([3, 6]) as usize;
            let open_arc = 1.05; // leave +Z walk-in shelter mouth open
            for i in 0..main_n {
                let frac = if main_n <= 1 {
                    0.5
                } else {
                    i as f32 / (main_n - 1) as f32
                };
                let ang = open_arc * 0.5 + frac * (TAU - open_arc);
                let dist = r * rng.range([0.28, 0.44]);
                let p = pk.to_world(dist * ang.sin(), dist * ang.cos());
                // Face inward toward pocket center and lean inward 18-32 deg.
                let face_in = (pk.yaw_deg + ang.to_degrees() + 180.0).rem_euclid(360.0);
                let lean = rng.range([18.0, 32.0]);
                let sc = rng.range([2.0, 3.5]);
                let shape = if i % 2 == 0 { "slab" } else { "block" };
                let stretch = Vec3::new(sc * 1.15, sc * 1.25, sc * 0.72);
                place_rock_in_tile(
                    tile,
                    models,
                    &rl,
                    shape,
                    pk.seed as u64 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    face_in,
                    lean,
                    rng.range([-6.0, 6.0]),
                    stretch,
                    0.28,
                    solid,
                );
            }
            // Rubble boulders & sprigs around feet.
            for i in 0..8 {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.48, 0.92]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = rng.range([0.65, 1.4]);
                place_rock_in_tile(
                    tile,
                    models,
                    &rl,
                    "boulder",
                    pk.seed as u64 + 30 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    rng.range([0.0, 360.0]),
                    0.0,
                    0.0,
                    Vec3::new(sc, sc * 0.72, sc),
                    0.28,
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

        // 6. BOULDER_FIELD: 15-35 scattered region-matched boulders/blocks/slabs
        // (0.5-2 m, sunk -0.25*s) + sparse sprig/dry_shrub tucked beside stones.
        "boulder_field" => {
            let count = (15 + ((r - 15.0).max(0.0) * 0.8) as usize).clamp(15, 35);
            for i in 0..count {
                let a = i as f32 * 2.399_96 + rng.range([-0.3, 0.3]);
                let d = r * rng.range([0.1, 0.96]).sqrt();
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = rng.range([0.65, 2.25]);
                let shape = ["boulder", "block", "slab"][i % 3];
                let stretch = match shape {
                    "slab" => Vec3::new(sc * 1.15, sc * 0.58, sc),
                    "block" => Vec3::new(sc, sc * 0.82, sc * 0.9),
                    _ => Vec3::new(sc, sc * 0.75, sc * 0.95),
                };
                place_rock_in_tile(
                    tile,
                    models,
                    &rl,
                    shape,
                    pk.seed as u64 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    rng.range([0.0, 360.0]),
                    rng.range([-8.0, 8.0]),
                    rng.range([-8.0, 8.0]),
                    stretch,
                    0.26,
                    solid,
                );
                if i % 3 == 0 {
                    let sp = [p[0] + rng.range([-1.1, 1.1]), p[1] + rng.range([-1.1, 1.1])];
                    let kind = if i % 6 == 0 { rl.shrub } else { rl.sprig };
                    let s_sc = if kind == rl.shrub {
                        rng.range([0.45, 0.85])
                    } else {
                        rng.range([0.28, 0.55])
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

        // 7. GULLY: Bed boulders along the winding trough floor + shrub/dry_shrub
        // & sprig clusters along both upper rims.
        "gully" => {
            let half_len = pk.radius_m * 0.5;
            let hw = pk.width_m.unwrap_or(8.0) * 0.5;
            let bed_n = ((pk.radius_m * 0.45) as usize).clamp(12, 28);
            for i in 0..bed_n {
                let lz = rng.range([-half_len * 0.86, half_len * 0.86]);
                let cx = pk.cut_centerline_x(lz);
                let lx = cx + rng.range([-hw * 0.42, hw * 0.42]);
                let p = pk.to_world(lx, lz);
                let sc = rng.range([0.55, 1.35]);
                let shape = if i % 2 == 0 { "boulder" } else { "slab" };
                place_rock_in_tile(
                    tile,
                    models,
                    &rl,
                    shape,
                    pk.seed as u64 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    rng.range([0.0, 360.0]),
                    0.0,
                    0.0,
                    Vec3::new(sc, sc * 0.65, sc),
                    0.28,
                    solid,
                );
            }
            // Bushes & sprigs clinging to both upper rims.
            let rim_n = ((pk.radius_m * 0.55) as usize).clamp(16, 32);
            for i in 0..rim_n {
                let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
                let cx = pk.cut_centerline_x(lz);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = cx + side * rng.range([hw * 0.88, hw * 1.32]);
                let p = pk.to_world(lx, lz);
                let kind = if i % 3 == 0 { rl.sprig } else { rl.shrub };
                let sc = if kind == rl.sprig {
                    rng.range([0.35, 0.65])
                } else {
                    rng.range([0.75, 1.35])
                };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 100 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.10, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(sc),
                    false,
                );
            }
        }

        // 8. DRY_WASH: Low pebble/sandstone bars + caught dry_shrub/rust_shrub &
        // small deadwood logs along the banks.
        "dry_wash" => {
            let half_len = pk.radius_m * 0.5;
            let hw = pk.width_m.unwrap_or(11.0) * 0.5;
            let stone_n = ((pk.radius_m * 0.35) as usize).clamp(12, 24);
            for i in 0..stone_n {
                let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
                let cx = pk.cut_centerline_x(lz);
                let lx = cx + rng.range([-hw * 0.72, hw * 0.72]);
                let p = pk.to_world(lx, lz);
                let sc = rng.range([0.45, 1.05]);
                let shape = if i % 2 == 0 { "boulder" } else { "slab" };
                place_rock_in_tile(
                    tile,
                    models,
                    &rl,
                    shape,
                    pk.seed as u64 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    rng.range([0.0, 360.0]),
                    0.0,
                    0.0,
                    Vec3::new(sc * 1.1, sc * 0.52, sc),
                    0.30,
                    false,
                );
            }
            // Caught dead brush along the banks.
            let brush_n = ((pk.radius_m * 0.42) as usize).clamp(14, 26);
            let wash_shrub = if pk.region == "the_eastern_bloodsteppe" {
                "rust_shrub"
            } else {
                "dry_shrub"
            };
            for i in 0..brush_n {
                let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
                let cx = pk.cut_centerline_x(lz);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = cx + side * rng.range([hw * 0.72, hw * 1.25]);
                let p = pk.to_world(lx, lz);
                place_model_in_tile(
                    tile,
                    models,
                    wash_shrub,
                    pk.seed as u64 + 100 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.55, 1.15])),
                    false,
                );
            }
            // 2-3 small driftwood/deadwood logs caught along the edges.
            let log_n = rng.count([2, 3]) as usize;
            for i in 0..log_n {
                let lz = rng.range([-half_len * 0.7, half_len * 0.7]);
                let cx = pk.cut_centerline_x(lz);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let a = pk.to_world(cx + side * hw * 0.65, lz - 1.5);
                let b = pk.to_world(cx + side * hw * 0.82, lz + 1.5);
                place_log_between(
                    tile,
                    c,
                    models,
                    rl.log,
                    pk.seed as u64 + 200 + i as u64,
                    a,
                    b,
                    rng.range([0.55, 0.82]),
                    false,
                );
            }
        }

        // 9. POND: Ring of Engine reeds in the shallows (water_y - 0.45 .. +0.15),
        // ferns & 1-2 willows/shrubs on one bank, mossy boulders, leaving 1-2
        // trodden muddy access edges.
        "pond" => {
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
            let reed_n = ((r * 3.0) as usize).clamp(18, 42);
            for i in 0..reed_n {
                let a = (i as f32 + rng.range([-0.35, 0.35])) / reed_n as f32 * TAU;
                if is_access(a) {
                    continue;
                }
                let d = r * rng.range([0.52, 0.88]);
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
                let d = r * rng.range([1.05, 1.24]);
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
                let d = r * rng.range([0.92, 1.22]);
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
            // 3-5 mossy boulders at the rim.
            for i in 0..rng.count([3, 5]) as usize {
                let a = rng.range([0.0, TAU]);
                if is_access(a) {
                    continue;
                }
                let d = r * rng.range([0.82, 1.08]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = rng.range([0.75, 1.35]);
                let lod = hab.mossy_boulder[(pk.seed as usize + i) % hab.mossy_boulder.len()];
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.22 * sc, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sc, sc * 0.72, sc));
                place_if_in_tile(tile, lod, place, None, false);
            }
        }

        // 10. SPRING: Uphill backing arc of 3-5 mossy boulders/slabs where the seep
        // emerges + lush fern & reed cluster down the wet mossy 12-25 m runnel.
        "spring" => {
            let runnel_m = match pk.terrain {
                ResolvedHabitatTerrain::Bowl { runnel_m, .. } => runnel_m.max(12.0),
                _ => 16.0,
            };
            // Uphill rock arc (local -Z behind the pool).
            let rock_n = rng.count([3, 5]) as usize;
            for i in 0..rock_n {
                let frac = if rock_n <= 1 {
                    0.5
                } else {
                    i as f32 / (rock_n - 1) as f32
                };
                let ang = PI * (0.62 + 0.76 * frac); // arc behind (-Z)
                let d = r * rng.range([0.75, 1.05]);
                let p = pk.to_world(d * ang.sin(), d * ang.cos());
                let sc = rng.range([1.1, 2.1]);
                if i % 2 == 0 {
                    let lod = hab.mossy_boulder[(pk.seed as usize + i) % hab.mossy_boulder.len()];
                    let place = Place::new(p[0], c.height(p[0], p[1]) - 0.28 * sc, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_stretch(Vec3::new(sc, sc * 0.8, sc));
                    let s = solid.then(|| Solid::post(Vec3::new(p[0], c.height(p[0], p[1]), p[1]), sc * 0.65, sc * 0.7));
                    place_if_in_tile(tile, lod, place, s, solid);
                } else {
                    place_rock_in_tile(
                        tile,
                        models,
                        &rl,
                        "slab",
                        pk.seed as u64 + i as u64,
                        p[0],
                        p[1],
                        c.height(p[0], p[1]),
                        pk.yaw_deg + rng.range([-30.0, 30.0]),
                        rng.range([-8.0, 12.0]),
                        0.0,
                        Vec3::new(sc * 1.2, sc * 0.72, sc),
                        0.28,
                        solid,
                    );
                }
            }
            // Lush ferns & reeds clustered around the pool and down the downhill runnel.
            let veg_n = ((runnel_m * 1.4) as usize).clamp(16, 36);
            for i in 0..veg_n {
                let lz = rng.range([-r * 0.3, runnel_m * 0.94]);
                let cx = if lz > 0.0 {
                    pk.spring_runnel_x(lz)
                } else {
                    0.0
                };
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = cx + side * rng.range([0.45, 2.0]);
                let p = pk.to_world(lx, lz);
                let kind = if i % 3 == 0 { "reed" } else { "fern" };
                let sc = if kind == "reed" {
                    rng.range([0.65, 1.15])
                } else {
                    rng.range([0.85, 1.4])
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
        // 2-3 low sandstone boulders, 1-2 bone piles near rim, 1-2 dry_shrub/acacia
        // set back outside the trampled ring.
        "waterhole" => {
            let water_y = match pk.terrain {
                ResolvedHabitatTerrain::Bowl { water_y, .. } => water_y.unwrap_or(pk.center_y),
                _ => pk.center_y,
            };
            // 1-2 sparse reed tufts (3-4 clumps total).
            for i in 0..rng.count([3, 5]) as usize {
                let a = pk.yaw_deg.to_radians() + (i / 2) as f32 * 2.4 + rng.range([-0.22, 0.22]);
                let d = r * rng.range([0.58, 0.82]);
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
            // 2-3 low sandstone boulders near the margin.
            for i in 0..rng.count([2, 3]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.82, 1.1]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let sc = rng.range([0.8, 1.45]);
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.28 * sc, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sc * 1.15, sc * 0.6, sc));
                place_model_in_tile(
                    tile,
                    models,
                    "sand_boulder",
                    pk.seed as u64 + 20 + i as u64,
                    place,
                    solid,
                );
            }
            // 1-2 bleached bone piles near the rim.
            for _ in 0..rng.count([1, 2]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.92, 1.18]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.03, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([1.0, 1.45]));
                place_if_in_tile(tile, hab.bone_pile, place, None, false);
            }
            // 1-2 acacias or dry shrubs set back outside the trampled ring.
            for i in 0..rng.count([1, 2]) as usize {
                let a = pk.yaw_deg.to_radians() + 1.1 + i as f32 * 2.1;
                let d = r * rng.range([1.22, 1.42]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i == 0 && pk.region == "the_eastern_bloodsteppe" {
                    "acacia"
                } else {
                    "dry_shrub"
                };
                let sc = if kind == "acacia" {
                    rng.range([0.85, 1.15])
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

        // 12. FALLEN_GIANT: Huge fallen biome log (~12-16 m long in 2 joined
        // tapered sections) + prop_root_plate.glb standing 3-4 m at the butt end
        // over the root-pit hollow + prop_shelf_fungi.glb + fern/shrub skirt!
        "fallen_giant" => {
            let half = pk.fallen_trunk_half();
            let butt = pk.to_world(0.0, -half);
            let mid = pk.to_world(0.0, 0.9);
            let tip = pk.to_world(0.0, half);
            // Smoothly tapered two-section giant trunk overlapping cleanly in the middle.
            place_log_between(
                tile,
                c,
                models,
                rl.log,
                pk.seed as u64,
                butt,
                mid,
                rng.range([1.72, 1.92]),
                solid,
            );
            place_log_between(
                tile,
                c,
                models,
                rl.log,
                pk.seed as u64 + 1,
                pk.to_world(0.0, -0.9),
                tip,
                rng.range([1.48, 1.66]),
                solid,
            );
            // Standing root plate (3.35 m tall at scale 1.0 -> 3.4-4.1 m!) at the butt end.
            let rp_sc = rng.range([1.02, 1.24]);
            let rp_y = c.height(butt[0], butt[1]) - 0.15;
            let rp_place = Place::new(butt[0], rp_y, butt[1])
                .with_yaw_deg(pk.yaw_deg)
                .with_scale(rp_sc);
            let rp_solid = solid.then(|| {
                Solid::cuboid(
                    Vec3::new(butt[0], rp_y + 1.6 * rp_sc, butt[1]),
                    Vec3::new(1.5 * rp_sc, 1.6 * rp_sc, 0.9 * rp_sc),
                    pk.yaw_deg,
                )
            });
            place_if_in_tile(tile, hab.root_plate, rp_place, rp_solid, solid);
            // Shelf fungi brackets growing along the mossy fallen trunk.
            for i in 0..rng.count([2, 4]) as usize {
                let lz = rng.range([-half * 0.65, half * 0.65]);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let fp = pk.to_world(side * 0.58, lz);
                let place = Place::new(fp[0], c.height(fp[0], fp[1]) + rng.range([0.28, 0.65]), fp[1])
                    .with_yaw_deg(pk.yaw_deg + if side > 0.0 { 90.0 } else { 270.0 })
                    .with_scale(rng.range([0.9, 1.4]));
                place_if_in_tile(tile, hab.shelf_fungi, place, None, false);
            }
            // Ferns & shrubs crowding both sides of the fallen trunk and root hollow.
            for i in 0..14 {
                let lz = rng.range([-half - 1.5, half + 1.5]);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let lx = side * rng.range([1.15, 3.0]);
                let p = pk.to_world(lx, lz);
                let kind = if i % 3 == 0 { rl.shrub } else { "fern" };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 40 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.75, 1.35])),
                    false,
                );
            }
        }

        // 13. GLADE: Sunlit open wildflower clearing inside woods (wild trees
        // cleared), 1-3 biome stumps + 1 mossy log near perimeter, vivid
        // gold_tuft & fireweed flowering shrubs.
        "glade" => {
            let stump_n = rng.count([1, 3]) as usize;
            for i in 0..stump_n {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.45, 0.82]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                place_model_in_tile(
                    tile,
                    models,
                    rl.stump,
                    pk.seed as u64 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.95, 1.45])),
                    solid,
                );
            }
            // 1 mossy fallen log resting along the sunny perimeter.
            let la = rng.range([0.0, TAU]);
            let lc = [
                pk.at[0] + r * 0.68 * la.cos(),
                pk.at[1] + r * 0.68 * la.sin(),
            ];
            let tang = la + PI * 0.5;
            place_log_between(
                tile,
                c,
                models,
                "mossy_oak_log",
                pk.seed as u64 + 20,
                [lc[0] - tang.cos() * 2.4, lc[1] - tang.sin() * 2.4],
                [lc[0] + tang.cos() * 2.4, lc[1] + tang.sin() * 2.4],
                rng.range([0.9, 1.15]),
                false,
            );
            // Vivid gold_tuft & fireweed wildflower patches across the sunlit glade.
            let flower_n = ((r * 1.1) as usize).clamp(14, 28);
            for i in 0..flower_n {
                let a = i as f32 * 2.399_96 + rng.range([-0.3, 0.3]);
                let d = r * rng.range([0.10, 0.88]).sqrt();
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let set = if i % 3 == 0 {
                    &hab.fireweed
                } else {
                    &hab.gold_tuft
                };
                let lod = set[(pk.seed as usize + i) % set.len()];
                let sc = rng.range([0.38, 0.72]);
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(sc);
                place_if_in_tile(tile, lod, place, None, false);
            }
        }

        // 14. WALL_STUB: Either a drystone sheep-fold corner (field_walls WallSet)
        // or a pre-baked weathered Concord ashlar wall-stub LOD + Concord block &
        // column drum rubble + nettle/fern/shrub weeds along the base.
        "wall_stub" => {
            let use_sheep_fold = field_walls.is_some()
                && (pk.region == "suncoast_downs"
                    || pk.region == "brambleford_vale"
                    || pk.seed % 3 == 0);
            if use_sheep_fold {
                if let Some((walls, size)) = field_walls {
                    let len1 = rng.range([5.5, 8.0]);
                    let len2 = rng.range([4.2, 6.5]);
                    let tall = rng.range([1.15, 1.55]);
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
                            scale: [len / size.x, tall / size.y, 1.05],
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
                let place = Place::new(pk.at[0], c.height(pk.at[0], pk.at[1]), pk.at[1])
                    .with_yaw_deg(pk.yaw_deg);
                place_baked_structure(tile, stub, place, solid);
                // Fallen Concord column drum or base beside the wall stub.
                if rng.chance(0.65) {
                    let cp = pk.to_world(rng.range([1.8, 3.6]), rng.range([1.4, 2.8]));
                    let lod = if rng.chance(0.45) {
                        hab.concord_column_base
                    } else {
                        hab.concord_column_drum
                    };
                    let sc = rng.range([0.75, 1.05]);
                    let roll = if lod == hab.concord_column_drum {
                        84.0
                    } else {
                        0.0
                    };
                    let cplace = Place::new(
                        cp[0],
                        c.height(cp[0], cp[1]) + if roll > 45.0 { 0.32 * sc } else { -0.08 },
                        cp[1],
                    )
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_roll_deg(roll)
                    .with_scale(sc);
                    place_if_in_tile(tile, lod, cplace, None, false);
                }
            }
            // Fallen cut-stone rubble blocks along the foot.
            for i in 0..rng.count([4, 7]) as usize {
                let p = pk.to_world(rng.range([-4.2, 4.2]), rng.range([-3.2, 3.2]));
                let sc = rng.range([0.45, 0.95]);
                let lod = hab.concord_block_rock[(pk.seed as usize + i) % hab.concord_block_rock.len()];
                let place = Place::new(p[0], c.height(p[0], p[1]) - 0.18 * sc, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sc * 1.1, sc * 0.65, sc));
                place_if_in_tile(tile, lod, place, None, false);
            }
            // Nettles, ferns, and wild shrubs crowding the wall base.
            for i in 0..10 {
                let p = pk.to_world(rng.range([-4.5, 4.5]), rng.range([-3.0, 3.0]));
                let kind = if i % 3 == 0 { rl.shrub } else { "fern" };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 60 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.06, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.7, 1.25])),
                    false,
                );
            }
        }

        // 15. BARROW: Grassed mound + pre-baked weathered rubble trilithon
        // doorway LOD flush into the mound flank + ring of 4-7 weathered
        // standing-stone monoliths (some leaning/fallen) + 0-2 cypress in Downs/Vale.
        "barrow" => {
            let door = hab.barrow_doors[pk.seed as usize % hab.barrow_doors.len()];
            let dp = pk.to_world(0.0, r * 0.54);
            let dy = c.height(dp[0], dp[1]) - 0.30;
            let door_place = Place::new(dp[0], dy, dp[1]).with_yaw_deg(pk.yaw_deg);
            place_baked_structure(tile, door, door_place, solid);

            // Ring of 4-7 weathered grey standing stones (chunky slab/block
            // monoliths 2.1-3.4 m tall, some leaning or fallen), leaving an
            // approach gap in front of the doorway (+Z).
            let stone_n = rng.count([4, 7]) as usize;
            let monolith_tint = rgb(230, 234, 228);
            for i in 0..stone_n {
                let frac = (i as f32 + 0.5) / stone_n as f32;
                let ang = 0.62 + frac * (TAU - 1.24);
                let d = r * rng.range([1.02, 1.26]);
                let p = pk.to_world(d * ang.sin(), d * ang.cos());
                let fallen = i == stone_n - 1 && rng.chance(0.45);
                let sc = rng.range([0.78, 1.18]);
                let shape = if i % 2 == 0 { "block" } else { "slab" };
                let (pitch, roll, stretch, sink) = if fallen {
                    (
                        0.0,
                        84.0,
                        Vec3::new(sc * 0.95, sc * 2.55, sc * 0.65),
                        -0.14,
                    )
                } else {
                    (
                        rng.range([-7.0, 7.0]),
                        rng.range([-9.0, 9.0]),
                        Vec3::new(sc * 1.05, sc * 2.85, sc * 0.68),
                        0.28,
                    )
                };
                let place = Place::new(p[0], c.height(p[0], p[1]) - stretch.y * sink, p[1])
                    .with_yaw_deg(pk.yaw_deg + ang.to_degrees())
                    .with_pitch_deg(pitch)
                    .with_roll_deg(roll)
                    .with_stretch(stretch)
                    .with_tint(monolith_tint);
                place_model_in_tile(
                    tile,
                    models,
                    shape,
                    pk.seed as u64 + 10 + i as u64,
                    place,
                    solid && !fallen,
                );
            }
            // 0-2 sentinel cypresses at perimeter in Downs / Vale.
            if pk.region == "suncoast_downs" || pk.region == "brambleford_vale" {
                for i in 0..rng.count([0, 2]) as usize {
                    let ang = rng.range([1.4, TAU - 1.4]);
                    let d = r * rng.range([1.25, 1.48]);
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

        // 16. CAIRN: prop_stone_cairn.glb + prop_rag_stake.glb + prop_bone_pile.glb
        // + 3-6 scattered base stones.
        "cairn" => {
            let sc = rng.range([1.35, 1.85]);
            let cy = c.height(pk.at[0], pk.at[1]) - 0.06;
            let cplace = Place::new(pk.at[0], cy, pk.at[1])
                .with_yaw_deg(pk.yaw_deg)
                .with_scale(sc);
            let csolid = solid.then(|| {
                Solid::post(Vec3::new(pk.at[0], cy, pk.at[1]), 0.45 * sc, 1.0 * sc)
            });
            place_if_in_tile(tile, hab.stone_cairn, cplace, csolid, solid);

            // Rag-tied marker stake beside the stacked stones.
            let sp = pk.to_world(rng.range([0.75, 1.35]), rng.range([-0.5, 0.5]));
            let sy = c.height(sp[0], sp[1]) - 0.06;
            let stake_sc = rng.range([0.95, 1.25]);
            let splace = Place::new(sp[0], sy, sp[1])
                .with_yaw_deg(pk.yaw_deg + rng.range([-25.0, 25.0]))
                .with_scale(stake_sc);
            let ssolid = solid.then(|| Solid::post(Vec3::new(sp[0], sy, sp[1]), 0.14, 1.7 * stake_sc));
            place_if_in_tile(tile, hab.rag_stake, splace, ssolid, solid);

            // Bleached bones at the foot of the cairn.
            let bp = pk.to_world(rng.range([-1.3, -0.65]), rng.range([0.45, 1.15]));
            let bplace = Place::new(bp[0], c.height(bp[0], bp[1]) - 0.03, bp[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.95, 1.35]));
            place_if_in_tile(tile, hab.bone_pile, bplace, None, false);

            // 3-6 scattered base stones around the cairn.
            for i in 0..rng.count([3, 6]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = rng.range([1.1, r * 0.72]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let rsc = rng.range([0.42, 0.88]);
                place_rock_in_tile(
                    tile,
                    models,
                    &rl,
                    if i % 2 == 0 { "boulder" } else { "slab" },
                    pk.seed as u64 + 10 + i as u64,
                    p[0],
                    p[1],
                    c.height(p[0], p[1]),
                    rng.range([0.0, 360.0]),
                    0.0,
                    0.0,
                    Vec3::new(rsc, rsc * 0.58, rsc),
                    0.30,
                    false,
                );
            }
        }

        // 17. ACACIA_ISLAND: 3-8 acacias clustered for shade + prop_termite_mound.glb
        // on a red-dust patch + 1-2 rust_shrub/dry_shrub + low sandstone boulders.
        "acacia_island" => {
            let tree_n = (3 + ((r - 14.0).max(0.0) * 0.32) as usize).clamp(3, 8);
            for i in 0..tree_n {
                let a = i as f32 * 2.399_96 + rng.range([-0.3, 0.3]);
                let d = r * (0.18 + 0.56 * ((i as f32 + 0.5) / tree_n as f32).sqrt());
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                place_model_in_tile(
                    tile,
                    models,
                    "acacia",
                    pk.seed as u64 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.12, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.85, 1.32])),
                    solid,
                );
            }
            // Termite mound at local (1.8, 1.0) matching the painted red-dust patch.
            let tp = pk.to_world(1.8, 1.0);
            let ty = c.height(tp[0], tp[1]) - 0.08;
            let tsc = rng.range([0.95, 1.35]);
            let tplace = Place::new(tp[0], ty, tp[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(tsc);
            let tsolid = solid.then(|| {
                Solid::post(Vec3::new(tp[0], ty, tp[1]), 0.85 * tsc, 2.0 * tsc)
            });
            place_if_in_tile(tile, hab.termite_mound, tplace, tsolid, solid);

            // 1-2 rust/dry shrubs + 2-4 low sandstone boulders.
            for i in 0..rng.count([2, 3]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.35, 0.85]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let kind = if i % 2 == 0 { "rust_shrub" } else { "dry_shrub" };
                place_model_in_tile(
                    tile,
                    models,
                    kind,
                    pk.seed as u64 + 30 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.08, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_scale(rng.range([0.75, 1.3])),
                    false,
                );
            }
            for i in 0..rng.count([2, 4]) as usize {
                let a = rng.range([0.0, TAU]);
                let d = r * rng.range([0.3, 0.88]);
                let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
                let bsc = rng.range([0.65, 1.3]);
                place_model_in_tile(
                    tile,
                    models,
                    "sand_boulder",
                    pk.seed as u64 + 50 + i as u64,
                    Place::new(p[0], c.height(p[0], p[1]) - 0.26 * bsc, p[1])
                        .with_yaw_deg(rng.range([0.0, 360.0]))
                        .with_stretch(Vec3::new(bsc * 1.1, bsc * 0.65, bsc)),
                    solid,
                );
            }
        }

        _ => {}
    }

    // 18. DEN OVERLAY: Whenever `pk.den == true`, tuck `prop_den_mouth.glb`
    // naturally into the pocket's shelter facing outward + `prop_bone_pile.glb`
    // outside the mouth.
    if let Some((dp, dyaw)) = pk.den_anchor() {
        let sc = rng.range([0.92, 1.18]);
        let dy = c.height(dp[0], dp[1]) - 0.08;
        let place = Place::new(dp[0], dy, dp[1])
            .with_yaw_deg(dyaw)
            .with_scale(sc);
        // Keep the front opening unobstructed while making the mounded back solid.
        let (sn, cs) = dyaw.to_radians().sin_cos();
        let dsolid = solid.then(|| {
            Solid::post(
                Vec3::new(dp[0] - sn * 0.55 * sc, dy, dp[1] - cs * 0.55 * sc),
                0.78 * sc,
                1.05 * sc,
            )
        });
        place_if_in_tile(tile, hab.den_mouth, place, dsolid, solid);

        // Gnawed bones scattered just outside the den apron.
        let bx = dp[0] + sn * (1.45 * sc) + cs * rng.range([-0.7, 0.7]);
        let bz = dp[1] + cs * (1.45 * sc) - sn * rng.range([-0.7, 0.7]);
        let bplace = Place::new(bx, c.height(bx, bz) - 0.03, bz)
            .with_yaw_deg(dyaw + rng.range([-50.0, 50.0]))
            .with_scale(rng.range([0.9, 1.3]));
        place_if_in_tile(tile, hab.bone_pile, bplace, None, false);
    }
}
