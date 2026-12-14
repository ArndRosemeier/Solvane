//! Data-driven micro-recipes (`pockets`), causal frontier spillover vignettes,
//! diegetic road wayfinding (signposts & Concord milestones), local atmosphere
//! blending, positional audio registration, and inspectable lore clues in Engine.
//!
//! Pure layout, terrain shaping, and water surface levels live in
//! [`solvane_areas::pockets`]. Heavy asset work (loading all 18 QA-green
//! `AssetGenerator` `.glb` props, generating Engine rock & vegetation LODs, and
//! preparing Concord ashlar masonry) happens strictly on a background thread in
//! [`PocketAssets::prepare`] (invoked by [`crate::land::LandLoader`]), keeping
//! the main gameplay thread hitch-free.

use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use engine::egui::{pos2, vec2, Align2, Rect};
use engine::glam::Mat4;
use engine::mesh::AlbedoMap;
use engine::particles::{ParticleBlend, ParticleShape, ParticleSilhouette, SizeOverLife};
use engine::prelude::*;
use solvane_areas::noise::Rng;
use solvane_areas::pockets::{
    Milestone, PlannedPocket, PocketAir, PocketKind, PocketPlan, Signpost,
};

use crate::land::Looks;
use crate::look::Air;
use crate::nav::WalkMap;
use crate::world_map::MapPlace;

/// Max distance (m) from the camera at which levitating pocket pieces animate.
const ANIMATE_REACH_M: f32 = 150.0;
/// Reach (m) within which a player can inspect a pocket anchor, signpost, or milestone.
const INSPECT_REACH_M: f32 = 4.6;
/// Distance (m) past which an open inspection note closes automatically.
const INSPECT_CLOSE_M: f32 = 7.0;
/// Draw distance (m) for `.glb` pocket props & wayfinding fixtures.
const PROP_SEEN_M: f32 = 240.0;

/// Directory holding Solvane's static `.glb` props (`game/assets/props`).
pub fn props_dir() -> PathBuf {
    crate::game_root().join("assets/props")
}

/// All 40 QA-green `AssetGenerator` `.glb` props used by Veridia pockets,
/// frontier spillover vignettes, and road wayfinding (paths relative to
/// `game/assets/props`; reuses `gnoll/palisade.glb` & `gnoll/totem.glb` directly).
pub const POCKET_PROP_FILES: &[(&str, &str)] = &[
    ("road_signpost", "pockets/prop_road_signpost.glb"),
    ("concord_milestone", "pockets/prop_concord_milestone.glb"),
    ("waypost_lantern", "pockets/prop_waypost_lantern.glb"),
    (
        "timber_warning_post",
        "pockets/prop_timber_warning_post.glb",
    ),
    ("plank_footbridge", "pockets/prop_plank_footbridge.glb"),
    (
        "concord_column_base",
        "pockets/prop_concord_column_base.glb",
    ),
    (
        "concord_column_drum",
        "pockets/prop_concord_column_drum.glb",
    ),
    ("stone_cairn", "pockets/prop_stone_cairn.glb"),
    ("shelf_fungi", "pockets/prop_shelf_fungi.glb"),
    ("cart", "pockets/prop_forester_cart.glb"),
    ("star_glass_cluster", "pockets/prop_star_glass_cluster.glb"),
    ("crown_shard_prop", "pockets/prop_crown_shard.glb"),
    ("barrel", "pockets/prop_barrel.glb"),
    ("crate_prop", "pockets/prop_crate.glb"),
    ("bone_pile", "pockets/prop_bone_pile.glb"),
    ("crypt_lantern", "pockets/prop_crypt_lantern.glb"),
    ("fireweed_drift", "pockets/plant_fireweed_drift.glb"),
    ("charred_log_split", "pockets/prop_charred_log_split.glb"),
    ("travertine_rim", "pockets/prop_travertine_rim.glb"),
    ("spider_web_span", "pockets/prop_spider_web_span.glb"),
    ("spider_web_funnel", "pockets/prop_spider_web_funnel.glb"),
    ("spider_cocoon", "pockets/prop_spider_cocoon.glb"),
    ("roost_nest", "pockets/prop_roost_nest.glb"),
    ("drake_nest", "pockets/prop_drake_nest.glb"),
    (
        "aqueduct_drain_mouth",
        "pockets/prop_aqueduct_drain_mouth.glb",
    ),
    ("stone_cliff_stairs", "pockets/prop_stone_cliff_stairs.glb"),
    ("broken_ferry_punt", "pockets/prop_broken_ferry_punt.glb"),
    ("ferry_pier_ruin", "pockets/prop_ferry_pier_ruin.glb"),
    ("goblin_scrap_pile", "pockets/prop_goblin_scrap_pile.glb"),
    (
        "highland_shrine_altar",
        "pockets/prop_highland_shrine_altar.glb",
    ),
    ("contested_pillar", "pockets/prop_contested_pillar.glb"),
    ("campfire_ring", "pockets/prop_campfire_ring.glb"),
    ("camp_banner", "pockets/prop_camp_banner.glb"),
    ("tent_canvas", "pockets/prop_tent_canvas.glb"),
    ("rag_stake", "pockets/prop_rag_stake.glb"),
    ("den_mouth", "pockets/prop_den_mouth.glb"),
    ("termite_mound", "pockets/prop_termite_mound.glb"),
    ("meadow_wildflowers", "pockets/plant_meadow_wildflowers.glb"),
    ("gnoll_palisade", "gnoll/palisade.glb"),
    ("gnoll_totem", "gnoll/totem.glb"),
];

/// Smoky amethyst glass for the Star-Glass Thicket shards: a dark, see-through
/// body, a silver Fresnel rim and sharp sun glints. A bright body (the first
/// version) read as opaque white plastic in the calibration shots.
const STAR_GLASS_WGSL: &str = r#"fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let n = normalize(m.normal);
    let v = normalize(m.view_dir);
    let ndv = clamp(abs(dot(n, v)), 0.0, 1.0);
    let fresnel = pow(1.0 - ndv, 4.0);
    // Smoky glass: a dark, see-through violet-grey body that lets the ground
    // show through, a silver rim where the faces turn away, and small sharp
    // glints. Bright bodies read as white plastic, not glass.
    let body = mix(vec3<f32>(0.20, 0.15, 0.30), base.color.rgb * vec3<f32>(0.62, 0.52, 0.82), 0.4);
    let rim = vec3<f32>(0.78, 0.82, 0.92);
    o.color = vec4<f32>(mix(body, rim, fresnel * 0.6), 0.46 + fresnel * 0.42);
    o.roughness = 0.04;
    o.metallic = 0.0;
    let sun = normalize(vec3<f32>(-0.56, 0.58, 0.59));
    let h = normalize(sun + v);
    let ndh = clamp(abs(dot(n, h)), 0.0, 1.0);
    let glint = pow(ndh, 120.0) * 4.0;
    o.emission = vec3<f32>(1.0, 0.97, 0.92) * glint + vec3<f32>(0.10, 0.08, 0.16) * fresnel;
    return o;
}
"#;

/// Any pocket `.glb` prop file missing under `game_root/assets/props`.
pub fn missing_files(game_root: &Path) -> Vec<PathBuf> {
    let dir = game_root.join("assets/props");
    POCKET_PROP_FILES
        .iter()
        .map(|(_, rel)| dir.join(rel))
        .filter(|p| !p.is_file())
        .collect()
}

/// Prepared LOD chain ready for `World::spawn_lod_prepared` without main-thread work.
#[derive(Clone)]
struct PreparedLod {
    levels: Vec<(PreparedMesh, f32)>,
    /// Measured span along `+X` (used for aligning Engine `log_model`s between two endpoints).
    length_x: f32,
    /// Measured trunk radius (m) for flush attachment of bark-mounted props (`prop_shelf_fungi`).
    trunk_radius: f32,
}

fn prepare_rock_lod(r: RockModel, scale_hint: f32) -> PreparedLod {
    let k = scale_hint.max(0.1);
    PreparedLod {
        levels: vec![
            (r.near.prepare(), 35.0 * k),
            (r.mid.prepare(), 110.0 * k),
            (r.far.prepare(), 420.0 * k),
        ],
        length_x: r.foot * 2.0,
        trunk_radius: r.foot,
    }
}

fn prepare_tree_lod(t: TreeModel, near_m: f32, mid_m: f32, far_m: f32) -> PreparedLod {
    let length_x = t
        .near
        .bounds()
        .map_or(4.2, |(mn, mx)| (mx.x - mn.x).max(0.5));
    let trunk_radius = t.trunk_radius.max(0.18);
    PreparedLod {
        levels: vec![
            (t.near.prepare(), near_m),
            (t.mid.prepare(), mid_m),
            (t.far.prepare(), far_m),
        ],
        length_x,
        trunk_radius,
    }
}

fn apply_rock_growth(r: &mut RockModel, g: Growth) -> EngineResult<()> {
    r.near.set_growth(g)?;
    r.mid.set_growth(g)?;
    r.far.set_growth(g)?;
    Ok(())
}

fn apply_rock_layer(
    r: &mut RockModel,
    layer: &TextureLayer,
    tile_m: f32,
    roughness: f32,
) -> EngineResult<()> {
    let sm = SurfaceMaterial {
        roughness,
        ..SurfaceMaterial::DEFAULT
    };
    for m in [&mut r.near, &mut r.mid, &mut r.far] {
        // Clear rock_model_with's dark grey vertex color so authored PBR sets like
        // granite, travertine, and Concord limestone render at true brightness.
        m.paint_all(rgb(255, 255, 255));
        layer.apply_scaled(m, tile_m)?;
        m.set_surface_material(sm);
    }
    Ok(())
}

/// Remap a dead bare-branch desert snag (`tree_model_decayed` with `sparse: 1.0`)
/// into sun-bleached smoky-silver weathered wood with subtle vitreous specular glint
/// (NO leafy puffballs, NO lavender paint).
fn apply_sun_bleached_glass_bark(t: &mut TreeModel) -> EngineResult<()> {
    let orm = AlbedoMap {
        width: 2,
        height: 2,
        // R=255 (AO 1.0), G=68 (roughness ~0.27 -> weathered smoky-silver sheen), B=58
        rgba: [255u8, 68, 58, 255].repeat(4).into(),
    };
    for m in [&mut t.near, &mut t.mid, &mut t.far] {
        if let Some(src) = m.albedo() {
            let mut rgba = Vec::with_capacity(src.rgba.len());
            for px in src.rgba.chunks_exact(4) {
                let lum = 0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32;
                let v = (lum * 0.78 + 86.0).clamp(48.0, 224.0);
                rgba.push((v * 0.99).min(255.0) as u8);
                rgba.push((v * 0.98).min(255.0) as u8);
                rgba.push((v * 1.03).min(255.0) as u8);
                rgba.push(px[3]);
            }
            m.set_albedo_map(AlbedoMap {
                width: src.width,
                height: src.height,
                rgba: rgba.into(),
            })?;
        }
        let mut maps = m.material_maps().cloned().unwrap_or_default();
        maps.orm = Some(orm.clone());
        m.set_material_maps(maps)?;
    }
    Ok(())
}

/// Load a multi-material `.glb` prop with `Model::load_scene_with`, preserving
/// every material's baked PBR maps (albedo, normal, ORM, emissive) and BLEND alpha.
pub(crate) fn load_scene_prop(
    path: &Path,
    props_root: &Path,
    key: &str,
) -> EngineResult<Vec<PreparedMesh>> {
    Ok(scene_prop_meshes(path, props_root, key)?
        .into_iter()
        .map(|m| m.prepare())
        .collect())
}

/// A prop's parts as meshes, with the loader's material fixes below (the
/// monuments place them with their masonry).
pub(crate) fn scene_prop_meshes(
    path: &Path,
    props_root: &Path,
    key: &str,
) -> EngineResult<Vec<Mesh>> {
    let scene = crate::material_assets::scene(path, props_root)?;
    let mut out = Vec::with_capacity(scene.parts.len());
    for (pi, mut mesh) in scene.parts.into_iter().enumerate() {
        // Engine's glTF loader classifies any material whose name contains "crown"
        // as tree-crown `SurfaceMaterial::FOLIAGE`; override crystal props explicitly
        // with crisp mineral PBR so `prop_crown_shard.glb` renders solid & faceted!
        if key == "crown_shard_prop" {
            mesh.set_surface_material(SurfaceMaterial {
                roughness: 0.22,
                metallic: 0.18,
                emission: 0.0,
                ..SurfaceMaterial::DEFAULT
            });
        } else if mesh.albedo().is_some()
            && mesh.surface_material().profile == SurfaceMaterial::WOOD.profile
        {
            // Engine's loader turns any material named "*bark*", "*wood*" or
            // "*trunk*" into its procedural WOOD grain, which washes a baked
            // AssetGenerator bark (charred logs, the fallen giant) out to pale
            // tan. Baked maps already carry the grain: keep the plain surface.
            let baked = mesh.surface_material();
            mesh.set_surface_material(SurfaceMaterial {
                roughness: baked.roughness.max(0.8),
                ..SurfaceMaterial::DEFAULT
            });
        } else if key == "star_glass_cluster" && pi > 0 {
            mesh.set_surface_material(SurfaceMaterial {
                roughness: 0.05,
                metallic: 0.15,
                emission: 0.0,
                ..SurfaceMaterial::DEFAULT
            });
        }
        out.push(mesh);
    }
    Ok(out)
}

/// All pocket `.glb` props, Engine rock/vegetation LODs, and Concord masonry
/// prepared off the main thread during loading (mirroring `land::generate_models`
/// and `dungeon::DungeonProps`).
pub struct PocketAssets {
    props: BTreeMap<&'static str, Vec<PreparedMesh>>,
    granite_boulder: Vec<PreparedLod>,
    granite_slab: Vec<PreparedLod>,
    granite_block: Vec<PreparedLod>,
    mossy_boulder: Vec<PreparedLod>,
    travertine_slab: Vec<PreparedLod>,
    travertine_boulder: Vec<PreparedLod>,
    concord_block_rock: Vec<PreparedLod>,
    crown_fragment: Vec<PreparedMesh>,
    pine_log: Vec<PreparedLod>,
    pine_stump: Vec<PreparedLod>,
    charred_snag: Vec<PreparedLod>,
    scorched_edge_tree: Vec<PreparedLod>,
    charred_log: Vec<PreparedLod>,
    charred_stump: Vec<PreparedLod>,
    rot_snag: Vec<PreparedLod>,
    dark_canopy_tree: Vec<PreparedLod>,
    mossy_log: Vec<PreparedLod>,
    mossy_stump: Vec<PreparedLod>,
    star_glass_snag: Vec<PreparedLod>,
    fern: Vec<PreparedLod>,
    reed: Vec<PreparedLod>,
    sheared_ring_terrace_ashlar: PreparedMesh,
    sheared_ring_terrace_blocks: PreparedMesh,
    sheared_ring_terrace_flags: PreparedMesh,
    sheared_ring_terrace_ledge: Vec<(PreparedMesh, f32)>,
}

impl PocketAssets {
    /// Load every `.glb` prop and build all Engine procedural rock, vegetation,
    /// and Concord masonry meshes on the calling (background) thread.
    pub fn prepare(textures_dir: &Path, props_root: &Path) -> EngineResult<Self> {
        let looks = Looks::load(textures_dir)?;
        Self::prepare_with_looks(&looks, textures_dir, props_root)
    }

