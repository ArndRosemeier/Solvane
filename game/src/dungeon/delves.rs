//! Cyclic mid-level delves in Engine and Host: prepares fitted masonry jamb
//! infill and `#373` dungeon props off the frame thread, installs authoritative
//! `BuiltCover` + `Mechanism` fixtures on the host, and syncs live portcullis,
//! progress-door, lever, key-shrine and reliquary visuals from host state.

use super::fittings::{Motion, Travel};
use crate::host::{BuiltCover, Host, Mechanism};
use crate::towns::canopy::{Shutter, LEAF};
use crate::towns::{PAY_CHEST, PAY_CHEST_HINGE};
use engine::masonry::{Architecture, Masonry};
use engine::prelude::*;
use engine::settlement::solids::SolidBox;
use solvane_areas::dungeon::{
    bar_mark, blow_mark, DelvePlan, DoorLook, DoorOpens, DoorSpec, DoorwayFrame, FixtureKind, HazardKind, HazardPhase, HazardZone, Hides, InfillBox, LeverMount,
    Pull, StairFlight, Warren,
};
use solvane_rules::inventory::{Goods, Thing};
use std::path::Path;
use std::sync::Arc;

mod chests;
mod clues;
mod crossbar;
mod dynamo;
mod false_wall;
mod finds;
pub mod fissure;
mod puff;
pub mod steam;
mod leaves;
mod notes;
mod pulls;
mod offering;
mod ship;
mod surround;
pub mod treasure;
#[cfg(test)]
pub(super) use chests::half_of as chest_half;
pub(crate) use chests::show as show_chests;
pub(crate) use clues::show as show_secrets;
pub(crate) use surround::show as show_walls;

/// Keep floor dressing out of constructed decks, including the tapered ends.
/// Bound the actual collision slabs, never a second hand-drawn footprint.
pub(super) fn reserve_deck(plan: &DelvePlan, clear: &mut Vec<(Vec3, f32)>) {
    let mut deck = Vec::new();
    ship::deck_support(plan, &mut deck);
    clear.extend(
        deck.into_iter()
            .map(|(p, half)| (p.position, half.length() + 0.2)),
    );
}

const IRON: [u8; 3] = [69, 65, 58];
const BRASS: [u8; 3] = [224, 168, 62];
const RAISE_OPEN_M: f32 = 3.25;
/// How far an opened door's plain box goes down, out of everybody's way.
const BOX_SINKS_M: f32 = 9.;
const HAZARD_SITE_MARGIN_M: f32 = 48.0;

/// Pure rules-side description of one delve's static covers, mechanisms and
/// site-scoped timed hazards. Shared across primary host, snapshot mirrors,
/// and stand-in hosts.
#[derive(Clone, engine_shelf::Keep)]
struct SiteRules {
    id: String,
    drops: Vec<(String, String, String)>,
    secrets: Vec<solvane_areas::dungeon::Secret>,
    levels: std::collections::BTreeMap<String, u32>,
    treasure_level: u32,
    covers: Vec<BuiltCover>,
    fixtures: Vec<FixtureRule>,
    hazard_site: Option<([f32; 3], f32, Vec<HazardZone>)>,
}

#[derive(Clone, engine_shelf::Keep)]
enum FixtureRule {
    Grate {
        id: String,
        at: [f32; 3],
        yaw_deg: f32,
        width: f32,
        height: f32,
        passage: Option<[f32; 2]>,
    },
    KeySource {
        id: String,
        at: [f32; 3],
        label: String,
        key_name: String,
        lever: bool,
    },
    ProgressDoor {
        id: String,
        at: [f32; 3],
        yaw_deg: f32,
        width: f32,
        height: f32,
        passage: Option<[f32; 2]>,
        door: DoorSpec,
        /// The source is a lever: pulling it opens the door.
        by_lever: bool,
    },
    BarredReturn {
        id: String,
        at: [f32; 3],
        yaw_deg: f32,
        width: f32,
        height: f32,
        passage: Option<[f32; 2]>,
        lever: [f32; 3],
    },
    Chest {
        id: String,
        at: [f32; 3],
        reward_id: String,
        reward_name: String,
    },
    Reliquary {
        id: String,
        at: [f32; 3],
        reward_id: String,
        reward_name: String,
    },
    Hidden {
        id: String,
        at: [f32; 3],
        is: Hides,
        label: String,
        name: String,
    },
}

/// Authoritative host rules for all active delves. Mutate only via
/// `DelveSetPlan::prepare` or `DelveRules::from_warrens`.
#[derive(Clone, Default, engine_shelf::Keep)]
pub struct DelveRules {
    sites: Vec<SiteRules>,
    treasure: Arc<[treasure::Cache]>,
}

fn collider(b: &InfillBox) -> (Place, Vec3) {
    (
        Place::new(b.center[0], b.center[1], b.center[2]).with_yaw_deg(b.yaw_deg),
        Vec3::from_array(b.half),
    )
}

fn infill_solid_box(b: &InfillBox) -> SolidBox {
    SolidBox {
        center: b.center.map(f64::from),
        half: b.half.map(f64::from),
        yaw_deg: f64::from(b.yaw_deg),
        pitch_deg: 0.0,
    }
}

fn delve_masonry_cut() -> Masonry {
    Masonry {
        course: [0.36, 0.52],
        block: [0.62, 1.15],
        depth: 0.14,
        chipped: 0.44,
        variation: 0.32,
        ..Default::default()
    }
}

/// Build the world-space step box colliders of a `StairFlight` directly from
/// `Architecture::stair::solids()`. Shared by live spawning and headless tests.
pub fn stair_world_solids(
    st: &StairFlight,
    seed: u32,
) -> EngineResult<(Architecture, Place, Vec<(Place, Vec3)>)> {
    let cut = delve_masonry_cut();
    let part = Architecture::stair(st.width_m, st.rise_m, st.run_m, st.steps, &cut, seed)?;
    let pose =
        Place::new(st.bottom_at[0], st.bottom_at[1], st.bottom_at[2]).with_yaw_deg(st.yaw_deg);
    let transform = pose.to_matrix();
    let mut solids = Vec::with_capacity(part.solids().len());
    for &(mut local, half) in part.solids() {
        local.position = transform.transform_point3(local.position);
        local.yaw_degrees += st.yaw_deg;
        let roundoff = local.position.abs().max_element() * f32::EPSILON;
        solids.push((local, half + Vec3::splat(roundoff)));
    }
    Ok((part, pose, solids))
}

impl DelveRules {
    /// Build host cover, mechanism, and hazard rules directly from any slice of
    /// warrens (zero GPU/mesh/asset I/O; safe for `< 50 ms` headless tests).
    pub fn from_warrens(warrens: &[Arc<Warren>]) -> Self {
        let mut sites = Vec::new();
        for w in warrens {
            if let Some(plan) = w.delve() {
                let mut site = SiteRules::from_plan(plan);
                site.drops = w.fittings.drops.clone();
                sites.push(site);
            }
            let f = &w.fittings;
            if !f.fixtures.is_empty() || !f.hazards.is_empty() {
                let boxes = f
                    .fixtures
                    .iter()
                    .filter_map(|fx| fx.frame.as_ref())
                    .flat_map(|frame| frame.infill.iter())
                    .map(infill_solid_box)
                    .collect::<Vec<_>>();
                let covers = f
                    .fixtures
                    .iter()
                    .filter(|fx| fx.frame.is_some())
                    .map(|fx| BuiltCover::new(boxes.clone(), fx.at[1]))
                    .collect();
                let mut site = SiteRules::new(w.id(), 1, covers, &f.fixtures, &f.hazards);
                site.drops = f.drops.clone();
                site.secrets = f.secrets.clone();
                for fx in &f.fixtures {
                    let [x, y, z] = fx.at;
                    let level = w.wing_index([x, y + 1., z]).map_or(1, |i| {
                        let [a, b] = w.file.wings[i].levels;
                        a.midpoint(b)
                    });
                    site.levels.insert(fx.id.clone(), level);
                }
                sites.push(site);
            }
        }
        Self {
            sites,
            ..Self::default()
        }
    }

    pub fn install(&self, host: &mut Host) -> Result<(), String> {
        for cache in self.treasure.iter() {
            host.install_mechanism(cache.mechanism())?;
        }
        for site in &self.sites {
            for cover in &site.covers {
                host.install_built_cover(cover.clone());
            }
            for fx in &site.fixtures {
                let m = fx.to_mechanism();
                let level = site
                    .levels
                    .get(m.fixture_id())
                    .copied()
                    .unwrap_or(site.treasure_level);
                host.install_delve_fixture(m, level)?;
            }
            for secret in &site.secrets {
                host.install_secret(secret.clone());
            }
            for (boss, id, name) in &site.drops {
                host.install_key_drop(boss, id, name)?;
            }
            if let Some((center, radius_m, zones)) = &site.hazard_site {
                host.install_hazard_site(site.id.clone(), *center, *radius_m, zones.clone())?;
            }
        }
        Ok(())
    }
}

impl SiteRules {
    fn from_plan(plan: &DelvePlan) -> Self {
        let all_solids: Vec<SolidBox> = plan
            .structural_boxes()
            .iter()
            .map(infill_solid_box)
            .collect();
        // Emit one BuiltCover per distinct storey elevation so Routes::steer
        // separates upper and lower navigation cleanly while cross-storey eye
        // rays evaluate all structural boxes in 3D.
        let covers = plan
            .storey_floors()
            .into_iter()
            .map(|fy| BuiltCover::new(all_solids.clone(), fy))
            .collect();

        Self::new(
            &plan.id,
            plan.levels[0].midpoint(plan.levels[1]),
            covers,
            &plan.fixtures,
            &plan.hazards,
        )
    }
    fn new(
        id: &str,
        treasure_level: u32,
        covers: Vec<BuiltCover>,
        parts: &[solvane_areas::dungeon::DelveFixture],
        zones: &[HazardZone],
    ) -> Self {
        let fixtures = parts
            .iter()
            .map(|fx| match &fx.kind {
                FixtureKind::Grate { rail_height_m, .. } => {
                    let (w, h) = match rail_height_m {
                        Some(rh) => (
                            fx.frame.as_ref().map_or(2.9, |f| f.opening_width_m + 0.1),
                            *rh,
                        ),
                        None => fx
                            .frame
                            .as_ref()
                            .map_or((2.6, 3.1), DoorwayFrame::leaf_size),
                    };
                    FixtureRule::Grate {
                        id: fx.id.clone(),
                        at: fx.at,
                        yaw_deg: fx.yaw_deg,
                        width: w,
                        height: h,
                        passage: fx.frame.as_ref().and_then(DoorwayFrame::shuts),
                    }
                }
                FixtureKind::KeySource {
                    label,
                    key_name,
                    lever,
                    ..
                } => FixtureRule::KeySource {
                    id: fx.id.clone(),
                    at: fx.at,
                    label: label.clone(),
                    key_name: key_name.clone(),
                    lever: lever.is_some(),
                },
                FixtureKind::ProgressDoor(door) => {
                    let (w, h) = fx
                        .frame
                        .as_ref()
                        .map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                    FixtureRule::ProgressDoor {
                        id: fx.id.clone(),
                        at: fx.at,
                        yaw_deg: fx.yaw_deg,
                        width: w,
                        height: h,
                        passage: fx.frame.as_ref().and_then(DoorwayFrame::shuts),
                        door: door.clone(),
                        by_lever: matches!(&door.opens, DoorOpens::Key { source, .. } if parts.iter().any(
                            |src| &src.id == source && matches!(src.kind, FixtureKind::KeySource { lever: Some(_), .. }),
                        )),
                    }
                }
                FixtureKind::BarredReturn { lever, .. } => {
                    let (w, h) = fx
                        .frame
                        .as_ref()
                        .map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                    FixtureRule::BarredReturn {
                        id: fx.id.clone(),
                        at: fx.at,
                        yaw_deg: fx.yaw_deg,
                        width: w,
                        height: h,
                        passage: fx.frame.as_ref().and_then(DoorwayFrame::shuts),
                        lever: *lever,
                    }
                }
                FixtureKind::Chest {
                    reward_id,
                    reward_name,
                    ..
                } => FixtureRule::Chest {
                    id: fx.id.clone(),
                    at: fx.at,
                    reward_id: reward_id.clone(),
                    reward_name: reward_name.clone(),
                },
                FixtureKind::Hidden { is, label, name } => {
                    FixtureRule::Hidden { id: fx.id.clone(), at: fx.at, is: *is, label: label.clone(), name: name.clone() }
                }
                FixtureKind::Reliquary {
                    reward_id,
                    reward_name,
                } => FixtureRule::Reliquary {
                    id: fx.id.clone(),
                    at: fx.at,
                    reward_id: reward_id.clone(),
                    reward_name: reward_name.clone(),
                },
            })
            .collect();

        let hazard_site = if zones.is_empty() {
            None
        } else {
            let n = zones.len() as f32;
            let mut center = [0.0f32; 3];
            for h in zones {
                center[0] += h.center[0] / n;
                center[1] += h.center[1] / n;
                center[2] += h.center[2] / n;
            }
            let max_r = zones
                .iter()
                .map(|h| {
                    let dx = h.center[0] - center[0];
                    let dy = h.center[1] - center[1];
                    let dz = h.center[2] - center[2];
                    (dx * dx + dy * dy + dz * dz).sqrt() + h.radius_m
                })
                .fold(0.0f32, f32::max);
            Some((center, max_r + HAZARD_SITE_MARGIN_M, zones.to_vec()))
        };

        Self {
            id: id.into(),
            drops: vec![],
            secrets: vec![],
            levels: Default::default(),
            treasure_level,
            covers,
            fixtures,
            hazard_site,
        }
    }
}

