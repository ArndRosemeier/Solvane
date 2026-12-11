//! Data-driven micro-recipes (`pockets`), causal frontier spillover vignettes,
//! diegetic road wayfinding (signposts & Concord milestones), local atmosphere
//! blending, positional audio registration, and inspectable lore clues in Engine.
//!
//! Pure layout, terrain shaping, and water surface levels live in
//! [`solvane_areas::pockets`]. Heavy asset work (loading all 16 QA-green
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
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/props")
}

/// All 16 QA-green `AssetGenerator` `.glb` props used by Veridia pockets,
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
    ("cart", "pockets/prop_cart.glb"),
    ("barrel", "pockets/prop_barrel.glb"),
    ("crate_prop", "pockets/prop_crate.glb"),
    ("bone_pile", "pockets/prop_bone_pile.glb"),
    ("crypt_lantern", "pockets/prop_crypt_lantern.glb"),
    ("gnoll_palisade", "gnoll/palisade.glb"),
    ("gnoll_totem", "gnoll/totem.glb"),
];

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
    }
}

fn prepare_tree_lod(t: TreeModel, near_m: f32, mid_m: f32, far_m: f32) -> PreparedLod {
    let length_x = t
        .near
        .bounds()
        .map_or(4.2, |(mn, mx)| (mx.x - mn.x).max(0.5));
    PreparedLod {
        levels: vec![
            (t.near.prepare(), near_m),
            (t.mid.prepare(), mid_m),
            (t.far.prepare(), far_m),
        ],
        length_x,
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
        // Clear rock_model_with's dark grey vertex color so pale PBR sets like
        // travertine and Concord limestone render at true authored brightness.
        m.paint_all(rgb(255, 255, 255));
        layer.apply_scaled(m, tile_m)?;
        m.set_surface_material(sm);
    }
    Ok(())
}

fn apply_rock_surface(r: &mut RockModel, sm: SurfaceMaterial, tint_color: Option<Color>) {
    for m in [&mut r.near, &mut r.mid, &mut r.far] {
        m.set_surface_material(sm);
        if let Some(c) = tint_color {
            m.paint_all(c);
        }
    }
}

/// Remap an Engine `TreeModel`'s bark albedo texture into chalk-bleached
/// pale silver-grey deadwood while keeping its furrowed pine bark normal map.
fn bleach_tree_bark(t: &mut TreeModel) -> EngineResult<()> {
    for m in [&mut t.near, &mut t.mid, &mut t.far] {
        m.paint_all(rgb(255, 255, 255));
        if let Some(src) = m.albedo() {
            let mut rgba = Vec::with_capacity(src.rgba.len());
            for px in src.rgba.chunks_exact(4) {
                let lum = 0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32;
                let v = (lum * 0.62 + 122.0).clamp(64.0, 234.0);
                rgba.push((v * 1.01).min(255.0) as u8);
                rgba.push(v as u8);
                rgba.push((v * 0.96).min(255.0) as u8);
                rgba.push(px[3]);
            }
            m.set_albedo_map(AlbedoMap {
                width: src.width,
                height: src.height,
                rgba: rgba.into(),
            })?;
        }
    }
    Ok(())
}