    /// Same as [`Self::prepare`], reusing an already-loaded [`Looks`] bundle so
    /// Solvane does not decode the masonry/flagstone texture sets twice.
    pub fn prepare_with_looks(
        looks: &Looks,
        textures_dir: &Path,
        props_root: &Path,
    ) -> EngineResult<Self> {
        // 1. Load & prepare all 26 QA-green AssetGenerator .glb props with full
        //    multi-material PBR & BLEND translucency (`Model::load_scene_with`).
        let mut props = BTreeMap::new();
        for &(key, rel) in POCKET_PROP_FILES {
            let parts = load_scene_prop(&props_root.join(rel), props_root, key)?;
            props.insert(key, parts);
        }

        // 2. Load texture layers for jointed granite, travertine ledges, & Concord masonry.
        let granite_layer = crate::material_assets::layer(textures_dir.join("granite"), 2.2)?;
        let travertine_layer = crate::material_assets::layer(textures_dir.join("travertine"), 2.0)?;
        let concord_face_layer =
            crate::material_assets::layer(textures_dir.join("concord_face"), 1.4)?;

        // 3. Engine procedural rock families (angular jointed granite blocks/slabs,
        //    muted Fen-style mossy granite, organic travertine lips, Concord stone).
        let granite_boulder = build_all(&[601u32, 602], |&s| {
            rock_model_with(RockShape::Boulder, s, Some(NaturalLayer::RockFace))
        })?
        .into_iter()
        .map(|r| prepare_rock_lod(r, 1.4))
        .collect();

        let mut granite_slab_raw = build_all(&[611u32, 612, 613], |&s| {
            rock_model_with(RockShape::Slab, s, None)
        })?;
        for r in &mut granite_slab_raw {
            apply_rock_layer(r, &granite_layer, 2.2, 0.86)?;
        }
        let granite_slab = granite_slab_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.4))
            .collect();

        let mut granite_block_raw = build_all(&[621u32, 622, 623], |&s| {
            rock_model_with(RockShape::Block, s, None)
        })?;
        for r in &mut granite_block_raw {
            apply_rock_layer(r, &granite_layer, 2.0, 0.86)?;
        }
        let granite_block = granite_block_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.3))
            .collect();

        // Pale-Rot Hollow mossy rocks: angular weathered granite Blocks & Slabs with
        // restrained muted Fen-style moss/lichen (never bright neon-green potato blobs).
        let mut mossy_raw =
            build_all(&[(631u32, true), (632, false), (633, true)], |&(s, blk)| {
                rock_model_with(
                    if blk {
                        RockShape::Block
                    } else {
                        RockShape::Slab
                    },
                    s,
                    None,
                )
            })?;
        for r in &mut mossy_raw {
            apply_rock_layer(r, &granite_layer, 2.0, 0.88)?;
            apply_rock_growth(
                r,
                Growth {
                    moss: 0.24,
                    lichen: 0.55,
                    stains: 0.58,
                },
            )?;
        }
        let mossy_boulder = mossy_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.3))
            .collect();

        let mut trav_slabs_raw = build_all(&[641u32, 642, 643], |&s| {
            rock_model_with(RockShape::Slab, s, None)
        })?;
        for r in &mut trav_slabs_raw {
            apply_rock_layer(r, &travertine_layer, 2.0, 0.62)?;
            apply_rock_growth(
                r,
                Growth {
                    moss: 0.0,
                    lichen: 0.06,
                    stains: 0.14,
                },
            )?;
        }
        let travertine_slab = trav_slabs_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.5))
            .collect();

        let mut trav_boulders_raw = build_all(&[651u32, 652, 653], |&s| {
            rock_model_with(RockShape::Boulder, s, None)
        })?;
        for r in &mut trav_boulders_raw {
            apply_rock_layer(r, &travertine_layer, 1.8, 0.64)?;
            apply_rock_growth(
                r,
                Growth {
                    moss: 0.0,
                    lichen: 0.05,
                    stains: 0.12,
                },
            )?;
        }
        let travertine_boulder = trav_boulders_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.3))
            .collect();

        let mut concord_rocks_raw = build_all(&[661u32, 662], |&s| {
            rock_model_with(RockShape::Block, s, None)
        })?;
        for r in &mut concord_rocks_raw {
            apply_rock_layer(r, &concord_face_layer, 1.4, 0.84)?;
            apply_rock_growth(
                r,
                Growth {
                    moss: 0.0,
                    lichen: 0.12,
                    stains: 0.16,
                },
            )?;
        }
        let concord_block_rock = concord_rocks_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.1))
            .collect();

        // Orbiting angular jointed basalt/granite stone fragments around the Crown-Scar shard.
        let mut frags_raw = build_all(&[681u32, 682, 683], |&s| {
            rock_model_with(RockShape::Block, s, None)
        })?;
        let mut crown_fragment = Vec::with_capacity(frags_raw.len());
        for r in &mut frags_raw {
            apply_rock_layer(r, &granite_layer, 1.6, 0.82)?;
            crown_fragment.push(r.near.clone().prepare());
        }

        // 4. Engine procedural vegetation & decayed/charred deadwood families.
        let pine_log = build_all(&[20u32, 21], |&k| log_model(TreeSpecies::Pine, k))?
            .into_iter()
            .map(|t| prepare_tree_lod(t, 45.0, 120.0, 320.0))
            .collect();

        let pine_stump = build_all(&[20u32, 21], |&k| stump_model(TreeSpecies::Pine, k))?
            .into_iter()
            .map(|t| prepare_tree_lod(t, 40.0, 100.0, 260.0))
            .collect();

        // Cinder Swath: Engine 0.294 full-black alligator-charred standing snags
        // (`char_m >= 2.5` selects `CHAR_BARK_STRIP = 14`), plus scorched-crown
        // perimeter pines bridging the burn swath cleanly into the green forest.
        let charred_snag = build_all(
            &[
                (TreeSpecies::Ponderosa, 10u32, 6.2f32),
                (TreeSpecies::Pine, 14, 5.4),
                (TreeSpecies::Oak, 17, 6.8),
                (TreeSpecies::Ponderosa, 23, 4.8),
                (TreeSpecies::Pine, 29, 7.5),
                (TreeSpecies::Birch, 33, 4.5),
            ],
            |&(sp, v, char_m)| {
                let decay = Decay {
                    moss: 0.0,
                    lichen: 0.04,
                    char_m,
                    ..Decay::dead()
                };
                tree_model_decayed(sp, v, &decay)
            },
        )?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 60.0, 150.0, 420.0))
        .collect();

        let scorched_edge_tree = build_all(
            &[
                (TreeSpecies::Pine, 41u32, 4.2f32),
                (TreeSpecies::Ponderosa, 43, 5.2),
                (TreeSpecies::Pine, 47, 3.8),
            ],
            |&(sp, v, char_m)| {
                let decay = Decay {
                    char_m,
                    sickly: 0.80,
                    sparse: 0.55,
                    moss: 0.0,
                    lichen: 0.10,
                    ..Decay::default()
                };
                tree_model_decayed(sp, v, &decay)
            },
        )?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 60.0, 150.0, 420.0))
        .collect();

        let charred_log = build_all(&[(0u32, 4.2f32), (1, 5.4), (2, 3.8)], |&(k, cm)| {
            deadwood_model_charred(TreeSpecies::Pine, k + 4, true, cm, 0.05)
        })?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 45.0, 120.0, 320.0))
        .collect();

        let charred_stump = build_all(&[(0u32, 4.2f32), (1, 5.6)], |&(k, cm)| {
            deadwood_model_charred(TreeSpecies::Pine, k + 4, false, cm, 0.04)
        })?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 40.0, 100.0, 260.0))
        .collect();

        // Pale-Rot Hollow: Engine 0.294 realistic hand-wide oak bark + weathered
        // grey-olive moss beards on lower limbs, plus tall dark-canopy living
        // pines/oaks forming a shaded forest wall around the hollow.
        let rot_snag = build_all(
            &[
                (TreeSpecies::Oak, 22u32, 0.62f32),
                (TreeSpecies::Oak, 35, 0.55),
                (TreeSpecies::Oak, 29, 0.70),
                (TreeSpecies::Birch, 31, 0.40),
            ],
            |&(sp, v, moss)| {
                let decay = Decay {
                    moss,
                    lichen: 1.0,
                    ..Decay::dead()
                };
                tree_model_decayed(sp, v, &decay)
            },
        )?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 60.0, 150.0, 420.0))
        .collect();

        let dark_canopy_tree = build_all(
            &[
                (TreeSpecies::Pine, 61u32),
                (TreeSpecies::Ponderosa, 63),
                (TreeSpecies::Oak, 65),
                (TreeSpecies::Pine, 67),
            ],
            // Old wood: the oaks of the ring carry moss beards and lichen too, so the
            // hollow reads hung and damp (the paint-over), not a clean park edge.
            |&(sp, v)| {
                if sp == TreeSpecies::Oak {
                    let decay = Decay {
                        moss: 0.6,
                        lichen: 0.7,
                        sparse: 0.15,
                        ..Decay::default()
                    };
                    tree_model_decayed(sp, v, &decay)
                } else {
                    tree_model(sp, v)
                }
            },
        )?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 65.0, 160.0, 460.0))
        .collect();

        let mossy_log = build_all(
            &[(TreeSpecies::Oak, 0u32), (TreeSpecies::Pine, 1)],
            |&(sp, k)| deadwood_model_mossy(sp, k + 2, true, 1.0),
        )?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 45.0, 120.0, 320.0))
        .collect();

        let mossy_stump = build_all(
            &[(TreeSpecies::Oak, 0u32), (TreeSpecies::Pine, 1)],
            |&(sp, k)| deadwood_model_mossy(sp, k + 2, false, 1.0),
        )?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 40.0, 100.0, 260.0))
        .collect();

        // Star-Glass Thicket: thicker gnarled dead `Olive`, `Oak`, and `Acacia`
        // snags (`Decay::dead()`, sun-bleached smoky-silver bark — ZERO puffballs!).
        let mut star_glass_raw = build_all(
            &[
                (TreeSpecies::Olive, 50u32),
                (TreeSpecies::Oak, 52),
                (TreeSpecies::Acacia, 53),
                (TreeSpecies::Olive, 55),
                (TreeSpecies::Oak, 57),
            ],
            |&(sp, v)| {
                let decay = Decay {
                    moss: 0.0,
                    lichen: 0.12,
                    ..Decay::dead()
                };
                tree_model_decayed(sp, v, &decay)
            },
        )?;
        for t in &mut star_glass_raw {
            apply_sun_bleached_glass_bark(t)?;
        }
        let star_glass_snag = star_glass_raw
            .into_iter()
            .map(|t| prepare_tree_lod(t, 60.0, 150.0, 460.0))
            .collect();

        let fern = build_all(&[20u32, 21], |&k| fern_model(k))?
            .into_iter()
            .map(|t| prepare_tree_lod(t, 24.0, 65.0, 130.0))
            .collect();

        let reed = build_all(&[20u32, 21], |&k| reed_model(k))?
            .into_iter()
            .map(|t| prepare_tree_lod(t, 28.0, 75.0, 160.0))
            .collect();

        // 5. Textured Age II Silver Concord masonry for The Sheared Ring terrace
        //    (stepped individual stone seat blocks + raised stone court rings + real
        //    3D `LedgeGrowth` joint grass tufts, overgrown with weathered breaks).
        let (
            sheared_ring_terrace_ashlar,
            sheared_ring_terrace_blocks,
            sheared_ring_terrace_flags,
            sheared_ring_terrace_ledge,
        ) = build_sheared_ring_terrace(looks)?;

        Ok(Self {
            props,
            granite_boulder,
            granite_slab,
            granite_block,
            mossy_boulder,
            travertine_slab,
            travertine_boulder,
            concord_block_rock,
            crown_fragment,
            pine_log,
            pine_stump,
            charred_snag,
            scorched_edge_tree,
            charred_log,
            charred_stump,
            rot_snag,
            dark_canopy_tree,
            mossy_log,
            mossy_stump,
            star_glass_snag,
            fern,
            reed,
            sheared_ring_terrace_ashlar,
            sheared_ring_terrace_blocks,
            sheared_ring_terrace_flags,
            sheared_ring_terrace_ledge,
        })
    }

    /// Clone a background-prepared multi-material `.glb` prop by key (`stone_cairn`,
    /// `bone_pile`, `shelf_fungi`, `concord_column_base`, `concord_column_drum`,
    /// `crate_prop`, `barrel`, `waypost_lantern`, `timber_warning_post`,
    /// `star_glass_cluster`, `crown_shard_prop`, `spider_web_funnel`, ...).
    pub(crate) fn prop_prepared(&self, key: &str) -> Option<Vec<PreparedMesh>> {
        self.props.get(key).cloned()
    }
}

/// One diegetic inspectable clue in the world (pocket anchor, signpost, or milestone).
#[derive(Clone, Debug, PartialEq)]
pub struct Inspectable {
    pub id: String,
    pub at: [f32; 2],
    pub prompt_label: String,
    pub title: String,
    pub subtitle: String,
    pub body: String,
}

/// An animated floating element (orbiting crater stone or bobbing sheared marble drum).
#[derive(Clone, Debug)]
struct Floater {
    entity: EntityId,
    pocket_center: Vec3,
    kind: FloaterKind,
}

#[derive(Clone, Debug)]
enum FloaterKind {
    Orbit {
        orbit_r: f32,
        base_y: f32,
        speed: f32,
        phase: f32,
        bob_amp: f32,
        spin_speed: f32,
        scale: Vec3,
    },
    Bob {
        base_pos: Vec3,
        base_yaw: f32,
        phase: f32,
        bob_amp: f32,
        bob_speed: f32,
        sway_deg: f32,
        scale: f32,
    },
}

/// Pale Crown / Silver Concord anomaly site that subtly resonates on Star-Ash nights.
struct AnomalySite {
    center: Vec3,
    lamp: Option<(LampId, Vec3, Color, f32, f32)>,
    seam_lines: Vec<(engine::fx_lines::FxLineId, Color, f32)>,
    resonance_pos: Vec3,
    resonance_spread: Vec3,
    resonance_emitter: Option<EmitterId>,
    last_boost: f32,
}

/// Batches instanced LOD placements across all pockets and wayfinding fixtures
/// so every shared `.glb` submesh, rock, and vegetation variant is spawned ONCE.
#[derive(Default)]
struct InstanceBatch {
    props: BTreeMap<&'static str, Vec<Place>>,
    lods: BTreeMap<(&'static str, usize), Vec<Place>>,
}

impl InstanceBatch {
    fn prop(&mut self, name: &'static str, place: Place) {
        self.props.entry(name).or_default().push(place);
    }

    fn lod(&mut self, family: &'static str, variant: usize, place: Place) {
        self.lods.entry((family, variant)).or_default().push(place);
    }

    fn flush(self, world: &mut World, assets: &PocketAssets) -> EngineResult<()> {
        let mut star_glass_mat: Option<CustomMaterialId> = None;
        for (name, places) in self.props {
            if places.is_empty() {
                continue;
            }
            let parts = assets.props.get(name).ok_or_else(|| {
                EngineError::InvalidValue(format!("missing pocket prop '{name}'"))
            })?;
            if name == "star_glass_cluster" && parts.len() > 1 {
                // Part 0 is the opaque `alkali_stone` rock base; parts 1.. are the
                // translucent `star_glass` & `star_glass_violet` shards with Fresnel shader.
                let base_id = world.spawn_lod_prepared(vec![(parts[0].clone(), PROP_SEEN_M)])?;
                world.set_lod_places(base_id, &places)?;
                let mat_id = match star_glass_mat {
                    Some(id) => id,
                    None => {
                        let id = world.add_material(
                            CustomMaterial::new("star_glass", STAR_GLASS_WGSL).see_through(),
                        )?;
                        star_glass_mat = Some(id);
                        id
                    }
                };
                for part in &parts[1..] {
                    for &place in &places {
                        let e = world.spawn_prepared(part.clone());
                        world.set_place(e, place)?;
                        world.set_custom_material(e, mat_id)?;
                    }
                }
            } else {
                for part in parts {
                    let id = world.spawn_lod_prepared(vec![(part.clone(), PROP_SEEN_M)])?;
                    world.set_lod_places(id, &places)?;
                }
            }
        }
        for ((family, variant), places) in self.lods {
            if places.is_empty() {
                continue;
            }
            let set: &[PreparedLod] = match family {
                "granite_boulder" => &assets.granite_boulder,
                "granite_slab" => &assets.granite_slab,
                "granite_block" => &assets.granite_block,
                "mossy_boulder" => &assets.mossy_boulder,
                "travertine_slab" => &assets.travertine_slab,
                "travertine_boulder" => &assets.travertine_boulder,
                "concord_block_rock" => &assets.concord_block_rock,
                "pine_log" => &assets.pine_log,
                "pine_stump" => &assets.pine_stump,
                "charred_snag" => &assets.charred_snag,
                "scorched_edge_tree" => &assets.scorched_edge_tree,
                "charred_log" => &assets.charred_log,
                "charred_stump" => &assets.charred_stump,
                "rot_snag" => &assets.rot_snag,
                "dark_canopy_tree" => &assets.dark_canopy_tree,
                "mossy_log" => &assets.mossy_log,
                "mossy_stump" => &assets.mossy_stump,
                "star_glass_snag" => &assets.star_glass_snag,
                "fern" => &assets.fern,
                "reed" => &assets.reed,
                _ => {
                    return Err(EngineError::InvalidValue(format!(
                        "unknown pocket LOD family '{family}'"
                    )));
                }
            };
            let lod = &set[variant % set.len()];
            let id = world.spawn_lod_prepared(lod.levels.clone())?;
            world.set_lod_places(id, &places)?;
        }
        Ok(())
    }
}

/// All pocket & wayfinding runtime state spawned into Engine.
pub struct PocketWorld {
    plan: Arc<PocketPlan>,
    floaters: Vec<Floater>,
    anomalies: Vec<AnomalySite>,
    inspectables: Vec<Inspectable>,
    /// Positional audio emitters `(sounds.json emitter kind, world pos)`.
    pub audio_emitters: Vec<(String, Vec3)>,
    time: f32,
    pub animated_last_frame: usize,
}

impl PocketWorld {
    /// Build and spawn every pocket, vignette, signpost, and milestone into `world`.
    ///
    /// Pass background-prepared `assets` from [`crate::land::LandLoader::take_pocket_assets`]
    /// so spawning does zero file I/O or model generation on the main thread.
    pub fn spawn(
        world: &mut World,
        plan: Arc<PocketPlan>,
        assets: Option<&PocketAssets>,
        height: &dyn Fn(f32, f32) -> f32,
    ) -> EngineResult<Self> {
        let owned;
        let assets = match assets {
            Some(a) => a,
            None => {
                owned = PocketAssets::prepare(&crate::land::textures_dir(), &props_dir())?;
                &owned
            }
        };

        let mut batch = InstanceBatch::default();
        let mut floaters = Vec::new();
        let mut anomalies = Vec::new();
        let mut inspectables = Vec::new();
        let mut audio_emitters = Vec::new();

        for p in &plan.pockets {
            spawn_pocket(
                world,
                p,
                assets,
                height,
                &mut batch,
                &mut floaters,
                &mut anomalies,
            )?;
            if let Some(audio) = &p.spec.audio {
                let y = height(p.spec.at[0], p.spec.at[1]) + 1.2;
                audio_emitters.push((audio.clone(), Vec3::new(p.spec.at[0], y, p.spec.at[1])));
            }
            if let Some(lore) = &p.spec.lore {
                let anchor = p.anchor_xz();
                inspectables.push(Inspectable {
                    id: p.spec.id.clone(),
                    at: anchor,
                    prompt_label: lore.anchor_label.clone(),
                    title: lore.title.clone(),
                    subtitle: if p.spec.discoverable {
                        "Field Note".into()
                    } else {
                        "Wayfarer Sign".into()
                    },
                    body: lore.body.clone(),
                });
            }
        }

        for sp in &plan.wayfinding.signposts {
            spawn_signpost(world, sp, height, &mut batch)?;
            inspectables.push(signpost_inspectable(sp));
        }

        for ms in &plan.wayfinding.milestones {
            spawn_milestone(world, ms, height, &mut batch)?;
            inspectables.push(milestone_inspectable(ms));
        }

        batch.flush(world, assets)?;

        Ok(PocketWorld {
            plan,
            floaters,
            anomalies,
            inspectables,
            audio_emitters,
            time: 0.0,
            animated_last_frame: 0,
        })
    }

