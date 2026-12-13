//! Mid-level cyclic delves: deterministic seeded plans shared by terrain
//! carving (`Warren`), fitted masonry jamb infill, host mechanisms, dressing,
//! encounters and two-stage validation.
//!
//! Offline site anchors live in `data/world/veridia/delves.json` so a biome or
//! survey tweak can never move an occupied delve.

use super::cyclic::{Beat, CyclicGraph, GraphBuilder, LinkKind, RoomSize};
use super::validate::{validate_geometry, validate_graph, SeedFailure};
use super::{
    Gorge, PieceDef, PieceKind, Site, Warren, WarrenError, WarrenFile, Yard, MIN_HEADROOM_M,
};
use crate::{continent::Continent, noise::Rng};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

/// Maximum deterministic seed-retry attempts before reporting failure.
pub const MAX_ATTEMPTS: u32 = 24;

/// Exact width and height of `prop_dungeon_portcullis.glb` (metres).
pub const PORTCULLIS_WIDTH_M: f32 = 2.5;
pub const PORTCULLIS_HEIGHT_M: f32 = 3.0;
/// Mechanism collider leaf embeds 5 cm into both stone jambs and 10 cm into the
/// lintel so no float-rounding ray or walker can slip past the frame edge.
pub const LEAF_EMBED_X_M: f32 = 0.05;
pub const LEAF_EMBED_Y_M: f32 = 0.10;
/// Solid masonry collar thickness around fitted doorways (metres).
pub const JAMB_THICKNESS_M: f32 = 1.2;
/// Outward jamb pier span from each opening edge into the carved rock wall (m).
pub const JAMB_WING_M: f32 = 3.5;
/// Top of the masonry header above floor level, sealing into the roof rock (m).
pub const JAMB_TOP_M: f32 = 7.0;

/// Supported delve archetypes (Phase 2A: `Cistern`; Phase 2B adds `BasaltSump`
/// and `Reliquary`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DelveArchetype {
    Cistern,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DelveBook {
    sites: Vec<DelveSpec>,
}

/// Authored anchor entry in `data/world/veridia/delves.json`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DelveSpec {
    pub id: String,
    pub name: String,
    pub region: String,
    pub town: String,
    pub theme: String,
    pub archetype: DelveArchetype,
    pub levels: [u32; 2],
    pub seed: u64,
    pub at: [f32; 2],
    pub yaw_deg: f32,
}

/// One carved room in world space, paired 1-to-1 with `CyclicGraph::rooms`.
#[derive(Clone, Debug, PartialEq)]
pub struct DelveRoom {
    pub id: usize,
    pub piece_id: String,
    pub beat: Beat,
    pub size: RoomSize,
    pub center: [f32; 3],
    pub half: [f32; 3],
    pub yaw_deg: f32,
}

/// One carved connecting passage in world space, paired with `CyclicGraph::links`.
#[derive(Clone, Debug, PartialEq)]
pub struct DelvePassage {
    pub link_id: usize,
    pub a: usize,
    pub b: usize,
    pub kind: LinkKind,
    pub points: Vec<[f32; 3]>,
    pub width_m: f32,
    pub height_m: f32,
}

/// Solid masonry infill box (world centre, half extents, yaw) sealing the gap
/// between a carved rock opening and a fitted catalogue portcullis or door.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfillBox {
    pub center: [f32; 3],
    pub half: [f32; 3],
    pub yaw_deg: f32,
}

impl InfillBox {
    /// Whether world point `p` lies inside (or within `pad` of) this solid box.
    pub fn contains(&self, p: [f32; 3], pad: f32) -> bool {
        let (s, c) = self.yaw_deg.to_radians().sin_cos();
        let (dx, dy, dz) = (
            p[0] - self.center[0],
            p[1] - self.center[1],
            p[2] - self.center[2],
        );
        let lx = dx * c - dz * s;
        let lz = dx * s + dz * c;
        lx.abs() <= self.half[0] + pad
            && dy.abs() <= self.half[1] + pad
            && lz.abs() <= self.half[2] + pad
    }