impl FixtureRule {
    fn to_mechanism(&self) -> Mechanism {
        match self {
            FixtureRule::Grate {
                id,
                at,
                yaw_deg,
                width,
                height,
                passage,
            } => Mechanism::grate(id, *at, *yaw_deg, *width, *height).across(*passage),
            FixtureRule::KeySource {
                id,
                at,
                label,
                key_name,
                lever,
            } => {
                let m = Mechanism::key_source(id, *at, label.clone(), key_name.clone());
                if *lever {
                    m.pulled()
                } else {
                    m
                }
            }
            FixtureRule::ProgressDoor {
                id,
                at,
                yaw_deg,
                width,
                height,
                passage,
                door,
                by_lever,
            } => Mechanism::door(id, *at, *yaw_deg, [*width, *height], door, *by_lever).across(*passage),
            FixtureRule::BarredReturn {
                id,
                at,
                yaw_deg,
                width,
                height,
                passage,
                lever,
            } => Mechanism::barred(id, *at, *yaw_deg, *width, *height, *lever).across(*passage),
            FixtureRule::Chest {
                id,
                at,
                reward_id,
                reward_name,
            } => Mechanism::chest(
                id,
                *at,
                Thing::Goods(Goods {
                    id: reward_id.clone(),
                    name: reward_name.clone(),
                    kind: "relic".into(),
                    value: 35,
                    weight: 0.35,
                }),
            ),
            FixtureRule::Hidden { id, at, is, label, name } => Mechanism::hidden(id, *at, *is, label, name),
            FixtureRule::Reliquary {
                id,
                at,
                reward_id,
                reward_name,
            } => Mechanism::reliquary(
                id,
                *at,
                Thing::Goods(Goods {
                    id: reward_id.clone(),
                    name: reward_name.clone(),
                    kind: "relic".into(),
                    value: 45,
                    weight: 0.4,
                }),
            ),
        }
    }
}

#[derive(engine_shelf::Keep)]
struct PreparedFixture {
    id: String,
    at: Vec3,
    yaw_deg: f32,
    kind: PreparedFixtureKind,
}

#[derive(engine_shelf::Keep)]
enum PreparedFixtureKind {
    Grate {
        leaf_w: f32,
        leaf_h: f32,
    },
    KeySource {
        lever: Option<LeverMount>,
        written: Option<notes::Stand>,
        reads: bool,
    },
    Door { leaves: leaves::Leaves, bar: Option<crossbar::Crossbar>, handle: Option<LeverAt> },
    /// Two iron leaves, with leaves of crystal (Sylvaris).
    Shutter {
        open_w: f32,
        open_h: f32,
    },
    BarredReturn {
        leaf_w: f32,
        leaf_h: f32,
        lever: Vec3,
        mount: Option<LeverMount>,
    },
    /// None: the iron-bound trunk, whose model every dungeon shares.
    Chest(Option<chests::Made>),
    /// The big copper chest of Contraband Cove.
    PayChest,
    /// A chest its surroundings draw: only what is in it is ours.
    DrawnChest,
    /// Something small that is hidden, and what of it comes out: shut, and open.
    Hidden { is: Hides, moves: Option<(PreparedMesh, [Place; 2])> },
    Reliquary,
}

/// Off-thread prepared masonry jamb infill, drop lips, stairs, `#373` dungeon
/// props, thermal fissure visuals, and host rules.
#[derive(engine_shelf::Keep)]
pub struct DelveSetPlan {
    scenery: Vec<(PreparedMesh, Place)>,
    scenery_lamps: Vec<Lamp>,
    solids: Vec<(Place, Vec3)>,
    fixtures: Vec<PreparedFixture>,
    clues: Vec<clues::Clues>,
    hazards: Vec<Vent>,
    portcullis: PreparedMesh,
    cell_door: PreparedMesh,
    /// The leaf of Sylvaris' shutters, where the plan has any.
    shutter: Option<Shutter>,
    altar: PreparedMesh,
    chest_base: PreparedMesh,
    chest_lid: PreparedMesh,
    /// Body and lid of the pay chest, where the plan has it.
    pay_chest: Option<[PreparedMesh; 2]>,
    reliquary_base: PreparedMesh,
    reliquary_lid: PreparedMesh,
    pulls: pulls::Pulls,
    key_relic: PreparedMesh,
    pages: PreparedMesh,
    rules: DelveRules,
}

/// A vent's look, by what comes out of it.
#[derive(engine_shelf::Keep)]
enum Vent {
    Melt(fissure::Fissure, Color),
    Steam(steam::Valve),
    Dust(puff::Puffball),
}

impl Vent {
    fn prepare(w: &Warren, h: &HazardZone, stone: &TextureLayer, tint: Color) -> EngineResult<Self> {
        let c = Vec3::from_array(h.center);
        let floor = |x: f32, z: f32| w.drawn_floor(x, c.y, z);
        Ok(match h.kind {
            HazardKind::Steam => Vent::Steam(steam::Valve::prepare(&h.id, c, h.radius_m, &floor)?),
            HazardKind::Dust => Vent::Dust(puff::Puffball::prepare(&h.id, c, h.radius_m, &floor)?),
            _ => Vent::Melt(fissure::Fissure::prepare(&h.id, c, h.radius_m, &floor, stone)?, tint),
        })
    }

    /// What one cannot walk through.
    fn body(&self) -> Option<(Place, Vec3)> {
        match self {
            Vent::Dust(p) => Some(p.body()),
            Vent::Melt(..) | Vent::Steam(_) => None,
        }
    }

    fn place(self, world: &mut World) -> EngineResult<LiveVent> {
        Ok(match self {
            Vent::Melt(f, tint) => LiveVent::Melt(f.place(world, tint)?),
            Vent::Steam(v) => LiveVent::Steam(v.place(world)?),
            Vent::Dust(p) => LiveVent::Dust(p.place(world)?),
        })
    }
}

enum LiveVent {
    Melt(fissure::LiveFissure),
    Steam(steam::LiveValve),
    Dust(puff::LivePuffball),
}

impl LiveVent {
    fn id(&self) -> &str {
        match self {
            LiveVent::Melt(f) => &f.id,
            LiveVent::Steam(v) => &v.id,
            LiveVent::Dust(p) => &p.id,
        }
    }

    fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        match self {
            LiveVent::Melt(f) => f.sync(world, phase, time).map(|()| None),
            LiveVent::Steam(v) => v.sync(world, phase, time),
            LiveVent::Dust(p) => p.sync(world, phase, time),
        }
    }
}

/// Something to take hold of, on its post.
#[derive(engine_shelf::Keep)]
struct LeverAt {
    at: Vec3,
    mount: solvane_areas::dungeon::LeverMount,
}

/// The cell door's leaf as it is modelled (m), and how much thicker it is drawn.
const CELL_DOOR: Vec3 = Vec3::new(1.041, 2., 1.35);

impl PreparedFixture {
    fn make(
        fx: &solvane_areas::dungeon::DelveFixture,
        wall: Option<false_wall::FalseWall>,
        scenery: &mut Vec<(PreparedMesh, Place)>,
    ) -> EngineResult<Self> {
        let kind = match &fx.kind {
            FixtureKind::Grate { rail_height_m, .. } => {
                let (leaf_w, leaf_h) = match rail_height_m {
                    Some(rh) => (
                        fx.frame.as_ref().map_or(2.9, |f| f.opening_width_m + 0.1),
                        *rh,
                    ),
                    None => fx
                        .frame
                        .as_ref()
                        .map_or((2.6, 3.1), DoorwayFrame::leaf_size),
                };
                PreparedFixtureKind::Grate { leaf_w, leaf_h }
            }
            FixtureKind::KeySource { lever, written, .. } => {
                if let Some(m) = lever {
                    scenery.push(pulls::bracket(Vec3::from_array(fx.at), m)?);
                }
                let on = match written {
                    Some(on) => notes::Stand::make(*on, solvane_base::rng::name_hash(0, &fx.id))?,
                    None => None,
                };
                PreparedFixtureKind::KeySource { lever: *lever, written: on, reads: written.is_some() }
            }
            FixtureKind::ProgressDoor(spec) => {
                let opening = fx.frame.as_ref().map_or([2.5, 3.0], |d| [d.opening_width_m, d.opening_height_m]);
                let handle = spec.handle.as_ref().map(|h| LeverAt { at: Vec3::from_array(h.at), mount: h.mount() });
                if let Some(h) = &handle {
                    scenery.push(pulls::bracket(h.at, &h.mount)?);
                }
                PreparedFixtureKind::Door {
                    leaves: match wall {
                        Some(wall) => leaves::Leaves::of_wall(wall),
                        None => leaves::Leaves::make(spec, opening, solvane_base::rng::name_hash(0, &fx.id))?,
                    },
                    bar: spec.bar.as_ref().map(|b| crossbar::Crossbar::make(b, opening[0])).transpose()?,
                    handle,
                }
            }
            FixtureKind::BarredReturn { lever, mount } => {
                let (leaf_w, leaf_h) = fx
                    .frame
                    .as_ref()
                    .map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                if let Some(m) = mount {
                    scenery.push(pulls::bracket(Vec3::from_array(*lever), m)?);
                }
                PreparedFixtureKind::BarredReturn {
                    leaf_w,
                    leaf_h,
                    lever: Vec3::from_array(*lever),
                    mount: *mount,
                }
            }
            FixtureKind::Chest { look, .. } => {
                PreparedFixtureKind::Chest(chests::Made::of(*look, &fx.id)?)
            }
            FixtureKind::Hidden { is, .. } => PreparedFixtureKind::Hidden { is: *is, moves: None },
            FixtureKind::Reliquary { .. } => PreparedFixtureKind::Reliquary,
        };
        Ok(Self {
            id: fx.id.clone(),
            at: Vec3::from_array(fx.at),
            yaw_deg: fx.yaw_deg,
            kind,
        })
    }
}