    /// Lightweight per-frame animation update, proximity-culled to `150 m` of `eye`.
    /// On Star-Ash nights (`star_ash_intensity > 0`), Pale Crown (`crown_scar`) and
    /// Silver Concord (`updraft_monoliths`) anomalies subtly brighten their cool
    /// silver-blue sheen and motes within the strict `<= 1.8×` HDR budget.
    pub fn update(
        &mut self,
        world: &mut World,
        eye: Vec3,
        _hour: f32,
        star_ash_intensity: f32,
        dt: f32,
    ) -> EngineResult<()> {
        self.time += dt;
        let reach2 = ANIMATE_REACH_M * ANIMATE_REACH_M;
        let t = self.time;
        let mut count = 0usize;
        for f in &self.floaters {
            let d2 = (eye.x - f.pocket_center.x).powi(2) + (eye.z - f.pocket_center.z).powi(2);
            if d2 > reach2 {
                continue;
            }
            count += 1;
            match &f.kind {
                FloaterKind::Orbit {
                    orbit_r,
                    base_y,
                    speed,
                    phase,
                    bob_amp,
                    spin_speed,
                    scale,
                } => {
                    let a = phase + t * speed;
                    let x = f.pocket_center.x + a.cos() * orbit_r;
                    let z = f.pocket_center.z + a.sin() * orbit_r;
                    let y = base_y + (t * 0.9 + phase * 1.7).sin() * bob_amp;
                    let yaw = (a.to_degrees() + t * spin_speed).rem_euclid(360.0);
                    let pitch = (t * 0.55 + phase).sin() * 14.0;
                    let roll = (t * 0.42 + phase * 1.3).cos() * 11.0;
                    world.set_place(
                        f.entity,
                        Place::new(x, y, z)
                            .with_yaw_deg(yaw)
                            .with_pitch_deg(pitch)
                            .with_roll_deg(roll)
                            .with_stretch(*scale),
                    )?;
                }
                FloaterKind::Bob {
                    base_pos,
                    base_yaw,
                    phase,
                    bob_amp,
                    bob_speed,
                    sway_deg,
                    scale,
                } => {
                    let dy = (t * bob_speed + phase).sin() * bob_amp;
                    let yaw = base_yaw + (t * 0.25 + phase).sin() * sway_deg;
                    let roll = (t * 0.35 + phase * 0.8).cos() * 1.4;
                    world.set_place(
                        f.entity,
                        Place::new(base_pos.x, base_pos.y + dy, base_pos.z)
                            .with_yaw_deg(yaw)
                            .with_roll_deg(roll)
                            .with_scale(*scale),
                    )?;
                }
            }
        }

        // Subtle Star-Ash resonance on Pale Crown & Silver Concord anomalies (strictly <= 1.8x HDR).
        let ash = star_ash_intensity.clamp(0.0, 1.0);
        let silver = rgb(220, 228, 242);
        for site in &mut self.anomalies {
            let d2 = (eye.x - site.center.x).powi(2) + (eye.z - site.center.z).powi(2);
            let near = d2 <= reach2;
            let want = if near { ash } else { 0.0 };
            if (want - site.last_boost).abs() > 0.03 {
                site.last_boost = want;
                let mult = (1.0 + 0.55 * want).min(crate::weather::MAX_HDR_GLOW);
                if let Some((lamp_id, pos, base_col, base_int, base_range)) = site.lamp {
                    let col = blend_color(base_col, silver, want * 0.35);
                    let _ = world.set_lamp(
                        lamp_id,
                        Lamp::point(pos, col, base_int * mult, base_range * (1.0 + 0.14 * want)),
                    );
                }
                for &(line_id, base_col, base_glow) in &site.seam_lines {
                    if let Some(line) = world.fx_lines_mut().get_mut(line_id) {
                        line.glow =
                            (base_glow * (1.0 + 0.26 * want)).min(crate::weather::MAX_HDR_GLOW);
                        line.color = blend_color(base_col, silver, want * 0.40);
                    }
                }
            }
            if want > 0.15 {
                let running = site
                    .resonance_emitter
                    .is_some_and(|id| world.particles_mut().is_running(id));
                if !running {
                    let res = ParticleEmitter::new(site.resonance_pos)
                        .with_rate(5.5)
                        .with_shape(ParticleShape::Sphere)
                        .with_spread(site.resonance_spread)
                        .with_velocity(Vec3::new(0.0, 0.28, 0.0))
                        .with_velocity_jitter(Vec3::new(0.09, 0.09, 0.09))
                        .with_silhouette(ParticleSilhouette::SoftOrb)
                        .with_blend(ParticleBlend::Additive)
                        .with_color(Color::rgba(220, 228, 242, 160))
                        .with_secondary_color(Color::rgba(184, 206, 238, 45))
                        .with_size(0.042)
                        .with_size_variation(0.45)
                        .with_size_over_life(SizeOverLife::FadeInOut)
                        .with_lifetime(4.8)
                        .with_drag(0.25)
                        .with_emissive_intensity(1.50);
                    site.resonance_emitter = Some(world.particles_mut().start(res)?);
                }
            } else if let Some(id) = site.resonance_emitter.take() {
                if world.particles_mut().is_running(id) {
                    let _ = world.particles_mut().stop(id);
                }
            }
        }

        self.animated_last_frame = count;
        Ok(())
    }

    /// Nearest inspectable clue (pocket anchor, signpost, or milestone) within reach.
    pub fn inspect_near(&self, feet_xz: [f32; 2]) -> Option<&Inspectable> {
        self.inspectables
            .iter()
            .filter_map(|item| {
                let d = (item.at[0] - feet_xz[0]).hypot(item.at[1] - feet_xz[1]);
                (d <= INSPECT_REACH_M).then_some((d, item))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, item)| item)
    }

    /// Look up an inspectable by id.
    pub fn inspectable(&self, id: &str) -> Option<&Inspectable> {
        self.inspectables.iter().find(|i| i.id == id)
    }

    /// Blend local pocket atmosphere smoothly onto `base` at `eye`.
    pub fn pocket_air_blend(&self, base: &Air, eye: Vec3) -> Air {
        blend_air(&self.plan, base, eye.x, eye.z)
    }

    pub fn plan(&self) -> &PocketPlan {
        &self.plan
    }
}

// ------------------------------------------------------------ pure helpers

/// Convert discoverable Hero Pockets into [`MapPlace`] entries for [`crate::world_map::Charting`].
pub fn pocket_map_places(plan: &PocketPlan) -> Vec<MapPlace> {
    plan.pockets
        .iter()
        .filter(|p| p.spec.discoverable)
        .map(|p| MapPlace {
            id: p.spec.id.clone(),
            name: p.spec.name.clone(),
            kind: "pocket".into(),
            size: None,
            at: p.spec.at,
            footprint_m: p.spec.radius_m.max(25.0),
        })
        .collect()
}

/// One-time exploration discovery XP authored for `pocket_id` (0 if none / not a pocket).
pub fn discovery_xp_for(plan: &PocketPlan, pocket_id: &str) -> f32 {
    plan.find(pocket_id)
        .filter(|p| p.spec.discoverable)
        .and_then(|p| p.spec.lore.as_ref())
        .map_or(0.0, |l| l.discovery_xp.max(0.0))
}

/// Blend a pocket's [`PocketAir`] cleanly into the regional [`Air`] at `(x, z)`.
pub fn blend_air(plan: &PocketPlan, base: &Air, x: f32, z: f32) -> Air {
    let Some((pa, w)) = plan.air_at(x, z) else {
        return base.clone();
    };
    let target = pocket_air_to_air(pa);
    Air::mix([(base, (1.0 - w).max(0.0)), (&target, w)]).unwrap_or_else(|| base.clone())
}

fn pocket_air_to_air(pa: &PocketAir) -> Air {
    Air {
        haze: pa.haze,
        haze_height_m: pa.haze_height_m,
        distance_scale: pa.distance_scale,
        ground: pa.ground,
    }
}

/// Block solid pocket anchors, column bases, signposts, and milestones on `WalkMap`.
pub fn block(walk: &mut WalkMap, plan: &PocketPlan) {
    for p in &plan.pockets {
        let anchor = p.anchor_xz();
        walk.block_box(anchor, [0.8, 0.8], p.spec.yaw_deg);
        match p.spec.kind {
            PocketKind::CrownScar => {
                walk.block_box(p.spec.at, [3.2, 3.2], p.spec.yaw_deg);
            }
            PocketKind::UpdraftMonoliths => {
                for i in 0..8 {
                    let a = i as f32 * TAU / 8.0 + PI / 8.0;
                    let pt = p.world_xz(a.cos() * 8.4, a.sin() * 8.4);
                    walk.block_box(pt, [1.0, 1.0], 0.0);
                }
            }
            PocketKind::BurnedCart => {
                walk.block_box(p.spec.at, [1.9, 1.3], p.spec.yaw_deg);
            }
            PocketKind::FelledBarricade => {
                walk.block_box(p.spec.at, [3.8, 1.2], p.spec.yaw_deg);
            }
            _ => {}
        }
    }
    for sp in &plan.wayfinding.signposts {
        walk.block_box(sp.at, [0.65, 0.65], 0.0);
    }
    for ms in &plan.wayfinding.milestones {
        walk.block_box(ms.at, [0.65, 0.65], ms.yaw_deg);
    }
}

/// Compass direction in Veridia's coordinate frame (`+X` east, `+Z` south).
pub fn cardinal_name(yaw_deg: f32) -> &'static str {
    // Engine yaw: 0 faces +Z (south), 90 faces +X (east), 180 faces -Z (north), 270 faces -X (west).
    let a = yaw_deg.rem_euclid(360.0);
    let idx = ((a + 22.5) / 45.0).floor() as usize % 8;
    [
        "south",
        "southeast",
        "east",
        "northeast",
        "north",
        "northwest",
        "west",
        "southwest",
    ][idx]
}

/// Human-scale road distance in paces (`< 450 m`) or leagues (`1 league = 1200 m`).
pub fn format_distance(meters: f32) -> String {
    if meters < 450.0 {
        let paces = ((meters / 0.8).round() as u32).max(20);
        format!("{paces} paces")
    } else {
        let leagues = (meters / 1200.0).max(0.2);
        format!("{leagues:.1} leagues")
    }
}

/// Format an inspectable clue for a wooden road signpost.
pub fn signpost_inspectable(sp: &Signpost) -> Inspectable {
    let mut lines = Vec::with_capacity(sp.arms.len());
    for arm in &sp.arms {
        lines.push(format!(
            "{} — {} ({})",
            arm.label,
            format_distance(arm.distance_m),
            cardinal_name(arm.yaw_deg)
        ));
    }
    Inspectable {
        id: sp.id.clone(),
        at: sp.at,
        prompt_label: "Road Signpost".into(),
        title: "Crossroads Signpost".into(),
        subtitle: "Carved Cedar Boards".into(),
        body: lines.join("\n"),
    }
}

/// Format an inspectable clue for a Silver Concord stone milestone.
pub fn milestone_inspectable(ms: &Milestone) -> Inspectable {
    let roman = roman_numeral(ms.index);
    let road_name = ms
        .road_id
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), c.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    Inspectable {
        id: ms.id.clone(),
        at: ms.at,
        prompt_label: "Concord Milestone".into(),
        title: format!("Concord Milestone {roman}"),
        subtitle: road_name,
        body: format!(
            "Weathered Age II chisel-work marks {} to {}. Silver-inlaid notches along the plinth once counted imperial wagon stages.",
            format_distance(ms.distance_m),
            ms.near_place
        ),
    }
}

fn roman_numeral(n: u32) -> String {
    let mut v = n.max(1);
    let mut out = String::new();
    for (num, sym) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while v >= num {
            out.push_str(sym);
            v -= num;
        }
    }
    out
}

// ---------------------------------------------------- diegetic inspect UI

/// Lightweight living-ink parchment reader for inspecting pocket anchors,
/// signposts, and milestones (no floating world markers).
pub struct PocketInspectUi {
    skin: Arc<UiSkin>,
    open: Option<(Inspectable, f32)>,
}

impl PocketInspectUi {
    pub fn new(ui_dir: &std::path::Path) -> EngineResult<Self> {
        Ok(Self {
            skin: Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            open: None,
        })
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    /// Handle E (or Talk key when no NPC is near) & Escape, and close when walking away.
    pub fn update(
        &mut self,
        input: &Input,
        ctx: &engine::egui::Context,
        feet_xz: [f32; 2],
        near: Option<&Inspectable>,
        npc_near: bool,
        talk_key: Key,
        now: f32,
    ) -> Option<String> {
        if ctx.input(|i| i.key_pressed(engine::egui::Key::Escape)) {
            self.open = None;
            return None;
        }
        if let Some((item, _)) = &self.open {
            let d = (item.at[0] - feet_xz[0]).hypot(item.at[1] - feet_xz[1]);
            if d > INSPECT_CLOSE_M {
                self.open = None;
            }
        }
        let pressed = input.pressed(Key::E) || (!npc_near && input.pressed(talk_key));
        if pressed {
            if self.open.is_some() {
                self.open = None;
                return None;
            }
            if let Some(item) = near {
                let title = item.title.clone();
                self.open = Some((item.clone(), now));
                return Some(title);
            }
        }
        None
    }

    /// Draw the quiet bottom-center interact hint or the open parchment clue note.
    pub fn draw(&mut self, frame: &Frame, near: Option<&Inspectable>, npc_near: bool) {
        let now = frame.time;
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, now).design_height(900.0);
        let size = ui.size();
        if self.open.is_none() && !npc_near {
            if let Some(item) = near {
                ui.label(
                    pos2(size.x * 0.5, size.y - 190.0),
                    Align2::CENTER_CENTER,
                    &format!("E  Inspect {}", item.prompt_label),
                    "tip",
                );
            }
        }
        if let Some((item, since)) = &self.open {
            let rect = Rect::from_min_size(pos2(size.x - 620.0, 120.0), vec2(540.0, 265.0));
            ui.block("pocket_inspect", rect.expand(14.0));
            let page = ui.book(
                ("pocket_inspect", item.id.as_str(), (*since * 100.0) as i64),
                rect,
                false,
            );
            let l = rect.min + vec2(40.0, 36.0);
            let w = rect.width() - 80.0;
            ui.ink_label(
                &page,
                l,
                Align2::LEFT_TOP,
                &item.title,
                "ink_title",
                0.0,
                0.0,
            );
            if !item.subtitle.is_empty() {
                ui.ink_label(
                    &page,
                    l + vec2(0.0, 34.0),
                    Align2::LEFT_TOP,
                    &item.subtitle,
                    "ink_quiet",
                    0.0,
                    0.0,
                );
            }
            let body_y = if item.subtitle.is_empty() { 42.0 } else { 66.0 };
            for (li, line) in wrap_lines(&item.body, 54).iter().enumerate() {
                ui.ink_label(
                    &page,
                    l + vec2(0.0, body_y + li as f32 * 22.0),
                    Align2::LEFT_TOP,
                    line,
                    "ink",
                    0.0,
                    0.0,
                );
            }
            ui.ink_label(
                &page,
                pos2(l.x + w, rect.max.y - 34.0),
                Align2::RIGHT_BOTTOM,
                "E or Esc to close",
                "ink_quiet",
                0.0,
                0.0,
            );
        }
    }
}

fn wrap_lines(text: &str, max_chars: usize) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if !cur.is_empty() && cur.len() + 1 + word.len() > max_chars {
                out.push(cur);
                cur = String::new();
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            out.push(cur);
        }
    }
    out
}

// --------------------------------------------------- 3D pocket helpers

fn blend_color(a: Color, b: Color, t: f32) -> Color {
    let k = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * k,
        g: a.g + (b.g - a.g) * k,
        b: a.b + (b.b - a.b) * k,
        a: a.a + (b.a - a.a) * k,
    }
}

/// Place a real Engine deadwood log (`pine_log`, `charred_log`, or `mossy_log`,
/// spanning local `+X` around the origin) cleanly along the ground slope from `a` to `b`.
#[allow(clippy::too_many_arguments)]
fn place_fallen_log_family(
    batch: &mut InstanceBatch,
    assets: &PocketAssets,
    family: &'static str,
    variant: usize,
    a: [f32; 2],
    b: [f32; 2],
    thickness: f32,
    tint: Color,
    height: &dyn Fn(f32, f32) -> f32,
) {
    let set = match family {
        "charred_log" => &assets.charred_log,
        "mossy_log" => &assets.mossy_log,
        _ => &assets.pine_log,
    };
    let lod = &set[variant % set.len()];
    let ya = height(a[0], a[1]);
    let yb = height(b[0], b[1]);
    let mid_x = (a[0] + b[0]) * 0.5;
    let mid_z = (a[1] + b[1]) * 0.5;
    let y_mid = height(mid_x, mid_z);
    // `grow_deadwood` builds log centerlines at y ≈ r*0.8 + rise*t above local origin;
    // seating below min(chord_mid, y_mid) embeds both ends and belly cleanly on slopes.
    let mid_y = ((ya + yb) * 0.5).min(y_mid) - 0.14 * thickness;
    let d = Vec3::new(b[0] - a[0], yb - ya, b[1] - a[1]);
    let len = d.length().max(0.8);
    let horiz = d.x.hypot(d.z).max(1e-3);
    // Place rotation: RotY(yaw) * RotX(pitch) * RotZ(roll) maps +X to:
    //   (cos(yaw)*cos(roll), sin(roll), -sin(yaw)*cos(roll))
    let yaw = (-d.z).atan2(d.x).to_degrees();
    let roll = d.y.atan2(horiz).to_degrees();
    let sx = (len / lod.length_x.max(1.0)).clamp(0.45, 2.2);
    batch.lod(
        family,
        variant,
        Place::new(mid_x, mid_y, mid_z)
            .with_yaw_deg(yaw)
            .with_roll_deg(roll)
            .with_stretch(Vec3::new(sx, thickness, thickness))
            .with_tint(tint),
    );
}

#[allow(clippy::too_many_arguments)]
fn place_fallen_log(
    batch: &mut InstanceBatch,
    assets: &PocketAssets,
    variant: usize,
    a: [f32; 2],
    b: [f32; 2],
    thickness: f32,
    tint: Color,
    height: &dyn Fn(f32, f32) -> f32,
) {
    place_fallen_log_family(
        batch, assets, "pine_log", variant, a, b, thickness, tint, height,
    );
}