    /// Finite 3D segment intersection test (exact slab clip matching `CoverBox`).
    pub fn blocks_segment(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        let (s, c) = self.yaw_deg.to_radians().sin_cos();
        let to_local = |p: [f32; 3]| -> [f32; 3] {
            let (dx, dy, dz) = (
                p[0] - self.center[0],
                p[1] - self.center[1],
                p[2] - self.center[2],
            );
            [dx * c - dz * s, dy, dx * s + dz * c]
        };
        let sa = to_local(a);
        let sb = to_local(b);
        let d = [sb[0] - sa[0], sb[1] - sa[1], sb[2] - sa[2]];
        let (mut enter, mut exit) = (0.0f32, 1.0f32);
        for axis in 0..3 {
            let h = self.half[axis];
            if d[axis].abs() < 1e-8 {
                if sa[axis].abs() > h {
                    return false;
                }
                continue;
            }
            let t0 = (-h - sa[axis]) / d[axis];
            let t1 = (h - sa[axis]) / d[axis];
            enter = enter.max(t0.min(t1));
            exit = exit.min(t0.max(t1));
            if enter > exit {
                return false;
            }
        }
        true
    }
}

/// Fitted doorway masonry framing a catalogue portcullis or door inside a wider
/// carved rock tunnel. Emits left/right jamb piers and an overhead lintel slab
/// sealing flush into the surrounding rock with zero walkable or reach gap.
#[derive(Clone, Debug, PartialEq)]
pub struct DoorwayFrame {
    pub opening_width_m: f32,
    pub opening_height_m: f32,
    pub carved_width_m: f32,
    pub carved_height_m: f32,
    pub thickness_m: f32,
    /// Left jamb pier, right jamb pier, and overhead lintel slab.
    pub infill: [InfillBox; 3],
}

impl DoorwayFrame {
    /// Build fitted masonry jambs + lintel centred at `at` (floor level),
    /// facing `yaw_deg` (+Z local along passage, +X local across passage).
    pub fn fitted(
        at: [f32; 3],
        yaw_deg: f32,
        opening_width_m: f32,
        opening_height_m: f32,
        carved_width_m: f32,
        carved_height_m: f32,
    ) -> Self {
        let (s, c) = yaw_deg.to_radians().sin_cos();
        let place = |lx: f32, ly: f32, lz: f32| -> [f32; 3] {
            [
                at[0] + lx * c + lz * s,
                at[1] + ly,
                at[2] + lz * c - lx * s,
            ]
        };
        let half_open = opening_width_m * 0.5;
        let wing = JAMB_WING_M.max(carved_width_m * 0.5 - half_open + 2.5);
        let top = JAMB_TOP_M.max(carved_height_m + 1.8);
        let foot = -0.6f32;
        let jamb_h = top - foot;
        let jamb_cy = foot + jamb_h * 0.5;
        let half_t = JAMB_THICKNESS_M * 0.5;

        let left = InfillBox {
            center: place(-(half_open + wing * 0.5), jamb_cy, 0.0),
            half: [wing * 0.5, jamb_h * 0.5, half_t],
            yaw_deg,
        };
        let right = InfillBox {
            center: place(half_open + wing * 0.5, jamb_cy, 0.0),
            half: [wing * 0.5, jamb_h * 0.5, half_t],
            yaw_deg,
        };
        let lintel_h = (top - opening_height_m).max(1.0);
        let lintel_cy = opening_height_m + lintel_h * 0.5;
        let lintel_half_w = half_open + wing;
        let lintel = InfillBox {
            center: place(0.0, lintel_cy, 0.0),
            half: [lintel_half_w, lintel_h * 0.5, half_t],
            yaw_deg,
        };
        Self {
            opening_width_m,
            opening_height_m,
            carved_width_m,
            carved_height_m,
            thickness_m: JAMB_THICKNESS_M,
            infill: [left, right, lintel],
        }
    }

    /// Mechanism leaf collider width/height (slightly embedded into the stone
    /// jambs and lintel so there is never a seam between leaf and masonry).
    pub fn leaf_size(&self) -> (f32, f32) {
        (
            self.opening_width_m + LEAF_EMBED_X_M * 2.0,
            self.opening_height_m + LEAF_EMBED_Y_M,
        )
    }
}