/// The stone the jambs, stairs and burst floors are cut from.
pub fn cut_stone() -> EngineResult<TextureLayer> {
    crate::material_assets::layer(crate::land::textures_dir().join("concord_face"), 1.4)
}

impl DelveSetPlan {
    /// Prepare masonry jambs, cantilevered drop lips, cut-stone stairs, `#373`
    /// dungeon props, hazard visuals, and host rules off the frame thread for
    /// every one of `dungeons`.
    pub fn prepare(dungeons: &[Arc<Warren>], props_dir: &Path) -> EngineResult<Self> {
        let rules = DelveRules::from_warrens(dungeons);
        let stone = cut_stone()?;
        let cut = delve_masonry_cut();
        let surrounds = surround::Surrounds::load(&crate::game_root().join("../data"))?;
        let paints = false_wall::Paints::load(&crate::game_root().join("../data"))?;
        let mut clues = Vec::new();

        let mut scenery = Vec::new();
        let mut scenery_lamps = Vec::new();
        let mut solids = Vec::new();
        let mut fixtures = Vec::new();
        let mut hazards = Vec::new();
        let mut seed = 1401u32;

        let push_slab = |masonry: &mut Vec<(PreparedMesh, Place)>,
                         solids: &mut Vec<(Place, Vec3)>,
                         seed: &mut u32,
                         b: &InfillBox,
                         tint: Color|
         -> EngineResult<()> {
            let size = Vec3::new(b.half[0] * 2.0, b.half[1] * 2.0, b.half[2] * 2.0);
            let part = Architecture::slab(size, &cut, *seed)?;
            *seed = seed.wrapping_add(1);
            let mut mesh = part.into_mesh();
            stone.apply_scaled(&mut mesh, 1.4)?;
            mesh.set_growth(Growth {
                moss: 0.42,
                lichen: 0.24,
                stains: 0.52,
            })?;
            let bottom_y = b.center[1] - b.half[1];
            let mut pose = Place::new(b.center[0], bottom_y, b.center[2]).with_yaw_deg(b.yaw_deg);
            pose.tint = tint;
            masonry.push((mesh.prepare(), pose));
            solids.push(collider(b));
            Ok(())
        };

        for w in dungeons {
            let (parts, zones, stone_tint) = if let Some(plan) = w.delve() {
                ship::prepare(plan, &mut scenery, &mut solids, &mut scenery_lamps)?;
                dynamo::prepare(plan, &mut scenery, &mut scenery_lamps)?;
                let stone_tint = match plan.theme.as_str() {
                    "basalt_sump" => rgb(126, 118, 114),
                    "dynamo" => rgb(114, 132, 133),
                    "reliquary" => rgb(154, 162, 174),
                    _ => rgb(168, 178, 184),
                };
                for d in &plan.drops {
                    push_slab(&mut scenery, &mut solids, &mut seed, &d.slab, stone_tint)?;
                    push_slab(
                        &mut scenery,
                        &mut solids,
                        &mut seed,
                        &d.back_wall,
                        stone_tint,
                    )?;
                }
                for slab in &plan.landing_slabs {
                    push_slab(&mut scenery, &mut solids, &mut seed, slab, stone_tint)?;
                }
                for (idx, st) in plan.stairs.iter().enumerate() {
                    let (part, mut pose, step_solids) =
                        stair_world_solids(st, 2201u32.wrapping_add(idx as u32))?;
                    let mut mesh = part.into_mesh();
                    stone.apply_scaled(&mut mesh, 1.4)?;
                    mesh.set_growth(Growth {
                        moss: 0.32,
                        lichen: 0.22,
                        stains: 0.45,
                    })?;
                    pose.tint = stone_tint;
                    scenery.push((mesh.prepare(), pose));
                    solids.extend(step_solids);
                }
                (&plan.fixtures, &plan.hazards, stone_tint)
            } else {
                (
                    &w.fittings.fixtures,
                    &w.fittings.hazards,
                    rgb(130, 123, 118),
                )
            };
            for fx in parts {
                let secret = w.fittings.secrets.iter().find(|s| s.id == fx.id);
                if let (Some(secret), Some(frame)) = (secret, &fx.frame) {
                    let (wall, told) = hidden_wall(w, secret, frame, paints.at(w, fx.at)?, &mut scenery)?;
                    solids.extend(frame.infill.iter().map(collider));
                    clues.push(told);
                    fixtures.push(PreparedFixture::make(fx, Some(wall), &mut scenery)?);
                    continue;
                }
                if let Some(secret) = secret {
                    let (find, told) = hidden_find(w, secret, fx, paints.at(w, fx.at)?, &mut scenery, &mut solids)?;
                    clues.push(told);
                    fixtures.push(find);
                    continue;
                }
                if let Some(frame) = &fx.frame {
                    let (meshes, stands) = surround::build(frame, surrounds.at(w, fx.at)?, &fx.id)?;
                    scenery.extend(meshes.into_iter().map(|m| (m.prepare(), stands)));
                    solids.extend(frame.infill.iter().map(collider));
                }
                fixtures.push(PreparedFixture::make(fx, None, &mut scenery)?);
            }
            for h in zones {
                let vent = Vent::prepare(w, h, &stone, stone_tint)?;
                solids.extend(vent.body());
                hazards.push(vent);
            }
        }

        let load_prop = |rel: &str| -> EngineResult<PreparedMesh> {
            Ok(crate::material_assets::mesh(props_dir.join(rel), props_dir)?.prepare())
        };
        let portcullis = load_prop("dungeon/prop_dungeon_portcullis.glb")?;
        let cell_door = load_prop("dungeon/prop_dungeon_cell_door.glb")?;
        let altar = load_prop("dungeon/prop_shrine_altar.glb")?;
        let chest_base = load_prop("dungeon/prop_dungeon_chest_base.glb")?;
        let chest_lid = load_prop("dungeon/prop_dungeon_chest_lid.glb")?;
        let reliquary_base = load_prop("dungeon/prop_shrine_reliquary_base.glb")?;
        let reliquary_lid = load_prop("dungeon/prop_shrine_reliquary_lid.glb")?;
        let pulls = pulls::Pulls::make()?;
        let key_relic = offering::key()?.prepare();
        let pages = offering::pages(7)?.prepare();

        Ok(Self {
            scenery,
            scenery_lamps,
            solids,
            fixtures,
            clues,
            hazards,
            portcullis,
            cell_door,
            shutter: None,
            altar,
            chest_base,
            chest_lid,
            pay_chest: None,
            reliquary_base,
            reliquary_lid,
            pulls,
            key_relic,
            pages,
            rules,
        })
    }

    pub fn rules(&self) -> DelveRules {
        self.rules.clone()
    }

    /// What stands there and never moves.
    fn spawn_scenery(&mut self, world: &mut World) -> EngineResult<()> {
        for lamp in self.scenery_lamps.drain(..) {
            world.add_lamp(lamp)?;
        }
        for (mesh, place) in self.scenery.drain(..) {
            let lod = world.spawn_lod_prepared(vec![(mesh, 260.0)])?;
            world.set_lod_places(lod, &[place])?;
        }
        for (place, half) in self.solids.drain(..) {
            world.add_collider_box(place, half)?;
        }
        Ok(())
    }

    pub fn spawn(mut self, world: &mut World, host: &Host) -> EngineResult<DelveSet> {
        self.spawn_scenery(world)?;
        let mut synced = Vec::new();
        let mut glass = None;
        for fx in self.fixtures {
            let open = host.mechanism_open(&fx.id);
            let at = fx.at;
            let stand = stand_box(&fx.kind, at);
            let yaw = fx.yaw_deg;
            let base = Place::new(at.x, at.y, at.z).with_yaw_deg(yaw);
            let mut parts = Vec::new();
            let mut mount = |world: &mut World,
                             mesh: &PreparedMesh,
                             path: Motion,
                             solid: bool|
             -> EngineResult<EntityId> {
                let entity =
                    world.place_prepared(mesh.clone(), path.at(if open { 1. } else { 0. }))?;
                // The models start at floor level. Engine's bounding box carries
                // their local centre and scale as the actual leaf rotates or lifts.
                if solid {
                    world.add_body(entity, Body::kinematic().shape(BodyShape::BoundingBox))?;
                }
                parts.push((entity, path));
                Ok(entity)
            };
            let seconds = match fx.kind {
                PreparedFixtureKind::Grate { leaf_w, leaf_h } => {
                    world.place_prepared(self.portcullis.clone(), grille(base, leaf_w, leaf_h))?;
                    world.add_collider_box(
                        Place::new(at.x, at.y + leaf_h * 0.5, at.z).with_yaw_deg(yaw),
                        Vec3::new(leaf_w * 0.5, leaf_h * 0.5, Mechanism::HALF_DEPTH),
                    )?;
                    continue;
                }
                PreparedFixtureKind::KeySource { lever: Some(m), .. } => {
                    let (path, seconds) = pulls::motion(m.pull, at, m.yaw_deg);
                    mount(world, self.pulls.mesh(m.pull), path, false)?;
                    seconds
                }
                PreparedFixtureKind::KeySource { lever: None, written, reads } => {
                    let top = match &written {
                        Some(on) => stand_note(world, on, base)?,
                        None => {
                            stand_solid(world, &self.altar, base, Vec3::new(0.75, 0.6, 0.4))?;
                            None
                        }
                    };
                    // What is written on the thing itself has no pages.
                    if written.is_none() || top.is_some() {
                        let lies = [false, true].map(|taken| offering::pose(at, yaw, reads, top, taken));
                        let mesh = if reads { &self.pages } else { &self.key_relic };
                        mount(world, mesh, Motion::Slide(lies), false)?;
                    }
                    0.28
                }
                PreparedFixtureKind::Door { leaves: door, bar, handle } => {
                    let shared = if door.look == DoorLook::Portcullis { &self.portcullis } else { &self.cell_door };
                    synced.extend(hang_door(world, host, &fx.id, base, (door, shared), bar, handle.map(|h| (h, &self.pulls)))?);
                    continue;
                }
                PreparedFixtureKind::Shutter { open_w, open_h } => {
                    let leaf = self.shutter.as_ref().ok_or_else(|| EngineError::InvalidValue(format!("{}: no shutter was made", fx.id)))?;
                    let glass = match glass {
                        Some(glass) => glass,
                        None => *glass.insert(world.add_material(engine_canopy::stained_glass())?),
                    };
                    for side in [-1., 1.] {
                        let path = Motion::leaf(base, open_w, open_h, side, LEAF.extend(1.));
                        for (i, mesh) in leaf.carved.iter().enumerate() {
                            mount(world, mesh, path, i == 0)?;
                        }
                        for mesh in &leaf.glass {
                            let pane = mount(world, mesh, path, false)?;
                            world.set_custom_material(pane, glass)?;
                        }
                    }
                    1.1
                }
                PreparedFixtureKind::BarredReturn {
                    leaf_w,
                    leaf_h,
                    lever,
                    mount: wall,
                } => {
                    let closed = grille(base, leaf_w, leaf_h);
                    let mut raised = closed;
                    raised.position.y += RAISE_OPEN_M.max(leaf_h);
                    mount(world, &self.portcullis, Motion::Slide([closed, raised]), true)?;
                    let (handle, _) = pulls::motion(Pull::Lever, lever, wall.map_or(yaw, |m| m.yaw_deg));
                    mount(world, self.pulls.mesh(Pull::Lever), handle, false)?;
                    0.92
                }
                PreparedFixtureKind::Chest(Some(made)) => {
                    made.stand(world, base)?;
                    for (mesh, path) in made.lids(base) {
                        mount(world, mesh, path, false)?;
                    }
                    0.5
                }
                PreparedFixtureKind::Chest(None) => {
                    stand_solid(world, &self.chest_base, base, chests::TRUNK_HALF)?;
                    mount(world, &self.chest_lid, Motion::lid(base, 0.44, 0.275, -100.), false)?;
                    0.46
                }
                PreparedFixtureKind::PayChest => {
                    let [body, lid] = self.pay_chest.as_ref().ok_or_else(|| EngineError::InvalidValue(format!("{}: no pay chest was made", fx.id)))?;
                    stand_solid(world, body, base, PAY_CHEST * 0.5)?;
                    mount(world, lid, Motion::lid(base, PAY_CHEST_HINGE[0], PAY_CHEST_HINGE[1], -100.), false)?;
                    0.8
                }
                PreparedFixtureKind::DrawnChest => 0.,
                PreparedFixtureKind::Hidden { moves, .. } => {
                    synced.push(hang_find(world, fx.id, base, open, moves, stand)?);
                    continue;
                }
                PreparedFixtureKind::Reliquary => {
                    stand_solid(world, &self.altar, base, Vec3::new(0.75, 0.6, 0.4))?;
                    let mut shrine = base;
                    shrine.position.y += 1.205;
                    world.place_prepared(self.reliquary_base.clone(), shrine)?;
                    mount(world, &self.reliquary_lid, Motion::lid(shrine, 0.29, 0.13, -110.), false)?;
                    0.38
                }
            };
            synced.push(SyncedFixture {
                id: fx.id,
                travel: Travel::new(open),
                open,
                seconds,
                parts,
                stand,
            });
        }

        let hazards = self.hazards.into_iter().map(|v| v.place(world)).collect::<EngineResult<_>>()?;

        let clues = self.clues.into_iter().map(|c| c.spawn(world, host)).collect::<EngineResult<_>>()?;
        synced.sort_unstable_by(|a, b| a.id.cmp(&b.id));
        Ok(DelveSet {
            clues,
            seen: host.opened_fixtures().len(),
            turns: host.door_turns(),
            moving: Vec::new(),
            synced,
            hazards,
            heard: Vec::new(),
            clock_s: 0.,
        })
    }
}