/// Append one 3D curved cut-stone ashlar block (top, inner/outer faces, recessed
/// end faces) between angles `[a0, a1]`, radii `[r_in, r_out]`, and heights
/// `[y_bot, y_top]` with outward normals.
#[allow(clippy::too_many_arguments)]
fn append_arc_stone_block(
    mesh: &mut Mesh,
    a0: f32,
    a1: f32,
    r_in: f32,
    r_out: f32,
    y_bot: f32,
    y_top: f32,
    color: Color,
) -> EngineResult<()> {
    let amid = (a0 + a1) * 0.5;
    let p00 = Vec3::new(a0.cos() * r_in, y_bot, a0.sin() * r_in);
    let p01 = Vec3::new(a1.cos() * r_in, y_bot, a1.sin() * r_in);
    let p10 = Vec3::new(a0.cos() * r_in, y_top, a0.sin() * r_in);
    let p11 = Vec3::new(a1.cos() * r_in, y_top, a1.sin() * r_in);
    let q00 = Vec3::new(a0.cos() * r_out, y_bot, a0.sin() * r_out);
    let q01 = Vec3::new(a1.cos() * r_out, y_bot, a1.sin() * r_out);
    let q10 = Vec3::new(a0.cos() * r_out, y_top, a0.sin() * r_out);
    let q11 = Vec3::new(a1.cos() * r_out, y_top, a1.sin() * r_out);
    // Top face
    crate::land::quad(mesh, &Mat4::IDENTITY, [p10, p11, q11, q10], Vec3::Y, color)?;
    // Inner face
    let n_in = Vec3::new(-amid.cos(), 0.0, -amid.sin());
    crate::land::quad(mesh, &Mat4::IDENTITY, [p00, p01, p11, p10], n_in, color)?;
    // Outer face
    let n_out = Vec3::new(amid.cos(), 0.0, amid.sin());
    crate::land::quad(mesh, &Mat4::IDENTITY, [q01, q00, q10, q11], n_out, color)?;
    // Recessed radial joint end-faces (start & end of every individual stone block)
    let n_start = Vec3::new(a0.sin(), 0.0, -a0.cos());
    crate::land::quad(mesh, &Mat4::IDENTITY, [q00, p00, p10, q10], n_start, color)?;
    let n_end = Vec3::new(-a1.sin(), 0.0, a1.cos());
    crate::land::quad(mesh, &Mat4::IDENTITY, [p01, q01, q11, p11], n_end, color)?;
    Ok(())
}

/// Pre-build the Age II Silver Concord stepped circular limestone terrace,
/// entry stairs, flanking entrance piers, raised 3D stone court rings with
/// recessed block joints, and real 3D `LedgeGrowth` joint grass tufts for
/// `The Sheared Ring` (ZERO flat painted ring discs and ZERO `Growth::moss` decals).
fn build_sheared_ring_terrace(
    looks: &Looks,
) -> EngineResult<(
    PreparedMesh,
    PreparedMesh,
    PreparedMesh,
    Vec<(PreparedMesh, f32)>,
)> {
    let mut rng = Rng::new(61204);
    let stone_col = rgb(232, 226, 214);
    let mut ashlar = Mesh::new();
    let mut ledge = LedgeGrowth::new(
        Ledge {
            moss_per_m: 2.4,
            moss_size: 0.20,
            drape: 0.08,
            tufts_per_m: 8.0,
            tuft_height: 0.34,
            cover: 0.78,
            moss: rgb(90, 108, 64),
            grass: rgb(138, 150, 78),
        },
        61204,
    );

    // 1. Stepped 3-tier amphitheatre seating built from weathered 3D cut-stone
    //    blocks with ~15% omitted/broken blocks, height/tilt wear, and lush
    //    inner & outer joint grass tufts.
    let tiers: &[(f32, f32, f32, usize, f32)] = &[
        (10.80, 11.96, 0.42, 42, 0.0),
        (12.02, 13.18, 0.84, 46, 0.5),
        (13.24, 14.42, 1.24, 50, 0.25),
    ];
    for &(r_in, r_out, y_top, segs, phase) in tiers {
        let step_a = TAU / segs as f32;
        let joint_a = (0.055 / ((r_in + r_out) * 0.5)).min(step_a * 0.16);
        let is_gap = |amid: f32| amid.cos().abs() < 0.28 && amid.sin().abs() > 0.86;
        for i in 0..segs {
            let a0_raw = (i as f32 + phase) * step_a;
            let a1_raw = (i as f32 + 1.0 + phase) * step_a;
            let amid = (a0_raw + a1_raw) * 0.5;
            if is_gap(amid) {
                continue;
            }
            // Omit ~15% of weathered seat blocks for authentic ruined gaps.
            if rng.f32() < 0.15 {
                let p0 = Vec3::new(
                    a0_raw.cos() * r_in,
                    (y_top - 0.36).max(0.05),
                    a0_raw.sin() * r_in,
                );
                let p1 = Vec3::new(
                    a1_raw.cos() * r_in,
                    (y_top - 0.36).max(0.05),
                    a1_raw.sin() * r_in,
                );
                let out_in = Vec3::new(-amid.cos(), 0.0, -amid.sin());
                ledge.edge(&[p0, p1], out_in, 0.45);
                continue;
            }
            let a0 = a0_raw + joint_a * 0.5 + rng.range([0.0, joint_a * 0.35]);
            let a1 = a1_raw - joint_a * 0.5 - rng.range([0.0, joint_a * 0.35]);
            // Pronounced weathered settling & chipped stone variation per block.
            let dy = rng.range([-0.048, 0.042]);
            let dr_in = rng.range([-0.032, 0.032]);
            let dr_out = rng.range([-0.032, 0.032]);
            let shade = rng.range([0.84, 1.04]);
            let c = Color {
                r: (stone_col.r * shade).min(1.0),
                g: (stone_col.g * shade).min(1.0),
                b: (stone_col.b * shade).min(1.0),
                a: 1.0,
            };
            append_arc_stone_block(
                &mut ashlar,
                a0,
                a1,
                r_in + dr_in,
                r_out + dr_out,
                -0.55,
                y_top + dy,
                c,
            )?;
            // Tuck dense 3D grass & moss tufts along BOTH inner and outer step joints.
            let p0_in = Vec3::new(
                a0.cos() * (r_in + 0.04),
                y_top + dy,
                a0.sin() * (r_in + 0.04),
            );
            let p1_in = Vec3::new(
                a1.cos() * (r_in + 0.04),
                y_top + dy,
                a1.sin() * (r_in + 0.04),
            );
            let out_in = Vec3::new(-amid.cos(), 0.0, -amid.sin());
            ledge.edge(&[p0_in, p1_in], out_in, 0.32);
            if i % 2 == 0 {
                let p0_out = Vec3::new(
                    a0.cos() * (r_out - 0.04),
                    y_top + dy,
                    a0.sin() * (r_out - 0.04),
                );
                let p1_out = Vec3::new(
                    a1.cos() * (r_out - 0.04),
                    y_top + dy,
                    a1.sin() * (r_out - 0.04),
                );
                let out_dir = Vec3::new(amid.cos(), 0.0, amid.sin());
                ledge.edge(&[p0_out, p1_out], out_dir, 0.28);
            }
        }
    }
    let mut ashlar = looks.finish(ashlar, "concord_ashlar")?;
    // Little moss on the seat tops: at 0.35 it covered every flat top in one even
    // green panel (critic pass); the paint-over keeps grey stone, moss in the joints.
    ashlar.set_growth(Growth {
        moss: 0.04,
        lichen: 0.40,
        stains: 0.25,
    })?;

    // 2. Cut-block masonry entry stairs & flanking piers (real Engine `masonry_box`!).
    let mut blocks = Mesh::new();
    let stair_spec = Masonry {
        missing: 0.04,
        ruin: 0.14,
        chipped: 0.35,
        variation: 0.35,
        ..Masonry::default()
    };
    let pier_spec = Masonry {
        missing: 0.04,
        ruin: 0.18,
        chipped: 0.38,
        variation: 0.38,
        ..Masonry::default()
    };
    for (di, dir) in [-1.0f32, 1.0f32].iter().enumerate() {
        for step in 0..3 {
            let z = dir * (11.2 + step as f32 * 0.95);
            let h_step = 0.30 + step as f32 * 0.28;
            let tread = masonry_box(
                Vec3::new(4.4, h_step + 0.22, 0.96),
                &stair_spec,
                700 + di as u32 * 17 + step as u32,
            )?;
            blocks.append_translated(&tread, Vec3::new(0.0, -0.18, z))?;
        }
        for (si, sx) in [-2.6f32, 2.6f32].iter().enumerate() {
            let pier = masonry_box(
                Vec3::new(1.12, 1.38, 1.12),
                &pier_spec,
                750 + di as u32 * 11 + si as u32,
            )?;
            blocks.append_translated(&pier, Vec3::new(*sx, -0.22, dir * 13.8))?;
        }
    }
    let mut blocks = looks.finish(blocks, "concord_block")?;
    blocks.set_growth(Growth {
        moss: 0.04,
        lichen: 0.40,
        stains: 0.25,
    })?;

    // 3. Raised 3D cut-stone concentric court ring blocks with ~16% missing blocks,
    //    weathered settling, moss growth, and dense inner + outer joint grass tufts.
    let mut flags = Mesh::new();
    for &(ring_r, width, n, y_top) in &[
        (2.55f32, 0.64f32, 18usize, 0.10f32),
        (5.10f32, 0.62f32, 28usize, 0.095f32),
        (8.40f32, 1.32f32, 40usize, 0.11f32),
    ] {
        let step_a = TAU / n as f32;
        let joint_a = (0.055 / ring_r).min(step_a * 0.18);
        let r0 = ring_r - width * 0.5;
        let r1 = ring_r + width * 0.5;
        for i in 0..n {
            let a0_raw = i as f32 * step_a;
            let a1_raw = (i + 1) as f32 * step_a;
            let amid = (a0_raw + a1_raw) * 0.5;
            if rng.f32() < 0.16 {
                let p0 = Vec3::new(a0_raw.cos() * ring_r, 0.04, a0_raw.sin() * ring_r);
                let p1 = Vec3::new(a1_raw.cos() * ring_r, 0.04, a1_raw.sin() * ring_r);
                let out = Vec3::new(amid.cos(), 0.0, amid.sin());
                ledge.edge(&[p0, p1], out, 0.32);
                continue;
            }
            let a0 = a0_raw + joint_a * 0.5;
            let a1 = a1_raw - joint_a * 0.5;
            let dy = rng.range([-0.036, 0.032]);
            let shade = rng.range([0.84, 1.04]);
            let c = Color {
                r: (stone_col.r * shade).min(1.0),
                g: (stone_col.g * shade).min(1.0),
                b: (stone_col.b * shade).min(1.0),
                a: 1.0,
            };
            append_arc_stone_block(&mut flags, a0, a1, r0, r1, -0.14, y_top + dy, c)?;
            // Dense real grass tufts along BOTH inner and outer court ring joints.
            let p0_out = Vec3::new(a0.cos() * r1, y_top + dy, a0.sin() * r1);
            let p1_out = Vec3::new(a1.cos() * r1, y_top + dy, a1.sin() * r1);
            let out = Vec3::new(amid.cos(), 0.0, amid.sin());
            ledge.edge(&[p0_out, p1_out], out, 0.24);
            if i % 2 == 0 {
                let p0_in = Vec3::new(a0.cos() * r0, y_top + dy, a0.sin() * r0);
                let p1_in = Vec3::new(a1.cos() * r0, y_top + dy, a1.sin() * r0);
                ledge.edge(&[p0_in, p1_in], -out, 0.22);
            }
        }
    }
    let mut flags = looks.finish(flags, "concord_ashlar")?;
    flags.set_growth(Growth {
        moss: 0.04,
        lichen: 0.40,
        stains: 0.25,
    })?;

    let ledge_model = ledge.build()?;
    let ledge_levels = vec![
        (ledge_model.near.prepare(), 65.0),
        (ledge_model.far.prepare(), 220.0),
    ];

    Ok((
        ashlar.prepare(),
        blocks.prepare(),
        flags.prepare(),
        ledge_levels,
    ))
}

// --------------------------------------------------- 3D pocket builders

#[allow(clippy::too_many_arguments)]
fn spawn_pocket(
    world: &mut World,
    p: &PlannedPocket,
    assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
    floaters: &mut Vec<Floater>,
    anomalies: &mut Vec<AnomalySite>,
) -> EngineResult<()> {
    match p.spec.kind {
        PocketKind::CrownScar => {
            spawn_crown_scar(world, p, assets, height, batch, floaters, anomalies)
        }
        PocketKind::SteamingTerraces => spawn_steaming_terraces(world, p, height, batch),
        PocketKind::PaleRotGrove => spawn_pale_rot_grove(world, p, assets, height, batch),
        PocketKind::UpdraftMonoliths => {
            spawn_updraft_monoliths(world, p, assets, height, batch, floaters, anomalies)
        }
        PocketKind::GlassOrchard => spawn_glass_orchard(world, p, assets, height, batch),
        PocketKind::WildfireScar => spawn_wildfire_scar(world, p, assets, height, batch),
        PocketKind::BurnedCart => spawn_burned_cart(world, p, height, batch),
        PocketKind::FelledBarricade => spawn_felled_barricade(world, p, assets, height, batch),
        PocketKind::RedjawWarning => spawn_redjaw_warning(world, p, height, batch),
        PocketKind::LumberStack => spawn_lumber_stack(world, p, assets, height, batch),
        PocketKind::ColdCamp => spawn_cold_camp(world, p, assets, height, batch),
        PocketKind::ConcordDrum => spawn_concord_drum(world, p, height, batch),
        PocketKind::Composed => spawn_composed(world, p, height, batch),
    }
}

/// The pocket LOD families a `composed` pocket's `dress` may name (`lod:<family>`).
pub const LOD_FAMILIES: &[&str] = &[
    "granite_boulder",
    "granite_slab",
    "granite_block",
    "mossy_boulder",
    "travertine_slab",
    "travertine_boulder",
    "concord_block_rock",
    "pine_log",
    "pine_stump",
    "charred_snag",
    "scorched_edge_tree",
    "charred_log",
    "charred_stump",
    "rot_snag",
    "dark_canopy_tree",
    "mossy_log",
    "mossy_stump",
    "star_glass_snag",
    "fern",
    "reed",
];

/// What a `dress` rule places: a prop key or an LOD family, as the static
/// names the instance batch keys by. `None` for an unknown name.
pub fn dress_target(what: &str) -> Option<(bool, &'static str)> {
    if let Some(k) = what.strip_prefix("prop:") {
        POCKET_PROP_FILES
            .iter()
            .find(|(key, _)| *key == k)
            .map(|(key, _)| (true, *key))
    } else if let Some(f) = what.strip_prefix("lod:") {
        LOD_FAMILIES.iter().find(|n| **n == f).map(|n| (false, *n))
    } else {
        None
    }
}

/// A composed story pocket: its `dress` rules, read from `pockets.json`. Its
/// habitat-pocket `parts` are drawn by the habitat pockets on the land.
fn spawn_composed(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed ^ 0xD8E5_5000);
    for (di, d) in p.spec.dress.iter().enumerate() {
        let Some((is_prop, key)) = dress_target(&d.what) else {
            return Err(EngineError::InvalidValue(format!(
                "pocket {}: dress {di}: unknown '{}' (prop:<key> or lod:<family>)",
                p.spec.id, d.what
            )));
        };
        for i in 0..d.count {
            let (lx, lz, dir) = match d.ring {
                Some([r0, r1]) => {
                    let a = match d.arc_deg {
                        Some([a0, a1]) => {
                            let t = if d.count > 1 {
                                (i as f32 + rng.range([0.2, 0.8])) / d.count as f32
                            } else {
                                0.5
                            };
                            (a0 + (a1 - a0) * t).to_radians()
                        }
                        None => (i as f32 + rng.range([0.15, 0.85])) * TAU / d.count as f32,
                    };
                    let rad = rng.range([r0, r1]);
                    // Local forward is +z: angle 0 points forward.
                    (d.at[0] + a.sin() * rad, d.at[1] + a.cos() * rad, Some(a))
                }
                None => (d.at[0], d.at[1], None),
            };
            let pt = p.world_xz(lx, lz);
            let s = rng.range(d.scale);
            let face = match (d.face.as_deref(), dir) {
                (Some("in"), Some(a)) => a.to_degrees() + 180.0,
                (Some("out"), Some(a)) => a.to_degrees(),
                _ => 0.0,
            };
            let yaw = match d.yaw_deg {
                Some(y) => p.spec.yaw_deg + face + y,
                None if d.face.is_some() => p.spec.yaw_deg + face + rng.range([-20.0, 20.0]),
                None => rng.range([0.0, 360.0]),
            };
            let y = height(pt[0], pt[1]) - d.sink_m * s;
            let mut place = Place::new(pt[0], y, pt[1]).with_yaw_deg(yaw);
            if d.tilt_deg > 0.0 {
                place = place
                    .with_pitch_deg(rng.range([-d.tilt_deg, d.tilt_deg]))
                    .with_roll_deg(rng.range([-d.tilt_deg, d.tilt_deg]));
            }
            place = match d.stretch {
                Some([sx, sy, sz]) => place.with_stretch(Vec3::new(sx * s, sy * s, sz * s)),
                None => place.with_scale(s),
            };
            if let Some([r, g, b]) = d.tint {
                place = place.with_tint(rgb(r, g, b));
            }
            if is_prop {
                batch.prop(key, place);
            } else {
                batch.lod(key, i as usize, place);
            }
            if let Some([hx, hy, hz]) = d.solid {
                world.add_collider_box(
                    Place::new(pt[0], y + hy * s, pt[1]).with_yaw_deg(yaw),
                    Vec3::new(hx * s, hy * s, hz * s),
                )?;
            }
            if let Some(l) = d.lamp {
                world.add_lamp(Lamp::point(
                    Vec3::new(pt[0], y + l.height_m, pt[1]),
                    rgb(l.color[0], l.color[1], l.color[2]),
                    l.intensity,
                    l.range_m,
                ))?;
            }
        }
    }
    Ok(())
}