/// Interactive or structural fixture installed from the shared `DelvePlan`.
#[derive(Clone, Debug, PartialEq)]
pub enum FixtureKind {
    /// Permanent bars: admits sight, blocks crossing and reaching, no prompt.
    Grate {
        viewer_room: usize,
        target_room: usize,
    },
    /// Shared world-progress key source resting on a shrine altar.
    KeySource {
        label: String,
        key_name: String,
    },
    /// 1-to-1 progress-bound door unlocked once `key_source_id` is recorded.
    ProgressDoor {
        key_source_id: String,
        key_name: String,
    },
    /// Lever-operated shortcut back to the entrance (`lever` on the +Z inside).
    BarredReturn {
        lever: [f32; 3],
    },
    /// Climax reward reliquary in the goal chamber.
    Reliquary {
        reward_id: String,
        reward_name: String,
    },
}

/// One stable, world-positioned fixture belonging to a delve.
#[derive(Clone, Debug, PartialEq)]
pub struct DelveFixture {
    /// Stable ID across retries and releases (e.g. `amber_weir_cistern/grate_0`).
    pub id: String,
    pub room: usize,
    pub link_id: Option<usize>,
    pub at: [f32; 3],
    pub yaw_deg: f32,
    pub kind: FixtureKind,
    pub frame: Option<DoorwayFrame>,
}

/// Single deterministic plan shared by terrain carving, masonry infill,
/// host mechanism installation, dressing, encounters and validation.
#[derive(Clone, Debug, PartialEq)]
pub struct DelvePlan {
    pub id: String,
    pub name: String,
    pub region: String,
    pub town: String,
    pub theme: String,
    pub archetype: DelveArchetype,
    pub levels: [u32; 2],
    pub seed: u64,
    pub attempt: u32,
    pub yaw_deg: f32,
    pub(super) axis: [f32; 2],
    pub floor_y: f32,
    pub graph: CyclicGraph,
    pub rooms: Vec<DelveRoom>,
    pub passages: Vec<DelvePassage>,
    pub fixtures: Vec<DelveFixture>,
}

impl DelvePlan {
    /// Every solid masonry jamb/lintel infill box across all doorways.
    pub fn infill_boxes(&self) -> Vec<InfillBox> {
        self.fixtures
            .iter()
            .filter_map(|f| f.frame.as_ref())
            .flat_map(|frame| frame.infill.iter().copied())
            .collect()
    }

    /// Look up a fixture by its stable ID.
    pub fn fixture(&self, id: &str) -> Option<&DelveFixture> {
        self.fixtures.iter().find(|f| f.id == id)
    }

    /// Goal chamber piece ID (for Wonder and climax encounter placement).
    pub fn goal_piece_id(&self) -> &str {
        &self.rooms[self.graph.goal].piece_id
    }
}

impl DelveBook {
    fn read(path: &Path) -> Result<Self, WarrenError> {
        let bytes =
            std::fs::read(path).map_err(|e| WarrenError(format!("{}: {e}", path.display())))?;
        let book: Self = serde_json::from_slice(&bytes)
            .map_err(|e| WarrenError(format!("{}: {e}", path.display())))?;
        let mut ids = BTreeSet::new();
        for s in &book.sites {
            if !ids.insert(&s.id)
                || s.id.is_empty()
                || s.name.is_empty()
                || s.theme.is_empty()
                || s.levels[0] == 0
                || s.levels[0] > s.levels[1]
                || s.levels[1] > 60
            {
                return Err(WarrenError(format!("invalid delve {:?}", s.id)));
            }
        }
        Ok(book)
    }
}

impl Warren {
    /// Shared cyclic delve plan, if this warren is a generated delve.
    pub fn delve(&self) -> Option<&DelvePlan> {
        self.delve.as_ref()
    }

    /// True for walk-in generated underground dungeons (starter hollows and
    /// mid-level delves) that share the cut-brow entrance and exclusion rules.
    pub fn is_walk_in(&self) -> bool {
        self.hollow.is_some() || self.delve.is_some()
    }