/// The false wall of `secret` and what gives it away. What of it never moves joins the scenery.
fn hidden_wall(
    w: &Warren,
    secret: &solvane_areas::dungeon::Secret,
    frame: &DoorwayFrame,
    paint: &false_wall::Paint,
    scenery: &mut Vec<(PreparedMesh, Place)>,
) -> EngineResult<(false_wall::FalseWall, clues::Clues)> {
    let mut wall = false_wall::FalseWall::build(frame, paint, &secret.id)?;
    let [x, y, z] = secret.at;
    let base = Place::new(x, y, z).with_yaw_deg(secret.yaw_deg);
    let own = solvane_base::flat::Frame::new(secret.at, secret.yaw_deg);
    let floor = |ox: f32, oz: f32| {
        let [px, pz] = own.to_world([ox, oz]);
        // Where the drawn rock has no floor near, the thing lies in it and is not seen.
        w.drawn_floor(px, y, pz).map_or(-0.3, |f| f - y)
    };
    let told = clues::Clues::make(secret, &wall.skin, &floor)?;
    let mut stands = base;
    stands.position.y -= wall.skin.down;
    scenery.push((std::mem::take(&mut wall.stands).prepare(), stands));
    Ok((wall, told))
}

/// The chest that a false bottom is in, how it looks: one of the place's own or of a delve's plan.
pub(super) fn chest_over(w: &Warren, secret: &solvane_areas::dungeon::Secret) -> Option<solvane_areas::dungeon::ChestLook> {
    let chest = secret.within.as_ref()?;
    w.fixtures().find_map(|fx| match fx.kind {
        FixtureKind::Chest { look, .. } if fx.id == *chest => Some(look),
        _ => None,
    })
}

/// Something small that is hidden, with what gives it away.
fn hidden_find(
    w: &Warren,
    secret: &solvane_areas::dungeon::Secret,
    fx: &solvane_areas::dungeon::DelveFixture,
    paint: &false_wall::Paint,
    scenery: &mut Vec<(PreparedMesh, Place)>,
    solids: &mut Vec<(Place, Vec3)>,
) -> EngineResult<(PreparedFixture, clues::Clues)> {
    let FixtureKind::Hidden { is, name, .. } = &fx.kind else {
        return Err(EngineError::InvalidValue(format!("{}: a secret of no kind", fx.id)));
    };
    let [x, y, z] = secret.at;
    let own = solvane_base::flat::Frame::new(secret.at, secret.yaw_deg);
    let floor = |ox: f32, oz: f32| {
        let [px, pz] = own.to_world([ox, oz]);
        w.drawn_floor(px, y, pz).map_or(0., |f| f - y)
    };
    let find = finds::Find::make(secret, paint, chest_over(w, secret), name, &floor)?;
    let base = Place::new(x, y, z).with_yaw_deg(secret.yaw_deg);
    scenery.extend(find.stands.into_iter().map(|m| (m.prepare(), base)));
    if let Some(half) = find.half {
        solids.push((Place::new(x, y + half.y, z).with_yaw_deg(secret.yaw_deg), half));
    }
    let made = PreparedFixture {
        id: fx.id.clone(),
        at: Vec3::from_array(secret.at),
        yaw_deg: secret.yaw_deg,
        kind: PreparedFixtureKind::Hidden { is: *is, moves: find.moves.map(|(mesh, lies)| (mesh.prepare(), lies)) },
    };
    Ok((made, clues::Clues::itself(secret, find.sign, *is == Hides::Writing)))
}

/// What comes out of the wall or up out of the chest where something small is hidden.
fn hang_find(
    world: &mut World,
    id: String,
    base: Place,
    open: bool,
    moves: Option<(PreparedMesh, [Place; 2])>,
    stand: Option<(Vec3, f32)>,
) -> EngineResult<SyncedFixture> {
    let mut parts = vec![];
    if let Some((mesh, lies)) = moves {
        let path = leaves::hung(base, Motion::Slide(lies));
        let out = world.place_prepared(mesh, path.at(if open { 1. } else { 0. }))?;
        world.set_passable(out, true)?;
        parts.push((out, path));
    }
    Ok(SyncedFixture { id, travel: Travel::new(open), open, seconds: 0.6, parts, stand })
}

/// Hangs a door with its bar and with what it is worked by.
fn hang_door(
    world: &mut World,
    host: &Host,
    id: &str,
    base: Place,
    (door, shared): (leaves::Leaves, &PreparedMesh),
    bar: Option<crossbar::Crossbar>,
    handle: Option<(LeverAt, &pulls::Pulls)>,
) -> EngineResult<Vec<SyncedFixture>> {
    let mut lots = spawn_door(world, host, id, base, door, shared)?;
    if let (Some((h, pulls)), Some(last)) = (handle, lots.last_mut()) {
        let (path, _) = pulls::motion(h.mount.pull, h.at, h.mount.yaw_deg);
        let open = if host.mechanism_open(id) { 1. } else { 0. };
        last.parts.push((world.place_prepared(pulls.mesh(h.mount.pull).clone(), path.at(open))?, path));
    }
    if let Some(bar) = bar {
        lots.push(hang_bar(world, host, id, base, bar)?);
    }
    Ok(lots)
}

/// Hangs a door. Each blow that it takes moves pieces of its own, by the mark the
/// host leaves for it; the last ones go with the door's own id.
fn spawn_door(
    world: &mut World,
    host: &Host,
    id: &str,
    base: Place,
    door: leaves::Leaves,
    shared: &PreparedMesh,
) -> EngineResult<Vec<SyncedFixture>> {
    let open = host.mechanism_open(id);
    let seconds = door.seconds();
    let mut lots: Vec<SyncedFixture> = (1..=door.blows)
        .map(|n| {
            let last = n == door.blows;
            let id = if last { id.to_string() } else { blow_mark(id, n) };
            let done = open || host.mechanism_open(&id);
            SyncedFixture { id, travel: Travel::new(done), open: done, seconds, parts: vec![], stand: None }
        })
        .collect();
    let last = lots.len() - 1;
    for path in door.shared(base) {
        let leaf = world.place_prepared(shared.clone(), path.at(if open { 1. } else { 0. }))?;
        world.add_body(leaf, Body::kinematic().shape(BodyShape::BoundingBox))?;
        lots[last].parts.push((leaf, path));
    }
    if door.boxed() {
        // Nobody squeezes through between two boards.
        let half = Vec3::new(door.open_w * 0.5, door.open_h * 0.5, 0.16);
        let mut shut = base;
        shut.position.y += half.y;
        let mut gone = shut;
        gone.position.y -= BOX_SINKS_M;
        let path = Motion::Slide([shut, gone]);
        let stands_in = world.place_prepared(Mesh::ball(Vec3::ZERO, 0.02, Color::WHITE)?.prepare(), path.at(if open { 1. } else { 0. }))?;
        world.set_unseen(stands_in, true)?;
        world.add_body(stands_in, Body::kinematic().shape(BodyShape::Box(half)))?;
        lots[last].parts.push((stands_in, path));
    }
    for piece in door.pieces {
        let path = leaves::hung(base, piece.motion);
        let lot = usize::from(piece.blow).checked_sub(1);
        let done = lot.is_some_and(|lot| lots[lot].travel.is_open());
        let entity = world.place_prepared(piece.mesh, path.at(if done { 1. } else { 0. }))?;
        if piece.solid {
            world.add_body(entity, Body::kinematic().shape(BodyShape::BoundingBox))?;
        } else {
            world.set_passable(entity, true)?;
        }
        if let Some(lot) = lot {
            lots[lot].parts.push((entity, path));
        }
    }
    Ok(lots)
}

/// Lays the bar of the door `id` across it or beside it, as the host has it.
fn hang_bar(world: &mut World, host: &Host, id: &str, base: Place, bar: crossbar::Crossbar) -> EngineResult<SyncedFixture> {
    let hooks = world.place_prepared(bar.hooks, base)?;
    world.set_passable(hooks, true)?;
    let off = !host.bar_lies(id);
    let path = leaves::hung(base, bar.off);
    let beam = world.place_prepared(bar.beam, path.at(if off { 1. } else { 0. }))?;
    world.add_body(beam, Body::kinematic().shape(BodyShape::BoundingBox))?;
    Ok(SyncedFixture {
        id: bar_mark(id),
        travel: Travel::new(off),
        open: off,
        seconds: crossbar::Crossbar::SECONDS,
        parts: vec![(beam, path)],
        stand: None,
    })
}