/// 1. The Crown-Scar: real Engine crater lake (`Land::water_level`), razor-sharp
/// faceted lunar-silver `prop_crown_shard.glb` monolith + orbiting angular
/// jointed granite rock fragments, raw broken crater walls ringed with jagged
/// granite strata ledges, radially felled dead pine trunks pitched downslope
/// along the crater wall, dead rim snags, moonlight dust motes, and foreground
/// `prop_timber_warning_post.glb`.
fn spawn_crown_scar(
    world: &mut World,
    p: &PlannedPocket,
    assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
    floaters: &mut Vec<Floater>,
    anomalies: &mut Vec<AnomalySite>,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let [cx, cz] = p.spec.at;
    let r = p.spec.radius_m;
    let floor_y = height(cx, cz);
    let water_y = p.crown_water_y();

    // 1. Central Pale Crown faceted lunar-silver crystal monolith (`prop_crown_shard.glb`,
    //    5.56 m tall, razor-sharp flat facets, subtle lunar glint, zero bloom clipping).
    batch.prop(
        "crown_shard_prop",
        Place::new(cx, water_y - 0.92, cz)
            .with_yaw_deg(p.spec.yaw_deg + 24.0)
            .with_pitch_deg(5.0)
            .with_scale(1.12)
            .with_tint(rgb(168, 184, 206)),
    );
    world.add_collider_box(Place::new(cx, water_y + 1.8, cz), Vec3::new(1.8, 2.8, 1.8))?;

    // Subtle moonlight-blue lamp above shard (05 §2.3 cool silver-blue, low-lux, no facet clipping).
    let lamp_pos = Vec3::new(cx, water_y + 4.8, cz);
    let lamp_col = rgb(184, 204, 230);
    let lamp_id = world.add_lamp(Lamp::point(lamp_pos, lamp_col, 0.85, 16.0))?;
    anomalies.push(AnomalySite {
        center: Vec3::new(cx, floor_y, cz),
        lamp: Some((lamp_id, lamp_pos, lamp_col, 0.85, 16.0)),
        seam_lines: Vec::new(),
        resonance_pos: Vec3::new(cx, water_y + 1.9, cz),
        resonance_spread: Vec3::new(5.2, 2.6, 5.2),
        resonance_emitter: None,
        last_boost: 0.0,
    });

    // Pale silver dust motes rising gently from the shard.
    let motes = ParticleEmitter::new(Vec3::new(cx, water_y + 1.5, cz))
        .with_rate(7.0)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(4.4, 2.2, 4.4))
        .with_velocity(Vec3::new(0.0, 0.22, 0.0))
        .with_velocity_jitter(Vec3::new(0.08, 0.08, 0.08))
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Additive)
        .with_color(Color::rgba(195, 214, 236, 150))
        .with_secondary_color(Color::rgba(165, 190, 220, 80))
        .with_size(0.045)
        .with_size_variation(0.5)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_lifetime(5.5)
        .with_drag(0.25)
        .with_emissive_intensity(1.2);
    world.particles_mut().start(motes)?;

    // 2. 7 lazily orbiting angular jointed granite/basalt fragments around the shard.
    let center3 = Vec3::new(cx, floor_y, cz);
    for i in 0..7 {
        let mesh = assets.crown_fragment[i % assets.crown_fragment.len()].clone();
        let orbit_r = 3.9 + (i as f32) * 0.62;
        let phase = i as f32 * TAU / 7.0 + 0.4;
        let base_y = water_y + 1.55 + (i % 3) as f32 * 0.95;
        let sx = 0.36 + (i % 3) as f32 * 0.13;
        let sy = 0.44 + ((i + 1) % 3) as f32 * 0.15;
        let scale = Vec3::new(sx, sy, sx * 0.86);
        let entity = world.spawn_prepared(mesh);
        world.set_place(
            entity,
            Place::new(
                cx + phase.cos() * orbit_r,
                base_y,
                cz + phase.sin() * orbit_r,
            )
            .with_stretch(scale)
            .with_tint(rgb(156, 162, 170)),
        )?;
        floaters.push(Floater {
            entity,
            pocket_center: center3,
            kind: FloaterKind::Orbit {
                orbit_r,
                base_y,
                speed: 0.14 + (i % 3) as f32 * 0.035,
                phase,
                bob_amp: 0.28 + (i % 2) as f32 * 0.14,
                spin_speed: 8.0 + (i as f32) * 2.5,
                scale,
            },
        });
    }

    // 3. Raw broken crater walls: jagged `granite_slab` strata ledges jutting from
    //    the steep inner crater wall + sharp-faceted outer rim crags & wet shore blocks.
    // Tints stay light: the granite set already carries its grey, and a dark
    // tint multiplied into it turned the rim and the strata ledges near black.
    let rim_tint = rgb(226, 220, 210);
    let strata_tint = rgb(212, 204, 192);
    for i in 0..22 {
        let a = i as f32 * TAU / 22.0 + rng.range([-0.08, 0.08]);
        let rad = r * rng.range([0.46, 0.64]);
        let x = cx + a.cos() * rad;
        let z = cz + a.sin() * rad;
        let y = height(x, z);
        let s = rng.range([1.35, 2.25]);
        let inward_yaw = (-a.cos()).atan2(-a.sin()).to_degrees();
        batch.lod(
            "granite_slab",
            i,
            Place::new(x, y - 0.36 * s, z)
                .with_yaw_deg(inward_yaw + rng.range([-18.0, 18.0]))
                .with_pitch_deg(rng.range([14.0, 28.0]))
                .with_roll_deg(rng.range([-8.0, 8.0]))
                .with_stretch(Vec3::new(s * 1.45, s * 0.68, s * 1.05))
                .with_tint(strata_tint),
        );
    }
    for i in 0..26 {
        let a = i as f32 * TAU / 26.0 + rng.range([-0.08, 0.08]);
        let rad = r * rng.range([0.62, 0.80]);
        let x = cx + a.cos() * rad;
        let z = cz + a.sin() * rad;
        let y = height(x, z);
        let s = rng.range([1.15, 2.30]);
        let family = match i % 3 {
            0 => "granite_block",
            1 => "granite_slab",
            _ => "mossy_boulder",
        };
        batch.lod(
            family,
            i,
            Place::new(x, y - 0.40 * s, z)
                .with_yaw_deg(a.to_degrees() + rng.range([-32.0, 32.0]))
                .with_pitch_deg(rng.range([-8.0, 14.0]))
                .with_stretch(Vec3::new(s * 1.18, s * 0.78, s * 0.96))
                .with_tint(rim_tint),
        );
    }
    // Smaller angular wet shore blocks right near the waterline.
    for i in 0..18 {
        let a = i as f32 * TAU / 18.0 + 0.18 + rng.range([-0.1, 0.1]);
        let rad = r * rng.range([0.42, 0.52]);
        let x = cx + a.cos() * rad;
        let z = cz + a.sin() * rad;
        let y = height(x, z);
        let s = rng.range([0.48, 0.95]);
        // Damp shore stones carry moss (the paint-over); every other one stays bare.
        let (family, tint) = if i % 2 == 0 {
            ("mossy_boulder", rgb(170, 176, 160))
        } else {
            ("granite_block", rgb(196, 198, 194))
        };
        batch.lod(
            family,
            i,
            Place::new(x, y - 0.18 * s, z)
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(s)
                .with_tint(tint),
        );
    }

    // 4. Radially felled dead pine trunks pitched DOWNSLOPE along the inner crater wall
    //    (from outer rim crest down toward the waterline, following terrain pitch).
    // Light tint: the mossy log bark is dark already, and the old mid-brown
    // tint left the trunks reading black on the sunny crater wall.
    let dead_wood = rgb(206, 196, 182);
    for i in 0..18 {
        let a = i as f32 * TAU / 18.0 + rng.range([-0.09, 0.09]);
        let r_top = r * rng.range([0.68, 0.80]);
        let r_bot = (r_top - rng.range([5.0, 7.6])).max(r * 0.42);
        let a_pt = [cx + a.cos() * r_top, cz + a.sin() * r_top];
        let b_pt = [cx + a.cos() * r_bot, cz + a.sin() * r_bot];
        // Thick mossy trunks: the plain pine logs read as thin black sticks
        // from the rim (critic pass); the paint-over has grey-brown, mossed boles.
        place_fallen_log_family(
            batch,
            assets,
            "mossy_log",
            i,
            a_pt,
            b_pt,
            rng.range([1.05, 1.45]),
            dead_wood,
            height,
        );
    }
    // Shattered stumps & real Engine decayed dead rim snags on the outer lip.
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + 0.35;
        let dist_r = r * rng.range([0.74, 0.90]);
        let pt = [cx + a.cos() * dist_r, cz + a.sin() * dist_r];
        let y = height(pt[0], pt[1]);
        if i % 2 == 0 {
            batch.lod(
                "charred_snag",
                i,
                Place::new(pt[0], y - 0.14, pt[1])
                    .with_yaw_deg(a.to_degrees() + rng.range([-25.0, 25.0]))
                    .with_scale(rng.range([0.62, 0.88])),
            );
        } else {
            batch.lod(
                "pine_stump",
                i,
                Place::new(pt[0], y - 0.12, pt[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.9, 1.3]))
                    .with_tint(dead_wood),
            );
        }
    }

    // 5. Foreground human-scale anchor: QA-green `prop_timber_warning_post.glb`
    //    seated flush on the crater rim beside angular granite rim slabs.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    batch.prop(
        "timber_warning_post",
        Place::new(anchor[0], ay - 0.08, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg + 165.0)
            .with_scale(1.18),
    );
    world.add_collider_box(
        Place::new(anchor[0], ay + 0.75, anchor[1]),
        Vec3::new(0.32, 0.85, 0.32),
    )?;
    for &(ox, oz, s) in &[(1.45, -0.55, 1.15), (-1.25, -0.75, 0.95)] {
        let rp = [anchor[0] + ox, anchor[1] + oz];
        batch.lod(
            "granite_block",
            0,
            Place::new(rp[0], height(rp[0], rp[1]) - 0.28 * s, rp[1])
                .with_yaw_deg(p.spec.yaw_deg + ox * 35.0)
                .with_scale(s)
                .with_tint(rim_tint),
        );
    }
    Ok(())
}

/// 2. Ochre Springs: 7 wider overlapping scalloped crescent basins filled flush
/// with Engine `Water`, chalk-white to warm cream layered `prop_travertine_rim.glb`
/// cascading lips (ZERO orange sandstone blobs!), volumetric Engine `LocalFog`
/// geothermal steam plumes + dense lit steam particles, real Engine ferns & reeds,
/// angular red-crag framing outcrops, and foreground footbridge/cairn/lantern.
fn spawn_steaming_terraces(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let basins = p.terrace_basins();
    // Chalk-white to pale bone-cream travertine (thin ochre streaks live in the
    // prop's baked PBR texture on wet outer faces — never tint orange!).
    let trav_chalk = rgb(255, 254, 250);
    let trav_cream = rgb(246, 243, 236);
    let red_crag = rgb(176, 114, 82);

    // 1. Overlapping scalloped `prop_travertine_rim.glb` crescent lips (4.61 m wide,
    //    0.91 m tall, convex scalloped cascade lip facing local +Z) around every basin.
    for (bi, b) in basins.iter().enumerate() {
        let center = p.world_xz(b.local[0], b.local[1]);
        let segs = 9usize;
        for i in 0..segs {
            let a = i as f32 * TAU / segs as f32 + (bi as f32 * 0.27);
            let scallop = 1.0 + 0.06 * (a * 3.0 + bi as f32 * 1.1).sin();
            let radial = 1.02 * scallop + rng.range([-0.02, 0.02]);
            let lx = b.local[0] + a.cos() * b.radii[0] * radial;
            let lz = b.local[1] + a.sin() * b.radii[1] * radial;
            let pt = p.world_xz(lx, lz);
            let downhill = a.sin() > -0.15;
            // Point convex cascading outer lip (+Z of prop_travertine_rim) outward from basin.
            let outward_yaw =
                (p.spec.yaw_deg + a.cos().atan2(a.sin()).to_degrees()).rem_euclid(360.0);
            let sx = rng.range([0.92, 1.18]);
            let sy = if downhill {
                rng.range([0.95, 1.25])
            } else {
                rng.range([0.62, 0.86])
            };
            let sz = rng.range([0.88, 1.15]);
            // Seat lip crest ~0.18 m above the basin's water surface so turquoise water brims right behind it.
            let base_y = b.water_y - 0.72 * sy + 0.16;
            batch.prop(
                "travertine_rim",
                Place::new(pt[0], base_y, pt[1])
                    .with_yaw_deg(outward_yaw + rng.range([-8.0, 8.0]))
                    .with_pitch_deg(if downhill {
                        rng.range([3.0, 9.0])
                    } else {
                        rng.range([-3.0, 3.0])
                    })
                    .with_stretch(Vec3::new(sx, sy, sz))
                    .with_tint(if i % 3 == 0 { trav_cream } else { trav_chalk }),
            );
            // Stepped lower cascading rim apron directly beneath downhill edges so upper
            // pools visibly step down into lower pools.
            if downhill && (i + bi) % 2 == 0 {
                let lx2 = b.local[0] + a.cos() * b.radii[0] * (radial + 0.18);
                let lz2 = b.local[1] + a.sin() * b.radii[1] * (radial + 0.18);
                let pt2 = p.world_xz(lx2, lz2);
                let lower_y = (b.water_y - 0.78).min(height(pt2[0], pt2[1]) - 0.20);
                batch.prop(
                    "travertine_rim",
                    Place::new(pt2[0], lower_y, pt2[1])
                        .with_yaw_deg(outward_yaw + rng.range([-6.0, 6.0]))
                        .with_pitch_deg(rng.range([6.0, 12.0]))
                        .with_stretch(Vec3::new(sx * 0.92, sy * 0.85, sz * 0.90))
                        .with_tint(trav_cream),
                );
            }
        }

        // Dense sunlit rising geothermal steam particles over every steaming basin.
        if b.steam {
            let steam = ParticleEmitter::new(Vec3::new(center[0], b.water_y + 0.45, center[1]))
                // Thin wisps that spread as they rise: dense, opaque orbs read as
                // glowing cotton balls over the pools.
                .with_rate(20.0)
                .with_shape(ParticleShape::Sphere)
                .with_spread(Vec3::new(b.radii[0] * 0.56, 0.35, b.radii[1] * 0.56))
                .with_velocity(Vec3::new(0.18, 0.85, 0.12))
                .with_velocity_jitter(Vec3::new(0.22, 0.2, 0.22))
                .with_silhouette(ParticleSilhouette::SmokeCloud)
                .with_blend(ParticleBlend::Alpha)
                .with_color(Color::rgba(236, 240, 244, 58))
                .with_secondary_color(Color::rgba(226, 232, 238, 10))
                .with_size(1.4)
                .with_size_variation(0.45)
                .with_size_over_life(SizeOverLife::Expand)
                .with_lifetime(5.5)
                .with_drag(0.28);
            world.particles_mut().start(steam)?;
        }
    }

    // 2. Volumetric Engine `LocalFog` steam banks hovering over the cascading hot-spring
    //    terraces so sunlit rising steam dominates the pocket's silhouette & mood.
    for (fi, &(lx, lz, sx, sy, sz, density)) in [
        (-1.2f32, -10.5f32, 17.0f32, 6.5f32, 13.0f32, 0.26f32),
        (3.0, -3.5, 19.0, 7.2, 14.0, 0.28),
        (-3.5, 1.5, 18.0, 6.8, 14.0, 0.26),
        (1.5, 7.0, 17.0, 6.0, 12.0, 0.22),
    ]
    .iter()
    .enumerate()
    {
        let pt = p.world_xz(lx, lz);
        let gy = height(pt[0], pt[1]);
        let fog = engine::local_fog::LocalFog::bank((pt[0], gy + sy * 0.42, pt[1]), (sx, sy, sz))
            .density(density)
            .color(rgb(244, 248, 252))
            .falloff(2.0)
            .edge(3.2)
            .patchiness(0.65)
            .patch_size(4.5)
            .wind(Vec3::new(0.25, 0.38, 0.15))
            .forward(0.68)
            .seed(61202 + fi as u32 * 31);
        world.local_fog_mut().spawn(fog)?;
    }

    // 3. Angular red-crag framing rock outcrops seated deeply along the back/side banks.
    for i in 0..14 {
        let a = -PI * 0.95 + (i as f32 / 13.0) * PI * 1.15;
        let rad = rng.range([17.0, 22.5]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad * 1.12);
        let y = height(pt[0], pt[1]);
        let s = rng.range([1.25, 2.35]);
        batch.lod(
            if i % 2 == 0 {
                "granite_block"
            } else {
                "granite_slab"
            },
            i,
            Place::new(pt[0], y - 0.58 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.2, s * 0.85, s))
                .with_tint(red_crag),
        );
    }

    // 4. Lush real Engine fern clusters & reeds hugging the outer damp pool margins.
    for i in 0..40 {
        let b = &basins[i % basins.len()];
        let a = (i as f32 * 2.39996) + rng.range([-0.25, 0.25]);
        let rad_mult = rng.range([1.16, 1.40]);
        let pt = p.world_xz(
            b.local[0] + a.cos() * b.radii[0] * rad_mult,
            b.local[1] + a.sin() * b.radii[1] * rad_mult,
        );
        let y = height(pt[0], pt[1]);
        batch.lod(
            "fern",
            i,
            Place::new(pt[0], y - 0.04, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.9, 1.5])),
        );
    }
    for i in 0..16 {
        let b = &basins[i % basins.len()];
        let a = i as f32 * 1.9 + 0.5;
        let pt = p.world_xz(
            b.local[0] + a.cos() * b.radii[0] * 1.12,
            b.local[1] + a.sin() * b.radii[1] * 1.12,
        );
        batch.lod(
            "reed",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.06, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.65, 0.95])),
        );
    }

    // 5. Foreground human-scale anchors: `prop_stone_cairn.glb`,
    //    `prop_waypost_lantern.glb`, and `prop_plank_footbridge.glb`.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    batch.prop(
        "stone_cairn",
        Place::new(anchor[0], ay - 0.05, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg + 15.0)
            .with_scale(1.12),
    );
    world.add_collider_box(
        Place::new(anchor[0], ay + 0.55, anchor[1]),
        Vec3::new(0.55, 0.65, 0.55),
    )?;

    let lp = p.world_xz(-p.spec.radius_m * 0.32, p.spec.radius_m * 0.60);
    let ly = height(lp[0], lp[1]);
    batch.prop(
        "waypost_lantern",
        Place::new(lp[0], ly - 0.06, lp[1])
            .with_yaw_deg(p.spec.yaw_deg + 90.0)
            .with_scale(1.05),
    );
    world.add_lamp(
        Lamp::fire(Vec3::new(lp[0], ly + 2.05, lp[1]))
            .intensity(3.0)
            .range(9.5),
    )?;

    let br_pt = p.world_xz(-p.spec.radius_m * 0.14, p.spec.radius_m * 0.62);
    let by = height(br_pt[0], br_pt[1]);
    batch.prop(
        "plank_footbridge",
        Place::new(br_pt[0], by - 0.03, br_pt[1])
            .with_yaw_deg(p.spec.yaw_deg + 24.0)
            .with_scale(1.18),
    );
    Ok(())
}