/// Apply a crisp glossy smoky-silver/amethyst volcanic-glass look (both albedo
/// vitrification and low-roughness ORM) to an Engine `TreeModel` while preserving
/// its normal map, alpha-tested leaf cards, and surface overrides.
fn apply_volcanic_glass_look(t: &mut TreeModel) -> EngineResult<()> {
    let orm = AlbedoMap {
        width: 2,
        height: 2,
        // R=255 (AO 1.0), G=28 (roughness *= 0.11 -> crisp volcanic glass), B=92
        rgba: [255u8, 28, 92, 255].repeat(4).into(),
    };
    for m in [&mut t.near, &mut t.mid, &mut t.far] {
        if let Some(src) = m.albedo() {
            let mut rgba = Vec::with_capacity(src.rgba.len());
            for px in src.rgba.chunks_exact(4) {
                let lum = 0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32;
                let v = (lum * 0.82 + 74.0).clamp(38.0, 236.0);
                rgba.push((v * 0.95).min(255.0) as u8);
                rgba.push((v * 0.92).min(255.0) as u8);
                rgba.push((v * 1.06).min(255.0) as u8);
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

/// All pocket `.glb` props, Engine rock/vegetation LODs, and Concord masonry
/// prepared off the main thread during loading (mirroring `land::generate_models`
/// and `dungeon::DungeonProps`).
pub struct PocketAssets {
    props: BTreeMap<&'static str, PreparedMesh>,
    granite_boulder: Vec<PreparedLod>,
    granite_slab: Vec<PreparedLod>,
    granite_block: Vec<PreparedLod>,
    mossy_boulder: Vec<PreparedLod>,
    travertine_slab: Vec<PreparedLod>,
    travertine_boulder: Vec<PreparedLod>,
    concord_block_rock: Vec<PreparedLod>,
    crown_shard: Vec<PreparedLod>,
    crown_fragment: Vec<PreparedMesh>,
    fulgurite_spire: Vec<PreparedLod>,
    pine_log: Vec<PreparedLod>,
    pine_stump: Vec<PreparedLod>,
    bleached_log: Vec<PreparedLod>,
    bleached_stump: Vec<PreparedLod>,
    fern: Vec<PreparedLod>,
    reed: Vec<PreparedLod>,
    fireweed: Vec<PreparedLod>,
    gold_tuft: Vec<PreparedLod>,
    glass_acacia: Vec<PreparedLod>,
    glass_juniper: Vec<PreparedLod>,
    sheared_ring_terrace_ashlar: PreparedMesh,
    sheared_ring_terrace_blocks: PreparedMesh,
    sheared_ring_terrace_flags: PreparedMesh,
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
        // 1. Load & prepare all 16 QA-green AssetGenerator .glb props.
        let mut props = BTreeMap::new();
        for &(key, rel) in POCKET_PROP_FILES {
            let mesh =
                Model::load_with(props_root.join(rel), props_root, &EngineLimits::default())?;
            props.insert(key, mesh.prepare());
        }

        // 2. Load texture layers for travertine ledges & Concord masonry.
        let travertine_layer = TextureLayer::load(textures_dir.join("travertine"), 2.4)?;
        let concord_face_layer = TextureLayer::load(textures_dir.join("concord_face"), 1.4)?;

        // 3. Engine procedural rock families (2 deterministic variants each).
        let granite_boulder = build_all(&[601u32, 602], |&s| {
            rock_model_with(RockShape::Boulder, s, Some(NaturalLayer::RockFace))
        })?
        .into_iter()
        .map(|r| prepare_rock_lod(r, 1.4))
        .collect();

        let granite_slab = build_all(&[611u32, 612], |&s| {
            rock_model_with(RockShape::Slab, s, Some(NaturalLayer::RockFace))
        })?
        .into_iter()
        .map(|r| prepare_rock_lod(r, 1.4))
        .collect();

        let granite_block = build_all(&[621u32, 622], |&s| {
            rock_model_with(RockShape::Block, s, Some(NaturalLayer::RockFace))
        })?
        .into_iter()
        .map(|r| prepare_rock_lod(r, 1.2))
        .collect();

        let mut mossy_raw = build_all(&[631u32, 632], |&s| {
            rock_model_with(RockShape::Boulder, s, Some(NaturalLayer::RockFace))
        })?;
        for r in &mut mossy_raw {
            apply_rock_growth(
                r,
                Growth {
                    moss: 0.88,
                    lichen: 0.35,
                    stains: 0.45,
                },
            )?;
        }
        let mossy_boulder = mossy_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.3))
            .collect();

        let mut trav_slabs_raw = build_all(&[641u32, 642], |&s| {
            rock_model_with(RockShape::Slab, s, None)
        })?;
        for r in &mut trav_slabs_raw {
            apply_rock_layer(r, &travertine_layer, 2.4, 0.56)?;
        }
        let travertine_slab = trav_slabs_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.5))
            .collect();

        let mut trav_boulders_raw = build_all(&[651u32, 652], |&s| {
            rock_model_with(RockShape::Boulder, s, None)
        })?;
        for r in &mut trav_boulders_raw {
            apply_rock_layer(r, &travertine_layer, 2.2, 0.58)?;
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
                    moss: 0.14,
                    lichen: 0.22,
                    stains: 0.18,
                },
            )?;
        }
        let concord_block_rock = concord_rocks_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.1))
            .collect();

        // Pale Crown central shard: textured fractured rock spire with cool silver-slate
        // mineral shading and subtle daylight sheen (<= 0.20, never clipped white plastic!).
        let mut shards_raw = build_all(&[671u32, 672], |&s| {
            rock_model_with(RockShape::Spire, s, Some(NaturalLayer::RockFace))
        })?;
        for r in &mut shards_raw {
            apply_rock_surface(
                r,
                SurfaceMaterial {
                    roughness: 0.14,
                    metallic: 0.34,
                    emission: 0.16,
                    ..SurfaceMaterial::STONE
                },
                Some(rgb(184, 206, 232)),
            );
        }
        let crown_shard = shards_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 2.0))
            .collect();

        // Orbiting fractured stone chunks around the Crown-Scar shard.
        let mut frags_raw = build_all(&[681u32, 682], |&s| {
            rock_model_with(RockShape::Block, s, Some(NaturalLayer::RockFace))
        })?;
        let mut crown_fragment = Vec::with_capacity(frags_raw.len());
        for r in &mut frags_raw {
            r.near.paint_all(rgb(174, 180, 190));
            crown_fragment.push(r.near.clone().prepare());
        }

        // Dark glossy volcanic-glass fulgurite spires (zero neon, crisp specular).
        let mut fulg_raw = build_all(&[691u32, 692], |&s| {
            rock_model_with(RockShape::Spire, s, Some(NaturalLayer::RockFace))
        })?;
        for r in &mut fulg_raw {
            apply_rock_surface(
                r,
                SurfaceMaterial {
                    roughness: 0.12,
                    metallic: 0.42,
                    emission: 0.0,
                    ..SurfaceMaterial::STONE
                },
                Some(rgb(72, 68, 86)),
            );
        }
        let fulgurite_spire = fulg_raw
            .into_iter()
            .map(|r| prepare_rock_lod(r, 1.3))
            .collect();

        // 4. Engine procedural vegetation families.
        let pine_log = build_all(&[20u32, 21], |&k| log_model(TreeSpecies::Pine, k))?
            .into_iter()
            .map(|t| prepare_tree_lod(t, 45.0, 120.0, 320.0))
            .collect();

        let pine_stump = build_all(&[20u32, 21], |&k| stump_model(TreeSpecies::Pine, k))?
            .into_iter()
            .map(|t| prepare_tree_lod(t, 40.0, 100.0, 260.0))
            .collect();

        // Chalk-bleached deadwood bark for The Pale-Rot Hollow's standing snags.
        let mut bleached_log_raw = log_model(TreeSpecies::Pine, 23)?;
        bleach_tree_bark(&mut bleached_log_raw)?;
        let bleached_log = vec![prepare_tree_lod(bleached_log_raw, 45.0, 120.0, 320.0)];

        let mut bleached_stump_raw = stump_model(TreeSpecies::Pine, 23)?;
        bleach_tree_bark(&mut bleached_stump_raw)?;
        let bleached_stump = vec![prepare_tree_lod(bleached_stump_raw, 40.0, 100.0, 260.0)];

        let fern = build_all(&[20u32, 21], |&k| fern_model(k))?
            .into_iter()
            .map(|t| prepare_tree_lod(t, 24.0, 65.0, 130.0))
            .collect();

        let reed = build_all(&[20u32, 21], |&k| reed_model(k))?
            .into_iter()
            .map(|t| prepare_tree_lod(t, 28.0, 75.0, 160.0))
            .collect();

        let fireweed = build_all(&[30u32, 31], |&k| {
            shrub_model_in_bloom(k, Bloom::new(rgb(214, 88, 160), 0.98))
        })?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 30.0, 80.0, 180.0))
        .collect();

        let gold_tuft = build_all(&[40u32, 41], |&k| {
            shrub_model_in_bloom(k, Bloom::new(rgb(198, 166, 76), 0.94))
        })?
        .into_iter()
        .map(|t| prepare_tree_lod(t, 28.0, 70.0, 160.0))
        .collect();

        let mut glass_acacia_raw = build_all(&[50u32, 51], |&k| {
            tree_model_in_bloom(TreeSpecies::Acacia, k, Bloom::new(rgb(216, 210, 232), 1.0))
        })?;
        for t in &mut glass_acacia_raw {
            apply_volcanic_glass_look(t)?;
        }
        let glass_acacia = glass_acacia_raw
            .into_iter()
            .map(|t| prepare_tree_lod(t, 55.0, 140.0, 480.0))
            .collect();

        let mut glass_juniper_raw = build_all(&[53u32, 54], |&k| {
            tree_model_in_bloom(TreeSpecies::Juniper, k, Bloom::new(rgb(206, 200, 224), 1.0))
        })?;
        for t in &mut glass_juniper_raw {
            apply_volcanic_glass_look(t)?;
        }
        let glass_juniper = glass_juniper_raw
            .into_iter()
            .map(|t| prepare_tree_lod(t, 50.0, 130.0, 420.0))
            .collect();

        // 5. Textured Age II Silver Concord masonry for The Sheared Ring terrace.
        let (sheared_ring_terrace_ashlar, sheared_ring_terrace_blocks, sheared_ring_terrace_flags) =
            build_sheared_ring_terrace(looks)?;

        Ok(Self {
            props,
            granite_boulder,
            granite_slab,
            granite_block,
            mossy_boulder,
            travertine_slab,
            travertine_boulder,
            concord_block_rock,
            crown_shard,
            crown_fragment,
            fulgurite_spire,
            pine_log,
            pine_stump,
            bleached_log,
            bleached_stump,
            fern,
            reed,
            fireweed,
            gold_tuft,
            glass_acacia,
            glass_juniper,
            sheared_ring_terrace_ashlar,
            sheared_ring_terrace_blocks,
            sheared_ring_terrace_flags,
        })
    }

    /// Clone a background-prepared `.glb` prop by key (`stone_cairn`, `bone_pile`,
    /// `shelf_fungi`, `concord_column_base`, `concord_column_drum`, `crate_prop`,
    /// `barrel`, `waypost_lantern`, `timber_warning_post`, ...).
    pub(crate) fn prop_prepared(&self, key: &str) -> Option<PreparedMesh> {
        self.props.get(key).cloned()
    }

    /// Background-prepared mossy boulder LOD chains (near/mid/far).
    pub(crate) fn mossy_boulder_lods(&self) -> Vec<Vec<(PreparedMesh, f32)>> {
        self.mossy_boulder.iter().map(|l| l.levels.clone()).collect()
    }

    /// Background-prepared Concord cut-block rock LOD chains.
    pub(crate) fn concord_block_lods(&self) -> Vec<Vec<(PreparedMesh, f32)>> {
        self.concord_block_rock
            .iter()
            .map(|l| l.levels.clone())
            .collect()
    }

    /// Background-prepared flowering fireweed shrub LOD chains.
    pub(crate) fn fireweed_lods(&self) -> Vec<Vec<(PreparedMesh, f32)>> {
        self.fireweed.iter().map(|l| l.levels.clone()).collect()
    }

    /// Background-prepared flowering gold-tuft shrub LOD chains.
    pub(crate) fn gold_tuft_lods(&self) -> Vec<Vec<(PreparedMesh, f32)>> {
        self.gold_tuft.iter().map(|l| l.levels.clone()).collect()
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
/// so every shared `.glb`, rock, and vegetation variant is spawned ONCE.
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
        for (name, places) in self.props {
            if places.is_empty() {
                continue;
            }
            let mesh = assets
                .props
                .get(name)
                .ok_or_else(|| EngineError::InvalidValue(format!("missing pocket prop '{name}'")))?
                .clone();
            let id = world.spawn_lod_prepared(vec![(mesh, PROP_SEEN_M)])?;
            world.set_lod_places(id, &places)?;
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
                "crown_shard" => &assets.crown_shard,
                "fulgurite_spire" => &assets.fulgurite_spire,
                "pine_log" => &assets.pine_log,
                "pine_stump" => &assets.pine_stump,
                "bleached_log" => &assets.bleached_log,
                "bleached_stump" => &assets.bleached_stump,
                "fern" => &assets.fern,
                "reed" => &assets.reed,
                "fireweed" => &assets.fireweed,
                "gold_tuft" => &assets.gold_tuft,
                "glass_acacia" => &assets.glass_acacia,
                "glass_juniper" => &assets.glass_juniper,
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

/// Place a real Engine `log_model` (which spans local `+X` around the origin)
/// cleanly along the ground slope from `a` to `b`.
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
    let lod = &assets.pine_log[variant % assets.pine_log.len()];
    let ya = height(a[0], a[1]) + 0.14 * thickness;
    let yb = height(b[0], b[1]) + 0.14 * thickness;
    let pa = Vec3::new(a[0], ya, a[1]);
    let pb = Vec3::new(b[0], yb, b[1]);
    let mid = (pa + pb) * 0.5;
    let d = pb - pa;
    let len = d.length().max(0.8);
    let horiz = d.x.hypot(d.z).max(1e-3);
    // Place rotation: RotY(yaw) * RotX(pitch) * RotZ(roll) maps +X to:
    //   (cos(yaw)*cos(roll), sin(roll), -sin(yaw)*cos(roll))
    let yaw = (-d.z).atan2(d.x).to_degrees();
    let roll = d.y.atan2(horiz).to_degrees();
    let sx = (len / lod.length_x.max(1.0)).clamp(0.45, 2.6);
    batch.lod(
        "pine_log",
        variant,
        Place::new(mid.x, mid.y, mid.z)
            .with_yaw_deg(yaw)
            .with_roll_deg(roll)
            .with_stretch(Vec3::new(sx, thickness, thickness))
            .with_tint(tint),
    );
}

/// Place a tall standing dead snag made from real bark-textured Engine
/// `stump_model` (flared root base) + upright `log_model` trunk + 2 angled
/// broken `log_model` limbs embedded solidly into the trunk centerline.
#[allow(clippy::too_many_arguments)]
fn place_standing_snag(
    batch: &mut InstanceBatch,
    assets: &PocketAssets,
    variant: usize,
    at: [f32; 2],
    y: f32,
    tall_m: f32,
    thickness: f32,
    yaw_deg: f32,
    lean_deg: f32,
    trunk_tint: Color,
    root_tint: Color,
    bleached: bool,
) {
    let stump_family = if bleached {
        "bleached_stump"
    } else {
        "pine_stump"
    };
    let log_family = if bleached { "bleached_log" } else { "pine_log" };
    // 1. Flared natural root stump seated into the ground.
    batch.lod(
        stump_family,
        variant,
        Place::new(at[0], y - 0.14, at[1])
            .with_yaw_deg(yaw_deg)
            .with_stretch(Vec3::new(
                thickness * 1.45,
                thickness * 1.35,
                thickness * 1.45,
            ))
            .with_tint(root_tint),
    );
    // 2. Upright bark-textured trunk (log_model rolled ~90 deg along +Y).
    let set = if bleached {
        &assets.bleached_log
    } else {
        &assets.pine_log
    };
    let lod = &set[variant % set.len()];
    let sx = (tall_m / lod.length_x.max(1.0)).clamp(0.7, 3.2);
    let actual_len = sx * lod.length_x;
    let trunk_mid = Vec3::new(at[0], y + actual_len * 0.46, at[1]);
    let trunk_roll = 90.0 + lean_deg.clamp(-3.5, 3.5);
    let yr = yaw_deg.to_radians();
    let rr = trunk_roll.to_radians();
    // Exact +X axis of Place::with_yaw_deg(yaw).with_roll_deg(roll) (pitch = 0).
    let trunk_dir = Vec3::new(yr.cos() * rr.cos(), rr.sin(), -yr.sin() * rr.cos());
    batch.lod(
        log_family,
        variant,
        Place::new(trunk_mid.x, trunk_mid.y, trunk_mid.z)
            .with_yaw_deg(yaw_deg)
            .with_roll_deg(trunk_roll)
            .with_stretch(Vec3::new(sx, thickness * 1.15, thickness * 1.15))
            .with_tint(trunk_tint),
    );
    // 3. Two angled broken upper snag limbs anchored directly inside the trunk centerline.
    for k in 0..2 {
        let s_along = actual_len * (0.10 + k as f32 * 0.22);
        let attach = trunk_mid + trunk_dir * s_along;
        let limb_yaw = (yaw_deg + 65.0 + k as f32 * 145.0).rem_euclid(360.0);
        let limb_roll = 34.0 + k as f32 * 10.0;
        let limb_len = 1.45 + (k as f32) * 0.45;
        let lyr = limb_yaw.to_radians();
        let lrr = limb_roll.to_radians();
        let limb_dir = Vec3::new(lyr.cos() * lrr.cos(), lrr.sin(), -lyr.sin() * lrr.cos());
        // Center at 0.34 * limb_len so the inner butt embeds cleanly past the trunk center.
        let limb_mid = attach + limb_dir * (limb_len * 0.34);
        batch.lod(
            log_family,
            variant + k + 1,
            Place::new(limb_mid.x, limb_mid.y, limb_mid.z)
                .with_yaw_deg(limb_yaw)
                .with_roll_deg(limb_roll)
                .with_stretch(Vec3::new(
                    (limb_len / lod.length_x.max(1.0)).clamp(0.25, 0.85),
                    thickness * 0.36,
                    thickness * 0.36,
                ))
                .with_tint(trunk_tint),
        );
    }
}

/// Pre-build the Age II Silver Concord stepped circular limestone terrace,
/// entry stairs, flanking entrance piers, and inlaid pavement rings for
/// `The Sheared Ring` using real Engine `Looks` (`concord_ashlar`,
/// `concord_block`, `flagstone`) and `masonry_box` blocks.
fn build_sheared_ring_terrace(
    looks: &Looks,
) -> EngineResult<(PreparedMesh, PreparedMesh, PreparedMesh)> {
    let stone_col = rgb(232, 226, 214);
    let mut ashlar = Mesh::new();
    let segs = 36usize;
    let is_gap = |idx: usize| {
        let amid = (idx as f32 + 0.5) * TAU / segs as f32;
        amid.cos().abs() < 0.28 && amid.sin().abs() > 0.86
    };
    for &(r_in, r_out, y_top) in &[
        (10.8f32, 12.0f32, 0.42f32),
        (12.0f32, 13.2f32, 0.84f32),
        (13.2f32, 14.4f32, 1.24f32),
    ] {
        for i in 0..segs {
            if is_gap(i) {
                continue;
            }
            let a0 = i as f32 * TAU / segs as f32;
            let a1 = (i + 1) as f32 * TAU / segs as f32;
            let amid = (a0 + a1) * 0.5;
            let p00 = Vec3::new(a0.cos() * r_in, -0.55, a0.sin() * r_in);
            let p01 = Vec3::new(a1.cos() * r_in, -0.55, a1.sin() * r_in);
            let p10 = Vec3::new(a0.cos() * r_in, y_top, a0.sin() * r_in);
            let p11 = Vec3::new(a1.cos() * r_in, y_top, a1.sin() * r_in);
            let q00 = Vec3::new(a0.cos() * r_out, -0.55, a0.sin() * r_out);
            let q01 = Vec3::new(a1.cos() * r_out, -0.55, a1.sin() * r_out);
            let q10 = Vec3::new(a0.cos() * r_out, y_top, a0.sin() * r_out);
            let q11 = Vec3::new(a1.cos() * r_out, y_top, a1.sin() * r_out);
            // Top tread, inner riser, outer wall (outward normals)
            crate::land::quad(
                &mut ashlar,
                &Mat4::IDENTITY,
                [p10, p11, q11, q10],
                Vec3::Y,
                stone_col,
            )?;
            let n_in = Vec3::new(-amid.cos(), 0.0, -amid.sin());
            crate::land::quad(
                &mut ashlar,
                &Mat4::IDENTITY,
                [p00, p01, p11, p10],
                n_in,
                stone_col,
            )?;
            let n_out = Vec3::new(amid.cos(), 0.0, amid.sin());
            crate::land::quad(
                &mut ashlar,
                &Mat4::IDENTITY,
                [q01, q00, q10, q11],
                n_out,
                stone_col,
            )?;
            // Solid stone end-caps wherever the ring terminates at the entry stair openings.
            if is_gap((i + segs - 1) % segs) {
                let n_start = Vec3::new(a0.sin(), 0.0, -a0.cos());
                crate::land::quad(
                    &mut ashlar,
                    &Mat4::IDENTITY,
                    [q00, p00, p10, q10],
                    n_start,
                    stone_col,
                )?;
            }
            if is_gap((i + 1) % segs) {
                let n_end = Vec3::new(-a1.sin(), 0.0, a1.cos());
                crate::land::quad(
                    &mut ashlar,
                    &Mat4::IDENTITY,
                    [p01, q01, q11, p11],
                    n_end,
                    stone_col,
                )?;
            }
        }
    }
    let mut ashlar = looks.finish(ashlar, "concord_ashlar")?;
    ashlar.set_growth(Growth {
        moss: 0.08,
        lichen: 0.16,
        stains: 0.18,
    })?;

    // Cut-block masonry entry stairs & flanking piers (real Engine `masonry_box`!).
    let mut blocks = Mesh::new();
    let stair_spec = Masonry {
        missing: 0.0,
        ruin: 0.04,
        ..Masonry::default()
    };
    let pier_spec = Masonry {
        missing: 0.0,
        ruin: 0.08,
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
        moss: 0.08,
        lichen: 0.16,
        stains: 0.18,
    })?;

    // Concentric flagstone court rings inlaid flush in the gravel center.
    let mut flags = Mesh::new();
    for &(ring_r, width) in &[(2.5f32, 0.65f32), (5.0f32, 0.60f32), (8.4f32, 1.25f32)] {
        let n = 32usize;
        let r0 = ring_r - width * 0.5;
        let r1 = ring_r + width * 0.5;
        for i in 0..n {
            let a0 = i as f32 * TAU / n as f32;
            let a1 = (i + 1) as f32 * TAU / n as f32;
            let y = 0.045;
            let pts = [
                Vec3::new(a0.cos() * r0, y, a0.sin() * r0),
                Vec3::new(a1.cos() * r0, y, a1.sin() * r0),
                Vec3::new(a1.cos() * r1, y, a1.sin() * r1),
                Vec3::new(a0.cos() * r1, y, a0.sin() * r1),
            ];
            crate::land::quad(&mut flags, &Mat4::IDENTITY, pts, Vec3::Y, stone_col)?;
        }
    }
    let mut flags = looks.finish(flags, "flagstone")?;
    flags.set_growth(Growth {
        moss: 0.10,
        lichen: 0.14,
        stains: 0.14,
    })?;

    Ok((ashlar.prepare(), blocks.prepare(), flags.prepare()))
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
        PocketKind::GlassOrchard => spawn_glass_orchard(world, p, height, batch),
        PocketKind::WildfireScar => spawn_wildfire_scar(world, p, assets, height, batch),
        PocketKind::BurnedCart => spawn_burned_cart(world, p, height, batch),
        PocketKind::FelledBarricade => spawn_felled_barricade(world, p, assets, height, batch),
        PocketKind::RedjawWarning => spawn_redjaw_warning(world, p, height, batch),
        PocketKind::LumberStack => spawn_lumber_stack(world, p, assets, height, batch),
        PocketKind::ColdCamp => spawn_cold_camp(world, p, assets, height, batch),
        PocketKind::ConcordDrum => spawn_concord_drum(world, p, height, batch),
    }
}