/// Sets a thing down on its foot, with a box of these half sizes round it.
fn stand_solid(world: &mut World, mesh: &PreparedMesh, foot: Place, half: Vec3) -> EngineResult<()> {
    world.place_prepared(mesh.clone(), foot)?;
    collider_stand(world, foot, half)
}

/// The box that stops a body, over the foot of what stands there.
fn collider_stand(world: &mut World, foot: Place, half: Vec3) -> EngineResult<()> {
    let mut middle = foot;
    middle.position.y += half.y;
    world.add_collider_box(middle, half)?;
    Ok(())
}

/// Sets down what a note is on. How high its pages lie, if it has any.
fn stand_note(world: &mut World, on: &notes::Stand, foot: Place) -> EngineResult<Option<f32>> {
    let (first, rest) = on.meshes.split_first().ok_or_else(|| EngineError::InvalidValue("a note is on nothing".into()))?;
    stand_solid(world, first, foot, on.half)?;
    for mesh in rest {
        let laid = world.place_prepared(mesh.clone(), foot)?;
        world.set_passable(laid, true)?;
    }
    Ok(on.pages_m)
}

/// Mutate only via DelveSet::sync. A single clock drives both halves of a door.
struct SyncedFixture {
    id: String,
    travel: Travel,
    /// Where it is on its way to.
    open: bool,
    seconds: f32,
    parts: Vec<(EntityId, Motion)>,
    /// The centre and reach of the plain collider box it stands on (a
    /// chest's body, an altar): a ray that hits such a box names no entity.
    stand: Option<(Vec3, f32)>,
}

/// Where a click on a fixture's plain collider box lands, and how far from
/// that box's centre a hit still counts (half its diagonal and a little).
fn stand_box(kind: &PreparedFixtureKind, at: Vec3) -> Option<(Vec3, f32)> {
    match kind {
        PreparedFixtureKind::Chest(None) => Some((at + Vec3::Y * 0.22, 0.75)),
        PreparedFixtureKind::Chest(Some(made)) => Some((at + Vec3::Y * made.half.y, made.half.length() + 0.15)),
        PreparedFixtureKind::PayChest => Some((at + Vec3::Y * PAY_CHEST.y * 0.5, PAY_CHEST.length() * 0.5 + 0.08)),
        PreparedFixtureKind::DrawnChest => Some((at + Vec3::Y * 0.25, 0.7)),
        PreparedFixtureKind::Hidden { is, .. } => {
            let (up, reach) = finds::Find::seen(*is);
            Some((at + Vec3::Y * up, reach))
        }
        PreparedFixtureKind::KeySource { written: Some(on), .. } => Some((at + Vec3::Y * on.half.y, on.half.length() + 0.1)),
        PreparedFixtureKind::Reliquary | PreparedFixtureKind::KeySource { lever: None, .. } => {
            Some((at + Vec3::Y * 0.6, 1.2))
        }
        _ => None,
    }
}

impl Motion {
    fn leaf(base: Place, width: f32, height: f32, side: f32, model: Vec3) -> Self {
        // Both models have pintles on -X. Turn the right leaf around so
        // its lock faces the seam and both swing into the +Z passage.
        let half_width = width * 0.25;
        let mut closed = base.with_stretch(Vec3::new(2. * half_width / model.x, height / model.y, model.z));
        closed.position = base
            .to_matrix()
            .transform_point3(Vec3::X * (side * half_width));
        if side > 0. {
            closed.yaw_degrees += 180.;
        }
        Self::Swing {
            closed,
            arm: half_width,
            angle: side * 100.,
        }
    }

    fn lid(base: Place, height: f32, back: f32, angle: f32) -> Self {
        // dungeon_props.json supplies each lid's pivot in the base frame.
        let mut hinge = base;
        hinge.position = base
            .to_matrix()
            .transform_point3(Vec3::new(0., height, -back));
        Self::Slide([hinge, hinge.with_pitch_deg(angle)])
    }
}

fn grille(base: Place, width: f32, height: f32) -> Place {
    base.with_stretch(Vec3::new(width / 2.5, height / 3.02, 1.))
}