/// 3. The Pale-Rot Hollow: dense dark-canopy living forest enclosure casting
/// deep shade over the damp hollow, volumetric `LocalFog::ground_mist`, Engine
/// 0.294 realistic hand-wide oak bark + grey-olive moss beard snags studded
/// with `prop_shelf_fungi.glb`, spider webs (`prop_spider_web_span.glb`,
/// `prop_spider_web_funnel.glb`, `prop_spider_cocoon.glb`), muddy shoreline
/// with reeds/stones/floating leaves, mossy bank deadfall logs, and the
/// textured `prop_forester_cart.glb`.
fn spawn_pale_rot_grove(
    world: &mut World,
    p: &PlannedPocket,
    assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let [cx, cz] = p.spec.at;
    let r = p.spec.radius_m;
    let cy = height(cx, cz);
    let water_y = p.hollow_water_y();
    let anchor = p.anchor_xz();

    // 0. Dense encircling ring of tall dark-canopy living pines & oaks (`r * 0.62..1.05`)
    //    turning the hollow from sunny meadow into a dim, deeply shaded forest sink!
    for i in 0..28 {
        let a = i as f32 * TAU / 28.0 + rng.range([-0.08, 0.08]);
        let rad = r * if i % 2 == 0 {
            rng.range([0.62, 0.80])
        } else {
            rng.range([0.82, 1.08])
        };
        let lx = a.cos() * rad;
        let lz = a.sin() * rad;
        // Keep the narrow hero camera entrance slot & forester's cart clear of trunks.
        if lz > r * 0.56 && lx.abs() < 5.2 {
            continue;
        }
        let pt = p.world_xz(lx, lz);
        if (pt[0] - anchor[0]).hypot(pt[1] - anchor[1]) < 4.5 {
            continue;
        }
        let y = height(pt[0], pt[1]);
        batch.lod(
            "dark_canopy_tree",
            i,
            Place::new(pt[0], y - 0.22, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([1.05, 1.48])),
        );
    }

    // Volumetric Engine `LocalFog::ground_mist` pooling across the shaded hollow floor.
    let hollow_fog =
        engine::local_fog::LocalFog::ground_mist((cx, cy - 0.6 + 2.75, cz), (32.0, 5.5, 32.0))
            .density(0.13)
            .color(rgb(150, 164, 152))
            .falloff(1.8)
            .edge(4.2)
            .patchiness(0.56)
            .patch_size(5.5)
            .wind(Vec3::new(0.22, 0.04, 0.14))
            .forward(0.58)
            .seed(61203);
    world.local_fog_mut().spawn(hollow_fog)?;

    // 1. 8 gnarled decaying snags (`tree_model_decayed` Engine 0.294 hand-wide bark &
    //    grey-olive lower-limb moss beards) studded flush with `prop_shelf_fungi.glb`.
    let amber_fungi = rgb(198, 152, 102);
    let violet_fungi = rgb(146, 122, 154);
    let mut snag_positions: Vec<([f32; 2], f32)> = Vec::with_capacity(8);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + 0.24;
        let dist_r = r * rng.range([0.44, 0.64]);
        let pt = p.world_xz(a.cos() * dist_r, a.sin() * dist_r);
        let y = height(pt[0], pt[1]);
        let scale = rng.range([0.84, 1.10]);
        let snag_yaw = a.to_degrees() + rng.range([-35.0, 35.0]);
        let snag_lod = &assets.rot_snag[i % assets.rot_snag.len()];
        snag_positions.push((pt, y));
        batch.lod(
            "rot_snag",
            i,
            Place::new(pt[0], y - 0.18, pt[1])
                .with_yaw_deg(snag_yaw)
                .with_scale(scale),
        );
        world.add_collider_box(Place::new(pt[0], y + 2.5, pt[1]), Vec3::new(0.6, 2.5, 0.6))?;

        // Mount `prop_shelf_fungi.glb` clusters flush along the snag's real tapered trunk_radius.
        for k in 0..5 {
            let fy = y + 0.75 + k as f32 * 0.56;
            let fa = (i as f32 * 1.65 + k as f32 * 1.24) % TAU;
            let trunk_r = snag_lod.trunk_radius * scale * (0.86 - 0.06 * k as f32).max(0.45);
            let fx = pt[0] + fa.cos() * trunk_r;
            let fz = pt[1] + fa.sin() * trunk_r;
            let fungi_yaw = fa.to_degrees() + 90.0;
            batch.prop(
                "shelf_fungi",
                Place::new(fx, fy, fz)
                    .with_yaw_deg(fungi_yaw)
                    .with_scale(rng.range([0.78, 1.18]))
                    .with_tint(if k % 3 == 0 {
                        violet_fungi
                    } else {
                        amber_fungi
                    }),
            );
        }
    }

    // 1b. Spider webs stretched between adjacent snag trunks (`prop_spider_web_span.glb`,
    //     native 3.0 m wide along +X, 2.2 m tall) + funnels/cocoons at shaded root bases.
    for i in 0..snag_positions.len() {
        let (pa, ya) = snag_positions[i];
        let (pb, yb) = snag_positions[(i + 1) % snag_positions.len()];
        let dx = pb[0] - pa[0];
        let dz = pb[1] - pa[1];
        let span = dx.hypot(dz);
        if (3.0..=11.5).contains(&span) && i % 2 == 0 {
            let mid = [(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5];
            let mid_y = ((ya + yb) * 0.5).max(height(mid[0], mid[1])) + 0.85;
            let yaw = (-dz).atan2(dx).to_degrees();
            batch.prop(
                "spider_web_span",
                Place::new(mid[0], mid_y, mid[1])
                    .with_yaw_deg(yaw)
                    .with_stretch(Vec3::new((span * 0.92) / 3.0, rng.range([0.95, 1.25]), 1.0))
                    // Muted: at full white the stretched silk veils read as bunting
                    // in the shots, not as old webs in a dim hollow.
                    .with_tint(rgb(168, 170, 164)),
            );
        }
        if i % 3 == 1 {
            let off_a = i as f32 * 1.4;
            let wp = [pa[0] + off_a.cos() * 1.1, pa[1] + off_a.sin() * 1.1];
            batch.prop(
                "spider_web_funnel",
                Place::new(wp[0], height(wp[0], wp[1]) - 0.04, wp[1])
                    .with_yaw_deg(off_a.to_degrees() + 90.0)
                    .with_scale(rng.range([0.85, 1.15])),
            );
            let cp = [pa[0] + off_a.cos() * 1.45, pa[1] + off_a.sin() * 1.45];
            batch.prop(
                "spider_cocoon",
                Place::new(cp[0], height(cp[0], cp[1]) - 0.02, cp[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.9, 1.2])),
            );
        }
    }

    // 2. Fallen mossy deadfall logs kept along the banks / angled gently into the rim
    //    (NEVER slicing straight across the middle of the pool!).
    let damp_wood = rgb(148, 144, 128);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + 0.42;
        let bank_r = r * rng.range([0.48, 0.66]);
        let mid_pt = p.world_xz(a.cos() * bank_r, a.sin() * bank_r);
        if (mid_pt[0] - anchor[0]).hypot(mid_pt[1] - anchor[1]) < 4.2 {
            continue;
        }
        // Tangent to the bank curve so logs hug the hollow slopes cleanly.
        let dir = a + PI * 0.5 + rng.range([-0.28, 0.28]);
        let half = rng.range([2.0, 2.9]);
        place_fallen_log_family(
            batch,
            assets,
            "mossy_log",
            i,
            [mid_pt[0] - dir.cos() * half, mid_pt[1] - dir.sin() * half],
            [mid_pt[0] + dir.cos() * half, mid_pt[1] + dir.sin() * half],
            rng.range([0.92, 1.24]),
            damp_wood,
            height,
        );
        if i % 2 == 0 {
            batch.prop(
                "shelf_fungi",
                Place::new(mid_pt[0], height(mid_pt[0], mid_pt[1]) + 0.20, mid_pt[1])
                    .with_yaw_deg(dir.to_degrees())
                    .with_scale(0.86)
                    .with_tint(amber_fungi),
            );
        }
    }
    // Mossy stumps along the damp hollow rim.
    for i in 0..6 {
        let a = i as f32 * TAU / 6.0 + 0.82;
        let pt = p.world_xz(
            a.cos() * r * rng.range([0.48, 0.74]),
            a.sin() * r * rng.range([0.48, 0.74]),
        );
        if (pt[0] - anchor[0]).hypot(pt[1] - anchor[1]) < 3.4 {
            continue;
        }
        batch.lod(
            "mossy_stump",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.14, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.85, 1.18]))
                .with_tint(damp_wood),
        );
    }

    // 3. Shoreline breakup around the murky pool: dense reeds/sedge, mossy shore stones,
    //    and low floating leaf/scum pads near the muddy water edge (no hard flat edge!).
    let fen_stone_tint = rgb(148, 154, 140);
    for i in 0..28 {
        let a = i as f32 * TAU / 28.0 + rng.range([-0.14, 0.14]);
        let rad = r * rng.range([0.29, 0.42]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        batch.lod(
            "reed",
            i,
            Place::new(pt[0], y - 0.08, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.72, 1.25]))
                .with_tint(rgb(132, 146, 108)),
        );
    }
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0 + rng.range([-0.16, 0.16]);
        let rad = r * rng.range([0.28, 0.39]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        let s = rng.range([0.42, 0.88]);
        batch.lod(
            "mossy_boulder",
            i,
            Place::new(pt[0], y - 0.24 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.2, s * 0.52, s))
                .with_tint(fen_stone_tint),
        );
    }
    // Floating fallen leaves / muted pond-scum fronds resting along the shallows.
    let scum_tint = rgb(116, 126, 86);
    for i in 0..18 {
        let a = i as f32 * 2.39996 + rng.range([-0.2, 0.2]);
        let rad = r * rng.range([0.14, 0.31]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        if height(pt[0], pt[1]) < water_y {
            let s = rng.range([0.55, 1.05]);
            batch.lod(
                "fern",
                i,
                Place::new(pt[0], water_y + 0.015, pt[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(s, 0.07, s))
                    .with_tint(scum_tint),
            );
        }
    }

    // Outer mossy boulders & lush woodland ferns across the shaded slopes.
    for i in 0..14 {
        let a = i as f32 * TAU / 14.0 + rng.range([-0.15, 0.15]);
        let rad = rng.range([r * 0.44, r * 0.80]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        if (pt[0] - anchor[0]).hypot(pt[1] - anchor[1]) < 3.0 {
            continue;
        }
        let y = height(pt[0], pt[1]);
        let s = rng.range([0.75, 1.48]);
        batch.lod(
            "mossy_boulder",
            i,
            Place::new(pt[0], y - 0.30 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.15, s * 0.72, s))
                .with_tint(fen_stone_tint),
        );
    }
    for i in 0..38 {
        let a = i as f32 * 2.39996 + rng.range([-0.2, 0.2]);
        let rad = rng.range([r * 0.36, r * 0.85]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        batch.lod(
            "fern",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.04, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.85, 1.42])),
        );
    }

    // Forest-floor litter: fallen branches and twigs across the slopes (the paint-over's
    // floor is strewn with them; a bare floor reads as a park).
    for i in 0..34 {
        let a = i as f32 * 2.39996 + 0.7 + rng.range([-0.2, 0.2]);
        let rad = rng.range([r * 0.30, r * 0.86]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        if y < water_y + 0.05 || (pt[0] - anchor[0]).hypot(pt[1] - anchor[1]) < 2.0 {
            continue;
        }
        let len = rng.range([0.16, 0.34]);
        let girth = rng.range([0.10, 0.18]);
        batch.lod(
            "pine_log",
            i,
            Place::new(pt[0], y - 0.02, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(girth, girth, len))
                .with_tint(damp_wood),
        );
    }

    // 4. Low drifting cool greenish-grey ground mist particles reinforcing `LocalFog`.
    let mist = ParticleEmitter::new(Vec3::new(cx, cy + 0.55, cz))
        .with_rate(14.0)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(10.0, 0.75, 10.0))
        .with_velocity(Vec3::new(0.14, 0.06, 0.10))
        .with_velocity_jitter(Vec3::new(0.18, 0.06, 0.18))
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Alpha)
        .with_color(Color::rgba(150, 168, 156, 46))
        .with_secondary_color(Color::rgba(136, 156, 146, 16))
        .with_size(2.6)
        .with_size_variation(0.4)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_lifetime(7.0)
        .with_drag(0.45);
    world.particles_mut().start(mist)?;

    // 5. Two tiny low-lux bioluminescent fungal alcoves sheltered by angular mossy
    //    granite boulders with tucked `prop_spider_web_funnel.glb` & `prop_spider_cocoon.glb`.
    for (hi, (lx, lz, col, intensity, range)) in [
        (-4.8, -5.8, rgb(58, 168, 160), 1.9, 7.0),
        (5.0, -5.0, rgb(201, 140, 62), 1.9, 7.0),
    ]
    .into_iter()
    .enumerate()
    {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        for &(ox, oz, s) in &[
            (-1.55, -0.75, 0.95),
            (1.55, -0.75, 0.92),
            (0.0, -1.55, 1.12),
        ] {
            let mp = p.world_xz(lx + ox, lz + oz);
            batch.lod(
                "mossy_boulder",
                hi * 3 + 1,
                Place::new(mp[0], height(mp[0], mp[1]) - 0.30 * s, mp[1])
                    .with_yaw_deg(p.spec.yaw_deg + ox * 40.0)
                    .with_stretch(Vec3::new(s * 1.12, s * 0.78, s))
                    .with_tint(fen_stone_tint),
            );
        }
        let fp = p.world_xz(lx, lz - 0.55);
        batch.prop(
            "shelf_fungi",
            Place::new(fp[0], height(fp[0], fp[1]) + 0.14, fp[1])
                .with_yaw_deg(p.spec.yaw_deg)
                .with_scale(0.95)
                .with_tint(col),
        );
        let wp = p.world_xz(lx + if hi == 0 { 0.85 } else { -0.85 }, lz - 0.4);
        batch.prop(
            "spider_web_funnel",
            Place::new(wp[0], height(wp[0], wp[1]) - 0.04, wp[1])
                .with_yaw_deg(p.spec.yaw_deg + if hi == 0 { 30.0 } else { -35.0 })
                .with_scale(0.92),
        );
        let cp = p.world_xz(lx + if hi == 0 { -0.7 } else { 0.7 }, lz - 0.25);
        batch.prop(
            "spider_cocoon",
            Place::new(cp[0], height(cp[0], cp[1]) - 0.02, cp[1])
                .with_yaw_deg(p.spec.yaw_deg + 45.0)
                .with_scale(0.95),
        );
        world.add_lamp(Lamp::point(
            Vec3::new(pt[0], y + 0.45, pt[1]),
            col,
            intensity,
            range,
        ))?;
    }

    // 6. Foreground human-scale anchor: textured 2.9 MB `prop_forester_cart.glb`
    //    seated cleanly on the rim, with `prop_crypt_lantern.glb` beside it.
    let ay = height(anchor[0], anchor[1]);
    batch.prop(
        "cart",
        Place::new(anchor[0], ay - 0.03, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg - 42.0)
            .with_pitch_deg(2.0)
            .with_scale(1.18),
    );
    let lan = [anchor[0] - 0.95, anchor[1] + 0.55];
    batch.prop(
        "crypt_lantern",
        Place::new(lan[0], height(lan[0], lan[1]) - 0.02, lan[1])
            .with_yaw_deg(p.spec.yaw_deg + 20.0)
            .with_scale(0.95),
    );
    world.add_collider_box(
        Place::new(anchor[0], ay + 0.7, anchor[1]),
        Vec3::new(1.3, 0.8, 1.0),
    )?;
    Ok(())
}