/// 1. The Crown-Scar: real Engine crater lake (`Land::water_level`), fractured
/// silver-ivory Pale Crown spire shard + orbiting rock fragments, basalt crater
/// rim boulders, radially outward-felled dead pine trunks, rim snags, moonlight
/// dust motes, and foreground `prop_timber_warning_post.glb`.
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

    // 1. Central Pale Crown crystalline shard cluster (Engine RockShape::Spire
    //    with RockFace normal map, cool silver-slate mineral facets, restrained sheen).
    batch.lod(
        "crown_shard",
        0,
        Place::new(cx, water_y - 1.15, cz)
            .with_yaw_deg(p.spec.yaw_deg + 14.0)
            .with_pitch_deg(15.0)
            .with_stretch(Vec3::new(1.15, 2.55, 1.05)),
    );
    batch.lod(
        "crown_shard",
        1,
        Place::new(cx - 1.35, water_y - 0.95, cz + 0.72)
            .with_yaw_deg(p.spec.yaw_deg + 115.0)
            .with_pitch_deg(22.0)
            .with_stretch(Vec3::new(0.76, 1.50, 0.72)),
    );
    batch.lod(
        "crown_shard",
        2,
        Place::new(cx + 1.22, water_y - 0.90, cz - 0.65)
            .with_yaw_deg(p.spec.yaw_deg + 245.0)
            .with_pitch_deg(20.0)
            .with_stretch(Vec3::new(0.70, 1.35, 0.68)),
    );
    world.add_collider_box(Place::new(cx, water_y + 1.5, cz), Vec3::new(1.9, 2.6, 1.9))?;

    // Subtle moonlight-blue lamp at shard (05 §2.3 cool silver-blue, low-lux).
    let lamp_pos = Vec3::new(cx, water_y + 2.6, cz);
    let lamp_col = rgb(184, 204, 230);
    let lamp_id = world.add_lamp(Lamp::point(lamp_pos, lamp_col, 2.2, 16.0))?;
    anomalies.push(AnomalySite {
        center: Vec3::new(cx, floor_y, cz),
        lamp: Some((lamp_id, lamp_pos, lamp_col, 2.2, 16.0)),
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

    // 2. 7 lazily orbiting fractured rock chunks around the shard.
    let center3 = Vec3::new(cx, floor_y, cz);
    for i in 0..7 {
        let mesh = assets.crown_fragment[i % assets.crown_fragment.len()].clone();
        let orbit_r = 3.8 + (i as f32) * 0.62;
        let phase = i as f32 * TAU / 7.0 + 0.4;
        let base_y = water_y + 1.55 + (i % 3) as f32 * 0.95;
        let sx = 0.36 + (i % 3) as f32 * 0.14;
        let sy = 0.44 + ((i + 1) % 3) as f32 * 0.16;
        let scale = Vec3::new(sx, sy, sx * 0.88);
        let entity = world.spawn_prepared(mesh);
        world.set_place(
            entity,
            Place::new(
                cx + phase.cos() * orbit_r,
                base_y,
                cz + phase.sin() * orbit_r,
            )
            .with_stretch(scale),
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

    // 3. Dark granite/basalt crater rim ledges & shoreline boulders.
    let rim_tint = rgb(146, 142, 136);
    for i in 0..24 {
        let a = i as f32 * TAU / 24.0 + rng.range([-0.08, 0.08]);
        let rad = r * rng.range([0.56, 0.78]);
        let x = cx + a.cos() * rad;
        let z = cz + a.sin() * rad;
        let y = height(x, z);
        let s = rng.range([1.15, 2.35]);
        let family = if i % 3 == 0 {
            "granite_slab"
        } else {
            "granite_boulder"
        };
        batch.lod(
            family,
            i,
            Place::new(x, y - 0.38 * s, z)
                .with_yaw_deg(a.to_degrees() + rng.range([-35.0, 35.0]))
                .with_stretch(Vec3::new(s * 1.15, s * 0.72, s))
                .with_tint(rim_tint),
        );
    }
    // Smaller wet shore rocks right near the waterline.
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0 + 0.18 + rng.range([-0.1, 0.1]);
        let rad = r * rng.range([0.46, 0.56]);
        let x = cx + a.cos() * rad;
        let z = cz + a.sin() * rad;
        let y = height(x, z);
        let s = rng.range([0.45, 0.95]);
        batch.lod(
            "granite_block",
            i,
            Place::new(x, y - 0.18 * s, z)
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(s)
                .with_tint(rgb(118, 118, 116)),
        );
    }

    // 4. Radially outward-felled dead pine trunks (real Engine log_model + stump_model).
    let dead_wood = rgb(148, 134, 118);
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0 + rng.range([-0.10, 0.10]);
        let r0 = r * rng.range([0.46, 0.56]);
        let r1 = r0 + rng.range([5.4, 8.2]);
        let a_pt = [cx + a.cos() * r0, cz + a.sin() * r0];
        let b_pt = [cx + a.cos() * r1, cz + a.sin() * r1];
        place_fallen_log(
            batch,
            assets,
            i,
            a_pt,
            b_pt,
            rng.range([0.85, 1.25]),
            dead_wood,
            height,
        );
    }
    // Shattered stumps & weathered standing rim snags on the outer lip.
    for i in 0..6 {
        let a = i as f32 * TAU / 6.0 + 0.35;
        let dist_r = r * rng.range([0.74, 0.90]);
        let pt = [cx + a.cos() * dist_r, cz + a.sin() * dist_r];
        let y = height(pt[0], pt[1]);
        if i % 2 == 0 {
            place_standing_snag(
                batch,
                assets,
                i,
                pt,
                y,
                rng.range([5.8, 8.6]),
                rng.range([0.72, 0.95]),
                a.to_degrees(),
                rng.range([-3.5, 3.5]),
                rgb(138, 128, 118),
                rgb(112, 102, 92),
                false,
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
    //    seated flush on the crater rim beside weathered rim slabs.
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
            "granite_slab",
            0,
            Place::new(rp[0], height(rp[0], rp[1]) - 0.25 * s, rp[1])
                .with_yaw_deg(p.spec.yaw_deg + ox * 35.0)
                .with_scale(s)
                .with_tint(rim_tint),
        );
    }
    Ok(())
}

/// 2. Ochre Springs: real sculpted stepped basins filled with Engine `Water`,
/// scalloped travertine rock rims (`travertine_slab` / `travertine_boulder`
/// textured with the new `travertine` PBR set), warm ochre mineral spillovers,
/// rising white geothermal steam plumes, real Engine `fern_model` & `reed_model`,
/// red-crag framing boulders, and foreground `prop_plank_footbridge.glb`,
/// `prop_stone_cairn.glb`, & `prop_waypost_lantern.glb`.
fn spawn_steaming_terraces(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let basins = p.terrace_basins();
    let trav_cream = rgb(252, 246, 234);
    let trav_ochre = rgb(232, 182, 134);
    let red_crag = rgb(192, 114, 78);

    // 1. Overlapping pale creamy-white & ochre travertine rim shelves ringing each pool.
    for (bi, b) in basins.iter().enumerate() {
        let center = p.world_xz(b.local[0], b.local[1]);
        let segs = 16usize;
        for i in 0..segs {
            let a = i as f32 * TAU / segs as f32 + (bi as f32 * 0.23);
            let scallop = 1.0 + 0.05 * (a * 3.0 + bi as f32).sin();
            let lx = b.local[0] + a.cos() * b.radii[0] * 1.06 * scallop;
            let lz = b.local[1] + a.sin() * b.radii[1] * 1.06 * scallop;
            let pt = p.world_xz(lx, lz);
            let rim_y = b.water_y + 0.05;
            // Downhill lip (+Z side of each basin) picks up warm rust-ochre mineral stain.
            let downhill = a.sin() > 0.25;
            let tint = if downhill && i % 2 == 0 {
                trav_ochre
            } else {
                trav_cream
            };
            let tangent_yaw = p.spec.yaw_deg + a.to_degrees() + 90.0;
            let s = rng.range([0.95, 1.32]);
            let family = if i % 4 == 0 {
                "travertine_boulder"
            } else {
                "travertine_slab"
            };
            batch.lod(
                family,
                bi * 16 + i,
                Place::new(pt[0], rim_y - 0.24, pt[1])
                    .with_yaw_deg(tangent_yaw + rng.range([-12.0, 12.0]))
                    .with_stretch(Vec3::new(s * 1.15, 0.44 + (i % 2) as f32 * 0.10, s * 0.76))
                    .with_tint(tint),
            );
            // Outer stepped cascade lip on the downhill apron.
            if downhill && i % 2 == 1 {
                let lx2 = b.local[0] + a.cos() * b.radii[0] * 1.24;
                let lz2 = b.local[1] + a.sin() * b.radii[1] * 1.24;
                let pt2 = p.world_xz(lx2, lz2);
                batch.lod(
                    "travertine_slab",
                    bi * 11 + i,
                    Place::new(pt2[0], height(pt2[0], pt2[1]) - 0.18, pt2[1])
                        .with_yaw_deg(tangent_yaw)
                        .with_stretch(Vec3::new(s * 1.08, 0.42, s * 0.72))
                        .with_tint(trav_ochre),
                );
            }
        }

        // Soft curling white rising geothermal steam plume over the water surface.
        if b.steam {
            let steam = ParticleEmitter::new(Vec3::new(center[0], b.water_y + 0.55, center[1]))
                .with_rate(22.0)
                .with_shape(ParticleShape::Sphere)
                .with_spread(Vec3::new(b.radii[0] * 0.50, 0.75, b.radii[1] * 0.50))
                .with_velocity(Vec3::new(0.14, 0.95, 0.08))
                .with_velocity_jitter(Vec3::new(0.24, 0.24, 0.24))
                .with_silhouette(ParticleSilhouette::SoftOrb)
                .with_blend(ParticleBlend::Alpha)
                .with_color(Color::rgba(246, 248, 250, 148))
                .with_secondary_color(Color::rgba(228, 234, 238, 18))
                .with_size(1.65)
                .with_size_variation(0.45)
                .with_size_over_life(SizeOverLife::FadeInOut)
                .with_lifetime(4.4)
                .with_drag(0.32);
            world.particles_mut().start(steam)?;
        }
    }

    // 2. Red-crag framing rock outcrops seated deeply along the back/side banks.
    for i in 0..14 {
        let a = -PI * 0.95 + (i as f32 / 13.0) * PI * 1.15;
        let rad = rng.range([15.5, 21.0]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad * 1.08);
        let y = height(pt[0], pt[1]);
        let s = rng.range([1.25, 2.35]);
        batch.lod(
            if i % 2 == 0 {
                "granite_boulder"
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

    // 3. Lush real Engine fern clusters & reeds hugging the damp pool margins.
    for i in 0..38 {
        let b = &basins[i % basins.len()];
        let a = (i as f32 * 2.39996) + rng.range([-0.25, 0.25]);
        let rad_mult = rng.range([1.16, 1.44]);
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
    for i in 0..14 {
        let b = &basins[i % basins.len()];
        let a = i as f32 * 1.9 + 0.5;
        let pt = p.world_xz(
            b.local[0] + a.cos() * b.radii[0] * 1.08,
            b.local[1] + a.sin() * b.radii[1] * 1.08,
        );
        batch.lod(
            "reed",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.06, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.65, 0.95])),
        );
    }

    // 4. Foreground human-scale anchors: `prop_stone_cairn.glb`,
    //    `prop_waypost_lantern.glb`, and `prop_plank_footbridge.glb`.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    batch.prop(
        "stone_cairn",
        Place::new(anchor[0], ay - 0.05, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg + 15.0)
            .with_scale(1.18),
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

/// 3. The Pale-Rot Hollow: real Engine hollow-floor water pool, tall chalk-bleached
/// bark-textured pine snags (`bleached_stump` + upright `bleached_log`) studded with
/// `prop_shelf_fungi.glb`, fallen mossy `pine_log` deadfall, Engine `fern_model`
/// & `mossy_boulder` mounds, low greenish-grey ground mist, two subtle low-lux
/// teal & spore-amber root-hollow lamps, and `prop_cart.glb` on the rim.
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
    let anchor = p.anchor_xz();

    // 1. 8 tall chalk-bleached bark-textured snag pines studded with `prop_shelf_fungi.glb`.
    let bleached_bark = rgb(242, 238, 230);
    let mossy_root = rgb(192, 198, 174);
    let amber_fungi = rgb(232, 182, 122);
    let violet_fungi = rgb(172, 142, 180);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + 0.24;
        let dist_r = r * rng.range([0.44, 0.72]);
        let pt = p.world_xz(a.cos() * dist_r, a.sin() * dist_r);
        let y = height(pt[0], pt[1]);
        let h_tree = rng.range([9.5, 13.5]);
        let thick = rng.range([1.05, 1.38]);
        place_standing_snag(
            batch,
            assets,
            i,
            pt,
            y,
            h_tree,
            thick,
            a.to_degrees(),
            rng.range([-2.5, 2.5]),
            bleached_bark,
            mossy_root,
            true,
        );
        world.add_collider_box(Place::new(pt[0], y + 2.5, pt[1]), Vec3::new(0.6, 2.5, 0.6))?;

        // Mount `prop_shelf_fungi.glb` clusters flush along the tapered bleached bark.
        for k in 0..6 {
            let fy = y + 0.9 + k as f32 * 0.68;
            let fa = (i as f32 * 1.65 + k as f32 * 1.18) % TAU;
            let trunk_r = 0.16 * thick * (1.0 - 0.05 * k as f32);
            let fx = pt[0] + fa.cos() * trunk_r;
            let fz = pt[1] + fa.sin() * trunk_r;
            let fungi_yaw = fa.to_degrees() + 90.0;
            batch.prop(
                "shelf_fungi",
                Place::new(fx, fy, fz)
                    .with_yaw_deg(fungi_yaw)
                    .with_scale(rng.range([0.85, 1.32]))
                    .with_tint(if k % 3 == 0 {
                        violet_fungi
                    } else {
                        amber_fungi
                    }),
            );
        }
    }

    // 2. Fallen mossy deadfall logs criss-crossing the hollow slopes (clear of cart wheels).
    let mossy_log = rgb(146, 156, 126);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + 0.42;
        let mid_pt = p.world_xz(a.cos() * r * 0.44, a.sin() * r * 0.44);
        if (mid_pt[0] - anchor[0]).hypot(mid_pt[1] - anchor[1]) < 3.4 {
            continue;
        }
        let dir = a + 1.12;
        let half = rng.range([2.6, 4.0]);
        place_fallen_log(
            batch,
            assets,
            i + 1,
            [mid_pt[0] - dir.cos() * half, mid_pt[1] - dir.sin() * half],
            [mid_pt[0] + dir.cos() * half, mid_pt[1] + dir.sin() * half],
            rng.range([0.9, 1.3]),
            mossy_log,
            height,
        );
        // Occasional shelf fungi sprouting from fallen logs.
        if i % 2 == 0 {
            batch.prop(
                "shelf_fungi",
                Place::new(mid_pt[0], height(mid_pt[0], mid_pt[1]) + 0.24, mid_pt[1])
                    .with_yaw_deg(dir.to_degrees())
                    .with_scale(0.95)
                    .with_tint(amber_fungi),
            );
        }
    }

    // 3. Mossy forest-floor boulders & lush Engine fern clumps around the hollow.
    for i in 0..14 {
        let a = i as f32 * TAU / 14.0 + rng.range([-0.15, 0.15]);
        let rad = rng.range([r * 0.36, r * 0.82]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        let s = rng.range([0.75, 1.55]);
        batch.lod(
            "mossy_boulder",
            i,
            Place::new(pt[0], y - 0.30 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.2, s * 0.75, s)),
        );
    }
    for i in 0..32 {
        let a = i as f32 * 2.39996 + rng.range([-0.2, 0.2]);
        let rad = rng.range([4.8, r * 0.85]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        batch.lod(
            "fern",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.04, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.85, 1.4])),
        );
    }

    // 4. Low cool greenish-grey ground mist drifting across the hollow floor.
    let mist = ParticleEmitter::new(Vec3::new(cx, cy + 0.55, cz))
        .with_rate(11.0)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(9.0, 0.65, 9.0))
        .with_velocity(Vec3::new(0.14, 0.06, 0.10))
        .with_velocity_jitter(Vec3::new(0.18, 0.06, 0.18))
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Alpha)
        .with_color(Color::rgba(154, 174, 160, 76))
        .with_secondary_color(Color::rgba(128, 148, 138, 12))
        .with_size(2.4)
        .with_size_variation(0.4)
        .with_size_over_life(SizeOverLife::FadeInOut)
        .with_lifetime(7.0)
        .with_drag(0.45);
    world.particles_mut().start(mist)?;

    // 5. Two tiny low-lux bioluminescent root-hollows sheltered under real mossy
    //    boulders & gnarled stumps (05 §2.3: teal & spore-amber, tight falloff).
    for (hi, (lx, lz, col, intensity, range)) in [
        (-4.8, -5.6, rgb(58, 168, 160), 2.1, 7.5),
        (5.0, -4.8, rgb(201, 140, 62), 1.9, 7.0),
    ]
    .into_iter()
    .enumerate()
    {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        // Natural mossy rock & stump overhang framing the deep-shade hollow.
        for &(ox, oz, s) in &[(-1.05, -0.35, 1.15), (1.05, -0.35, 1.1), (0.0, -0.95, 1.35)] {
            let mp = p.world_xz(lx + ox, lz + oz);
            batch.lod(
                "mossy_boulder",
                hi * 3 + 1,
                Place::new(mp[0], height(mp[0], mp[1]) - 0.25 * s, mp[1])
                    .with_yaw_deg(p.spec.yaw_deg + ox * 40.0)
                    .with_stretch(Vec3::new(s * 1.15, s * 0.95, s)),
            );
        }
        batch.lod(
            "pine_stump",
            hi,
            Place::new(pt[0], y + 0.15, pt[1])
                .with_yaw_deg(p.spec.yaw_deg + 30.0)
                .with_scale(1.25)
                .with_tint(mossy_root),
        );
        batch.prop(
            "shelf_fungi",
            Place::new(pt[0], y + 0.22, pt[1])
                .with_yaw_deg(p.spec.yaw_deg)
                .with_scale(1.1)
                .with_tint(col),
        );
        world.add_lamp(Lamp::point(
            Vec3::new(pt[0], y + 0.55, pt[1]),
            col,
            intensity,
            range,
        ))?;
    }

    // 6. Foreground human-scale anchor: QA-green `prop_cart.glb` (abandoned mossy
    //    forester's cart) seated cleanly on the hollow rim with a quiet `prop_crypt_lantern.glb`.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    batch.prop(
        "cart",
        Place::new(anchor[0], ay - 0.05, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg - 42.0)
            .with_pitch_deg(3.0)
            .with_scale(1.28)
            .with_tint(rgb(184, 192, 166)),
    );
    batch.prop(
        "crypt_lantern",
        Place::new(anchor[0] + 0.25, ay + 0.72, anchor[1] - 0.15)
            .with_yaw_deg(p.spec.yaw_deg + 20.0)
            .with_scale(1.0),
    );
    world.add_collider_box(
        Place::new(anchor[0], ay + 0.7, anchor[1]),
        Vec3::new(1.3, 0.8, 1.0),
    )?;
    Ok(())
}