/// Live delve visuals kept in sync with authoritative host `opened_fixtures`
/// and the single authoritative hazard phase clock (`host.hazard_phase`).
pub struct DelveSet {
    synced: Vec<SyncedFixture>,
    seen: usize,
    /// `Host::door_turns` at the last look.
    turns: usize,
    moving: Vec<usize>,
    clues: Vec<clues::LiveClues>,
    hazards: Vec<LiveVent>,
    /// What of it was heard since it was last asked, and where.
    heard: Vec<(&'static str, Vec3)>,
    /// Only makes fires leap.
    clock_s: f32,
}

impl DelveSet {
    pub fn clicked(&self, entity: EntityId) -> Option<&str> {
        self.synced
            .iter()
            .find(|fx| fx.parts.iter().any(|(id, _)| *id == entity))
            // A piece that a blow moves belongs to its door.
            .map(|fx| fx.id.split('#').next().unwrap_or(&fx.id))
    }
    /// The fixture whose plain collider box a click hit at `point`, if any.
    pub fn clicked_at(&self, point: Vec3) -> Option<&str> {
        self.synced
            .iter()
            .filter_map(|fx| {
                let (centre, reach) = fx.stand?;
                let d = centre.distance(point);
                (d <= reach).then_some((d, fx.id.as_str()))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }
    /// Sets the fixture `id` on its way.
    fn send(&mut self, id: &str, open: bool) {
        let Ok(index) = self.synced.binary_search_by(|fx| fx.id.as_str().cmp(id)) else { return };
        if self.synced[index].open != open {
            self.synced[index].open = open;
            if !self.moving.contains(&index) {
                self.moving.push(index);
            }
        }
    }
    /// Sets the door, chest or lever `id` on its way as the host has it, and the bar of a door.
    fn follow(&mut self, host: &Host, id: &str) {
        self.send(id, host.mechanism_open(id));
        self.send(&bar_mark(id), !host.bar_lies(id));
    }
    /// `who` looks on: what they have noticed stands out.
    pub fn sync(&mut self, world: &mut World, host: &Host, who: crate::intent::PlayerId, dt: f32) -> EngineResult<()> {
        // Late joins already have the final pose. Never poll every chest
        // against every claimed id per frame.
        let opened = host.opened_fixtures();
        for id in &opened[self.seen..] {
            self.follow(host, id);
        }
        self.seen = opened.len();
        if self.turns != host.door_turns() {
            self.turns = host.door_turns();
            for id in host.door_stands().keys() {
                self.follow(host, id);
            }
        }
        if dt > 0. {
            for i in (0..self.moving.len()).rev() {
                let fx = &mut self.synced[self.moving[i]];
                let Some(t) = fx.travel.step(fx.open, dt, fx.seconds) else {
                    self.moving.swap_remove(i);
                    continue;
                };
                for (entity, path) in &fx.parts {
                    world.set_place(*entity, path.at(t))?;
                }
            }
        }
        self.clock_s = (self.clock_s + dt) % 3600.;
        for c in &mut self.clues {
            c.sync(world, host, who, self.clock_s, dt)?;
        }
        for f in &mut self.hazards {
            let phase = host.hazard_phase(f.id()).unwrap_or(HazardPhase::Dormant);
            self.heard.extend(f.sync(world, phase, self.clock_s)?);
        }
        Ok(())
    }

    /// The sounds of its vents that begin now: names of `ambience.landmarks`.
    pub fn take_heard(&mut self) -> Vec<(&'static str, Vec3)> {
        std::mem::take(&mut self.heard)
    }
}

#[cfg(test)]
mod tests {
    use solvane_base::flat;
    use super::*;
    use crate::intent::Intent;
    use solvane_rules::fight::{Pos, Space};
    
    
    

    /// Frames, stairs, ledges and brackets of every dungeon and delve.
    #[test]
    #[ignore = "slow: carves every dungeon and lays its fitted masonry"]
    fn no_fitted_masonry_flickers() -> EngineResult<()> {
        let land = crate::land::game_continent(solvane_base::repo::data(), crate::land::game_area()?, 8.)?;
        let plan = DelveSetPlan::prepare(&land.dungeons, &solvane_base::repo::game().join("assets/props"))?;
        let mut check = engine::zfight::ZFightCheck::new();
        for (i, (mesh, at)) in plan.scenery.iter().enumerate() {
            check.add_built(format!("piece {i}"), mesh.built(), at.to_matrix());
        }
        let found = check.run();
        let mut faults = 0;
        for s in found.spots(2.) {
            // Less than a hand's breadth lies in the joints between stones.
            let p = (s.at + s.normal * 0.03).as_vec3().to_array();
            if s.area < 0.2 || !land.dungeons.iter().any(|w| w.open(p) < 0.) {
                continue;
            }
            faults += 1;
            println!("{:.2} m² at {:.2} facing {:.2}, {:?}", s.area, s.at, s.normal, s.sources);
        }
        assert_eq!(faults, 0, "faults printed above");
        Ok(())
    }

    #[test]
    fn moving_delves_keep_leaf_pintles_and_lid_pivots_fixed() {
        let base = Place::new(6., 1., -2.).with_yaw_deg(39.);
        let mut travel = Travel::new(false);
        let mid = travel.step(true, 0.25, 0.5).unwrap();
        assert!(mid > 0. && mid < 1.);
        for side in [-1., 1.] {
            let leaf = Motion::leaf(base, 2.5, 3., side, CELL_DOOR);
            let hinge = base.to_matrix().transform_point3(Vec3::X * (side * 1.25));
            for t in [0., mid, 1.] {
                let pose = leaf.at(t);
                let pin = pose.to_matrix().transform_point3(-Vec3::X * 0.5205);
                assert!(pin.distance(hinge) < 0.001);
            }
            assert!(leaf.at(1.).position.distance(base.position) > 1.25);
        }
        let lid = Motion::lid(base, 0.44, 0.275, -100.);
        assert!(lid.at(mid).position.distance(lid.at(0.).position) < 0.001);
        assert!(lid.at(mid).to_matrix().transform_point3(Vec3::Z * 0.5).y > base.position.y + 0.44);
    }

    /// Headless carved-rock space matching `LandSpace::sees` for a single Warren.
    struct WarrenSpace {
        warren: Arc<Warren>,
    }

    impl Space for WarrenSpace {
        fn ground_y(&self, p: Pos) -> f32 {
            self.warren
                .floor_below([p[0], p[1] + 1.5, p[2]], 4.0)
                .unwrap_or(p[1])
        }

        fn distance(&self, a: Pos, b: Pos) -> f32 {
            ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
        }

        fn sees(&self, a: Pos, b: Pos) -> bool {
            let ea = [a[0], a[1] + 1.5, a[2]];
            let eb = [b[0], b[1] + 1.5, b[2]];
            self.warren.clear_line(ea, eb)
        }
    }

    use solvane_rules::test_rules as rules;

    fn delve_sites() -> Vec<solvane_areas::dungeon::DelveSpec> {
        let data = solvane_base::repo::data();
        let bytes = std::fs::read(data.join("world/veridia/delves.json")).unwrap();
        #[derive(serde::Deserialize)]
        struct Book {
            sites: Vec<solvane_areas::dungeon::DelveSpec>,
        }
        serde_json::from_slice::<Book>(&bytes).unwrap().sites
    }

    fn single_delve(id: &str) -> Arc<Warren> {
        let Some(spec) = delve_sites().into_iter().find(|s| s.id == id) else {
            return Arc::new(Warren::load(&solvane_base::repo::data().join("dungeons"), id).unwrap());
        };
        Arc::new(solvane_areas::dungeon::build_single_attempt(&spec, 55.0, spec.seed, 0).unwrap())
    }

    /// Real collision, sight and reach geometry proof on the actual seeded
    /// `amber_weir_cistern` Warren + masonry jamb infill + Host mechanisms.
    #[test]
    fn weir_sluice_cistern_real_collision_sight_and_reach_geometry_proof() {
        let cistern = single_delve("amber_weir_cistern");
        let plan = cistern.delve().expect("cistern delve plan");
        let delve_rules = DelveRules::from_warrens(std::slice::from_ref(&cistern));

        let mut host = Host::new(
            rules(),
            WarrenSpace {
                warren: cistern.clone(),
            },
            "Weir-Sluice Cistern",
            vec![],
        );
        delve_rules.install(&mut host).unwrap();

        let grate = plan.fixture("amber_weir_cistern/grate_0").unwrap();
        let key_src = plan.fixture("amber_weir_cistern/key_source_0").unwrap();
        let door = plan.fixture("amber_weir_cistern/keyed_door_0").unwrap();
        let ret = plan.fixture("amber_weir_cistern/barred_return_0").unwrap();
        let reliq = plan.fixture("amber_weir_cistern/climax_reliquary").unwrap();
        let FixtureKind::BarredReturn { lever, .. } = ret.kind else {
            panic!("expected barred return lever");
        };

        let [gs, gc] = flat::toward(grate.yaw_deg);
        let grate_offset = |u: f32, v: f32| -> Pos {
            [
                grate.at[0] + u * gc + v * gs,
                grate.at[1],
                grate.at[2] + v * gc - u * gs,
            ]
        };

        let r0_center = plan.rooms[0].center;
        let r4_center = plan.rooms[4].center;
        let ada = host.join("Ada", r0_center, plan.yaw_deg);
        let bea = host.join("Bea", r4_center, (plan.yaw_deg + 180.0).rem_euclid(360.0));
        let u_ada = host.player(ada).unwrap().unit;
        let u_bea = host.player(bea).unwrap().unit;

        // 1. Sight from room_0 straight through the 2.5 m grate into room_4 PASSES.
        assert!(
            host.fight().sees(u_ada, u_bea),
            "player in room_0 must see straight through the seen-goal grate into room_4"
        );
        assert!(cistern.clear_line(
            [r0_center[0], r0_center[1] + 1.5, r0_center[2]],
            [r4_center[0], r4_center[1] + 1.5, r4_center[2]],
        ));

        // 2. Sight through the left/right masonry jamb infill piers is BLOCKED.
        for side in [-1.8f32, 1.8] {
            let p_out = grate_offset(side, -2.0);
            let p_in = grate_offset(side, 2.0);
            host.put_player(ada, p_out, grate.yaw_deg);
            host.put_player(bea, p_in, grate.yaw_deg);
            assert!(
                !host.fight().sees(u_ada, u_bea),
                "masonry jamb infill at lateral {side} m must block sight"
            );
        }

        // 3. Crossing through the grate AND flanking through the jamb infill is BLOCKED.
        for lateral in [0.0f32, -1.0, 1.0, -1.45, 1.45, -2.0, 2.0] {
            let start = grate_offset(lateral, -1.5);
            let goal = grate_offset(lateral, 1.5);
            assert_ne!(
                host.route_steer(u_ada, start, goal),
                goal,
                "crossing across grate/jamb at lateral {lateral} m must be blocked"
            );
        }

        // 4. Reaching through the bars to interact with a fixture right behind
        // the grate (within LOOT_RANGE_M) OR with the grate itself is BLOCKED.
        let behind_grate = grate_offset(0.0, 1.0);
        host.install_mechanism(Mechanism::chest(
            "test/behind_grate_probe",
            behind_grate,
            Thing::Goods(Goods {
                id: "probe".into(),
                name: "Probe".into(),
                kind: "quest".into(),
                value: 0,
                weight: 0.0,
            }),
        ))
        .unwrap();
        host.put_player(ada, grate_offset(0.0, -1.0), grate.yaw_deg);
        assert_eq!(
            host.near_mechanism(ada),
            None,
            "cannot prompt or reach through grate bars"
        );
        host.apply_intent(ada, Intent::Interact(grate.id.clone()));
        host.apply_intent(ada, Intent::Interact("test/behind_grate_probe".into()));
        assert!(!host.mechanism_open(&grate.id));
        assert!(!host.mechanism_open("test/behind_grate_probe"));

        // 5. The locked door says in its own words what holds it, never a key, and a
        // try before it is pulled says so.
        let door_outside = flat::ahead(door.at, door.yaw_deg, -1.4);
        host.put_player(ada, door_outside, door.yaw_deg);
        assert_eq!(host.mechanism_hint(ada), Some("The gate hangs from the weir’s own chain. Something further down holds it"));
        host.take_events();
        host.apply_intent(ada, Intent::Interact(door.id.clone()));
        assert!(host.take_events().iter().any(|e| matches!(
            e.event,
            crate::host::Event::DoorShut { .. }
        )));

        // Until then it blocks sight and crossing.
        let door_inside = flat::ahead(door.at, door.yaw_deg, 1.4);
        host.put_player(ada, door_outside, door.yaw_deg);
        host.put_player(bea, door_inside, door.yaw_deg);
        assert!(
            !host.fight().sees(u_ada, u_bea),
            "closed progress door blocks sight"
        );
        assert_ne!(
            host.route_steer(u_ada, door_outside, door_inside),
            door_inside,
            "closed progress door blocks crossing"
        );

        // 6. Walking the long route reaches the sluice-gate lever on room_3's
        // wall and records progress for the party as pulled, not found.
        let FixtureKind::KeySource {
            lever: Some(mount), ..
        } = &key_src.kind
        else {
            panic!("the cistern's key source is a wall lever");
        };
        assert!(mount.gap_m < 1.0, "lever bracket reaches the rock ({})", mount.gap_m);
        assert!(!cistern.clear_line(
            [key_src.at[0], key_src.at[1] + 1.15, key_src.at[2]],
            {
                let [s, c] = flat::toward(mount.yaw_deg);
                let back = mount.gap_m + 0.3;
                [key_src.at[0] - s * back, key_src.at[1] + 1.15, key_src.at[2] - c * back]
            },
        ));
        host.put_player(ada, [key_src.at[0], key_src.at[1], key_src.at[2]], 0.0);
        assert_eq!(host.near_mechanism(ada), Some(key_src.id.as_str()));
        assert_eq!(host.mechanism_hint(ada), Some("Pull the sluice-gate lever"));
        host.apply_intent(ada, Intent::Interact(key_src.id.clone()));
        assert!(host.mechanism_open(&key_src.id));
        assert!(host.take_events().iter().any(|e| matches!(
            e.event,
            crate::host::Event::ProgressKeyFound { pulled: true, .. }
        )));

        // 7. The lever opened its door from afar.
        assert!(host.mechanism_open(&door.id));
        host.put_player(ada, door_outside, door.yaw_deg);
        assert!(
            host.fight().sees(u_ada, u_bea),
            "opened progress door admits sight"
        );
        assert_eq!(
            host.route_steer(u_ada, door_outside, door_inside),
            door_inside,
            "opened progress door admits crossing"
        );

        // 8. Climax reliquary in room_4 is reachable and claims reward once.
        host.put_player(ada, reliq.at, 0.0);
        assert_eq!(host.near_mechanism(ada), Some(reliq.id.as_str()));
        host.apply_intent(ada, Intent::Interact(reliq.id.clone()));
        assert!(host.mechanism_open(&reliq.id));

        // 9. Barred return rejects outside interact and opens from the inside lever.
        let [rs, rc] = flat::toward(ret.yaw_deg);
        let ret_outside = flat::ahead(ret.at, ret.yaw_deg, -1.4);
        let ret_inside = flat::ahead(ret.at, ret.yaw_deg, 1.4);
        host.put_player(ada, ret_outside, ret.yaw_deg);
        assert_eq!(
            host.near_mechanism(ada),
            None,
            "cannot pull barred return from outside"
        );
        host.apply_intent(ada, Intent::Interact(ret.id.clone()));
        assert!(!host.mechanism_open(&ret.id));
        assert_ne!(
            host.route_steer(u_ada, ret_inside, ret_outside),
            ret_outside,
            "closed barred return blocks crossing"
        );

        // The lever is fixed to the throat's rock wall, not loose mid-floor.
        let FixtureKind::BarredReturn {
            mount: Some(wall), ..
        } = ret.kind
        else {
            panic!("the return lever is on the wall");
        };
        assert!(wall.gap_m < 1.0, "return lever bracket reaches the rock ({})", wall.gap_m);
        let off_axis = ((lever[0] - ret.at[0]) * rc - (lever[2] - ret.at[2]) * rs).abs();
        assert!(off_axis > 1.2, "return lever stands beside the passage, {off_axis} m off its axis");
        host.put_player(ada, lever, ret.yaw_deg);
        assert_eq!(host.mechanism_hint(ada), Some("Pull lever"));
        host.apply_intent(ada, Intent::Interact(ret.id.clone()));
        assert!(host.mechanism_open(&ret.id));
        assert_eq!(
            host.route_steer(u_ada, ret_inside, ret_outside),
            ret_outside,
            "opened barred return allows direct shortcut back to room_0"
        );
    }

    /// Real headless Engine physics proof for **Shattered Sump of Korrath**:
    /// - `Character::default().climbs()` steps off the `4.2 m` cantilevered
    ///   `DropLip` -> lands safely on the dry lower pad (`< 6.0 m` fall).
    /// - Walking/jumping/climbing back into the `2.5 m` cantilevered overhang
    ///   and retaining wall is physically blocked (`Character::climbs` never
    ///   reaches `y_upper`), with zero invisible walls.
    /// - Climbing Korrath's full-width `Architecture::stair` flight from the
    ///   sunken hall reaches the upper landing smoothly without snagging.
    #[test]
    fn korrath_drop_lip_climb_block_and_stair_traversal_proof() {
        const DT: f32 = 1.0 / 60.0;
        let korrath = single_delve("korrath_basalt_sump");
        let plan = korrath.delve().expect("korrath delve plan");
        let drop = &plan.drops[0];
        let stair = &plan.stairs[0];
        let y_upper = drop.lip_at[1];
        let y_lower = drop.landing_at[1];

        // 1. Drop-lip fall + unclimbable overhang proof in headless Engine World.
        let mut world = World::new();
        // Flat lower hall floor slab (top flush at y_lower).
        world
            .add_collider_box(
                Place::new(drop.landing_at[0], y_lower - 0.5, drop.landing_at[2]),
                Vec3::new(16.0, 0.5, 16.0),
            )
            .unwrap();
        // Exact cantilevered slab + retaining back wall from DelvePlan.
        for b in [drop.slab, drop.back_wall] {
            world
                .add_collider_box(
                    Place::new(b.center[0], b.center[1], b.center[2]).with_yaw_deg(b.yaw_deg),
                    Vec3::from_array(b.half),
                )
                .unwrap();
        }
        let [ds, dc] = flat::toward(drop.yaw_deg);
        let forward = Vec3::new(ds, 0.0, dc);
        // Start standing firmly on the cantilevered slab behind the lip edge.
        let start = Vec3::new(
            drop.lip_at[0] - ds * 1.6,
            y_upper + 0.05,
            drop.lip_at[2] - dc * 1.6,
        );
        let me = world
            .spawn(Shape::box_at((0.0, 0.9, 0.0), (0.6, 1.8, 0.6), rgb(200, 150, 100)).unwrap());
        world
            .set_place(me, Place::new(start.x, start.y, start.z))
            .unwrap();
        world
            .add_character(me, Character::default().climbs())
            .unwrap();

        // Walk forward off the cantilevered lip and fall onto the lower floor.
        for _ in 0..90 {
            world.walk(me, forward * 4.5).unwrap();
            world.tick_physics(DT);
        }
        let landed = world.world_transform(me).unwrap().w_axis.truncate();
        let actual_drop = y_upper - landed.y;
        assert!(
            (3.8..=4.6).contains(&actual_drop),
            "expected safe 4.2 m drop onto lower pad, got {actual_drop:.2} m (feet={landed:?})"
        );
        assert!(
            world.character(me).is_some_and(|s| s.grounded),
            "character must land grounded on lower pad"
        );

        // Turn around and try aggressively to walk, jump and climb back up
        // under the >= 1.4 m cantilevered overhang and up the retaining wall.
        let mut peak_y = landed.y;
        for step in 0..180 {
            world.walk(me, -forward * 4.5).unwrap();
            if step % 35 == 10 {
                let _ = world.jump(me, 4.8);
            }
            world.tick_physics(DT);
            let feet = world.world_transform(me).unwrap().w_axis.truncate();
            peak_y = peak_y.max(feet.y);
        }
        assert!(
            peak_y < y_upper - 0.6,
            "cantilevered overhang must physically block Character::climbs from regaining upper lip (peak_y={peak_y:.2}, y_upper={y_upper:.2})"
        );

        check_boarding_flight(stair);
    }

    #[test]
    fn ship_burial_boarding_and_retreat() {
        let tomb = single_delve("old_mariners_barrow_delve");
        check_boarding_flight(&tomb.delve().unwrap().stairs[0]);
    }

    // Exercise the same physical treads in both directions with a normal character.
    fn check_boarding_flight(stair: &StairFlight) {
        const DT: f32 = 1.0 / 60.0;
        let mut stair_world = World::new();
        let [ss, sc] = flat::toward(stair.yaw_deg);
        let up_dir = Vec3::new(ss, 0.0, sc);
        stair_world
            .add_collider_box(
                Place::new(
                    stair.bottom_at[0] - ss * 3.0,
                    stair.bottom_at[1] - 0.5,
                    stair.bottom_at[2] - sc * 3.0,
                )
                .with_yaw_deg(stair.yaw_deg),
                Vec3::new(4.0, 0.5, 4.0),
            )
            .unwrap();
        stair_world
            .add_collider_box(
                Place::new(
                    stair.top_at[0] + ss * 3.0,
                    stair.top_at[1] - 0.5,
                    stair.top_at[2] + sc * 3.0,
                )
                .with_yaw_deg(stair.yaw_deg),
                Vec3::new(4.0, 0.5, 3.0),
            )
            .unwrap();
        let (_, _, step_solids) = stair_world_solids(stair, 2201).unwrap();
        for (place, half) in step_solids {
            stair_world.add_collider_box(place, half).unwrap();
        }
        let climber = stair_world
            .spawn(Shape::box_at((0.0, 0.9, 0.0), (0.6, 1.8, 0.6), rgb(200, 150, 100)).unwrap());
        stair_world
            .set_place(
                climber,
                Place::new(
                    stair.bottom_at[0] - ss * 1.2,
                    stair.bottom_at[1] + 0.05,
                    stair.bottom_at[2] - sc * 1.2,
                ),
            )
            .unwrap();
        stair_world
            .add_character(climber, Character::default().climbs())
            .unwrap();
        let ticks = ((stair.run_m + 2.5) / (4.5 * DT)).ceil() as usize;
        for _ in 0..ticks {
            stair_world.walk(climber, up_dir * 4.5).unwrap();
            stair_world.tick_physics(DT);
        }
        let top_feet = stair_world
            .world_transform(climber)
            .unwrap()
            .w_axis
            .truncate();
        assert!(
            (top_feet.y - stair.top_at[1]).abs() < 0.12,
            "character must walk smoothly up the stair to top landing {:.2}, got {:.2}",
            stair.top_at[1],
            top_feet.y
        );
        assert!(stair_world.character(climber).is_some_and(|s| s.grounded));
        for _ in 0..ticks + 10 {
            stair_world.walk(climber, -up_dir * 4.5).unwrap();
            stair_world.tick_physics(DT);
        }
        let back = stair_world
            .world_transform(climber)
            .unwrap()
            .w_axis
            .truncate();
        assert!(
            (back.y - stair.bottom_at[1]).abs() < 0.12,
            "retreat: {back:?}"
        );
        assert!((back - Vec3::from_array(stair.bottom_at)).dot(up_dir) < -0.5);
        assert!(stair_world.character(climber).is_some_and(|s| s.grounded));
    }

    /// Real headless Engine double-flight `Architecture::stair` traversal proof
    /// on **Ash-Censer Reliquary** (lower flight -> solid stone mid-landing ->
    /// upper flight -> upper gallery landing).
    #[test]
    fn reliquary_double_flight_stair_traversal_proof() {
        const DT: f32 = 1.0 / 60.0;
        let reliquary = single_delve("ash_censer_reliquary");
        let plan = reliquary.delve().expect("reliquary plan");
        assert_eq!(plan.stairs.len(), 2);
        let f0 = &plan.stairs[0];
        let f1 = &plan.stairs[1];

        let mut world = World::new();
        let [ss, sc] = flat::toward(f0.yaw_deg);
        let up_dir = Vec3::new(ss, 0.0, sc);
        world
            .add_collider_box(
                Place::new(
                    f0.bottom_at[0] - ss * 3.0,
                    f0.bottom_at[1] - 0.5,
                    f0.bottom_at[2] - sc * 3.0,
                )
                .with_yaw_deg(f0.yaw_deg),
                Vec3::new(4.0, 0.5, 4.0),
            )
            .unwrap();
        world
            .add_collider_box(
                Place::new(
                    f1.top_at[0] + ss * 3.0,
                    f1.top_at[1] - 0.5,
                    f1.top_at[2] + sc * 3.0,
                )
                .with_yaw_deg(f1.yaw_deg),
                Vec3::new(4.0, 0.5, 3.0),
            )
            .unwrap();
        for slab in &plan.landing_slabs {
            world
                .add_collider_box(
                    Place::new(slab.center[0], slab.center[1], slab.center[2])
                        .with_yaw_deg(slab.yaw_deg),
                    Vec3::from_array(slab.half),
                )
                .unwrap();
        }
        for (idx, st) in plan.stairs.iter().enumerate() {
            let (_, _, step_solids) = stair_world_solids(st, 2201 + idx as u32).unwrap();
            for (place, half) in step_solids {
                world.add_collider_box(place, half).unwrap();
            }
        }
        let me = world
            .spawn(Shape::box_at((0.0, 0.9, 0.0), (0.6, 1.8, 0.6), rgb(200, 150, 100)).unwrap());
        world
            .set_place(
                me,
                Place::new(
                    f0.bottom_at[0] - ss * 1.2,
                    f0.bottom_at[1] + 0.05,
                    f0.bottom_at[2] - sc * 1.2,
                ),
            )
            .unwrap();
        world
            .add_character(me, Character::default().climbs())
            .unwrap();
        for _ in 0..200 {
            world.walk(me, up_dir * 4.5).unwrap();
            world.tick_physics(DT);
        }
        let top_feet = world.world_transform(me).unwrap().w_axis.truncate();
        assert!(
            (top_feet.y - f1.top_at[1]).abs() < 0.12,
            "character must ascend double-flight stair to {:.2}, got {:.2}",
            f1.top_at[1],
            top_feet.y
        );
        assert!(world.character(me).is_some_and(|s| s.grounded));
    }

    /// `seen-key` grate sight/block, `lock-key` door, gallery rail sight/walk-off
    /// block, and multi-storey `Routes::steer` separation proof on
    /// **Ash-Censer Reliquary**.
    #[test]
    fn reliquary_seen_key_gallery_and_multistorey_routes_proof() {
        let reliquary = single_delve("ash_censer_reliquary");
        let plan = reliquary.delve().expect("reliquary plan");
        let delve_rules = DelveRules::from_warrens(std::slice::from_ref(&reliquary));
        let mut host = Host::new(
            rules(),
            WarrenSpace {
                warren: reliquary.clone(),
            },
            "Ash-Censer Reliquary",
            vec![],
        );
        delve_rules.install(&mut host).unwrap();

        let grate = plan.fixture("ash_censer_reliquary/grate_0").unwrap();
        let gallery = plan.fixture("ash_censer_reliquary/gallery_rail_0").unwrap();
        let key_src = plan.fixture("ash_censer_reliquary/key_source_0").unwrap();
        let door = plan.fixture("ash_censer_reliquary/keyed_door_0").unwrap();

        let ada = host.join("Ada", plan.rooms[0].center, grate.yaw_deg);
        let bea = host.join("Bea", plan.rooms[3].center, 0.0);
        let u_ada = host.player(ada).unwrap().unit;
        let u_bea = host.player(bea).unwrap().unit;

        // `seen-key` sight from r0 through grate_0 into r3 passes; crossing blocked.
        assert!(
            host.fight().sees(u_ada, u_bea),
            "r0 must see key room r3 through grate_0"
        );
        let g_out = flat::ahead(grate.at, grate.yaw_deg, -1.4);
        let g_in = flat::ahead(grate.at, grate.yaw_deg, 1.4);
        assert_ne!(host.route_steer(u_ada, g_out, g_in), g_in);

        // Upper gallery overlook r1 sees down into lower nave r2 while rail blocks walk-off.
        host.put_player(ada, plan.rooms[1].center, plan.yaw_deg);
        host.put_player(bea, plan.rooms[2].center, plan.yaw_deg);
        assert!(
            host.fight().sees(u_ada, u_bea),
            "gallery r1 must see down into lower nave r2"
        );
        let [rs, rc] = flat::toward(gallery.yaw_deg);
        let rail_back = flat::ahead(gallery.at, gallery.yaw_deg, -1.4);
        let rail_over = flat::ahead(gallery.at, gallery.yaw_deg, 1.4);
        assert_ne!(
            host.route_steer(u_ada, rail_back, rail_over),
            rail_over,
            "gallery rail must block accidental walk-off on upper storey"
        );
        // Same XZ on lower nave storey (below rail) steers cleanly on lower BuiltCover!
        let lower_y = plan.rooms[2].center[1];
        let low_a = [gallery.at[0] - rs * 1.4, lower_y, gallery.at[2] - rc * 1.4];
        let low_b = [gallery.at[0] + rs * 1.4, lower_y, gallery.at[2] + rc * 1.4];
        assert_eq!(
            host.route_steer(u_ada, low_a, low_b),
            low_b,
            "multi-storey BuiltCover must not block lower storey with upper gallery rail"
        );

        // Progress key unlocks keyed_door_0.
        host.put_player(ada, key_src.at, 0.0);
        host.apply_intent(ada, Intent::Interact(key_src.id.clone()));
        assert!(host.mechanism_open(&key_src.id));
        let d_out = flat::ahead(door.at, door.yaw_deg, -1.4);
        host.put_player(ada, d_out, door.yaw_deg);
        host.apply_intent(ada, Intent::Interact(door.id.clone()));
        assert!(host.mechanism_open(&door.id));
    }

    /// Authoritative thermal fissure hazard proof:
    /// - Inactive site (players far away) performs 0 hazard ticks.
    /// - Single authoritative phase clock drives `Dormant -> Warning -> Active`
    ///   identically for initial host AND late-joining snapshot/tick mirrors.
    /// - Clear `HazardWarning` event fires before any damage.
    /// - Player inside active fissure takes damage; player on dry `escape_at`
    ///   rim takes 0 damage.
    /// - Decorative Wonder `ThermalVent` in `room_4` (The Korrath Fire-Well)
    ///   deals 0 damage across an entire cycle.
    #[test]
    fn thermal_fissure_authoritative_phase_late_join_and_harmless_wonder_proof() {
        use crate::host::{Event, OpenGround, Publisher};

        let korrath = single_delve("korrath_basalt_sump");
        let plan = korrath.delve().expect("korrath plan");
        let hz = &plan.hazards[0];
        let delve_rules = DelveRules::from_warrens(std::slice::from_ref(&korrath));

        let mut host = Host::new(
            rules(),
            WarrenSpace {
                warren: korrath.clone(),
            },
            "Shattered Sump of Korrath",
            vec![],
        );
        delve_rules.install(&mut host).unwrap();

        // 1. Inactive site performs 0 hazard ticks when players are far away.
        let ada = host.join("Ada", [0.0, 55.0, 0.0], 0.0);
        let bea = host.join("Bea", [5.0, 55.0, 0.0], 0.0);
        let u_ada = host.player(ada).unwrap().unit;
        let u_bea = host.player(bea).unwrap().unit;
        for _ in 0..40 {
            host.tick();
        }
        assert_eq!(
            host.hazard_ticks_processed(),
            0,
            "inactive hazard site must perform zero ticks when no player is nearby"
        );

        // 2. Move Ada inside the thermal fissure and Bea onto the dry escape rim.
        host.put_player(ada, hz.center, 0.0);
        host.put_player(bea, hz.escape_at, 0.0);
        let ada_full = host.fight().unit(u_ada).hp();
        let bea_full = host.fight().unit(u_bea).hp();
        let _ = host.take_events();

        // Tick from t=2.0 s into Dormant (ends at 4.5 s) -> Warning (4.5..7.0 s).
        // Stop right inside Warning (t = 5.5 s = 110 ticks total -> 70 more ticks).
        let mut saw_warning = false;
        for _ in 0..70 {
            host.tick();
            for e in host.take_events() {
                if matches!(
                    e.event,
                    Event::HazardWarning { who, ref hazard_id, .. }
                        if who == ada && hazard_id == &hz.id
                ) {
                    saw_warning = true;
                }
            }
        }
        assert!(
            matches!(host.hazard_phase(&hz.id), Some(HazardPhase::Warning(_))),
            "expected Warning phase at t={:.2}s, got {:?}",
            host.time_s(),
            host.hazard_phase(&hz.id)
        );
        assert!(
            saw_warning,
            "must emit clear HazardWarning before active flare"
        );
        assert_eq!(
            host.fight().unit(u_ada).hp(),
            ada_full,
            "no damage during Warning"
        );
        assert_eq!(
            host.fight().unit(u_bea).hp(),
            bea_full,
            "escape rim takes 0 damage"
        );

        // 3. Late joiner receives snapshot mid-Warning and matches authoritative
        // hazard phase + visual intensity identically across Warning -> Active!
        let mut pub_net = Publisher::new();
        let snap = pub_net.snapshot(&host, 0.0);
        let mut late = Host::from_snapshot(
            rules(),
            OpenGround,
            "Shattered Sump of Korrath",
            vec![],
            None,
            &snap,
            bea,
        )
        .unwrap();
        delve_rules.install(&mut late).unwrap();
        assert_eq!(
            late.hazard_phase(&hz.id),
            host.hazard_phase(&hz.id),
            "late joiner must match authoritative Warning phase immediately"
        );
        assert_eq!(
            fissure::fury(late.hazard_phase(&hz.id).unwrap()),
            fissure::fury(host.hazard_phase(&hz.id).unwrap()),
        );

        // Advance into Active flare (t = 5.5 s -> 8.5 s = 60 ticks).
        for _ in 0..60 {
            host.tick();
            let evs = host.take_events();
            let net_tick = pub_net.tick(&host, &evs, 0.0);
            late.apply_tick(&net_tick, bea).unwrap();
        }
        assert!(
            matches!(host.hazard_phase(&hz.id), Some(HazardPhase::Active(_))),
            "expected Active phase at t={:.2}s",
            host.time_s()
        );
        assert_eq!(
            late.hazard_phase(&hz.id),
            host.hazard_phase(&hz.id),
            "late joiner must stay locked to authoritative Active phase"
        );
        assert!(
            host.fight().unit(u_ada).hp() < ada_full,
            "player standing inside active thermal fissure must take damage"
        );
        assert_eq!(
            host.fight().unit(u_bea).hp(),
            bea_full,
            "player on dry escape rim must take zero damage"
        );

        // 4. Decorative Wonder ThermalVent in room_4 (Korrath Fire-Well) deals
        // zero damage across a full 10-second breathing cycle!
        let wonder_room = plan.rooms[plan.graph.goal].center;
        host.put_player(bea, wonder_room, 0.0);
        host.put_player(ada, wonder_room, 0.0);
        let hp_before_wonder = host.fight().unit(u_bea).hp();
        for _ in 0..200 {
            host.tick();
        }
        assert_eq!(
            host.fight().unit(u_bea).hp(),
            hp_before_wonder,
            "decorative Wonder ThermalVent must remain 100% harmless"
        );
    }

    fn verify_delve_dressing_props(theme: &str) {
        let data = solvane_base::repo::data();
        let props_dir = solvane_base::repo::game().join("assets/props");
        let dressing =
            crate::dungeon::hollow::delve_props(&data.join("looks/dungeons"), theme).unwrap();
        for (name, look) in &dressing.props {
            let rel = if look.file.is_empty() {
                crate::dungeon::hollow::prop_path(name).unwrap()
            } else {
                look.file.as_str()
            };
            assert!(
                props_dir.join(rel).is_file(),
                "{theme}: missing delve prop {name}: {rel}"
            );
        }
    }

    #[test]
    fn delve_dressing_recipe_resolves_and_all_props_exist() {
        // Check every distinct shipped theme here. The real map survey also
        // places every group against its own carved walls, lights and fixtures.
        let themes: std::collections::BTreeSet<_> =
            Warren::delves_flat(&solvane_base::repo::data().join("world/veridia/delves.json"), 55.)
                .unwrap()
                .iter()
                .filter_map(|w| Some(w.delve()?.theme.clone()))
                .collect();
        assert!(!themes.is_empty());
        for theme in themes {
            verify_delve_dressing_props(&theme);
        }
        let props_dir = solvane_base::repo::game().join("assets/props");
        for rel in [
            "dungeon/prop_dungeon_portcullis.glb",
            "dungeon/prop_dungeon_cell_door.glb",
            "dungeon/prop_dungeon_chest_base.glb",
            "dungeon/prop_dungeon_chest_lid.glb",
            "dungeon/prop_shrine_altar.glb",
            "dungeon/prop_shrine_reliquary_base.glb",
            "dungeon/prop_shrine_reliquary_lid.glb",
        ] {
            assert!(props_dir.join(rel).is_file(), "missing delve prop {rel}");
        }
    }

    #[test]
    fn dynamo_trip_works_across_storeys_and_leaves_the_paybox_optional() {
        let w = single_delve("drowned_dynamo");
        let plan = w.delve().unwrap();
        let mut host = Host::new(
            rules(),
            WarrenSpace { warren: w.clone() },
            "The Drowned Dynamo",
            vec![],
        );
        DelveRules::from_warrens(std::slice::from_ref(&w)).install(&mut host).unwrap();
        let switch = plan.fixture("drowned_dynamo/key_source_0").unwrap();
        let gate = plan.fixture("drowned_dynamo/keyed_door_0").unwrap();
        let outside = flat::ahead(gate.at, gate.yaw_deg, -1.4);
        let ada = host.join("Ada", outside, gate.yaw_deg);
        let bea = host.join("Bea", switch.at, switch.yaw_deg);
        host.apply_intent(ada, Intent::Interact(gate.id.clone()));
        assert!(!host.mechanism_open(&gate.id));
        assert_eq!(host.mechanism_hint(bea), Some("Pull the trip lever"));
        host.apply_intent(bea, Intent::Interact(switch.id.clone()));
        assert!(host.mechanism_open(&switch.id));
        assert!(host.mechanism_open(&gate.id), "the lever works its gate by itself, two storeys away");
        assert!(!host.mechanism_open("drowned_dynamo/sump_chest_0"));
    }

    #[test]
    fn dynamo_clock_clears_the_player_and_has_a_back_wall() {
        let w = single_delve("drowned_dynamo");
        let plan = w.delve().unwrap();
        let pose = dynamo::anchor(plan).to_matrix();
        assert!(dynamo::HEIGHT - dynamo::RADIUS > 2.7);
        for i in 0..12 {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
            let p = pose.transform_point3(Vec3::new(s, c, 0.) * dynamo::RADIUS);
            assert!(w.open(p.to_array()) > 0.1);
        }
        assert!(w.open(pose.transform_point3(Vec3::Z * dynamo::SHAFT).to_array()) < 0.);
    }

    #[test]
    #[ignore = "slow: loads real Veridia continent and verifies delves on live terrain"]
    fn real_map_delves_survey() {
        let data = solvane_base::repo::data();
        let area = crate::land::game_area().unwrap();
        let land = crate::land::game_continent(&data, area, 8.0).unwrap();
        let delves: Vec<_> = land.dungeons.iter().filter_map(|w| Some((w, w.delve()?))).collect();
        assert!(!delves.is_empty());
        for (w, plan) in delves {
            let id = w.id();
            crate::dungeon::DungeonLooks::for_warren(&data.join("looks/dungeons"), w)
                .unwrap_or_else(|e| panic!("{id} dressing: {e}"));
            let errs = solvane_areas::dungeon::validate_geometry(w, plan, |x, z| {
                w.shape_height(x, z, land.height(x, z))
            });
            assert!(errs.is_empty(), "{id} live terrain errors: {errs:?}");
            let spots = w.light_spots_without_braziers(&Default::default());
            let mut torches = 0;
            for light in spots {
                if light.kind == solvane_areas::dungeon::LightKind::Torch {
                    torches += 1;
                    let floor = w.dry_floor_below(light.at, 4.).expect("unsupported torch");
                    assert!((light.foot()[1] - floor).abs() < 0.002, "{id} {light:?}");
                }
            }
            assert!(torches > 0, "{id} lost all torches");
            println!("{id}: {torches} supported torches");
        }
    }
}