/// 4. The Sheared Ring: stepped 3D Age II Silver Concord limestone seat block
/// terrace (`concord_ashlar` individual blocks with recessed joints + `masonry_box`
/// stairs/piers + raised 3D concentric stone ring blocks + real 3D `LedgeGrowth`
/// joint grass tufts, ZERO flat painted rings or moss blotch decals), weathered
/// limestone rubble, 8 QA-green `prop_concord_column_base.glb` columns with
/// matching-diameter upgraded fluted chipped mossy `prop_concord_column_drum.glb`
/// segments hovering overhead (ZERO floating halo rings), and `prop_waypost_lantern.glb`
/// seated flush on the entrance pier.
fn spawn_updraft_monoliths(
    world: &mut World,
    p: &PlannedPocket,
    assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
    floaters: &mut Vec<Floater>,
    anomalies: &mut Vec<AnomalySite>,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    let terrace_place = Place::new(cx, cy, cz).with_yaw_deg(p.spec.yaw_deg);

    // 1. Textured Silver Concord stepped stone block terrace, stairs, piers,
    //    raised 3D concentric ring blocks, and lush 3D `LedgeGrowth` joint grass.
    for mesh in [
        &assets.sheared_ring_terrace_ashlar,
        &assets.sheared_ring_terrace_blocks,
        &assets.sheared_ring_terrace_flags,
    ] {
        let e = world.spawn_prepared(mesh.clone());
        world.set_place(e, terrace_place)?;
    }
    let ledge_id = world.spawn_lod_prepared(assets.sheared_ring_terrace_ledge.clone())?;
    world.set_lod_places(ledge_id, &[terrace_place])?;

    // Generous grass/fern tufts sprouting through court joints, missing-block gaps & rim.
    let dry_tuft = rgb(138, 146, 88);
    for i in 0..42 {
        let a = i as f32 * TAU / 42.0 + rng.range([-0.08, 0.08]);
        let rad = match i % 5 {
            0 => 2.85,
            1 => 5.38,
            2 => 8.95,
            3 => 10.75,
            _ => 14.55,
        };
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        if i % 3 == 0 {
            batch.lod(
                "fern",
                i,
                Place::new(pt[0], y - 0.04, pt[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.38, 0.68])),
            );
        } else {
            batch.lod(
                "reed",
                i,
                Place::new(pt[0], y - 0.05, pt[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(0.48, rng.range([0.22, 0.40]), 0.48))
                    .with_tint(dry_tuft),
            );
        }
    }

    // Weathered limestone rubble chunks scattered beside missing seat/ring blocks
    // both inside the court and along the outer terrace steps.
    for i in 0..28 {
        let a = i as f32 * TAU / 28.0 + rng.range([-0.18, 0.18]);
        let rad = if i % 3 == 0 {
            rng.range([5.4, 10.6])
        } else {
            rng.range([14.6, 18.4])
        };
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        let s = rng.range([0.32, 0.82]);
        batch.lod(
            "concord_block_rock",
            i,
            Place::new(pt[0], y - 0.16 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_pitch_deg(rng.range([-12.0, 12.0]))
                .with_stretch(Vec3::new(s * 1.15, s * 0.62, s)),
        );
    }

    // 2. 8 Age II Silver Concord columns: `prop_concord_column_base.glb` on the
    //    ring + gently bobbing multi-material `prop_concord_column_drum.glb`
    //    suspended overhead at matching shaft scale!
    let center3 = Vec3::new(cx, cy, cz);
    let col_r = 8.4f32;
    let perches = p.perches(height);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + PI / 8.0;
        let pt = p.world_xz(a.cos() * col_r, a.sin() * col_r);
        let gy = height(pt[0], pt[1]);
        let col_yaw = (a.to_degrees() + p.spec.yaw_deg).rem_euclid(360.0);
        let base_scale = 1.18 + (i % 3) as f32 * 0.10;
        let lower_top_y = gy - 0.06 + 2.966 * base_scale;
        let gap = 1.85 + ((i + 1) % 3) as f32 * 0.48;
        let drum_scale = base_scale;

        batch.prop(
            "concord_column_base",
            Place::new(pt[0], gy - 0.06, pt[1])
                .with_yaw_deg(col_yaw)
                .with_scale(base_scale),
        );
        world.add_collider_box(
            Place::new(pt[0], gy + 1.6, pt[1]),
            Vec3::new(0.75, 1.7, 0.75),
        )?;

        // Floating upper column drum (all submeshes animated together).
        let base_pos = Vec3::new(pt[0], lower_top_y + gap, pt[1]);
        for drum_mesh in &assets.props["concord_column_drum"] {
            let entity = world.spawn_prepared(drum_mesh.clone());
            world.set_place(
                entity,
                Place::new(base_pos.x, base_pos.y, base_pos.z)
                    .with_yaw_deg(col_yaw)
                    .with_scale(drum_scale),
            )?;
            floaters.push(Floater {
                entity,
                pocket_center: center3,
                kind: FloaterKind::Bob {
                    base_pos,
                    base_yaw: col_yaw,
                    phase: i as f32 * 0.9,
                    bob_amp: 0.20 + (i % 2) as f32 * 0.07,
                    bob_speed: 0.65 + (i % 3) as f32 * 0.12,
                    sway_deg: 2.0,
                    scale: drum_scale,
                },
            });
        }
    }

    // Place a weathered harpy/bird `prop_roost_nest.glb` cleanly atop a high monolith perch!
    if let Some(nest_perch) = perches.get(2).or_else(|| perches.first()) {
        batch.prop(
            "roost_nest",
            Place::new(nest_perch.at[0], nest_perch.at[1] - 0.04, nest_perch.at[2])
                .with_yaw_deg(nest_perch.yaw_deg)
                .with_scale(0.84),
        );
    }

    anomalies.push(AnomalySite {
        center: center3,
        lamp: None,
        seam_lines: Vec::new(),
        resonance_pos: Vec3::new(cx, cy + 2.5, cz),
        resonance_spread: Vec3::new(8.0, 2.8, 8.0),
        resonance_emitter: None,
        last_boost: 0.0,
    });

    // Subtle rising silver-dust motes inside the ring.
    let motes = ParticleEmitter::new(Vec3::new(cx, cy + 2.2, cz))
        .with_rate(6.0)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(7.5, 2.5, 7.5))
        .with_velocity(Vec3::new(0.0, 0.25, 0.0))
        .with_velocity_jitter(Vec3::new(0.06, 0.08, 0.06))
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Additive)
        .with_color(Color::rgba(180, 206, 240, 138))
        .with_secondary_color(Color::rgba(150, 180, 224, 55))
        .with_size(0.04)
        .with_size_variation(0.5)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_lifetime(5.0)
        .with_drag(0.2)
        .with_emissive_intensity(1.25);
    world.particles_mut().start(motes)?;

    // 3. Human-scale foreground anchor: QA-green `prop_waypost_lantern.glb`
    //    seated flush atop the right entrance pier.
    let pier_pt = p.world_xz(2.6, 13.8);
    let pier_top_y = cy + 1.12;
    batch.prop(
        "waypost_lantern",
        Place::new(pier_pt[0], pier_top_y, pier_pt[1])
            .with_yaw_deg(p.spec.yaw_deg + 180.0)
            .with_scale(1.0),
    );
    world.add_lamp(
        Lamp::fire(Vec3::new(pier_pt[0], pier_top_y + 2.0, pier_pt[1]))
            .intensity(2.8)
            .range(9.0),
    )?;
    Ok(())
}

/// 5. The Star-Glass Thicket: irregular multi-scale `alkali_crust` salt pan
/// broken up with dust & dark mud, 11 thicker gnarled dead `Olive`/`Oak`/`Acacia`
/// snags (`scale 1.05..1.45`) with glinting star-glass crystal clusters growing
/// along their main branch forks, and mixed tall (`1.30..1.85`) and broken low
/// (`0.45..0.85`) Fresnel-translucent `prop_star_glass_cluster.glb` eruptions
/// (ZERO matte lilac tint!).
fn spawn_glass_orchard(
    world: &mut World,
    p: &PlannedPocket,
    _assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    // Dark obsidian roots under the glass (the paint-over): the cluster base reads
    // pale white untinted; the star-glass shader keeps the crystals violet.
    let glass_root = rgb(104, 98, 112);

    // 1. 11 thicker gnarled dead desert snags (`Olive`, `Oak`, `Acacia` with
    //    sun-bleached smoky-silver bark) + glinting star-glass clusters mounted
    //    along main trunk & branch forks.
    let trees: [(f32, f32, f32, f32, usize); 11] = [
        (5.4, 3.2, 1.32, 24.0, 0),
        (-6.2, -1.6, 1.26, 148.0, 1),
        (1.2, -8.6, 1.18, 262.0, 2),
        (-3.0, 7.4, 1.42, 78.0, 3),
        (9.4, -4.8, 1.24, 312.0, 4),
        (-9.6, 4.2, 1.15, 195.0, 0),
        (11.8, 2.8, 1.34, 62.0, 1),
        (-11.4, -5.4, 1.20, 224.0, 2),
        (3.8, 10.4, 1.12, 134.0, 3),
        (-2.2, -11.8, 1.28, 18.0, 4),
        (8.6, 8.2, 1.08, 286.0, 0),
    ];
    for (ti, &(lx, lz, scale, yaw, variant)) in trees.iter().enumerate() {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        batch.lod(
            "star_glass_snag",
            variant,
            Place::new(pt[0], y - 0.16, pt[1])
                .with_yaw_deg(p.spec.yaw_deg + yaw)
                .with_scale(scale),
        );
        world.add_collider_box(
            Place::new(pt[0], y + 1.5, pt[1]),
            Vec3::new(0.72 * scale, 1.5, 0.72 * scale),
        )?;
        // Glinting star-glass crystal clusters growing out of main trunk/branch forks.
        for b in 0..2 {
            let ba = (yaw + b as f32 * 145.0 + ti as f32 * 37.0).to_radians();
            let rad_off = 0.55 + b as f32 * 0.45;
            let bp = [pt[0] + ba.cos() * rad_off, pt[1] + ba.sin() * rad_off];
            let by = y + (1.65 + b as f32 * 0.85) * scale;
            batch.prop(
                "star_glass_cluster",
                Place::new(bp[0], by, bp[1])
                    .with_yaw_deg(p.spec.yaw_deg + yaw + b as f32 * 120.0)
                    .with_pitch_deg(rng.range([18.0, 42.0]))
                    .with_roll_deg(rng.range([-28.0, 28.0]))
                    .with_scale(rng.range([0.34, 0.52]))
                    .with_tint(glass_root),
            );
        }
    }

    // 2. Mixed tall (1.30..1.85) and broken low (0.45..0.85) Fresnel-translucent
    //    `prop_star_glass_cluster.glb` eruptions (ZERO matte lilac `.with_tint`!).
    let shard_spots: &[(f32, f32, f32, f32, f32)] = &[
        // Tall hero crystal spires catching afternoon sun glints
        (0.2, -1.2, 1.78, 55.0, 7.0),
        (3.8, 4.6, 1.54, 18.0, 6.0),
        (-4.6, -0.4, 1.66, 75.0, 8.0),
        (7.8, -3.4, 1.48, 22.0, 9.0),
        (-1.4, 6.2, 1.38, 290.0, 6.0),
        (-0.8, -6.8, 1.42, 48.0, -6.0),
        (-8.4, 2.6, 1.32, 140.0, 8.0),
        (3.1, -2.8, 1.36, 304.0, 5.0),
        // Broken low crystal clusters & shattered stubs across the pan
        (6.8, 1.5, 0.72, 132.0, -14.0),
        (4.6, 0.9, 0.56, 244.0, 18.0),
        (-7.4, -3.2, 0.78, 210.0, -12.0),
        (-5.2, -4.1, 0.52, 315.0, 15.0),
        (2.8, -7.2, 0.64, 165.0, 11.0),
        (-4.8, 8.2, 0.68, 112.0, -16.0),
        (10.6, -6.0, 0.76, 188.0, -9.0),
        (-1.6, 2.4, 0.82, 198.0, -12.0),
        (1.8, 3.0, 0.48, 84.0, 22.0),
        (-2.8, -3.6, 0.54, 272.0, -19.0),
    ];
    for &(lx, lz, scale, yaw, pitch) in shard_spots {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        batch.prop(
            "star_glass_cluster",
            Place::new(pt[0], y - 0.14 * scale, pt[1])
                .with_yaw_deg(p.spec.yaw_deg + yaw)
                .with_pitch_deg(pitch)
                .with_roll_deg(rng.range([-8.0, 8.0]))
                .with_scale(scale)
                .with_tint(glass_root),
        );
    }
    // Shed shards: small crystal chips strewn over the pan around the eruptions
    // (the paint-over's floor glitters with them; a clean pan reads as a stage).
    for i in 0..40 {
        let a = i as f32 * 2.39996 + rng.range([-0.3, 0.3]);
        let rad = rng.range([1.5, p.spec.radius_m * 0.8]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        batch.prop(
            "star_glass_cluster",
            Place::new(pt[0], y - 0.03, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_pitch_deg(rng.range([-70.0, 70.0]))
                .with_roll_deg(rng.range([-40.0, 40.0]))
                .with_scale(rng.range([0.10, 0.20]))
                .with_tint(glass_root),
        );
    }

    // 3. Angular red sandstone rim ledges framing the salt pan.
    let red_rock = rgb(192, 112, 76);
    for i in 0..18 {
        let a = i as f32 * TAU / 18.0 + rng.range([-0.12, 0.12]);
        let rad = p.spec.radius_m * rng.range([0.74, 0.96]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad * 1.08);
        let y = height(pt[0], pt[1]);
        let s = rng.range([1.15, 2.25]);
        batch.lod(
            if i % 2 == 0 {
                "granite_slab"
            } else {
                "granite_block"
            },
            i,
            Place::new(pt[0], y - 0.42 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.25, s * 0.65, s))
                .with_tint(red_rock),
        );
    }

    // 4. Foreground human-scale anchor: naturally weathered `prop_stone_cairn.glb`
    //    seated visibly on a red-sandstone rim outcrop ledge.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    for &(ox, oz, s, yaw) in &[
        (-1.25, -0.35, 1.55f32, 22.0f32),
        (1.10, -0.55, 1.25, 148.0),
        (-0.20, -1.05, 1.30, 76.0),
    ] {
        let rp = [anchor[0] + ox, anchor[1] + oz];
        batch.lod(
            "granite_slab",
            0,
            Place::new(rp[0], height(rp[0], rp[1]) - 0.16 * s, rp[1])
                .with_yaw_deg(p.spec.yaw_deg + yaw)
                .with_stretch(Vec3::new(s * 1.35, s * 0.42, s * 1.05))
                .with_tint(red_rock),
        );
    }
    batch.prop(
        "stone_cairn",
        Place::new(anchor[0], ay - 0.04, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg + 145.0)
            .with_scale(0.92)
            .with_tint(rgb(184, 178, 170)),
    );
    world.add_collider_box(
        Place::new(anchor[0], ay + 0.55, anchor[1]),
        Vec3::new(0.55, 0.65, 0.55),
    )?;
    Ok(())
}

/// 6. The Cinder Swath: soft powdery `pocket_ash_soft` + bare soil + returning
/// outer green floor, 34 full-black Engine 0.294 alligator-charred standing snags
/// of mixed heights, a perimeter ring of 22 scorched-crown edge pines bridging
/// into the healthy forest, 18 alligator-charred split fallen logs
/// (`prop_charred_log_split.glb` — ZERO smooth rust-red pipes!), dense sunlit
/// drifts of vivid magenta `plant_fireweed_drift.glb`, angular weathered granite
/// boulders, and charred foreground `prop_timber_warning_post.glb`.
fn spawn_wildfire_scar(
    world: &mut World,
    p: &PlannedPocket,
    _assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let r = p.spec.radius_m;
    let long_r = r * p.spec.aspect.max(1.0);

    // Track standing snags, boulders, and the warning post so fallen logs never clip trunks.
    let mut obstacles: Vec<([f32; 2], f32)> = Vec::new();

    // 1. 34 full-black alligator-charred standing snags of mixed heights (`0.45..1.25`),
    //    keeping a crisp foreground sightline down the center while packing the burn lane.
    for i in 0..34 {
        let mut lx = rng.range([-r * 0.86, r * 0.86]);
        let lz = -long_r * 0.78 + (i as f32 / 33.0) * long_r * 1.56 + rng.range([-1.8, 1.8]);
        // Keep the immediate foreground camera lane clear (`lz < -long_r * 0.42`)
        if lz < -long_r * 0.40 && lx.abs() < 5.4 {
            lx = if i % 2 == 0 {
                rng.range([5.8, r * 0.85])
            } else {
                rng.range([-r * 0.85, -5.8])
            };
        }
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        let scale = rng.range([0.45, 1.25]);
        obstacles.push((pt, 1.8));
        batch.lod(
            "charred_snag",
            i,
            Place::new(pt[0], y - 0.18, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_pitch_deg(rng.range([-4.0, 4.0]))
                .with_scale(scale),
        );
    }

    // 1b. Perimeter ring of 22 scorched-crown edge pines (`char_m = 3.8..5.2`,
    //     `sickly = 0.8`, `sparse = 0.55`) bridging the burn swath cleanly into the green woods.
    for i in 0..22 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = side * rng.range([r * 0.82, r * 1.28]);
        let lz = -long_r * 0.82 + (i as f32 / 21.0) * long_r * 1.64 + rng.range([-2.0, 2.0]);
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        obstacles.push((pt, 2.0));
        batch.lod(
            "scorched_edge_tree",
            i,
            Place::new(pt[0], y - 0.18, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.82, 1.24])),
        );
    }

    // 2. Angular weathered granite boulders framing the foreground & margins.
    for i in 0..10 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let pt = p.world_xz(
            side * rng.range([r * 0.38, r * 0.88]),
            rng.range([-long_r * 0.65, long_r * 0.70]),
        );
        let s = rng.range([0.85, 1.65]);
        obstacles.push((pt, 1.5 * s + 1.0));
        batch.lod(
            if i % 2 == 0 {
                "granite_block"
            } else {
                "granite_slab"
            },
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.34 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.15, s * 0.72, s))
                .with_tint(rgb(138, 136, 132)),
        );
    }

    // 3. Foreground human-scale anchor: charred `prop_timber_warning_post.glb`
    //    flanked by an angular weathered granite outcrop.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    obstacles.push((anchor, 2.8));
    batch.prop(
        "timber_warning_post",
        Place::new(anchor[0], ay - 0.06, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg + 170.0)
            .with_scale(1.52)
            .with_tint(rgb(164, 152, 138)),
    );
    world.add_collider_box(
        Place::new(anchor[0], ay + 0.85, anchor[1]),
        Vec3::new(0.28, 0.95, 0.28),
    )?;
    let rp = [anchor[0] - 2.0, anchor[1] + 0.5];
    obstacles.push((rp, 2.6));
    batch.lod(
        "granite_block",
        1,
        Place::new(rp[0], height(rp[0], rp[1]) - 0.35, rp[1])
            .with_yaw_deg(p.spec.yaw_deg + 40.0)
            .with_stretch(Vec3::new(1.3, 0.75, 1.1))
            .with_tint(rgb(138, 134, 128)),
    );

    // 4. Alligator-charred split fallen logs (`prop_charred_log_split.glb`, 5.04 m
    //    along +X, min.y = 0, charred_bark + heartwood PBR — ZERO smooth rust pipes!)
    //    grounded cleanly along the terrain slope at varied lengths & scales.
    let clear_of_obstacles = |pt: [f32; 2], pad: f32| {
        obstacles
            .iter()
            .all(|&(op, orad)| (pt[0] - op[0]).hypot(pt[1] - op[1]) >= orad + pad)
    };
    let mut placed_logs: Vec<[f32; 2]> = Vec::new();
    for attempt in 0..64 {
        if placed_logs.len() >= 18 {
            break;
        }
        let lx = rng.range([-r * 0.62, r * 0.62]);
        let lz = -long_r * 0.64
            + ((attempt % 18) as f32 / 17.0) * long_r * 1.28
            + rng.range([-2.0, 2.0]);
        let sc_len = rng.range([0.74, 1.28]);
        let sc_thick = rng.range([0.82, 1.32]);
        let half = 2.52 * sc_len;
        let ang = if attempt % 3 == 0 {
            rng.range([0.65, 1.35])
        } else if attempt % 3 == 1 {
            rng.range([-1.35, -0.65])
        } else {
            rng.range([-0.45, 0.45])
        };
        let a = p.world_xz(lx - ang.sin() * half, lz - ang.cos() * half);
        let b = p.world_xz(lx + ang.sin() * half, lz + ang.cos() * half);
        let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        if !clear_of_obstacles(a, 0.45)
            || !clear_of_obstacles(b, 0.45)
            || !clear_of_obstacles(m, 0.65)
        {
            continue;
        }
        let ya = height(a[0], a[1]);
        let yb = height(b[0], b[1]);
        let ym = height(m[0], m[1]);
        if (ym - (ya + yb) * 0.5).abs() > 0.22 {
            continue;
        }
        let d = Vec3::new(b[0] - a[0], yb - ya, b[1] - a[1]);
        let horiz = d.x.hypot(d.z).max(1e-3);
        let yaw = (-d.z).atan2(d.x).to_degrees();
        let roll = d.y.atan2(horiz).to_degrees();
        let base_y = ((ya + yb) * 0.5).min(ym) - 0.08 * sc_thick;
        batch.prop(
            "charred_log_split",
            Place::new(m[0], base_y, m[1])
                .with_yaw_deg(yaw)
                .with_roll_deg(roll)
                .with_stretch(Vec3::new(sc_len, sc_thick, sc_thick)),
        );
        placed_logs.push(m);
    }

    // Full-black alligator-charred jagged stumps across the burn floor.
    for i in 0..14 {
        let lx = rng.range([-r * 0.72, r * 0.72]);
        let lz = rng.range([-long_r * 0.72, long_r * 0.72]);
        let pt = p.world_xz(lx, lz);
        if !clear_of_obstacles(pt, 0.5) {
            continue;
        }
        batch.lod(
            "charred_stump",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.14, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.82, 1.24])),
        );
    }

    // 5. Dense, sunlit drifts of vivid magenta `plant_fireweed_drift.glb` (the
    //    pocket's signature color note!) along sunlit ash margins, beside charred
    //    split logs, and framing the foreground warning post.
    // Drifts, not single stems: 32 clumps of three along both margins.
    for i in 0..96 {
        let clump = i / 3;
        let side = if clump % 2 == 0 { 1.0 } else { -1.0 };
        let mut crng = Rng::new(p.spec.seed ^ (0xF17E_0000 + clump as u64));
        let lx = side * crng.range([r * 0.22, r * 0.92]) + rng.range([-1.3, 1.3]);
        let lz = -long_r * 0.76
            + (clump as f32 / 31.0) * long_r * 1.52
            + crng.range([-2.2, 2.2])
            + rng.range([-1.3, 1.3]);
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        batch.prop(
            "fireweed_drift",
            Place::new(pt[0], y - 0.05, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.88, 1.42])),
        );
    }
    // Companion fireweed drifts sprouting directly beside fallen charred logs & warning post.
    for (li, &lm) in placed_logs.iter().enumerate() {
        if li % 2 == 0 {
            let a = rng.range([0.0, TAU]);
            let fp = [lm[0] + a.cos() * 1.15, lm[1] + a.sin() * 1.15];
            batch.prop(
                "fireweed_drift",
                Place::new(fp[0], height(fp[0], fp[1]) - 0.04, fp[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.92, 1.38])),
            );
        }
    }
    for &(ox, oz, sc) in &[
        (-1.45f32, -1.35f32, 1.22f32),
        (1.35, -0.85, 1.12),
        (-2.85, 1.65, 1.32),
        (2.65, 2.20, 1.18),
    ] {
        let fp = [anchor[0] + ox, anchor[1] + oz];
        batch.prop(
            "fireweed_drift",
            Place::new(fp[0], height(fp[0], fp[1]) - 0.04, fp[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(sc),
        );
    }

    // Returning pioneer bracken ferns & golden grass tufts along the outer margins.
    let meadow_straw = rgb(178, 166, 108);
    let dry_olive = rgb(138, 146, 98);
    for i in 0..36 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = side * rng.range([r * 0.44, r * 0.96]);
        let lz = rng.range([-long_r * 0.82, long_r * 0.82]);
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        if i % 2 == 0 {
            batch.lod(
                "fern",
                i,
                Place::new(pt[0], y - 0.04, pt[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.55, 0.92]))
                    .with_tint(dry_olive),
            );
        } else {
            let w = rng.range([0.42, 0.68]);
            let h = rng.range([0.34, 0.56]);
            batch.lod(
                "reed",
                i,
                Place::new(pt[0], y - 0.05, pt[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(w, h, w))
                    .with_tint(meadow_straw),
            );
        }
    }
    Ok(())
}