/// 4. The Sheared Ring: textured Age II Silver Concord limestone circular
/// terrace (`concord_ashlar` + `masonry_box` `concord_block` + `flagstone` +
/// `Growth`), weathered rubble blocks, 8 QA-green `prop_concord_column_base.glb`
/// bases with bobbing `prop_concord_column_drum.glb` segments suspended overhead,
/// subtle hairline silver-cobalt `FxLine` glints, and `prop_waypost_lantern.glb`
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

    // 1. Textured Silver Concord stepped limestone circular terrace, stairs,
    //    entrance piers, and inlaid flagstone court rings.
    for mesh in [
        &assets.sheared_ring_terrace_ashlar,
        &assets.sheared_ring_terrace_blocks,
        &assets.sheared_ring_terrace_flags,
    ] {
        let e = world.spawn_prepared(mesh.clone());
        world.set_place(e, terrace_place)?;
    }

    // Weathered limestone rubble blocks around the outer terrace steps.
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0 + rng.range([-0.15, 0.15]);
        let rad = rng.range([14.8, 18.2]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad);
        let y = height(pt[0], pt[1]);
        let s = rng.range([0.38, 0.85]);
        batch.lod(
            "concord_block_rock",
            i,
            Place::new(pt[0], y - 0.16 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.15, s * 0.65, s)),
        );
    }

    // 2. 8 Age II Silver Concord columns: `prop_concord_column_base.glb` on the
    //    ring + gently bobbing `prop_concord_column_drum.glb` suspended overhead!
    let center3 = Vec3::new(cx, cy, cz);
    let col_r = 8.4f32;
    let seam_col = rgb(139, 184, 240);
    let mut seam_lines = Vec::with_capacity(8);

    for i in 0..8 {
        let a = i as f32 * TAU / 8.0 + PI / 8.0;
        let pt = p.world_xz(a.cos() * col_r, a.sin() * col_r);
        let gy = height(pt[0], pt[1]);
        let col_yaw = (a.to_degrees() + p.spec.yaw_deg).rem_euclid(360.0);
        let base_scale = 1.18 + (i % 3) as f32 * 0.12;
        let lower_top_y = gy - 0.06 + 2.966 * base_scale;
        let gap = 2.1 + ((i + 1) % 3) as f32 * 0.55;
        let drum_scale = 1.28 + (i % 2) as f32 * 0.14;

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

        // Subtle hairline silver-cobalt fracture glint hugging the exact diagonal
        // bevel plane of `prop_concord_column_base.glb` (r=0.295, y=2.783 - 0.575*z).
        let (sy, cyw) = col_yaw.to_radians().sin_cos();
        let ring_pts: Vec<Vec3> = (0..16)
            .map(|k| {
                let ka = k as f32 * TAU / 16.0;
                let lx_u = ka.cos() * 0.295;
                let lz_u = ka.sin() * 0.295;
                let ly_u = 2.783 - 0.575 * lz_u + 0.012;
                let lx = lx_u * base_scale;
                let lz = lz_u * base_scale;
                Vec3::new(
                    pt[0] + lx * cyw + lz * sy,
                    gy - 0.06 + ly_u * base_scale,
                    pt[1] - lx * sy + lz * cyw,
                )
            })
            .collect();
        let seam_id = world
            .fx_lines_mut()
            .spawn(FxLine::closed(ring_pts, seam_col).width(0.016).glow(1.25))?;
        seam_lines.push((seam_id, seam_col, 1.25));

        // Floating upper column drum (`prop_concord_column_drum.glb`).
        let drum_mesh = assets.props["concord_column_drum"].clone();
        let base_pos = Vec3::new(pt[0], lower_top_y + gap, pt[1]);
        let entity = world.spawn_prepared(drum_mesh);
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
                bob_amp: 0.22 + (i % 2) as f32 * 0.08,
                bob_speed: 0.65 + (i % 3) as f32 * 0.12,
                sway_deg: 2.2,
                scale: drum_scale,
            },
        });
    }

    anomalies.push(AnomalySite {
        center: center3,
        lamp: None,
        seam_lines,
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

/// 5. The Star-Glass Thicket: pale cracked `alkali_crust` basin, 5 real Engine
/// `Acacia` & `Juniper` trees styled in glossy smoky-silver/amethyst volcanic
/// glass (zero neon!), 18 jagged dark glossy Engine `RockShape::Spire` fulgurite
/// spires erupting around the roots, red-rock rim ledges, and `prop_stone_cairn.glb`.
fn spawn_glass_orchard(
    world: &mut World,
    p: &PlannedPocket,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);

    // 1. 5 vitrified volcanic-glass desert trees (real Engine Acacia & Juniper silhouettes!).
    let trees: [(f32, f32, f32, f32, bool); 5] = [
        (5.4, 3.0, 0.92, 24.0, true),
        (-6.2, -1.8, 0.86, 148.0, true),
        (1.0, -8.8, 0.82, 262.0, true),
        (-3.2, 7.2, 0.96, 78.0, false),
        (9.2, -5.0, 0.88, 312.0, false),
    ];
    let glass_tint = rgb(232, 228, 246);
    for (ti, &(lx, lz, scale, yaw, is_acacia)) in trees.iter().enumerate() {
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        batch.lod(
            if is_acacia {
                "glass_acacia"
            } else {
                "glass_juniper"
            },
            ti,
            Place::new(pt[0], y - 0.14, pt[1])
                .with_yaw_deg(p.spec.yaw_deg + yaw)
                .with_scale(scale)
                .with_tint(glass_tint),
        );
        world.add_collider_box(
            Place::new(pt[0], y + 1.5, pt[1]),
            Vec3::new(0.75 * scale, 1.5, 0.75 * scale),
        )?;
    }

    // 2. 20 jagged dark glossy fulgurite spires (Engine RockShape::Spire) erupting
    //    outward in angular root clusters around the vitrified trees.
    for i in 0..20 {
        let (lx, lz, out_ang) = if i < 15 {
            let t = trees[i % trees.len()];
            let a = (i as f32 * 2.15) + rng.range([-0.28, 0.28]);
            let d = rng.range([1.3, 3.4]);
            (t.0 + a.cos() * d, t.1 + a.sin() * d, a)
        } else {
            let a = (i - 15) as f32 * TAU / 5.0 + rng.range([-0.25, 0.25]);
            let rad = rng.range([4.0, 12.0]);
            (a.cos() * rad, a.sin() * rad, a)
        };
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        let s = rng.range([0.48, 0.96]);
        batch.lod(
            "fulgurite_spire",
            i,
            Place::new(pt[0], y - 0.32 * s, pt[1])
                .with_yaw_deg(out_ang.to_degrees() + p.spec.yaw_deg)
                .with_pitch_deg(rng.range([10.0, 22.0]))
                .with_roll_deg(rng.range([-14.0, 14.0]))
                .with_stretch(Vec3::new(s * 0.88, s * rng.range([0.78, 1.25]), s * 0.82)),
        );
    }

    // 3. Red sandstone rim ledges framing the alkali pan.
    let red_rock = rgb(196, 114, 76);
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0 + rng.range([-0.12, 0.12]);
        let rad = p.spec.radius_m * rng.range([0.74, 0.96]);
        let pt = p.world_xz(a.cos() * rad, a.sin() * rad * 1.08);
        let y = height(pt[0], pt[1]);
        let s = rng.range([1.1, 2.2]);
        batch.lod(
            if i % 2 == 0 {
                "granite_slab"
            } else {
                "granite_boulder"
            },
            i,
            Place::new(pt[0], y - 0.38 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.25, s * 0.65, s))
                .with_tint(red_rock),
        );
    }

    // 4. Foreground human-scale anchor: QA-green `prop_stone_cairn.glb`
    //    (warm red-sandstone tint) seated cleanly on the foreground rim ledge.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    batch.prop(
        "stone_cairn",
        Place::new(anchor[0], ay - 0.06, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg + 25.0)
            .with_scale(1.38)
            .with_tint(rgb(212, 136, 94)),
    );
    world.add_collider_box(
        Place::new(anchor[0], ay + 0.65, anchor[1]),
        Vec3::new(0.65, 0.75, 0.65),
    )?;
    Ok(())
}