    /// Entrance forward axis `(sin(yaw), cos(yaw))` for walk-in dungeons.
    pub(super) fn walk_in_axis(&self) -> Option<[f32; 2]> {
        self.hollow
            .as_ref()
            .map(|h| h.axis)
            .or_else(|| self.delve.as_ref().map(|d| d.axis))
    }

    /// Load and build every delve in `path` against the live Veridia continent.
    pub fn delves(path: &Path, land: &Continent) -> Result<Vec<Self>, WarrenError> {
        let book = DelveBook::read(path)?;
        book.sites
            .iter()
            .map(|spec| {
                let [x, z] = spec.at;
                let region = &land.map.regions[land.region_index(x, z)].id;
                if region != &spec.region {
                    return Err(WarrenError(format!(
                        "{}: anchor {:?} lies in {region}, expected {}",
                        spec.id, spec.at, spec.region
                    )));
                }
                let ground = land.height(x, z);
                let (warren, _) = build_delve_checked(spec, ground, |qx, qz| land.height(qx, qz))
                    .map_err(|fails| {
                        let first = fails
                            .first()
                            .map(ToString::to_string)
                            .unwrap_or_else(|| "unknown failure".into());
                        WarrenError(format!("{}: delve validation failed: {first}", spec.id))
                    })?;
                Ok(warren)
            })
            .collect()
    }

    /// Build every delve in `path` on flat ground at `ground` m (fast tests and
    /// offline checks without loading a continent).
    pub fn delves_flat(path: &Path, ground: f32) -> Result<Vec<Self>, WarrenError> {
        let book = DelveBook::read(path)?;
        book.sites
            .iter()
            .map(|spec| {
                let (warren, _) = build_delve_checked(spec, ground, |_, _| ground).map_err(|fails| {
                    let first = fails
                        .first()
                        .map(ToString::to_string)
                        .unwrap_or_else(|| "unknown failure".into());
                    WarrenError(format!("{}: flat delve validation failed: {first}", spec.id))
                })?;
                Ok(warren)
            })
            .collect()
    }
}

/// Build a delve with bounded deterministic retries (`MAX_ATTEMPTS`), returning
/// the validated `Warren` and any rejected attempt diagnostics.
pub fn build_delve_checked(
    spec: &DelveSpec,
    ground: f32,
    base_height: impl Fn(f32, f32) -> f32,
) -> Result<(Warren, Vec<SeedFailure>), Vec<SeedFailure>> {
    let mut rejected = Vec::new();
    for attempt in 0..MAX_ATTEMPTS {
        let attempt_seed = spec.seed.wrapping_add(
            (attempt as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15),
        );
        let warren = match build_single_attempt(spec, ground, attempt_seed, attempt) {
            Ok(w) => w,
            Err(e) => {
                rejected.push(SeedFailure {
                    site_id: spec.id.clone(),
                    seed: spec.seed,
                    attempt,
                    stage: super::validate::ValidationStage::Geometry,
                    rule: super::validate::FailureRule::WarrenProblem,
                    detail: e.0,
                });
                continue;
            }
        };
        let plan = warren.delve().expect("built delve carries plan");
        let mut errs = validate_graph(&plan.graph, &spec.id, spec.seed, attempt);
        if errs.is_empty() {
            let shaped = |x: f32, z: f32| warren.shape_height(x, z, base_height(x, z));
            errs.extend(validate_geometry(&warren, plan, shaped));
        }
        if errs.is_empty() {
            return Ok((warren, rejected));
        }
        rejected.extend(errs);
    }
    Err(rejected)
}

/// Build a single unvalidated attempt for a delve spec (used by retries and
/// tests).
pub fn build_single_attempt(
    spec: &DelveSpec,
    ground: f32,
    attempt_seed: u64,
    attempt: u32,
) -> Result<Warren, WarrenError> {
    match spec.archetype {
        DelveArchetype::Cistern => build_cistern(spec, ground, attempt_seed, attempt),
    }
}