// --------------------------------------------------- frontier & roadside vignettes

fn spawn_burned_cart(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    let char_tint = rgb(92, 82, 74);
    batch.prop(
        "cart",
        Place::new(cx, cy - 0.04, cz)
            .with_yaw_deg(p.spec.yaw_deg)
            .with_roll_deg(32.0)
            .with_scale(1.22)
            .with_tint(char_tint),
    );
    for &(lx, lz, yaw, roll, prop) in &[
        (2.2, 0.8, 35.0, 86.0, "barrel"),
        (-1.9, 1.5, 120.0, 10.0, "barrel"),
        (1.4, -1.8, 70.0, 0.0, "crate_prop"),
        (-1.2, -1.4, 20.0, 0.0, "bone_pile"),
    ] {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        batch.prop(
            prop,
            Place::new(pt[0], y - 0.03, pt[1])
                .with_yaw_deg(yaw)
                .with_roll_deg(roll)
                .with_scale(1.1)
                .with_tint(char_tint),
        );
    }
    world.add_collider_box(Place::new(cx, cy + 0.65, cz), Vec3::new(1.5, 0.75, 1.1))?;
    Ok(())
}

fn spawn_felled_barricade(
    world: &mut World,
    p: &PlannedPocket,
    assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let timber = rgb(162, 138, 112);
    for (i, &(lz, thick)) in [(-0.45, 1.15), (0.35, 1.05), (0.0, 0.95)]
        .iter()
        .enumerate()
    {
        let a = p.world_xz(-3.6, lz);
        let b = p.world_xz(3.6, lz + 0.3);
        place_fallen_log(batch, assets, i, a, b, thick, timber, height);
    }
    // Gnoll/frontier timber palisade wall section braced behind the felled logs.
    let [cx, cz] = p.spec.at;
    let pal_pt = p.world_xz(0.0, 0.9);
    batch.prop(
        "gnoll_palisade",
        Place::new(pal_pt[0], height(pal_pt[0], pal_pt[1]) - 0.12, pal_pt[1])
            .with_yaw_deg(p.spec.yaw_deg)
            .with_scale(0.85),
    );
    world.add_collider_box(
        Place::new(cx, height(cx, cz) + 0.6, cz).with_yaw_deg(p.spec.yaw_deg),
        Vec3::new(3.6, 0.7, 0.9),
    )?;
    Ok(())
}

fn spawn_redjaw_warning(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    for &(lx, lz, s) in &[(0.0, 0.0, 0.95), (-2.2, 1.1, 0.78), (2.3, -0.8, 0.82)] {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        batch.prop(
            "gnoll_totem",
            Place::new(pt[0], y - 0.08, pt[1])
                .with_yaw_deg(p.spec.yaw_deg + lx * 14.0)
                .with_scale(s),
        );
    }
    let bp = p.world_xz(0.8, 0.9);
    batch.prop(
        "bone_pile",
        Place::new(bp[0], height(bp[0], bp[1]) - 0.03, bp[1])
            .with_yaw_deg(p.spec.yaw_deg + 45.0)
            .with_scale(1.35),
    );
    let [cx, cz] = p.spec.at;
    world.add_collider_box(
        Place::new(cx, height(cx, cz) + 1.2, cz),
        Vec3::new(0.45, 1.3, 0.45),
    )?;
    Ok(())
}

fn spawn_lumber_stack(
    world: &mut World,
    p: &PlannedPocket,
    assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    let peeled = rgb(196, 168, 128);
    // Stacked real Engine pine logs + work crate.
    for row in 0..2 {
        let count = 3 - row;
        for i in 0..count {
            let offset_x = (i as f32 - (count - 1) as f32 * 0.5) * 0.62;
            let lift = row as f32 * 0.42;
            let a = p.world_xz(offset_x, -2.0);
            let b = p.world_xz(offset_x, 2.0);
            let lod = &assets.pine_log[(row * 3 + i) % assets.pine_log.len()];
            let pa = Vec3::new(a[0], height(a[0], a[1]) + 0.16 + lift, a[1]);
            let pb = Vec3::new(b[0], height(b[0], b[1]) + 0.16 + lift, b[1]);
            let mid = (pa + pb) * 0.5;
            let d = pb - pa;
            let len = d.length().max(0.8);
            let yaw = (-d.z).atan2(d.x).to_degrees();
            batch.lod(
                "pine_log",
                row * 3 + i,
                Place::new(mid.x, mid.y, mid.z)
                    .with_yaw_deg(yaw)
                    .with_stretch(Vec3::new(
                        (len / lod.length_x.max(1.0)).clamp(0.5, 2.0),
                        0.92,
                        0.92,
                    ))
                    .with_tint(peeled),
            );
        }
    }
    let cp = p.world_xz(-1.8, 1.4);
    batch.prop(
        "crate_prop",
        Place::new(cp[0], height(cp[0], cp[1]) - 0.02, cp[1])
            .with_yaw_deg(p.spec.yaw_deg + 20.0)
            .with_scale(1.15),
    );
    world.add_collider_box(
        Place::new(cx, cy + 0.7, cz).with_yaw_deg(p.spec.yaw_deg),
        Vec3::new(1.1, 0.75, 2.0),
    )?;
    // Fresh-cut pine stumps nearby.
    for (i, &(lx, lz, s)) in [(2.6, 1.8, 1.05), (-2.8, -1.4, 1.18), (2.2, -2.2, 0.92)]
        .iter()
        .enumerate()
    {
        let pt = p.world_xz(lx, lz);
        batch.lod(
            "pine_stump",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.10, pt[1])
                .with_yaw_deg(i as f32 * 95.0)
                .with_scale(s),
        );
    }
    Ok(())
}

fn spawn_cold_camp(
    _world: &mut World,
    p: &PlannedPocket,
    assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    // Fire ring of real Engine granite boulders.
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        let pt = p.world_xz(a.cos() * 0.78, a.sin() * 0.78);
        batch.lod(
            "granite_boulder",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.08, pt[1])
                .with_yaw_deg(a.to_degrees())
                .with_scale(0.24)
                .with_tint(rgb(132, 128, 122)),
        );
    }
    // Camp crate, barrel, and quiet crypt lantern beside the ring.
    let cp = p.world_xz(1.4, 0.5);
    batch.prop(
        "crate_prop",
        Place::new(cp[0], height(cp[0], cp[1]) - 0.02, cp[1])
            .with_yaw_deg(p.spec.yaw_deg + 15.0)
            .with_scale(1.05),
    );
    let bp = p.world_xz(1.9, -0.4);
    batch.prop(
        "barrel",
        Place::new(bp[0], height(bp[0], bp[1]) - 0.02, bp[1])
            .with_yaw_deg(p.spec.yaw_deg)
            .with_scale(0.95),
    );
    batch.prop(
        "crypt_lantern",
        Place::new(cp[0], height(cp[0], cp[1]) + 0.56, cp[1])
            .with_yaw_deg(p.spec.yaw_deg)
            .with_scale(0.95),
    );
    // Hewn log bench.
    let a = p.world_xz(-1.6, -1.2);
    let b = p.world_xz(1.2, -1.6);
    place_fallen_log(batch, assets, 0, a, b, 0.85, rgb(162, 142, 118), height);
    Ok(())
}

fn spawn_concord_drum(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let [cx, cz] = p.spec.at;
    let cy = height(cx, cz);
    batch.prop(
        "concord_column_drum",
        Place::new(cx, cy + 0.42, cz)
            .with_yaw_deg(p.spec.yaw_deg)
            .with_pitch_deg(82.0)
            .with_scale(1.35),
    );
    world.add_collider_box(Place::new(cx, cy + 0.55, cz), Vec3::new(0.95, 0.65, 0.95))?;
    Ok(())
}

// --------------------------------------------------- wayfinding builders

fn spawn_signpost(
    world: &mut World,
    sp: &Signpost,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let [x, z] = sp.at;
    let y = height(x, z);
    let primary_yaw = sp.arms.first().map_or(0.0, |a| a.yaw_deg);
    batch.prop(
        "road_signpost",
        Place::new(x, y - 0.08, z)
            .with_yaw_deg(primary_yaw)
            .with_scale(1.12),
    );
    world.add_collider_box(Place::new(x, y + 1.3, z), Vec3::new(0.28, 1.35, 0.28))?;
    Ok(())
}

fn spawn_milestone(
    world: &mut World,
    ms: &Milestone,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let [x, z] = ms.at;
    let y = height(x, z);
    batch.prop(
        "concord_milestone",
        Place::new(x, y - 0.08, z)
            .with_yaw_deg(ms.yaw_deg)
            .with_scale(1.08),
    );
    world.add_collider_box(Place::new(x, y + 0.78, z), Vec3::new(0.38, 0.82, 0.38))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Host;
    use crate::space::LandSpace;
    use crate::world_map::Charting;
    use solvane_areas::continent::Continent;
    use solvane_areas::world::WorldMap;
    use solvane_areas::Area;
    use solvane_rules::Rules;
    use std::path::PathBuf;

    fn data_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    #[test]
    fn all_pocket_prop_glbs_are_present() {
        let game_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let missing = missing_files(&game_root);
        assert!(
            missing.is_empty(),
            "missing pocket prop .glb files: {missing:?}"
        );
        assert_eq!(POCKET_PROP_FILES.len(), 40);
    }

    /// Every dressing rule of a composed story pocket names a known prop or
    /// LOD family, and sensible numbers (a typo would only show in a run).
    #[test]
    fn composed_pocket_dressing_names_known_props_and_families() {
        let text = std::fs::read_to_string(data_dir().join("world/veridia/pockets.json")).unwrap();
        let file: solvane_areas::pockets::PocketsFile = serde_json::from_str(&text).unwrap();
        let mut composed = 0;
        for p in &file.pockets {
            if p.kind != PocketKind::Composed {
                assert!(
                    p.dress.is_empty() && p.parts.is_empty(),
                    "{}: dress/parts need kind composed",
                    p.id
                );
                continue;
            }
            composed += 1;
            assert!(
                !p.dress.is_empty(),
                "{}: a composed pocket needs dress",
                p.id
            );
            for (i, d) in p.dress.iter().enumerate() {
                assert!(
                    dress_target(&d.what).is_some(),
                    "{} dress {i}: unknown '{}'",
                    p.id,
                    d.what
                );
                assert!(
                    d.count >= 1 && d.scale[0] > 0.0 && d.scale[0] <= d.scale[1],
                    "{} dress {i}: count/scale",
                    p.id
                );
                if let Some([a, b]) = d.ring {
                    assert!(0.0 <= a && a <= b, "{} dress {i}: ring from..to", p.id);
                }
            }
        }
        assert_eq!(
            composed, 31,
            "the 25 story pockets of the pockets-and-life spec and 6 map landmarks"
        );
    }

    #[test]
    #[ignore = "slow: 389 ms here, over the 100 ms fast-test limit"]
    fn pocket_discovery_pins_and_one_time_xp_cannot_be_farmed() {
        let data = data_dir();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let base = Continent::new(map.clone(), Some(patch.clone()), 32.0);
        let plan = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());

        let mut charting = Charting::new(&map, &data).unwrap();
        let extra = pocket_map_places(&plan);
        assert_eq!(extra.len(), 6, "6 discoverable hero pockets");
        charting.add_places(extra);

        let rules: &'static Rules = Box::leak(Box::new(Rules::load(&data).unwrap()));
        let mut host = Host::new(
            rules,
            LandSpace {
                area: patch.clone(),
                continent: None,
            },
            patch.region_name(),
            patch.sites(),
        );
        let me = host.join("TestScout", [0.0, 0.0, 0.0], 0.0);
        let xp_before = host.player(me).unwrap().kit.xp;

        let crown = plan.find("crown_scar").unwrap();
        let found = charting.update_found(&[(me.0, crown.spec.at)]);
        assert!(
            found.iter().any(|(id, _)| id == "crown_scar"),
            "walking into crown_scar charts it: {found:?}"
        );
        assert!(charting.chart.places.contains("crown_scar"));

        let reward = discovery_xp_for(&plan, "crown_scar");
        assert!(
            reward >= 15.0 && reward <= 45.0,
            "modest discovery xp: {reward}"
        );
        assert!(host.discover_with_xp(me, "crown_scar", &crown.spec.name, reward));
        let xp_after = host.player(me).unwrap().kit.xp;
        assert!(
            xp_after > xp_before,
            "first discovery grants XP ({xp_before} -> {xp_after})"
        );

        // Second discovery attempt (revisit / reload) must award zero additional XP.
        assert!(!host.discover_with_xp(me, "crown_scar", &crown.spec.name, reward));
        assert_eq!(host.player(me).unwrap().kit.xp, xp_after);
        assert!(charting.update_found(&[(me.0, crown.spec.at)]).is_empty());
    }

    #[test]
    #[ignore = "slow: 386 ms here, over the 100 ms fast-test limit"]
    fn lore_inspection_and_signpost_formatting_are_grounded() {
        assert_eq!(cardinal_name(0.0), "south");
        assert_eq!(cardinal_name(90.0), "east");
        assert_eq!(cardinal_name(180.0), "north");
        assert_eq!(cardinal_name(270.0), "west");
        assert!(format_distance(240.0).contains("paces"));
        assert!(format_distance(1800.0).contains("leagues"));

        let data = data_dir();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let base = Continent::new(map, Some(patch), 32.0);
        let plan = PocketPlan::load(&data, "veridia", &base).unwrap();

        let sp = plan.wayfinding.signposts.first().expect("a road signpost");
        let clue = signpost_inspectable(sp);
        assert!(!clue.body.is_empty());
        assert!(clue.body.contains("leagues") || clue.body.contains("paces"));

        let ms = plan
            .wayfinding
            .milestones
            .first()
            .expect("a Concord milestone");
        let ms_clue = milestone_inspectable(ms);
        assert!(ms_clue.title.starts_with("Concord Milestone "));
        assert!(ms_clue.body.contains(&ms.near_place));
    }

    #[test]
    #[ignore = "slow: 381 ms here, over the 100 ms fast-test limit"]
    fn pocket_air_and_murky_water_blend_smoothly_near_hollow() {
        let data = data_dir();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let base_c = Continent::new(map, Some(patch), 32.0);
        let plan = PocketPlan::load(&data, "veridia", &base_c).unwrap();
        let base_air = Air {
            haze: 4.0,
            haze_height_m: Some(1200.0),
            distance_scale: 10.0,
            ground: Some([120, 120, 110]),
        };
        let hollow = plan.find("pale_rot_grove").unwrap();
        let inside = blend_air(&plan, &base_air, hollow.spec.at[0], hollow.spec.at[1]);
        assert!(inside.haze > base_air.haze + 4.0);
        let far = blend_air(&plan, &base_air, 0.0, 0.0);
        assert_eq!(far, base_air);

        let light = crate::look::LightFile::load(&data.join("looks/light.json")).unwrap();
        let (key, w) = plan
            .water_tint_at(hollow.spec.at[0], hollow.spec.at[1])
            .expect("pale_rot_grove has local murky water tint");
        assert!(w > 0.99);
        assert!(
            light.water.contains_key(key),
            "light.json water map missing key '{key}'"
        );
        assert!(plan.water_tint_at(0.0, 0.0).is_none());
    }
}