/// 6. The Cinder Swath: elongated downwind `wildfire_ash` burn clearing,
/// standing charcoal-grey pine snags (`pine_stump` + upright `pine_log`),
/// fallen charred `pine_log`s, blooming pioneer magenta-pink fireweed & golden
/// meadow tufts (real Engine `shrub_model_in_bloom`), weathered ridge boulders,
/// and charred foreground `prop_timber_warning_post.glb`.
fn spawn_wildfire_scar(
    world: &mut World,
    p: &PlannedPocket,
    assets: &PocketAssets,
    height: &dyn Fn(f32, f32) -> f32,
    batch: &mut InstanceBatch,
) -> EngineResult<()> {
    let mut rng = Rng::new(p.spec.seed);
    let r = p.spec.radius_m;
    let long_r = r * p.spec.aspect.max(1.0);
    // Chapter 05 §1.1: never crush charcoal bark to #000000; keep bark grain readable.
    let char_bark = rgb(92, 84, 78);
    let char_root = rgb(76, 70, 66);

    // 1. 12 standing charcoal pine snags distributed along the burn swath.
    for i in 0..12 {
        let lx = rng.range([-r * 0.72, r * 0.72]);
        let lz = -long_r * 0.74 + (i as f32 / 11.0) * long_r * 1.48 + rng.range([-2.2, 2.2]);
        let pt = p.world_xz(lx, lz);
        let y = height(pt[0], pt[1]);
        place_standing_snag(
            batch,
            assets,
            i,
            pt,
            y,
            rng.range([7.0, 12.2]),
            rng.range([0.75, 1.08]),
            rng.range([0.0, 360.0]),
            rng.range([-3.0, 3.0]),
            char_bark,
            char_root,
            false,
        );
    }

    // 2. 14 fallen charred pine logs aligned roughly downwind + 8 charred stumps.
    for i in 0..14 {
        let lx = rng.range([-r * 0.66, r * 0.66]);
        let lz = rng.range([-long_r * 0.72, long_r * 0.72]);
        let half = rng.range([2.5, 4.4]);
        let ang = rng.range([-0.48, 0.48]);
        let a = p.world_xz(lx - ang.sin() * half, lz - ang.cos() * half);
        let b = p.world_xz(lx + ang.sin() * half, lz + ang.cos() * half);
        place_fallen_log(
            batch,
            assets,
            i,
            a,
            b,
            rng.range([0.8, 1.2]),
            char_bark,
            height,
        );
    }
    for i in 0..8 {
        let lx = rng.range([-r * 0.75, r * 0.75]);
        let lz = rng.range([-long_r * 0.75, long_r * 0.75]);
        let pt = p.world_xz(lx, lz);
        batch.lod(
            "pine_stump",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.12, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.8, 1.25]))
                .with_tint(char_root),
        );
    }

    // 3. Pioneer magenta-pink fireweed & golden grass tufts blooming along both
    //    sunlit clearing margins (real Engine alpha-tested swaying bloom shrubs!).
    for i in 0..64 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = side * rng.range([r * 0.24, r * 0.90]);
        let lz = rng.range([-long_r * 0.84, long_r * 0.84]);
        let pt = p.world_xz(lx, lz);
        let s = rng.range([0.44, 0.72]);
        batch.lod(
            "fireweed",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.08, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.15, s * 0.88, s * 1.15)),
        );
    }
    for i in 0..44 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = side * rng.range([r * 0.18, r * 0.84]);
        let lz = rng.range([-long_r * 0.82, long_r * 0.82]);
        let pt = p.world_xz(lx, lz);
        let s = rng.range([0.34, 0.58]);
        batch.lod(
            "gold_tuft",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.06, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.2, s * 0.68, s * 1.2)),
        );
    }

    // Weathered ridge boulders framing the foreground & margins.
    for i in 0..10 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let pt = p.world_xz(
            side * rng.range([r * 0.35, r * 0.88]),
            rng.range([-long_r * 0.65, long_r * 0.70]),
        );
        let s = rng.range([0.85, 1.65]);
        batch.lod(
            "granite_boulder",
            i,
            Place::new(pt[0], height(pt[0], pt[1]) - 0.32 * s, pt[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(s * 1.15, s * 0.72, s))
                .with_tint(rgb(142, 138, 132)),
        );
    }

    // 4. Foreground human-scale anchor: charred `prop_timber_warning_post.glb`
    //    flanked by a weathered granite outcrop.
    let anchor = p.anchor_xz();
    let ay = height(anchor[0], anchor[1]);
    batch.prop(
        "timber_warning_post",
        Place::new(anchor[0], ay - 0.08, anchor[1])
            .with_yaw_deg(p.spec.yaw_deg + 170.0)
            .with_scale(1.38)
            .with_tint(rgb(174, 158, 140)),
    );
    world.add_collider_box(
        Place::new(anchor[0], ay + 0.8, anchor[1]),
        Vec3::new(0.28, 0.9, 0.28),
    )?;
    let rp = [anchor[0] - 1.5, anchor[1] + 0.4];
    batch.lod(
        "granite_boulder",
        1,
        Place::new(rp[0], height(rp[0], rp[1]) - 0.35, rp[1])
            .with_yaw_deg(p.spec.yaw_deg + 40.0)
            .with_stretch(Vec3::new(1.3, 0.75, 1.1))
            .with_tint(rgb(138, 134, 128)),
    );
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
        assert_eq!(POCKET_PROP_FILES.len(), 16);
    }

    #[test]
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
    fn pocket_air_blends_smoothly_near_pocket_and_is_identity_far_away() {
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
    }
}