/// Build **Weir-Sluice Cistern** (`seen-goal` grate, long route to key shrine,
/// `lock-key` progress door, climax chamber + reliquary, `barred-return`
/// shortcut back to the entrance vestibule).
fn build_cistern(
    spec: &DelveSpec,
    ground: f32,
    attempt_seed: u64,
    attempt: u32,
) -> Result<Warren, WarrenError> {
    let mut rng = Rng::new(attempt_seed);
    let (s, c) = spec.yaw_deg.to_radians().sin_cos();
    let y = ground - 5.0;
    // Deep enough that even an 8.0 m climax dome keeps >= 10 m cover on flat ground.
    const GALLERY_DROP_M: f32 = 13.5;
    let floor_y = y - GALLERY_DROP_M;
    let world = |u: f32, d: f32, v: f32| -> [f32; 3] {
        [
            spec.at[0] + u * c + v * s,
            y - d,
            spec.at[1] + v * c - u * s,
        ]
    };
    let yard = world(0.0, 0.0, 0.0);

    // 1. Construct the abstract cyclic graph using the shared pattern builders.
    let mut gb = GraphBuilder::new();
    let r0 = gb.room("room_0", Beat::Entrance, RoomSize::Medium, 0, 1, &["entrance", "vestibule"]);
    let r1 = gb.room("room_1", Beat::Build, RoomSize::Medium, 0, 1, &["basin", "sentries"]);
    let r2 = gb.room("room_2", Beat::Build, RoomSize::Medium, 0, 1, &["gallery", "pack"]);
    let r3 = gb.room("room_3", Beat::Side, RoomSize::Small, 0, 1, &["shrine", "key"]);
    let r4 = gb.room("room_4", Beat::Climax, RoomSize::Large, 0, 1, &["goal", "vault", "wonder"]);

    let l_grate = gb.apply_seen_goal(r0, r4);
    let l_01 = gb.link(r0, r1, LinkKind::Open, &["long-route"]);
    let l_12 = gb.link(r1, r2, LinkKind::Open, &["long-route"]);
    let l_23 = gb.link(r2, r3, LinkKind::Open, &["key-branch"]);
    let l_lock = gb.apply_lock_key(r2, r4, r3);
    let l_return = gb.apply_barred_return(r4, r0);
    let graph = gb.finish(r0, r4);

    // 2. Realize room geometry deterministically from the seed.
    // `side` mirrors the long route left or right across seeds while keeping
    // the seen-goal sightline straight ahead (+v) and the barred return on the
    // opposite flank (-side).
    let side = if rng.chance(0.5) { 1.0f32 } else { -1.0f32 };
    let j = |rng: &mut Rng, span: f32| rng.range([-span, span]);

    let c0 = world(0.0, GALLERY_DROP_M, 60.0);
    let c4 = world(0.0, GALLERY_DROP_M, 90.0);
    let c1 = world(side * 30.0 + j(&mut rng, 1.5), GALLERY_DROP_M, 60.0 + j(&mut rng, 1.5));
    let c2 = world(side * 32.0 + j(&mut rng, 1.5), GALLERY_DROP_M, 90.0 + j(&mut rng, 1.2));
    let c3 = world(side * 30.0 + j(&mut rng, 1.5), GALLERY_DROP_M, 120.0 + j(&mut rng, 1.5));

    let r0_half = [rng.range([8.2, 8.8]), rng.range([6.2, 6.8]), rng.range([8.2, 8.8])];
    let r1_half = [rng.range([8.0, 9.0]), rng.range([6.2, 7.0]), rng.range([8.0, 9.0])];
    let r2_half = [rng.range([8.2, 9.2]), rng.range([6.4, 7.2]), rng.range([8.2, 9.2])];
    let r3_half = [rng.range([7.6, 8.4]), rng.range([6.0, 6.8]), rng.range([7.6, 8.4])];
    let r4_half = [rng.range([9.4, 10.2]), rng.range([7.4, 8.0]), rng.range([9.4, 10.2])];

    let rooms = vec![
        DelveRoom {
            id: r0,
            piece_id: "room_0".into(),
            beat: Beat::Entrance,
            size: RoomSize::Medium,
            center: c0,
            half: r0_half,
            yaw_deg: spec.yaw_deg,
        },
        DelveRoom {
            id: r1,
            piece_id: "room_1".into(),
            beat: Beat::Build,
            size: RoomSize::Medium,
            center: c1,
            half: r1_half,
            yaw_deg: spec.yaw_deg + j(&mut rng, 20.0),
        },
        DelveRoom {
            id: r2,
            piece_id: "room_2".into(),
            beat: Beat::Build,
            size: RoomSize::Medium,
            center: c2,
            half: r2_half,
            yaw_deg: spec.yaw_deg + j(&mut rng, 20.0),
        },
        DelveRoom {
            id: r3,
            piece_id: "room_3".into(),
            beat: Beat::Side,
            size: RoomSize::Small,
            center: c3,
            half: r3_half,
            yaw_deg: spec.yaw_deg + j(&mut rng, 15.0),
        },
        DelveRoom {
            id: r4,
            piece_id: "room_4".into(),
            beat: Beat::Climax,
            size: RoomSize::Large,
            center: c4,
            half: r4_half,
            yaw_deg: spec.yaw_deg,
        },
    ];

    // 3. Realize connecting passages. Doorway tunnels stay straight and 4.4 m
    // wide (>= 4.0 m Warren minimum, >= 4.8 m headroom) with fitted 2.5 m
    // masonry jamb infill sealing flush into the rock walls.
    let door_w = 4.4f32;
    let door_h = 4.8f32.max(MIN_HEADROOM_M + 0.3);

    // Grate sightline: straight from room_0 to room_4 along u = 0.
    let grate_at = world(0.0, GALLERY_DROP_M, 75.0);
    let grate_pts = vec![c0, grate_at, c4];

    // Locked door passage: straight along v = 90 from room_2 to room_4.
    let lock_mid = [
        (c2[0] + c4[0]) * 0.5,
        floor_y,
        (c2[2] + c4[2]) * 0.5,
    ];
    let lock_dx = c4[0] - c2[0];
    let lock_dz = c4[2] - c2[2];
    let lock_yaw = lock_dx.atan2(lock_dz).to_degrees();
    let lock_pts = vec![c2, lock_mid, c4];

    // Barred-return shortcut on the opposite flank (-side * 16 m), with a
    // clean straight middle throat running parallel to +v (towards room_4).
    let ret_u = -side * 16.0;
    let ret_p1 = world(ret_u, GALLERY_DROP_M, 84.0);
    let ret_mid = world(ret_u, GALLERY_DROP_M, 75.0);
    let ret_p2 = world(ret_u, GALLERY_DROP_M, 66.0);
    // Pointing from outside (room_0 side, v=66) into inside (room_4 side, v=84):
    // +Z local is +v = spec.yaw_deg, so side(lever) > HALF_DEPTH is on room_4's side!
    let ret_yaw = spec.yaw_deg;
    let ret_lever = world(ret_u, GALLERY_DROP_M, 76.65);
    let ret_pts = vec![c4, ret_p1, ret_mid, ret_p2, c0];

    let mid_jitter = |rng: &mut Rng, a: [f32; 3], b: [f32; 3]| -> [f32; 3] {
        [
            (a[0] + b[0]) * 0.5 + rng.range([-1.8, 1.8]),
            floor_y,
            (a[2] + b[2]) * 0.5 + rng.range([-1.8, 1.8]),
        ]
    };

    let passages = vec![
        DelvePassage {
            link_id: l_grate,
            a: r0,
            b: r4,
            kind: LinkKind::Grate,
            points: grate_pts,
            width_m: door_w,
            height_m: door_h,
        },
        DelvePassage {
            link_id: l_01,
            a: r0,
            b: r1,
            kind: LinkKind::Open,
            points: vec![c0, mid_jitter(&mut rng, c0, c1), c1],
            width_m: 5.4,
            height_m: 5.5,
        },
        DelvePassage {
            link_id: l_12,
            a: r1,
            b: r2,
            kind: LinkKind::Open,
            points: vec![c1, mid_jitter(&mut rng, c1, c2), c2],
            width_m: 5.4,
            height_m: 5.5,
        },
        DelvePassage {
            link_id: l_23,
            a: r2,
            b: r3,
            kind: LinkKind::Open,
            points: vec![c2, mid_jitter(&mut rng, c2, c3), c3],
            width_m: 5.2,
            height_m: 5.4,
        },
        DelvePassage {
            link_id: l_lock,
            a: r2,
            b: r4,
            kind: LinkKind::Locked { key_room: r3 },
            points: lock_pts,
            width_m: door_w,
            height_m: door_h,
        },
        DelvePassage {
            link_id: l_return,
            a: r4,
            b: r0,
            kind: LinkKind::OneWay,
            points: ret_pts,
            width_m: door_w,
            height_m: door_h,
        },
    ];

    // 4. Build stable fixtures with fitted 2.5 m portcullis / doorway jamb infill.
    let key_source_id = format!("{}/key_source_0", spec.id);
    let key_name = "Sluice Gate Key".to_string();
    // Place key altar slightly past centre of room_3, facing back toward room_2.
    let key_at = [c3[0] + s * 2.2, floor_y, c3[2] + c * 2.2];
    let key_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);
    // Place climax reliquary on the far dry rim of room_4, visible straight
    // through the seen-goal grate from room_0!
    let reliquary_at = world(0.0, GALLERY_DROP_M, 94.5);
    let reliquary_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);

    let fixtures = vec![
        DelveFixture {
            id: format!("{}/grate_0", spec.id),
            room: r0,
            link_id: Some(l_grate),
            at: grate_at,
            yaw_deg: spec.yaw_deg,
            kind: FixtureKind::Grate {
                viewer_room: r0,
                target_room: r4,
            },
            frame: Some(DoorwayFrame::fitted(
                grate_at,
                spec.yaw_deg,
                PORTCULLIS_WIDTH_M,
                PORTCULLIS_HEIGHT_M,
                door_w,
                door_h,
            )),
        },
        DelveFixture {
            id: key_source_id.clone(),
            room: r3,
            link_id: None,
            at: key_at,
            yaw_deg: key_yaw,
            kind: FixtureKind::KeySource {
                label: format!("Take {key_name}"),
                key_name: key_name.clone(),
            },
            frame: None,
        },
        DelveFixture {
            id: format!("{}/keyed_door_0", spec.id),
            room: r2,
            link_id: Some(l_lock),
            at: lock_mid,
            yaw_deg: lock_yaw,
            kind: FixtureKind::ProgressDoor {
                key_source_id,
                key_name,
            },
            frame: Some(DoorwayFrame::fitted(
                lock_mid,
                lock_yaw,
                PORTCULLIS_WIDTH_M,
                PORTCULLIS_HEIGHT_M,
                door_w,
                door_h,
            )),
        },
        DelveFixture {
            id: format!("{}/barred_return_0", spec.id),
            room: r4,
            link_id: Some(l_return),
            at: ret_mid,
            yaw_deg: ret_yaw,
            kind: FixtureKind::BarredReturn { lever: ret_lever },
            frame: Some(DoorwayFrame::fitted(
                ret_mid,
                ret_yaw,
                PORTCULLIS_WIDTH_M,
                PORTCULLIS_HEIGHT_M,
                door_w,
                door_h,
            )),
        },
        DelveFixture {
            id: format!("{}/climax_reliquary", spec.id),
            room: r4,
            link_id: None,
            at: reliquary_at,
            yaw_deg: reliquary_yaw,
            kind: FixtureKind::Reliquary {
                reward_id: "sluice_glass_seal".into(),
                reward_name: "Sluice-Glass Seal".into(),
            },
            frame: None,
        },
    ];

    // 5. Emit carved `Warren` pieces directly from the same plan.
    let mut pieces = Vec::with_capacity(rooms.len() + passages.len() + 1);
    for room in &rooms {
        pieces.push(PieceDef {
            id: room.piece_id.clone(),
            kind: PieceKind::Chamber {
                at: room.center,
                size: room.half,
                yaw_deg: room.yaw_deg,
                pillars: Some(Vec::new()),
            },
        });
    }
    pieces.push(PieceDef {
        id: "mouth".into(),
        kind: PieceKind::Tunnel {
            points: vec![
                world(0.0, 0.0, 3.0),
                world(0.0, 0.0, 8.0),
                world(0.0, GALLERY_DROP_M, 48.0),
                c0,
            ],
            width_m: 8.5,
            height_m: 5.2,
            daylight: true,
        },
    });
    for p in &passages {
        pieces.push(PieceDef {
            id: format!("link_{}", p.link_id),
            kind: PieceKind::Tunnel {
                points: p.points.clone(),
                width_m: p.width_m,
                height_m: p.height_m,
                daylight: false,
            },
        });
    }

    let mut warren = Warren::new(WarrenFile {
        id: spec.id.clone(),
        name: spec.name.clone(),
        place: spec.town.clone(),
        note: "Cyclic mid-level delve".into(),
        seed: attempt_seed,
        site: Site {
            yard: Yard {
                at: yard,
                radius_m: 5.0,
                wall_steep: 2.5,
            },
            gorge: Gorge {
                from: world(0.0, -5.0, -24.0),
                to: yard,
                width_m: [7.0, 9.0],
                wall_steep: 2.5,
            },
        },
        pieces,
        pools: vec![],
        gates: vec![],
        wings: vec![],
        bridges: vec![],
    })?;

    warren.delve = Some(DelvePlan {
        id: spec.id.clone(),
        name: spec.name.clone(),
        region: spec.region.clone(),
        town: spec.town.clone(),
        theme: spec.theme.clone(),
        archetype: spec.archetype,
        levels: spec.levels,
        seed: spec.seed,
        attempt,
        yaw_deg: spec.yaw_deg,
        axis: [s, c],
        floor_y,
        graph,
        rooms,
        passages,
        fixtures,
    });
    Ok(warren)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::validate::validate_geometry;

    #[test]
    fn weir_sluice_cistern_seeded_fixture_is_deterministic_and_valid() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/world/veridia/delves.json");
        let a = Warren::delves_flat(&path, 55.0).unwrap();
        let b = Warren::delves_flat(&path, 55.0).unwrap();
        assert_eq!(a.len(), 1);
        let wa = &a[0];
        let wb = &b[0];
        assert_eq!(wa.id(), "amber_weir_cistern");
        assert_eq!(wa.bounds(), wb.bounds());
        let pa = wa.delve().expect("delve plan");
        let pb = wb.delve().expect("delve plan");
        assert_eq!(pa, pb, "same seed must produce bit-identical DelvePlan");
        assert_eq!(pa.attempt, 0);
        assert_eq!(pa.rooms.len(), 5);

        // Verify all 5 stable fixture IDs exist.
        for id in [
            "amber_weir_cistern/grate_0",
            "amber_weir_cistern/key_source_0",
            "amber_weir_cistern/keyed_door_0",
            "amber_weir_cistern/barred_return_0",
            "amber_weir_cistern/climax_reliquary",
        ] {
            assert!(pa.fixture(id).is_some(), "missing stable fixture {id}");
        }

        // Verify Stage 1 and Stage 2 validation pass cleanly.
        assert!(validate_graph(&pa.graph, &pa.id, pa.seed, pa.attempt).is_empty());
        let errs = validate_geometry(wa, pa, |x, z| wa.shape_height(x, z, 55.0));
        assert!(errs.is_empty(), "unexpected geometry errors: {errs:?}");
    }

    #[test]
    #[ignore = "slow: 100-seed sweep across Cistern archetype"]
    fn delve_seed_sweep_records_failures() {
        let mut spec = DelveSpec {
            id: "amber_weir_cistern".into(),
            name: "Weir-Sluice Cistern".into(),
            region: "the_amber_riverlands".into(),
            town: "wayfarers_rest".into(),
            theme: "cistern".into(),
            archetype: DelveArchetype::Cistern,
            levels: [9, 12],
            seed: 1,
            at: [2150.0, -500.0],
            yaw_deg: 115.0,
        };
        let mut logged_failures = Vec::new();
        for seed in 1u64..=100 {
            spec.seed = seed;
            let (w, rejects) = build_delve_checked(&spec, 55.0, |_, _| 55.0).unwrap();
            assert!(w.delve().is_some());
            logged_failures.extend(rejects);
        }
        assert!(logged_failures.len() < 100);
    }
}
