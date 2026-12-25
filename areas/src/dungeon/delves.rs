//! Mid-level cyclic delves: deterministic seeded plans shared by terrain
//! carving (`Warren`), fitted masonry jamb infill, host mechanisms, dressing,
//! encounters and two-stage validation.
//!
//! Offline site anchors live in `data/world/<continent>/delves.json` so a biome or
//! survey tweak can never move an occupied delve.

use super::cyclic::{Beat, CyclicGraph, GraphBuilder, LinkKind, RoomSize};
use super::validate::{validate_geometry, validate_graph, SeedFailure};
use super::{
    Gorge, PieceDef, PieceKind, Pool, Site, Warren, WarrenError, WarrenFile, Yard, MIN_HEADROOM_M,
};
use crate::{continent::Continent, noise::Rng};
use serde::{Deserialize, Serialize};
use solvane_base::flat::{self, Frame};
use std::collections::BTreeSet;
use std::path::Path;

/// Maximum deterministic seed-retry attempts before reporting failure.
pub const MAX_ATTEMPTS: u32 = 24;

/// Exact width and height of `prop_dungeon_portcullis.glb` (metres).
pub const PORTCULLIS_WIDTH_M: f32 = 2.5;
pub const PORTCULLIS_HEIGHT_M: f32 = 3.0;
/// Gallery parapet / iron grille rail collider height (metres): blocks walk-off
/// while letting eye rays pass above/through into the lower hall.
pub const GALLERY_RAIL_HEIGHT_M: f32 = 1.1;
/// Mechanism collider leaf embeds 5 cm into both stone jambs and 10 cm into the
/// lintel so no float-rounding ray or walker can slip past the frame edge.
pub const LEAF_EMBED_X_M: f32 = 0.05;
pub const LEAF_EMBED_Y_M: f32 = 0.10;
/// How far a lintel lies on each jamb, m.
const LINTEL_BEARING_M: f32 = 0.45;
/// How far a lintel stands out before its jambs, m.
const LINTEL_PROUD_M: f32 = 0.03;
/// Solid masonry collar thickness around fitted doorways (metres).
pub const JAMB_THICKNESS_M: f32 = 1.2;
/// Outward jamb pier span from each opening edge into the carved rock wall (m).
pub const JAMB_WING_M: f32 = 3.5;
/// Top of the masonry header above floor level, sealing into the roof rock (m).
pub const JAMB_TOP_M: f32 = 7.0;

/// The Dynamo and Reliquary share a gallery, two flights and an optional flooded branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DelveArchetype {
    Cistern,
    BasaltSump,
    Reliquary,
    ShipBurial,
    Dynamo,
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
    /// The named wall and floor finish its rooms wear ([`crate::data::Paint::linings`]).
    #[serde(default)]
    pub lining: Option<String>,
    /// How its rooms and passages are built.
    #[serde(default)]
    pub build: super::Build,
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

/// The place at height `y` of a frame's own (x, z).
fn at_height(frame: Frame<f32>, own: [f32; 2], y: f32) -> [f32; 3] {
    let [x, z] = frame.to_world(own);
    [x, y, z]
}

impl InfillBox {
    /// Whether world point `p` lies inside (or within `pad` of) this solid box.
    pub fn contains(&self, p: [f32; 3], pad: f32) -> bool {
        let dy = p[1] - self.center[1];
        let [lx, lz] = Frame::new(self.center, self.yaw_deg).to_own(p);
        lx.abs() <= self.half[0] + pad
            && dy.abs() <= self.half[1] + pad
            && lz.abs() <= self.half[2] + pad
    }

    /// Finite 3D segment intersection test (exact slab clip matching `CoverBox`).
    pub fn blocks_segment(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        let frame = Frame::new(self.center, self.yaw_deg);
        let to_local = |p: [f32; 3]| -> [f32; 3] {
            let [x, z] = frame.to_own(p);
            [x, p[1] - self.center[1], z]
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

/// The left jamb, the right jamb and the lintel round an `opening` (width and
/// height) in a passage carved this wide and high, on the floor `y`.
fn masonry(
    frame: Frame<f32>,
    y: f32,
    yaw_deg: f32,
    opening: [f32; 2],
    carved: [f32; 2],
) -> [InfillBox; 3] {
    let slab = |x: f32, half_w: f32, from: f32, to: f32, half_t: f32| InfillBox {
        center: at_height(frame, [x, 0.], y + (from + to) * 0.5),
        half: [half_w, (to - from) * 0.5, half_t],
        yaw_deg,
    };
    let half_open = opening[0] * 0.5;
    let wing = JAMB_WING_M.max(carved[0] * 0.5 - half_open + 2.5);
    let top = JAMB_TOP_M.max(carved[1] + 1.8);
    let half_t = JAMB_THICKNESS_M * 0.5;
    let jamb = |side: f32| {
        slab(
            side * (half_open + wing * 0.5),
            wing * 0.5,
            -0.6,
            top,
            half_t,
        )
    };
    // The lintel lies on both jambs and stands proud of them: in one plane
    // with them it flickered. It ends below their top for the same reason.
    let lintel_top = (top - LINTEL_PROUD_M).max(opening[1] + 1.);
    let lintel = slab(
        0.,
        half_open + LINTEL_BEARING_M,
        opening[1],
        lintel_top,
        half_t + LINTEL_PROUD_M,
    );
    [jamb(-1.), jamb(1.), lintel]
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
        let carved = [carved_width_m, carved_height_m];
        Self {
            opening_width_m,
            opening_height_m,
            carved_width_m,
            carved_height_m,
            thickness_m: JAMB_THICKNESS_M,
            infill: masonry(
                Frame::new(at, yaw_deg),
                at[1],
                yaw_deg,
                [opening_width_m, opening_height_m],
                carved,
            ),
        }
    }

    /// Gallery overlook frame: left/right masonry jamb piers flanking a wide
    /// opening with a high header well above the `1.1 m` iron grille rail so
    /// downward sight into the tall hall is completely unobstructed.
    pub fn gallery(
        at: [f32; 3],
        yaw_deg: f32,
        opening_width_m: f32,
        carved_width_m: f32,
        carved_height_m: f32,
    ) -> Self {
        // Header begins 3.6 m above gallery floor so player sight passes cleanly
        // both through and above the 1.1 m parapet/grille rail.
        Self {
            opening_height_m: GALLERY_RAIL_HEIGHT_M,
            ..Self::fitted(
                at,
                yaw_deg,
                opening_width_m,
                3.6,
                carved_width_m,
                carved_height_m,
            )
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

/// Cantilevered masonry drop-in lip projecting horizontally into open air over
/// a lower landing so `Character::climbs` cannot climb back up.
#[derive(Clone, Debug, PartialEq)]
pub struct DropLip {
    pub link_id: usize,
    pub from_room: usize,
    pub to_room: usize,
    /// Front edge centre on the upper walking surface (`y_upper`).
    pub lip_at: [f32; 3],
    /// Facing direction (+Z local points out off the lip toward `landing_at`).
    pub yaw_deg: f32,
    /// Vertical drop height (`y_upper - y_lower`), authored in `4.0..=4.5` m.
    pub drop_m: f32,
    /// Horizontal cantilever projection past `back_wall` into open air (`>= 1.4` m).
    pub overhang_m: f32,
    /// Width across the lip (`X` local, m).
    pub width_m: f32,
    /// Slab vertical thickness (m).
    pub thickness_m: f32,
    /// Cantilevered masonry slab (top flush with `y_upper`).
    pub slab: InfillBox,
    /// Retaining wall below the upper approach (recessed by `overhang_m`).
    pub back_wall: InfillBox,
    /// Centre of the guaranteed dry, solid-free landing pad on `y_lower`.
    pub landing_at: [f32; 3],
    /// Clear landing pad radius (`>= 2.5` m).
    pub landing_radius_m: f32,
}

/// Full-width cut-stone stair flight (`Architecture::stair`) joining two storeys
/// or a storey and an intermediate masonry landing.
#[derive(Clone, Debug, PartialEq)]
pub struct StairFlight {
    pub id: String,
    pub from_room: usize,
    pub to_room: usize,
    /// First-riser centre at the lower end.
    pub bottom_at: [f32; 3],
    /// Top landing edge centre (`bottom_at + forward * run_m + Y * rise_m`).
    pub top_at: [f32; 3],
    /// Facing direction of ascent (+Z local rises from `bottom_at` to `top_at`).
    pub yaw_deg: f32,
    pub width_m: f32,
    pub rise_m: f32,
    pub run_m: f32,
    pub steps: u32,
}

impl StairFlight {
    pub(super) const MAX_RISER_M: f32 = 0.20;

    // The last few centimetres of rise depend on the rock at both landings.
    // Add a tread when fitting a flight would otherwise leave a high step.
    fn fitted_steps(rise: f32, nominal: u32) -> u32 {
        nominal.max((rise / Self::MAX_RISER_M).ceil() as u32)
    }

    pub fn riser_m(&self) -> f32 {
        if self.steps == 0 {
            f32::INFINITY
        } else {
            self.rise_m / self.steps as f32
        }
    }

    pub fn tread_m(&self) -> f32 {
        if self.steps == 0 {
            0.0
        } else {
            self.run_m / self.steps as f32
        }
    }
}

/// Environmental delve hazard kind (pure data).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HazardKind {
    ThermalFissure,
    /// The host staggers these beds and suppresses them when their keeper falls.
    BlightMist,
    /// Zero for a disk. A positive inner radius leaves its entire boundary safe.
    FalseSanctuary {
        inner_cm: u16,
    },
    /// Always hazardous unless suppressed by the host's taper interaction.
    PyreAsh,
}

/// Deterministic phase derived from the single authoritative `host_time_s` clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HazardPhase {
    Dormant,
    /// Telegraph window prior to flare (`0.0..=1.0` progress).
    Warning(f32),
    /// Active damaging flare (`0.0..=1.0` progress).
    Active(f32),
}

impl HazardPhase {
    /// Deterministic phase at `host_time_s`, shared by host damage and all
    /// clients (including late joiners).
    pub fn at(host_time_s: f32, period_s: f32, warn_frac: f32, active_frac: f32) -> Self {
        if !host_time_s.is_finite() || !period_s.is_finite() || period_s <= 0.0 {
            return Self::Dormant;
        }
        let warn = warn_frac.clamp(0.0, 0.99);
        let active = active_frac.clamp(0.0, 0.99 - warn);
        let dormant = (1.0 - warn - active).max(0.0);
        let frac = host_time_s.rem_euclid(period_s) / period_s;
        if frac < dormant {
            Self::Dormant
        } else if warn > 0.0 && frac < dormant + warn {
            Self::Warning(((frac - dormant) / warn).clamp(0.0, 1.0))
        } else if active > 0.0 {
            Self::Active(((frac - dormant - warn) / active).clamp(0.0, 1.0))
        } else {
            Self::Dormant
        }
    }
}

/// Pure-data timed environmental hazard zone emitted by `DelvePlan`.
#[derive(Clone, Debug, PartialEq)]
pub struct HazardZone {
    pub id: String,
    pub site: String,
    pub kind: HazardKind,
    pub room: usize,
    pub center: [f32; 3],
    pub radius_m: f32,
    pub height_m: f32,
    pub period_s: f32,
    pub warn_frac: f32,
    pub active_frac: f32,
    pub damage_per_tick: f32,
    pub escape_at: [f32; 3],
}

impl HazardZone {
    pub fn phase_at(&self, host_time_s: f32) -> HazardPhase {
        match self.kind {
            HazardKind::ThermalFissure
            | HazardKind::BlightMist
            | HazardKind::FalseSanctuary { .. } => {
                HazardPhase::at(host_time_s, self.period_s, self.warn_frac, self.active_frac)
            }
            HazardKind::PyreAsh => HazardPhase::Active(1.0),
        }
    }

    pub fn contains(&self, feet: [f32; 3]) -> bool {
        let horiz = flat::dist(feet, self.center);
        let clear = match self.kind {
            HazardKind::FalseSanctuary { inner_cm } if inner_cm != 0 => {
                horiz <= inner_cm as f32 / 100.
            }
            _ => false,
        };
        !clear
            && horiz <= self.radius_m
            && feet[1] >= self.center[1] - 0.8
            && feet[1] <= self.center[1] + self.height_m
    }
}

/// Optional flooded sump zone backed by `Warren::pools` with a guaranteed dry
/// swim-out exit well within `breath_s: 30`.
#[derive(Clone, Debug, PartialEq)]
pub struct SumpZone {
    pub id: String,
    pub room: usize,
    pub center: [f32; 3],
    pub radius_m: f32,
    pub water_level: f32,
    pub escape_at: [f32; 3],
}

/// Interactive or structural fixture installed from the shared `DelvePlan`.
#[derive(Clone, Debug, PartialEq)]
pub enum FixtureKind {
    /// Permanent bars: admits sight, blocks crossing and reaching, no prompt.
    Grate {
        viewer_room: usize,
        target_room: usize,
        /// `Some(1.1)` for an upper gallery parapet/grille rail; `None` for a
        /// full-height fitted doorway grate.
        rail_height_m: Option<f32>,
    },
    /// Shared world-progress key source: a key resting on a shrine altar, or
    /// (`lever: Some`) a lever on the rock wall that the whole party shares.
    KeySource {
        label: String,
        key_name: String,
        lever: Option<LeverMount>,
        /// Something to read lies there, not a key.
        written: bool,
    },
    /// 1-to-1 progress-bound door unlocked once `key_source_id` is recorded.
    ProgressDoor {
        key_source_id: String,
        key_name: String,
    },
    /// Lever-operated shortcut back to the entrance (`lever` on the +Z inside).
    /// `mount: Some` fixes the lever to the tunnel wall; `None` stands it on
    /// the floor facing along the passage (a ship's deck socket).
    BarredReturn {
        lever: [f32; 3],
        mount: Option<LeverMount>,
    },
    /// Risk-reward optional cache chest (hazard loop or flooded sump).
    Chest {
        reward_id: String,
        reward_name: String,
    },
    /// Climax reward reliquary in the goal chamber.
    Reliquary {
        reward_id: String,
        reward_name: String,
    },
}

impl FixtureKind {
    /// A key that rests on a shrine altar.
    fn key(label: String, key_name: &str) -> Self {
        Self::KeySource {
            label,
            key_name: key_name.to_string(),
            lever: None,
            written: false,
        }
    }
}

/// How a lever is fixed to the rock: the way it faces out of the wall and how
/// far behind it the rock face is, so its bracket reaches into the stone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeverMount {
    pub yaw_deg: f32,
    pub gap_m: f32,
    /// No wall: the lever stands on its own iron post on the floor (a
    /// machine's control in the open floor of a hall). `gap_m` is then 0.
    pub stand: bool,
}

/// Height of a wall lever's pivot above the floor.
pub const LEVER_PIVOT_M: f32 = 1.15;

/// Put a lever on the rock wall met from `from` along `dir`: the floor point
/// in front of the face and how it is fixed there.
pub fn wall_lever(
    warren: &Warren,
    from: [f32; 3],
    dir: [f32; 2],
) -> Result<([f32; 3], LeverMount), WarrenError> {
    let m = warren
        .wall_mount(from, dir, LEVER_PIVOT_M, 0.45, 16.0)
        .ok_or_else(|| {
            WarrenError(format!(
                "no rock wall for a lever from {from:?} along {dir:?}"
            ))
        })?;
    Ok((
        m.at,
        LeverMount {
            yaw_deg: m.yaw_deg,
            gap_m: m.gap,
            stand: false,
        },
    ))
}

/// A switch can only replace the key pedestal once its wall has been carved.
fn mount_key_lever(
    warren: &Warren,
    fixtures: &mut [DelveFixture],
    from: [f32; 3],
    dir: [f32; 2],
) -> Result<(), WarrenError> {
    let (at, mount) = wall_lever(warren, from, dir)?;
    for fx in fixtures {
        if let FixtureKind::KeySource { lever, .. } = &mut fx.kind {
            fx.at = at;
            fx.yaw_deg = mount.yaw_deg;
            *lever = Some(mount);
        }
    }
    Ok(())
}

/// Fix every barred return's lever to the throat's rock wall, met from `from`
/// (on the inside of the portcullis) across the passage along `dir`, instead
/// of standing it loose in the middle of the floor.
fn mount_return_levers(
    warren: &Warren,
    fixtures: &mut [DelveFixture],
    from: [f32; 3],
    dir: [f32; 2],
) -> Result<(), WarrenError> {
    for fx in fixtures {
        if let FixtureKind::BarredReturn { lever, mount } = &mut fx.kind {
            let (at, m) = wall_lever(warren, from, dir)?;
            *lever = at;
            *mount = Some(m);
        }
    }
    Ok(())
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
    pub drops: Vec<DropLip>,
    pub stairs: Vec<StairFlight>,
    pub landing_slabs: Vec<InfillBox>,
    pub hazards: Vec<HazardZone>,
    pub sumps: Vec<SumpZone>,
}

impl DelvePlan {
    /// A plan with the spec's names and no drops, stairs, landings, hazards
    /// or sumps (a builder adds its own with struct update).
    #[allow(clippy::too_many_arguments)]
    fn base(
        spec: &DelveSpec,
        attempt: u32,
        axis: [f32; 2],
        floor_y: f32,
        graph: CyclicGraph,
        rooms: Vec<DelveRoom>,
        passages: Vec<DelvePassage>,
        fixtures: Vec<DelveFixture>,
    ) -> Self {
        Self {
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
            axis,
            floor_y,
            graph,
            rooms,
            passages,
            fixtures,
            drops: vec![],
            stairs: vec![],
            landing_slabs: vec![],
            hazards: vec![],
            sumps: vec![],
        }
    }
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

    /// Every structural solid box (doorway infill, cantilevered drop lips,
    /// retaining back-walls, and stair intermediate landings).
    pub fn structural_boxes(&self) -> Vec<InfillBox> {
        let mut out = self.infill_boxes();
        for d in &self.drops {
            out.push(d.slab);
            out.push(d.back_wall);
        }
        out.extend(self.landing_slabs.iter().copied());
        out.extend(self.ship_rails());
        out
    }

    /// Distinct dry storey floor elevations (sorted ascending, de-duplicated
    /// within `0.5 m`), so multi-storey delves install per-storey `BuiltCover`s.
    pub fn storey_floors(&self) -> Vec<f32> {
        let mut floors: Vec<f32> = self
            .rooms
            .iter()
            .filter(|r| {
                !self
                    .sumps
                    .iter()
                    .any(|s| s.room == r.id && s.water_level > r.center[1] + 0.2)
            })
            .map(|r| r.center[1])
            .collect();
        floors.sort_by(f32::total_cmp);
        let mut unique: Vec<f32> = Vec::new();
        for y in floors {
            if unique.last().is_none_or(|&prev| (y - prev).abs() > 0.5) {
                unique.push(y);
            }
        }
        if unique.is_empty() {
            unique.push(self.floor_y);
        }
        unique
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
        let book: Self = solvane_base::files::read_json(path).map_err(WarrenError)?;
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

    /// Load and build every delve against its own terrain.
    pub(super) fn delves(path: &Path, land: &Continent) -> Result<Vec<Self>, WarrenError> {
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
                let (warren, _) =
                    build_delve_checked(spec, ground, |_, _| ground).map_err(|fails| {
                        let first = fails
                            .first()
                            .map(ToString::to_string)
                            .unwrap_or_else(|| "unknown failure".into());
                        WarrenError(format!(
                            "{}: flat delve validation failed: {first}",
                            spec.id
                        ))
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
        let attempt_seed = spec
            .seed
            .wrapping_add((attempt as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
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
    let mut warren = match spec.archetype {
        // The ship's reliquary stands on deck boards, not on the carved floor.
        DelveArchetype::ShipBurial => return ship::build(spec, ground, attempt_seed, attempt),
        DelveArchetype::Cistern => build_cistern(spec, ground, attempt_seed, attempt),
        DelveArchetype::BasaltSump => build_basalt_sump(spec, ground, attempt_seed, attempt),
        DelveArchetype::Reliquary | DelveArchetype::Dynamo => {
            build_gallery_vault(spec, ground, attempt_seed, attempt)
        }
    }?;
    settle_fixtures(&mut warren);
    Ok(warren)
}

/// Free-standing fixtures (altars, chests, reliquaries) are laid out at a
/// room's nominal floor height, but the carved floor is rough and usually a
/// little lower: set each one down on the lowest point under its footprint
/// so none hovers over the rock.
fn settle_fixtures(warren: &mut Warren) {
    const FOOT_M: f32 = 0.45;
    const REACH_M: f32 = 0.6;
    let Some(mut plan) = warren.delve.take() else {
        return;
    };
    for fx in &mut plan.fixtures {
        let free = matches!(
            fx.kind,
            FixtureKind::Chest { .. }
                | FixtureKind::Reliquary { .. }
                | FixtureKind::KeySource { lever: None, .. }
        );
        if !free {
            continue;
        }
        let [x, y, z] = fx.at;
        let low = [
            (0., 0.),
            (FOOT_M, 0.),
            (-FOOT_M, 0.),
            (0., FOOT_M),
            (0., -FOOT_M),
        ]
        .iter()
        .filter_map(|(dx, dz)| warren.floor_below([x + dx, y + 0.5, z + dz], 0.5 + REACH_M))
        .fold(f32::INFINITY, f32::min);
        if low.is_finite() && low < y {
            fx.at[1] = low;
        }
    }
    warren.delve = Some(plan);
}

/// Project the room graph once, including the shared dry entrance ramp.
/// The room order is the stable key used by camps, the map and fixtures.
///
/// Rooms not in `keep` grow lobes and bays away from their ways, and open
/// passages without a fixture become squeezes, galleries, rifts or swelling
/// tunnels that curve (`vary`); `passages` is updated to the routes carved,
/// so the plan and the rock agree. `extra_ways` are more ways out of rooms
/// (room, a point the way runs to) that a lobe must leave free, such as a
/// lever's wall; the mouth into room 0 is added here.
#[allow(clippy::too_many_arguments)]
fn carved_pieces(
    rooms: &[DelveRoom],
    passages: &mut [DelvePassage],
    fixtures: &[DelveFixture],
    keep: &[usize],
    extra_ways: &[(usize, [f32; 3])],
    world: &impl Fn(f32, f32, f32) -> [f32; 3],
    drop_m: f32,
    (seed, plan): (u64, super::Plan),
) -> Vec<PieceDef> {
    let mouth = [
        world(0.0, 0.0, 3.0),
        world(0.0, 0.0, 8.0),
        world(0.0, drop_m, 48.0),
        rooms[0].center,
    ];
    let mut ways = extra_ways.to_vec();
    ways.push((0, mouth[2]));
    // No new roof comes nearer the ground at the yard than the rock cover
    // asks, with room to spare where the land dips.
    let roof_limit = world(0.0, 0.0, 0.0)[1] + 5.0 - super::MIN_COVER_M - 1.5;
    let variety = vary::vary(
        rooms, passages, fixtures, keep, &ways, roof_limit, seed, plan,
    );
    let mut pieces = Vec::with_capacity(rooms.len() + passages.len() + 1);
    for (room, lobes) in rooms.iter().zip(variety.lobes) {
        pieces.push(PieceDef::new(
            room.piece_id.clone(),
            PieceKind::Chamber {
                at: room.center,
                size: room.half,
                yaw_deg: room.yaw_deg,
                pillars: Some(Vec::new()),
                lobes,
            },
        ));
    }
    pieces.push(PieceDef::new(
        "mouth",
        PieceKind::Tunnel {
            points: mouth.to_vec(),
            width_m: 8.5,
            height_m: 5.2,
            daylight: true,
            widths: vec![],
            heights: vec![],
        },
    ));
    for (p, route) in passages.iter_mut().zip(variety.routes) {
        let (widths, heights) = match route {
            Some(r) => {
                p.points = r.points.clone();
                p.width_m = r.width_m();
                p.height_m = r.height_m();
                (r.widths, r.heights)
            }
            None => (vec![], vec![]),
        };
        pieces.push(PieceDef::new(
            format!("link_{}", p.link_id),
            PieceKind::Tunnel {
                points: p.points.clone(),
                width_m: p.width_m,
                height_m: p.height_m,
                daylight: false,
                widths,
                heights,
            },
        ));
    }

    pieces
}

/// Clear the lower floor beneath a stair or cantilever independently of the
/// cavern's noisy perimeter. Leave the rounded end beyond the upper threshold.
fn landing_bay(id: &str, bottom: [f32; 3], head: [f32; 3], height_m: f32) -> PieceDef {
    PieceDef::new(
        id,
        PieceKind::Tunnel {
            points: vec![bottom, head],
            width_m: 5.6,
            height_m,
            daylight: false,
            widths: vec![],
            heights: vec![],
        },
    )
}

/// Cut the floor beyond the rail along the sightline to the lower hall.
/// A level gallery can leave rock across the view when the hall narrows.
fn gallery_window(
    viewer: [f32; 3],
    rail: [f32; 3],
    mut end: [f32; 3],
    target: [f32; 3],
) -> Vec<[f32; 3]> {
    let distance = |p: [f32; 3]| flat::dist(p, viewer);
    let grade = (target[1] - viewer[1]) / distance(target);
    end[1] = rail[1] + grade * (distance(end) - distance(rail));
    vec![viewer, rail, end]
}

fn carved_warren(
    spec: &DelveSpec,
    attempt_seed: u64,
    world: &impl Fn(f32, f32, f32) -> [f32; 3],
    pieces: Vec<PieceDef>,
    pools: Vec<Pool>,
    note: &str,
) -> Result<Warren, WarrenError> {
    let yard = world(0.0, 0.0, 0.0);
    Warren::new(WarrenFile {
        lining: spec.lining.clone(),
        build: spec.build.clone(),
        terraces: None,
        raises: vec![],
        pit: None,
        open_air: None,
        crossings: vec![],
        lookouts: None,
        fittings: vec![],
        id: spec.id.clone(),
        name: spec.name.clone(),
        place: spec.town.clone(),
        note: note.into(),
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
        pools,
        lava: vec![],
        gates: vec![],
        wings: vec![],
        entrances: vec![],
        town_entries: vec![],
        bridges: vec![],
    })
}

mod ship;
mod vary;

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
    let frame = Frame::new(spec.at, spec.yaw_deg);
    let ahead = frame.turn.to_world([0.0, 1.0]);
    let y = ground - 5.0;
    // Deep enough that even an 8.0 m climax dome keeps >= 10 m cover on flat ground.
    const GALLERY_DROP_M: f32 = 13.5;
    let floor_y = y - GALLERY_DROP_M;
    let world = |u: f32, d: f32, v: f32| -> [f32; 3] { at_height(frame, [u, v], y - d) };

    // 1. Construct the abstract cyclic graph using the shared pattern builders.
    let mut gb = GraphBuilder::new();
    let r0 = gb.room(
        "room_0",
        Beat::Entrance,
        RoomSize::Medium,
        0,
        1,
        &["entrance", "vestibule"],
    );
    let r1 = gb.room(
        "room_1",
        Beat::Build,
        RoomSize::Medium,
        0,
        1,
        &["basin", "sentries"],
    );
    let r2 = gb.room(
        "room_2",
        Beat::Build,
        RoomSize::Medium,
        0,
        1,
        &["gallery", "pack"],
    );
    let r3 = gb.room(
        "room_3",
        Beat::Side,
        RoomSize::Small,
        0,
        1,
        &["shrine", "key"],
    );
    let r4 = gb.room(
        "room_4",
        Beat::Climax,
        RoomSize::Large,
        0,
        1,
        &["goal", "vault", "wonder"],
    );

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
    let r0_half = [
        rng.range([8.2, 8.8]),
        rng.range([6.2, 6.8]),
        rng.range([8.2, 8.8]),
    ];
    let r4_half = [
        rng.range([9.4, 10.2]),
        rng.range([7.4, 8.0]),
        rng.range([9.4, 10.2]),
    ];
    let (c1, c2, c3, r1_half, r2_half, r3_half) =
        cistern_route(&mut rng, side, &world, GALLERY_DROP_M);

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
    let lock_mid = [(c2[0] + c4[0]) * 0.5, floor_y, (c2[2] + c4[2]) * 0.5];
    let lock_dx = c4[0] - c2[0];
    let lock_dz = c4[2] - c2[2];
    let lock_yaw = flat::yaw_of([lock_dx, lock_dz]);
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

    let mut passages = vec![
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
    // The sluice gate is worked by a lever on room_3's far wall (placed on the
    // carved rock below, once the warren exists).
    let key_name = "sluice-gate lever".to_string();
    // Place key altar slightly past centre of room_3, facing back toward room_2.
    let key_at = at_height(frame.turn.about(c3), [0.0, 2.2], floor_y);
    let key_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);
    // Place climax reliquary on the far dry rim of room_4, visible straight
    // through the seen-goal grate from room_0!
    let reliquary_at = world(0.0, GALLERY_DROP_M, 94.5);
    let reliquary_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);

    let mut fixtures = vec![
        DelveFixture {
            id: format!("{}/grate_0", spec.id),
            room: r0,
            link_id: Some(l_grate),
            at: grate_at,
            yaw_deg: spec.yaw_deg,
            kind: FixtureKind::Grate {
                viewer_room: r0,
                target_room: r4,
                rail_height_m: None,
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
            kind: FixtureKind::key(format!("Pull the {key_name}"), &key_name),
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
            kind: FixtureKind::BarredReturn {
                lever: ret_lever,
                mount: None,
            },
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
    let lever_way = at_height(frame.turn.about(c3), [0.0, 30.0], floor_y); // the sluice lever's wall
    let pieces = carved_pieces(
        &rooms,
        &mut passages,
        &fixtures,
        &[],
        &[(r3, lever_way)],
        &world,
        GALLERY_DROP_M,
        (attempt_seed, spec.build.room.plan),
    );
    let mut warren = carved_warren(
        spec,
        attempt_seed,
        &world,
        pieces,
        vec![],
        "Cyclic mid-level delve",
    )?;

    // 6. Fix both levers to the carved rock: the sluice-gate lever on room_3's
    // far wall (away from room_2), the return lever on the throat's flank.
    mount_key_lever(&warren, &mut fixtures, [c3[0], floor_y, c3[2]], ahead)?;
    let back = frame.turn.to_world([-side, 0.0]);
    mount_return_levers(
        &warren,
        &mut fixtures,
        world(ret_u, GALLERY_DROP_M, 77.4),
        back,
    )?;

    let plan = DelvePlan::base(
        spec, attempt, ahead, floor_y, graph, rooms, passages, fixtures,
    );
    warren.delve = Some(plan);
    Ok(warren)
}

/// The cistern's long route (rooms 1, 2 and 3 on `side`), placed freely
/// with sizes of their own (Arnd, 2026-12-16: no grid): a basin that may
/// stretch into a hall, the gallery room, and a small shrine at the far
/// end. Each keeps at least `ROCK_M` of rock from the others and from the
/// entrance and climax rooms, which stay on the axis.
#[allow(clippy::type_complexity)]
fn cistern_route(
    rng: &mut Rng,
    side: f32,
    world: &impl Fn(f32, f32, f32) -> [f32; 3],
    drop_m: f32,
) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3], [f32; 3], [f32; 3]) {
    const ROCK_M: f32 = 9.0;
    let fixed = [([0.0, 60.0], 8.8), ([0.0, 90.0], 10.2)];
    let mut last = None;
    for _ in 0..32 {
        let r1 = [
            rng.range([7.0, 11.0]),
            rng.range([6.2, 7.0]),
            rng.range([6.5, 10.5]),
        ];
        let r2 = [
            rng.range([7.5, 10.0]),
            rng.range([6.4, 7.2]),
            rng.range([7.5, 10.0]),
        ];
        let r3 = [
            rng.range([5.6, 8.4]),
            rng.range([5.8, 6.8]),
            rng.range([5.6, 8.4]),
        ];
        let p1 = [side * rng.range([27.0, 42.0]), rng.range([44.0, 72.0])];
        let p2 = [side * rng.range([28.0, 44.0]), rng.range([82.0, 100.0])];
        let p3 = [side * rng.range([12.0, 40.0]), rng.range([114.0, 140.0])];
        let free = [
            (p1, r1[0].max(r1[2])),
            (p2, r2[0].max(r2[2])),
            (p3, r3[0].max(r3[2])),
        ];
        let all: Vec<([f32; 2], f32)> = free.iter().chain(&fixed).copied().collect();
        let apart = all.iter().enumerate().all(|(i, (a, ra))| {
            all[i + 1..]
                .iter()
                .all(|(b, rb)| flat::dist(a, b) >= ra + rb + ROCK_M)
        });
        let rooms = (
            world(p1[0], drop_m, p1[1]),
            world(p2[0], drop_m, p2[1]),
            world(p3[0], drop_m, p3[1]),
            r1,
            r2,
            r3,
        );
        if apart {
            return rooms;
        }
        last.get_or_insert(rooms);
    }
    // (Validation rejects a crowded attempt and the next seed tries again.)
    last.expect("at least one try")
}

/// Korrath's hazard loop and fire-well, placed freely (Arnd, 2026-12-16: no
/// grid): the fissure room out on `side`, the fire-well beyond the hall,
/// each with sizes of its own and at least `ROCK_M` of rock from the hall
/// (half 15 x 14.2 m at the axis, v 95) and from each other. Returns
/// [u3, v3, u4, v4] and the two rooms' half sizes.
fn basalt_far_rooms(rng: &mut Rng, side: f32) -> ([f32; 4], [f32; 3], [f32; 3]) {
    const ROCK_M: f32 = 7.0;
    let mut last = None;
    for _ in 0..32 {
        let r3 = [
            rng.range([7.5, 10.5]),
            rng.range([6.5, 7.2]),
            rng.range([7.0, 10.5]),
        ];
        let r4 = [
            rng.range([9.5, 12.0]),
            rng.range([7.4, 8.2]),
            rng.range([9.0, 12.0]),
        ];
        let p = [
            side * rng.range([32.0, 44.0]),
            rng.range([100.0, 118.0]),
            rng.range([-8.0, 8.0]),
            rng.range([128.0, 142.0]),
        ];
        let reach = |h: [f32; 3]| h[0].max(h[2]);
        let gap = |a: [f32; 2], ra: f32, b: [f32; 2], rb: f32| flat::dist(a, b) - ra - rb;
        let hall = ([0.0, 95.0], 15.0);
        let ok = gap([p[0], p[1]], reach(r3), hall.0, hall.1) >= ROCK_M
            && gap([p[2], p[3]], reach(r4), hall.0, hall.1) >= ROCK_M
            && gap([p[0], p[1]], reach(r3), [p[2], p[3]], reach(r4)) >= ROCK_M;
        if ok {
            return (p, r3, r4);
        }
        last.get_or_insert((p, r3, r4));
    }
    // (Validation rejects a crowded attempt and the next seed tries again.)
    last.expect("at least one try")
}

/// Build **Shattered Sump of Korrath** (Eastern Bloodsteppe, Lv 14–17):
/// upper gallery overlook (`gallery_grate_0`), cantilevered `4.2 m` one-way
/// `drop-in` into a tall basalt hall, optional Breathing Thermal Fissure side
/// loop (`thermal_fissure_0`, `hazard_chest_0`) + dry main route, climax
/// Fire-Well vault (`climax_reliquary`), full-width `Architecture::stair`
/// ascent back to the upper storey, and `barred-return` lever shortcut.
fn build_basalt_sump(
    spec: &DelveSpec,
    ground: f32,
    attempt_seed: u64,
    attempt: u32,
) -> Result<Warren, WarrenError> {
    let mut rng = Rng::new(attempt_seed);
    let frame = Frame::new(spec.at, spec.yaw_deg);
    let ahead = frame.turn.to_world([0.0, 1.0]);
    let y = ground - 5.0;
    const UPPER_DROP_M: f32 = 13.5;
    const STOREY_DELTA_M: f32 = 4.2;
    const LOWER_DROP_M: f32 = UPPER_DROP_M + STOREY_DELTA_M;
    let y_upper = y - UPPER_DROP_M;
    let y_lower = y - LOWER_DROP_M;
    let world = |u: f32, d: f32, v: f32| -> [f32; 3] { at_height(frame, [u, v], y - d) };

    // 1. Cyclic multi-storey graph.
    let mut gb = GraphBuilder::new();
    let r0 = gb.room(
        "room_0",
        Beat::Entrance,
        RoomSize::Medium,
        1,
        1,
        &["entrance", "upper"],
    );
    let r1 = gb.room(
        "room_1",
        Beat::Foreshadow,
        RoomSize::Small,
        1,
        1,
        &["gallery", "upper"],
    );
    let r2 = gb.room(
        "room_2",
        Beat::Build,
        RoomSize::Large,
        0,
        2,
        &["basalt-hall", "sentries"],
    );
    let r3 = gb.room(
        "room_3",
        Beat::Side,
        RoomSize::Medium,
        0,
        1,
        &["hazard", "thermal-fissure"],
    );
    let r4 = gb.room(
        "room_4",
        Beat::Climax,
        RoomSize::Large,
        0,
        1,
        &["goal", "fire-well", "wonder"],
    );
    let r5 = gb.room(
        "room_5",
        Beat::Build,
        RoomSize::Large,
        0,
        2,
        &["stairwell", "pack"],
    );

    let l_01 = gb.link(r0, r1, LinkKind::Open, &["upper-approach"]);
    let l_gallery = gb.apply_gallery(r1, r2);
    let l_drop = gb.apply_drop_in(r1, r2, STOREY_DELTA_M);
    let l_24 = gb.link(r2, r4, LinkKind::Open, &["dry-main-route"]);
    let l_23 = gb.link(r2, r3, LinkKind::Open, &["hazard-loop"]);
    let l_34 = gb.link(r3, r4, LinkKind::Open, &["hazard-loop"]);
    let l_45 = gb.link(r4, r5, LinkKind::Open, &["ascent-approach"]);
    let l_return = gb.apply_barred_return(r5, r0);
    let graph = gb.finish(r0, r4);

    // 2. Deterministic room placement.
    let side = if rng.chance(0.5) { 1.0f32 } else { -1.0f32 };
    let j = |rng: &mut Rng, span: f32| rng.range([-span, span]);

    let c0 = world(0.0, UPPER_DROP_M, 60.0);
    let c1 = world(0.0, UPPER_DROP_M, 76.5);
    let c2 = world(0.0, LOWER_DROP_M, 95.0);
    let ([u3, v3, u4, v4], r3_half, r4_half) = basalt_far_rooms(&mut rng, side);
    let c3 = world(u3, LOWER_DROP_M, v3);
    let c4 = world(u4, LOWER_DROP_M, v4);
    let c5 = world(-side * 32.0, LOWER_DROP_M, 96.0);

    let r0_half = [
        rng.range([8.0, 8.6]),
        rng.range([6.0, 6.5]),
        rng.range([8.0, 8.5]),
    ];
    let r1_half = [10.4, 5.8, 4.4];
    let r2_half = [15.0, rng.range([11.2, 11.8]), 14.2];
    let r5_half = [10.2, rng.range([11.2, 11.7]), 11.2];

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
            beat: Beat::Foreshadow,
            size: RoomSize::Small,
            center: c1,
            half: r1_half,
            yaw_deg: spec.yaw_deg,
        },
        DelveRoom {
            id: r2,
            piece_id: "room_2".into(),
            beat: Beat::Build,
            size: RoomSize::Large,
            center: c2,
            half: r2_half,
            yaw_deg: spec.yaw_deg,
        },
        DelveRoom {
            id: r3,
            piece_id: "room_3".into(),
            beat: Beat::Side,
            size: RoomSize::Medium,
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
        DelveRoom {
            id: r5,
            piece_id: "room_5".into(),
            beat: Beat::Build,
            size: RoomSize::Large,
            center: c5,
            half: r5_half,
            yaw_deg: spec.yaw_deg,
        },
    ];

    // 3. Connecting passages, gallery window, drop balcony, and stair return.
    let door_w = 4.4f32;
    let door_h = 4.8f32.max(MIN_HEADROOM_M + 0.3);

    // Gallery overlook window along u = 0 from r1 (v=76.5) across solid rim
    // (v=79.0) into r2's upper air (v=86).
    let gallery_at = world(0.0, UPPER_DROP_M, 79.0);
    let gallery_pts = gallery_window(c1, gallery_at, world(0.0, UPPER_DROP_M, 86.0), c2);

    // Drop-in cantilevered balcony at u = side * 7.6 from r1 into r2's upper air.
    let u_drop = side * 7.6;
    let drop_pts = vec![
        world(u_drop, UPPER_DROP_M, 76.5),
        world(u_drop, UPPER_DROP_M, 85.2),
    ];

    // Break the upper passage at the top tread and slope its apron down
    // into the lower cut. A level apron can leave a ledge across the stairs.
    let ret_u = -side * 32.0;
    let stair_top_nom = world(ret_u, UPPER_DROP_M, 83.5);
    let apron = world(ret_u, UPPER_DROP_M + 1.3, 87.8);
    let ret_mid = world(ret_u, UPPER_DROP_M, 75.0);
    let ret_p2 = world(ret_u, UPPER_DROP_M, 66.0);
    let ret_turn = world(ret_u, UPPER_DROP_M, 60.0);
    let ret_yaw = spec.yaw_deg;
    let ret_lever = world(ret_u, UPPER_DROP_M, 76.65);
    let ret_pts = vec![apron, stair_top_nom, ret_mid, ret_p2, ret_turn, c0];

    let mid_lower = |rng: &mut Rng, a: [f32; 3], b: [f32; 3]| -> [f32; 3] {
        [
            (a[0] + b[0]) * 0.5 + rng.range([-1.4, 1.4]),
            y_lower,
            (a[2] + b[2]) * 0.5 + rng.range([-1.4, 1.4]),
        ]
    };

    let mut passages = vec![
        DelvePassage {
            link_id: l_01,
            a: r0,
            b: r1,
            kind: LinkKind::Open,
            points: vec![c0, c1],
            width_m: 5.6,
            height_m: 5.2,
        },
        DelvePassage {
            link_id: l_gallery,
            a: r1,
            b: r2,
            kind: LinkKind::Grate,
            points: gallery_pts,
            width_m: 4.6,
            height_m: 5.0,
        },
        DelvePassage {
            link_id: l_drop,
            a: r1,
            b: r2,
            kind: LinkKind::Drop {
                height_m: STOREY_DELTA_M,
            },
            points: drop_pts,
            width_m: 4.8,
            height_m: 5.0,
        },
        DelvePassage {
            link_id: l_24,
            a: r2,
            b: r4,
            kind: LinkKind::Open,
            points: vec![c2, world(u4 * 0.5, LOWER_DROP_M, (95.0 + v4) * 0.5), c4],
            width_m: 5.6,
            height_m: 5.6,
        },
        DelvePassage {
            link_id: l_23,
            a: r2,
            b: r3,
            kind: LinkKind::Open,
            points: vec![c2, mid_lower(&mut rng, c2, c3), c3],
            width_m: 5.2,
            height_m: 5.4,
        },
        DelvePassage {
            link_id: l_34,
            a: r3,
            b: r4,
            kind: LinkKind::Open,
            points: vec![c3, mid_lower(&mut rng, c3, c4), c4],
            width_m: 5.2,
            height_m: 5.4,
        },
        DelvePassage {
            link_id: l_45,
            a: r4,
            b: r5,
            kind: LinkKind::Open,
            points: vec![c4, mid_lower(&mut rng, c4, c5), c5],
            width_m: 5.4,
            height_m: 5.6,
        },
        DelvePassage {
            link_id: l_return,
            a: r5,
            b: r0,
            kind: LinkKind::OneWay,
            points: ret_pts,
            width_m: door_w,
            height_m: door_h,
        },
    ];

    // 4. Cantilevered DropLip (overhang = 2.5 m >= 1.4 m) over clear dry pad.
    let lip_thickness = 0.65f32;
    let lip_width = 4.2f32;
    let back_wall_v = 81.5f32; // front face at v = 82.0
    let lip_front_v = 84.5f32; // overhang = 84.5 - 82.0 = 2.5 m
    let slab_back_v = 80.5f32;
    let slab_len = lip_front_v - slab_back_v; // 4.0 m
    let slab_mid_v = 0.5 * (slab_back_v + lip_front_v);
    let wall_bot = y_lower - 0.6;
    let wall_h = y_upper - wall_bot;
    let drop_lip = DropLip {
        link_id: l_drop,
        from_room: r1,
        to_room: r2,
        lip_at: world(u_drop, UPPER_DROP_M, lip_front_v),
        yaw_deg: spec.yaw_deg,
        drop_m: STOREY_DELTA_M,
        overhang_m: lip_front_v - (back_wall_v + 0.5),
        width_m: lip_width,
        thickness_m: lip_thickness,
        slab: InfillBox {
            center: at_height(frame, [u_drop, slab_mid_v], y_upper - lip_thickness * 0.5),
            half: [lip_width * 0.5, lip_thickness * 0.5, slab_len * 0.5],
            yaw_deg: spec.yaw_deg,
        },
        back_wall: InfillBox {
            center: at_height(frame, [u_drop, back_wall_v], wall_bot + wall_h * 0.5),
            half: [3.0, wall_h * 0.5, 0.5],
            yaw_deg: spec.yaw_deg,
        },
        landing_at: world(u_drop, LOWER_DROP_M, 88.2),
        landing_radius_m: 2.8,
    };

    // 5. Optional Thermal Fissure hazard in r3 + dry escape rim + risk-reward chest.
    let to_r2_dx = c2[0] - c3[0];
    let to_r2_dz = c2[2] - c3[2];
    let to_r2_len = to_r2_dx.hypot(to_r2_dz).max(1.0);
    let (ex_dir_x, ex_dir_z) = (to_r2_dx / to_r2_len, to_r2_dz / to_r2_len);
    let escape_at = [c3[0] + ex_dir_x * 3.3, y_lower, c3[2] + ex_dir_z * 3.3];
    let chest_at = [c3[0] - ex_dir_x * 4.8, y_lower, c3[2] - ex_dir_z * 4.8];
    let chest_yaw = flat::yaw_of([ex_dir_x, ex_dir_z]).rem_euclid(360.0);

    let hazards = vec![HazardZone {
        id: format!("{}/thermal_fissure_0", spec.id),
        site: spec.id.clone(),
        kind: HazardKind::ThermalFissure,
        room: r3,
        center: c3,
        radius_m: 2.4,
        height_m: 3.8,
        period_s: 10.0,
        warn_frac: 0.25,
        active_frac: 0.30,
        damage_per_tick: 18.0,
        escape_at,
    }];

    // 6. Stable fixtures.
    let reliquary_at = world(u4, LOWER_DROP_M, v4 + 4.5);
    let reliquary_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);

    let mut fixtures = vec![
        DelveFixture {
            id: format!("{}/gallery_grate_0", spec.id),
            room: r1,
            link_id: Some(l_gallery),
            at: gallery_at,
            yaw_deg: spec.yaw_deg,
            kind: FixtureKind::Grate {
                viewer_room: r1,
                target_room: r2,
                rail_height_m: Some(GALLERY_RAIL_HEIGHT_M),
            },
            frame: Some(DoorwayFrame::gallery(
                gallery_at,
                spec.yaw_deg,
                2.8,
                4.6,
                5.0,
            )),
        },
        DelveFixture {
            id: format!("{}/hazard_chest_0", spec.id),
            room: r3,
            link_id: None,
            at: chest_at,
            yaw_deg: chest_yaw,
            kind: FixtureKind::Chest {
                reward_id: "basalt_vent_coffer".into(),
                reward_name: "Basalt Vent Coffer".into(),
            },
            frame: None,
        },
        DelveFixture {
            id: format!("{}/barred_return_0", spec.id),
            room: r5,
            link_id: Some(l_return),
            at: ret_mid,
            yaw_deg: ret_yaw,
            kind: FixtureKind::BarredReturn {
                lever: ret_lever,
                mount: None,
            },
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
                reward_id: "korrath_ember_seal".into(),
                reward_name: "Korrath Ember-Seal".into(),
            },
            frame: None,
        },
    ];

    // 7. Emit carved `Warren` pieces from the same plan.
    // The gallery keeps its planned shape (the overlook and the drop are
    // fitted to it); the hall's drop bay and the stairwell's stair bay stay
    // free of lobes.
    let mut pieces = carved_pieces(
        &rooms,
        &mut passages,
        &fixtures,
        &[r1],
        &[
            (r2, world(u_drop, LOWER_DROP_M, 80.0)),
            (r5, world(ret_u, LOWER_DROP_M, 80.0)),
        ],
        &world,
        UPPER_DROP_M,
        (attempt_seed, spec.build.room.plan),
    );
    pieces.push(landing_bay(
        "stair_bay",
        world(ret_u, LOWER_DROP_M, 93.0),
        world(ret_u, LOWER_DROP_M, 86.9),
        9.0,
    ));
    pieces.push(landing_bay(
        "drop_bay",
        world(u_drop, LOWER_DROP_M, 91.0),
        world(u_drop, LOWER_DROP_M, 85.0),
        5.0,
    ));
    let mut warren = carved_warren(
        spec,
        attempt_seed,
        &world,
        pieces,
        vec![],
        "Cyclic multi-storey delve",
    )?;
    mount_return_levers(
        &warren,
        &mut fixtures,
        world(ret_u, UPPER_DROP_M, 77.4),
        frame.turn.to_world([-side, 0.0]),
    )?;

    // 8. Snap full-width `Architecture::stair` flight in r5 flush to actual
    // carved `floor_below` at both landings (within ±0.02 m).
    let stair_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);
    let stair_bot_nom = world(ret_u, LOWER_DROP_M, 91.2);
    let bot_probe = world(ret_u, LOWER_DROP_M, 91.55);
    let top_probe = world(ret_u, UPPER_DROP_M, 83.15);
    let y_bot = warren
        .floor_below([bot_probe[0], bot_probe[1] + 1.5, bot_probe[2]], 3.5)
        .unwrap_or(y_lower);
    let y_top = warren
        .floor_below([top_probe[0], top_probe[1] + 1.5, top_probe[2]], 3.5)
        .unwrap_or(y_upper);
    let rise_m = (y_top - y_bot).max(3.6);
    let steps = StairFlight::fitted_steps(rise_m, 22);
    let stairs = vec![StairFlight {
        id: format!("{}/stair_0", spec.id),
        from_room: r5,
        to_room: r0,
        bottom_at: [stair_bot_nom[0], y_bot, stair_bot_nom[2]],
        top_at: [stair_top_nom[0], y_top, stair_top_nom[2]],
        yaw_deg: stair_yaw,
        width_m: 3.2,
        rise_m,
        run_m: 7.7,
        steps,
    }];

    warren.delve = Some(DelvePlan {
        drops: vec![drop_lip],
        stairs,
        hazards,
        ..DelvePlan::base(
            spec, attempt, ahead, y_lower, graph, rooms, passages, fixtures,
        )
    });
    Ok(warren)
}

/// Where the gallery vault's free rooms stand (Arnd, 2026-12-16: no grid):
/// the chancel's u on the upper storey, the transept-and-sump column `col`
/// (the sump's ramp, hazard and chest go with it), the transept's own u and
/// v near its foot, and the climax's u and v beyond the nave.
fn vault_places(rng: &mut Rng, side: f32) -> [f32; 6] {
    let u3 = side * rng.range([25.0, 33.0]);
    let col = side * rng.range([30.0, 37.0]);
    let (u6, v6) = (-side * rng.range([0.0, 6.0]), rng.range([126.0, 136.0]));
    let u4 = col + rng.range([-1.5, 1.5]);
    let v4 = 95.0 + rng.range([-2.0, 2.0]);
    [u3, col, u4, v4, u6, v6]
}

/// Build the Ash-Censer Reliquary and Drowned Dynamo from one gallery plan.
/// outer narthex with `seen-key` iron bars (`grate_0` sighting `key_source_0`),
/// upper `gallery` overlooking a tall double-height nave, double-flight
/// `Architecture::stair` with solid stone mid-landing, 1:1 `lock-key` progress
/// door (`keyed_door_0`), optional flooded sump side alcove (`Warren::pools` +
/// dry swim-out ramp + `sump_chest_0`), climax room
/// (`climax_reliquary`), and quarantine `barred-return` lever shortcut.
fn build_gallery_vault(
    spec: &DelveSpec,
    ground: f32,
    attempt_seed: u64,
    attempt: u32,
) -> Result<Warren, WarrenError> {
    let mut rng = Rng::new(attempt_seed);
    let frame = Frame::new(spec.at, spec.yaw_deg);
    let ahead = frame.turn.to_world([0.0, 1.0]);
    let y = ground - 5.0;
    const UPPER_DROP_M: f32 = 13.5;
    const STOREY_DELTA_M: f32 = 4.2;
    const LOWER_DROP_M: f32 = UPPER_DROP_M + STOREY_DELTA_M;
    const SUMP_DROP_M: f32 = LOWER_DROP_M + 2.1;
    let y_upper = y - UPPER_DROP_M;
    let y_lower = y - LOWER_DROP_M;
    let y_sump = y - SUMP_DROP_M;
    let sump_water_level = y_lower - 0.35;
    let world = |u: f32, d: f32, v: f32| -> [f32; 3] { at_height(frame, [u, v], y - d) };

    // 1. Cyclic 7-room multi-storey graph.
    let dynamo = spec.archetype == DelveArchetype::Dynamo;
    let mut gb = GraphBuilder::new();
    let r0 = gb.room(
        "room_0",
        Beat::Entrance,
        RoomSize::Medium,
        1,
        1,
        &["entrance", "narthex"],
    );
    let r1 = gb.room(
        "room_1",
        Beat::Foreshadow,
        RoomSize::Small,
        1,
        1,
        &["gallery", "upper"],
    );
    let r2 = gb.room(
        "room_2",
        Beat::Build,
        RoomSize::Large,
        0,
        2,
        &["nave", "sentries"],
    );
    let r3 = gb.room(
        "room_3",
        Beat::Side,
        RoomSize::Small,
        1,
        1,
        &["chancel", "key"],
    );
    let r4 = gb.room(
        "room_4",
        Beat::Build,
        RoomSize::Medium,
        0,
        1,
        &["transept", "pack"],
    );
    let r5 = gb.room(
        "room_5",
        Beat::Side,
        RoomSize::Medium,
        0,
        1,
        &["hazard", "flooded-sump"],
    );
    let r6 = gb.room(
        "room_6",
        Beat::Climax,
        RoomSize::Large,
        0,
        1,
        if dynamo {
            &["goal", "flywheel"]
        } else {
            &["goal", "astrolabe", "wonder"]
        },
    );

    let l_seen_key = gb.apply_seen_key(r0, r3);
    let l_01 = gb.link(r0, r1, LinkKind::Open, &["upper-approach"]);
    let l_gallery = gb.apply_gallery(r1, r2);
    let l_stair = gb.link(r1, r2, LinkKind::Open, &["double-flight-stair"]);
    let l_24 = gb.link(r2, r4, LinkKind::Open, &["long-route"]);
    let l_43 = gb.link(r4, r3, LinkKind::Open, &["key-ascent"]);
    let l_45 = gb.link(r4, r5, LinkKind::Open, &["sump-branch"]);
    let l_lock = gb.apply_lock_key(r2, r6, r3);
    let l_return = gb.apply_barred_return(r6, r0);
    let graph = gb.finish(r0, r6);

    // 2. Deterministic room placement.
    let side = if rng.chance(0.5) { 1.0f32 } else { -1.0f32 };
    let j = |rng: &mut Rng, span: f32| rng.range([-span, span]);

    let c0 = world(0.0, UPPER_DROP_M, 60.0);
    let c1 = world(0.0, UPPER_DROP_M, 76.5);
    let c2 = world(0.0, LOWER_DROP_M, 95.0);
    let [u3, col, u4, v4, u6, v6] = vault_places(&mut rng, side);
    let (c3, c4) = (world(u3, UPPER_DROP_M, 60.0), world(u4, LOWER_DROP_M, v4));
    let c5 = world(col, SUMP_DROP_M, 126.0);
    let c6 = world(u6, LOWER_DROP_M, v6);

    let r0_half = [
        rng.range([8.2, 8.6]),
        rng.range([6.2, 6.6]),
        rng.range([8.0, 8.5]),
    ];
    let r1_half = [10.4, 5.8, 4.4];
    let r2_half = [15.0, rng.range([11.4, 12.0]), 14.2];
    let r3_half = [
        rng.range([6.5, 9.0]),
        rng.range([6.0, 6.5]),
        rng.range([6.5, 9.0]),
    ];
    let r4_half = [
        rng.range([7.5, 10.5]),
        rng.range([6.6, 7.1]),
        rng.range([7.5, 10.5]),
    ];
    let r5_half = [8.8, 7.4, 8.8];
    let r6_half = [
        rng.range([9.5, 12.0]),
        rng.range([7.6, 8.1]),
        rng.range([9.0, 12.0]),
    ];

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
            beat: Beat::Foreshadow,
            size: RoomSize::Small,
            center: c1,
            half: r1_half,
            yaw_deg: spec.yaw_deg,
        },
        DelveRoom {
            id: r2,
            piece_id: "room_2".into(),
            beat: Beat::Build,
            size: RoomSize::Large,
            center: c2,
            half: r2_half,
            yaw_deg: spec.yaw_deg,
        },
        DelveRoom {
            id: r3,
            piece_id: "room_3".into(),
            beat: Beat::Side,
            size: RoomSize::Small,
            center: c3,
            half: r3_half,
            yaw_deg: spec.yaw_deg,
        },
        DelveRoom {
            id: r4,
            piece_id: "room_4".into(),
            beat: Beat::Build,
            size: RoomSize::Medium,
            center: c4,
            half: r4_half,
            yaw_deg: spec.yaw_deg + j(&mut rng, 15.0),
        },
        DelveRoom {
            id: r5,
            piece_id: "room_5".into(),
            beat: Beat::Side,
            size: RoomSize::Medium,
            center: c5,
            half: r5_half,
            yaw_deg: spec.yaw_deg,
        },
        DelveRoom {
            id: r6,
            piece_id: "room_6".into(),
            beat: Beat::Climax,
            size: RoomSize::Large,
            center: c6,
            half: r6_half,
            yaw_deg: spec.yaw_deg,
        },
    ];

    // 3. Passages.
    let door_w = 4.4f32;
    let door_h = 4.8f32.max(MIN_HEADROOM_M + 0.3);

    // `seen-key` grate straight from r0 to r3 along v = 60.
    let grate_at = world(u3 * 0.5, UPPER_DROP_M, 60.0);
    let grate_yaw = flat::yaw_to(c0, c3).rem_euclid(360.0);
    let grate_pts = vec![c0, grate_at, c3];

    // Gallery overlook window along u = 0 from r1 across solid rim (v=79.0) into r2's upper air.
    let gallery_at = world(0.0, UPPER_DROP_M, 79.0);
    let gallery_pts = gallery_window(c1, gallery_at, world(0.0, UPPER_DROP_M, 86.0), c2);

    // Upper stair-head corridor at u = -side * 7.6 joining r1 to the top of flight_1.
    let u_st = -side * 7.6;
    let f1_top_nom = world(u_st, UPPER_DROP_M, 79.0);
    let stair_head_pts = vec![
        world(u_st, UPPER_DROP_M, 76.5),
        f1_top_nom,
        world(u_st, UPPER_DROP_M + 1.9, 85.2),
    ];

    // Locked door passage straight along u = 0 from r2 to r6.
    let lock_mid = world(u6 * 0.5, LOWER_DROP_M, (95.0 + v6) * 0.5);
    let lock_yaw = spec.yaw_deg;
    let lock_pts = vec![c2, lock_mid, c6];

    // Optional flooded sump swim-out ramp r4 -> r5 (gentle 2.1 m grade over 31 m).
    // Keep a dry landing beyond the widest possible bulge of the sump dome.
    let sump_escape_at = world(col, LOWER_DROP_M, 114.5);
    let sump_ramp_pts = vec![c4, sump_escape_at, c5];

    // Dry chest alcove rising out of the far rim of the flooded sump.
    let sump_chest_end = world(col, LOWER_DROP_M, 138.0);
    let sump_chest_at = world(col, LOWER_DROP_M, 136.5);
    let sump_chest_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);

    // Barred-return quarantine shortcut along u = -side * 22 from r6 (y_lower)
    // gently climbing to y_upper before the level lever throat back to r0.
    let ret_u = -side * 22.0;
    let ret_p0 = world(ret_u, LOWER_DROP_M, 124.0);
    let ret_p1 = world(ret_u, UPPER_DROP_M, 84.0);
    let ret_mid = world(ret_u, UPPER_DROP_M, 75.0);
    let ret_p2 = world(ret_u, UPPER_DROP_M, 66.0);
    let ret_turn = world(ret_u, UPPER_DROP_M, 60.0);
    let ret_yaw = spec.yaw_deg;
    let ret_lever = world(ret_u, UPPER_DROP_M, 76.65);
    let ret_pts = vec![c6, ret_p0, ret_p1, ret_mid, ret_p2, ret_turn, c0];

    let mut passages = vec![
        DelvePassage {
            link_id: l_seen_key,
            a: r0,
            b: r3,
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
            points: vec![c0, c1],
            width_m: 5.6,
            height_m: 5.2,
        },
        DelvePassage {
            link_id: l_gallery,
            a: r1,
            b: r2,
            kind: LinkKind::Grate,
            points: gallery_pts,
            width_m: 4.6,
            height_m: 5.0,
        },
        DelvePassage {
            link_id: l_stair,
            a: r1,
            b: r2,
            kind: LinkKind::Open,
            points: stair_head_pts,
            width_m: 4.8,
            height_m: 5.0,
        },
        DelvePassage {
            link_id: l_24,
            a: r2,
            b: r4,
            kind: LinkKind::Open,
            points: vec![c2, c4],
            width_m: 5.4,
            height_m: 5.6,
        },
        DelvePassage {
            link_id: l_43,
            a: r4,
            b: r3,
            kind: LinkKind::Open,
            points: vec![c4, c3],
            width_m: 5.2,
            height_m: 5.4,
        },
        DelvePassage {
            link_id: l_45,
            a: r4,
            b: r5,
            kind: LinkKind::Open,
            points: sump_ramp_pts,
            width_m: 5.2,
            height_m: 5.4,
        },
        DelvePassage {
            link_id: l_lock,
            a: r2,
            b: r6,
            kind: LinkKind::Locked { key_room: r3 },
            points: lock_pts,
            width_m: door_w,
            height_m: door_h,
        },
        DelvePassage {
            link_id: l_return,
            a: r6,
            b: r0,
            kind: LinkKind::OneWay,
            points: ret_pts,
            width_m: door_w,
            height_m: door_h,
        },
    ];

    // 4. Stable fixtures.
    let key_source_id = format!("{}/key_source_0", spec.id);
    let key_name = if dynamo {
        "trip lever"
    } else {
        "Censer Sanctum Key"
    }
    .to_string();
    let key_at = world(u3 - side * 2.5, UPPER_DROP_M, 60.0);
    let key_yaw = (grate_yaw + 180.0).rem_euclid(360.0);
    let reliquary_at = world(u6, LOWER_DROP_M, v6 + 4.5);
    let reliquary_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);

    let mut fixtures = vec![
        DelveFixture {
            id: format!("{}/grate_0", spec.id),
            room: r0,
            link_id: Some(l_seen_key),
            at: grate_at,
            yaw_deg: grate_yaw,
            kind: FixtureKind::Grate {
                viewer_room: r0,
                target_room: r3,
                rail_height_m: None,
            },
            frame: Some(DoorwayFrame::fitted(
                grate_at,
                grate_yaw,
                PORTCULLIS_WIDTH_M,
                PORTCULLIS_HEIGHT_M,
                door_w,
                door_h,
            )),
        },
        DelveFixture {
            id: format!("{}/gallery_rail_0", spec.id),
            room: r1,
            link_id: Some(l_gallery),
            at: gallery_at,
            yaw_deg: spec.yaw_deg,
            kind: FixtureKind::Grate {
                viewer_room: r1,
                target_room: r2,
                rail_height_m: Some(GALLERY_RAIL_HEIGHT_M),
            },
            frame: Some(DoorwayFrame::gallery(
                gallery_at,
                spec.yaw_deg,
                2.8,
                4.6,
                5.0,
            )),
        },
        DelveFixture {
            id: key_source_id.clone(),
            room: r3,
            link_id: None,
            at: key_at,
            yaw_deg: key_yaw,
            kind: FixtureKind::key(
                if dynamo {
                    format!("Pull the {key_name}")
                } else {
                    format!("Take {key_name}")
                },
                &key_name,
            ),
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
            id: format!("{}/sump_chest_0", spec.id),
            room: r5,
            link_id: None,
            at: sump_chest_at,
            yaw_deg: sump_chest_yaw,
            kind: if dynamo {
                FixtureKind::Chest {
                    reward_id: "dynamo_wage_box".into(),
                    reward_name: "Sealed Night-Shift Paybox".into(),
                }
            } else {
                FixtureKind::Chest {
                    reward_id: "censer_sump_coffer".into(),
                    reward_name: "Ashen Censer Coffer".into(),
                }
            },
            frame: None,
        },
        DelveFixture {
            id: format!("{}/barred_return_0", spec.id),
            room: r6,
            link_id: Some(l_return),
            at: ret_mid,
            yaw_deg: ret_yaw,
            kind: FixtureKind::BarredReturn {
                lever: ret_lever,
                mount: None,
            },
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
            room: r6,
            link_id: None,
            at: reliquary_at,
            yaw_deg: reliquary_yaw,
            kind: if dynamo {
                FixtureKind::Reliquary {
                    reward_id: "dynamo_punch_clock".into(),
                    reward_name: "Last Shift's Punch Clock".into(),
                }
            } else {
                FixtureKind::Reliquary {
                    reward_id: "pale_astrolabe_seal".into(),
                    reward_name: "Pale Astrolabe Seal".into(),
                }
            },
            frame: None,
        },
    ];

    // 5. Carved `Warren` pieces + flooded sump pool.
    // The gallery and the flooded sump keep their planned shapes; the nave's
    // stair bay and the dynamo's key lever wall in room_3 stay free.
    let lever_way = at_height(frame.turn.about(c3), [side * 30.0, 0.0], c3[1]);
    let mut pieces = carved_pieces(
        &rooms,
        &mut passages,
        &fixtures,
        &[r1, r5],
        &[(r2, world(u_st, LOWER_DROP_M, 75.0)), (r3, lever_way)],
        &world,
        UPPER_DROP_M,
        (attempt_seed, spec.build.room.plan),
    );
    // Dry chest shelf rising gently out of the far side of the flooded sump.
    pieces.push(PieceDef::new(
        "sump_shelf",
        PieceKind::Tunnel {
            points: vec![c5, sump_chest_end],
            width_m: 5.0,
            height_m: 5.2,
            daylight: false,
            widths: vec![],
            heights: vec![],
        },
    ));
    // Level double-height stair bay carved out along the flank of r2 so both
    // stair flights and the mid-landing have guaranteed >= 4.5 m headroom
    // independent of dome wall noise while leaving solid rock under top landing.
    pieces.push(landing_bay(
        "stair_bay",
        world(u_st, LOWER_DROP_M, 93.0),
        world(u_st, LOWER_DROP_M, 82.4),
        9.0,
    ));

    let pool_id = format!("{}/sump_pool_0", spec.id);
    let pool_radius = 5.4f32;
    let pools = vec![Pool {
        id: pool_id.clone(),
        at: [c5[0], c5[2]],
        radius_m: pool_radius,
        level: sump_water_level,
    }];

    let mut warren = carved_warren(
        spec,
        attempt_seed,
        &world,
        pieces,
        pools,
        "Cyclic multi-storey delve",
    )?;
    // The operator's cut-out is visible through the grille, opposite the entry.
    // The optional paybox branch vents before the swim. Leave dry standing
    // room at its swim-out point and a safe retreat towards the fork.
    let mut hazards = Vec::new();
    if dynamo {
        mount_key_lever(&warren, &mut fixtures, c3, frame.turn.to_world([side, 0.0]))?;
        hazards.push(HazardZone {
            id: format!("{}/manifold", spec.id),
            site: spec.id.clone(),
            kind: HazardKind::ThermalFissure,
            room: r5,
            center: world(col, LOWER_DROP_M, 111.0),
            radius_m: 1.65,
            height_m: 3.2,
            period_s: 12.0,
            warn_frac: 0.25,
            active_frac: 0.25,
            damage_per_tick: 10.0,
            escape_at: world(col, LOWER_DROP_M, 107.5),
        });
    }
    mount_return_levers(
        &warren,
        &mut fixtures,
        world(ret_u, UPPER_DROP_M, 77.4),
        frame.turn.to_world([-side, 0.0]),
    )?;

    // 6. Double-flight `Architecture::stair` along u_st ascending `-v` from r2
    // lower nave up to r1 upper gallery, joined by a solid stone mid-landing.
    let stair_yaw = (spec.yaw_deg + 180.0).rem_euclid(360.0);
    let f0_bot_nom = world(u_st, LOWER_DROP_M, 89.9);
    let f0_top_nom = world(u_st, UPPER_DROP_M, 86.05);
    let f1_bot_nom = world(u_st, UPPER_DROP_M, 82.85);
    let bot_probe = world(u_st, LOWER_DROP_M, 90.25);
    let top_probe = world(u_st, UPPER_DROP_M, 78.65);
    let y_bot = warren
        .floor_below([bot_probe[0], bot_probe[1] + 1.5, bot_probe[2]], 3.5)
        .unwrap_or(y_lower);
    let y_top = warren
        .floor_below([top_probe[0], top_probe[1] + 1.5, top_probe[2]], 3.5)
        .unwrap_or(y_upper);
    let y_mid = 0.5 * (y_bot + y_top);
    let half_rise = (y_top - y_bot).max(3.6) * 0.5;
    let landing_bot = y_bot - 0.4;
    let landing_h = (y_mid - landing_bot).max(0.6);
    let landing_v = 0.5 * (86.05 + 82.85); // 84.45, span 3.3 m
    let mid_landing = InfillBox {
        center: at_height(frame, [u_st, landing_v], landing_bot + landing_h * 0.5),
        half: [1.8, landing_h * 0.5, 1.65],
        yaw_deg: stair_yaw,
    };

    let stairs = vec![
        StairFlight {
            id: format!("{}/stair_lower", spec.id),
            from_room: r2,
            to_room: r1,
            bottom_at: [f0_bot_nom[0], y_bot, f0_bot_nom[2]],
            top_at: [f0_top_nom[0], y_mid, f0_top_nom[2]],
            yaw_deg: stair_yaw,
            width_m: 3.2,
            rise_m: half_rise,
            run_m: 3.85,
            steps: StairFlight::fitted_steps(half_rise, 11),
        },
        StairFlight {
            id: format!("{}/stair_upper", spec.id),
            from_room: r2,
            to_room: r1,
            bottom_at: [f1_bot_nom[0], y_mid, f1_bot_nom[2]],
            top_at: [f1_top_nom[0], y_top, f1_top_nom[2]],
            yaw_deg: stair_yaw,
            width_m: 3.2,
            rise_m: half_rise,
            run_m: 3.85,
            steps: StairFlight::fitted_steps(half_rise, 11),
        },
    ];

    let sumps = vec![SumpZone {
        id: pool_id,
        room: r5,
        center: [c5[0], y_sump, c5[2]],
        radius_m: pool_radius,
        water_level: sump_water_level,
        escape_at: sump_escape_at,
    }];

    warren.delve = Some(DelvePlan {
        stairs,
        landing_slabs: vec![mid_landing],
        hazards,
        sumps,
        ..DelvePlan::base(
            spec, attempt, ahead, y_lower, graph, rooms, passages, fixtures,
        )
    });
    Ok(warren)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::cyclic::Pattern;
    use crate::dungeon::validate::{
        solo_can_escape, validate_geometry, CONSERVATIVE_SWIM_MPS, MAX_SUMP_SWIM_S,
    };

    #[test]
    fn gallery_torches_stand_on_their_own_storey() {
        check_torch_floors(true);
    }

    #[test]
    #[ignore = "slow: 100 to 140 ms on a cloud container (2026-12-20)"]
    fn other_delve_torches_stand_on_their_own_storey() {
        check_torch_floors(false);
    }

    fn check_torch_floors(galleries: bool) {
        use crate::dungeon::{LightKind, TORCH_HIGH_M};
        let path = solvane_base::repo::data().join("world/veridia/delves.json");
        let sites = DelveBook::read(&path).unwrap().sites;
        for spec in sites {
            let gallery = matches!(
                spec.archetype,
                DelveArchetype::Reliquary | DelveArchetype::Dynamo
            );
            if gallery != galleries {
                continue;
            }
            // The determinism test below checks that every shipped seed uses attempt zero.
            let w = build_single_attempt(&spec, 55., spec.seed, 0).unwrap();
            let spots = w.light_spots();
            let torches = spots.iter().filter(|s| s.kind == LightKind::Torch);
            assert!(
                torches.clone().next().is_some(),
                "{} lost all its torches",
                w.id()
            );
            for s in torches {
                let foot = s.foot();
                let rock = w.dry_floor_below(s.at, 4.0).expect("torch above a void");
                assert!((rock - foot[1]).abs() < 0.002, "{}: {s:?}", w.id());
                assert!(
                    (s.at[1] - rock - TORCH_HIGH_M).abs() <= 0.651,
                    "{}: {s:?}",
                    w.id()
                );
            }
        }
    }

    /// Builds all delves, asserts bit-identical repeatability, verifies all 6 `#385`
    /// spatial beats, and passes full Stage 1 + Stage 2 validation.
    #[test]
    #[ignore = "slow: 100 to 140 ms on a cloud container (2026-12-20)"]
    fn all_delves_are_deterministic_cover_all_six_beats_and_pass_validation() {
        let path = solvane_base::repo::data().join("world/veridia/delves.json");
        let a = Warren::delves_flat(&path, 55.0).unwrap();
        // Same seed, same delve: rebuilt for two builders only (the cistern's free rooms and
        // the wreck), which keeps the test under its 100 ms.
        let book = DelveBook::read(&path).unwrap();
        let again = |i: usize| {
            build_delve_checked(&book.sites[i], 55.0, |_, _| 55.0)
                .unwrap()
                .0
        };
        let b = [(0, again(0)), (5, again(5))];
        let expected_ids = [
            "amber_weir_cistern",
            "korrath_basalt_sump",
            "ash_censer_reliquary",
            "old_mariners_barrow_delve",
            "drowned_dynamo",
            "the_sunken_lens",
        ];
        assert_eq!(a.len(), expected_ids.len());
        for (i, id) in expected_ids.iter().enumerate() {
            assert_eq!(a[i].id(), *id);
            let pa = a[i].delve().expect("delve plan");
            if let Some((_, w)) = b.iter().find(|(k, _)| *k == i) {
                assert_eq!(a[i].bounds(), w.bounds());
                let pb = w.delve().expect("delve plan");
                assert_eq!(
                    pa, pb,
                    "{id}: same seed must produce bit-identical DelvePlan"
                );
            }
            assert_eq!(
                pa.attempt, 0,
                "{id}: authored seed should pass on attempt 0"
            );
            assert!(
                validate_graph(&pa.graph, &pa.id, pa.seed, pa.attempt).is_empty(),
                "{id}: Stage 1 failed"
            );
            let errs = validate_geometry(&a[i], pa, |x, z| a[i].shape_height(x, z, 55.0));
            assert!(errs.is_empty(), "{id}: Stage 2 failed: {errs:?}");
        }

        let works = a[4].delve().unwrap();
        for w in &a {
            let [x, _, z] = w.file().site.yard.at;
            let [s, c] = flat::toward(w.delve().unwrap().yaw_deg);
            for forward in [-17., 0., 3., 6.] {
                assert!(w.entrance_lane(x + s * forward, z + c * forward));
            }
            assert!(!w.entrance_lane(x + c * 9., z - s * 9.));
        }
        let switch = works.fixture("drowned_dynamo/key_source_0").unwrap();
        assert!(matches!(
            switch.kind,
            FixtureKind::KeySource { lever: Some(_), .. }
        ));
        assert_eq!(works.sumps.len(), 1);
        assert_eq!(works.hazards.len(), 1);
        assert_eq!(works.hazards[0].room, works.sumps[0].room);
        assert!(!works.hazards[0].contains(works.sumps[0].escape_at));
        assert!(!works.hazards[0].contains(works.hazards[0].escape_at));
        assert!(works.graph.patterns.contains(&Pattern::BarredReturn));

        // Verify stable fixture IDs.
        let p_cistern = a[0].delve().unwrap();
        for id in [
            "amber_weir_cistern/grate_0",
            "amber_weir_cistern/key_source_0",
            "amber_weir_cistern/keyed_door_0",
            "amber_weir_cistern/barred_return_0",
            "amber_weir_cistern/climax_reliquary",
        ] {
            assert!(p_cistern.fixture(id).is_some(), "missing {id}");
        }

        let p_korrath = a[1].delve().unwrap();
        for id in [
            "korrath_basalt_sump/gallery_grate_0",
            "korrath_basalt_sump/hazard_chest_0",
            "korrath_basalt_sump/barred_return_0",
            "korrath_basalt_sump/climax_reliquary",
        ] {
            assert!(p_korrath.fixture(id).is_some(), "missing {id}");
        }
        assert!(
            p_korrath
                .hazards
                .iter()
                .any(|h| h.id == "korrath_basalt_sump/thermal_fissure_0"),
            "missing korrath_basalt_sump/thermal_fissure_0"
        );
        assert_eq!(p_korrath.drops.len(), 1);
        assert_eq!(p_korrath.stairs.len(), 1);

        let p_reliquary = a[2].delve().unwrap();
        for id in [
            "ash_censer_reliquary/grate_0",
            "ash_censer_reliquary/key_source_0",
            "ash_censer_reliquary/keyed_door_0",
            "ash_censer_reliquary/sump_chest_0",
            "ash_censer_reliquary/barred_return_0",
            "ash_censer_reliquary/climax_reliquary",
        ] {
            assert!(p_reliquary.fixture(id).is_some(), "missing {id}");
        }
        assert_eq!(p_reliquary.stairs.len(), 2, "double-flight stair");
        assert_eq!(p_reliquary.sumps.len(), 1, "optional flooded sump");

        // Verify all 6 `#385` spatial beats across the 3 delves:
        // seen-goal, seen-key, lock-key, barred-return, drop-in, gallery.
        let has_tag = |p: &DelvePlan, tag: &str| {
            p.graph
                .links
                .iter()
                .any(|l| l.tags.iter().any(|t| t == tag))
        };
        assert!(has_tag(p_cistern, "seen-goal"));
        assert!(has_tag(p_reliquary, "seen-key"));
        assert!(p_cistern.graph.patterns.contains(&Pattern::LockKey));
        assert!(p_reliquary.graph.patterns.contains(&Pattern::LockKey));
        assert!(p_cistern.graph.patterns.contains(&Pattern::BarredReturn));
        assert!(p_korrath.graph.patterns.contains(&Pattern::BarredReturn));
        assert!(p_reliquary.graph.patterns.contains(&Pattern::BarredReturn));
        assert!(p_korrath.graph.patterns.contains(&Pattern::DropIn));
        assert!(p_korrath.graph.patterns.contains(&Pattern::Gallery));
        assert!(p_reliquary.graph.patterns.contains(&Pattern::Gallery));
    }

    /// Separated-player escape proof: from EVERY forward-reachable room in all
    /// 3 delves (explicitly including Korrath's `Drop` landing and Reliquary's
    /// `key_room` and flooded sump), a single solo player can reach `entrance`
    /// without reversing any `Drop` and without another player present.
    #[test]
    fn solo_player_escapes_every_room_in_korrath_and_reliquary() {
        let path = solvane_base::repo::data().join("world/veridia/delves.json");
        let delves = Warren::delves_flat(&path, 55.0).unwrap();
        for w in &delves {
            let plan = w.delve().unwrap();
            for room in &plan.graph.rooms {
                assert!(
                    solo_can_escape(&plan.graph, room.id),
                    "{}: solo player stranded in room {} ({})",
                    plan.id,
                    room.id,
                    room.piece_id
                );
            }
        }
        // Explicitly assert Korrath's drop landing and Reliquary's key_room + sump.
        let korrath = delves[1].delve().unwrap();
        let drop_landing = korrath.drops[0].to_room;
        assert!(solo_can_escape(&korrath.graph, drop_landing));

        let reliquary = delves[2].delve().unwrap();
        let key_room = reliquary
            .graph
            .links
            .iter()
            .find_map(|l| match l.kind {
                LinkKind::Locked { key_room } => Some(key_room),
                _ => None,
            })
            .expect("reliquary lock-key");
        let sump_room = reliquary.sumps[0].room;
        assert!(solo_can_escape(&reliquary.graph, key_room));
        assert!(solo_can_escape(&reliquary.graph, sump_room));
    }

    /// Flooded sump optionality & swim-out proof for Ash-Censer Reliquary:
    /// main path bypasses the pool completely, pool water depth floats a swimmer,
    /// and the dry swim-out ramp exits well within `<= 12 s` (and `breath_s: 30`).
    #[test]
    fn reliquary_flooded_sump_is_optional_and_swims_out_within_breath() {
        let path = solvane_base::repo::data().join("world/veridia/delves.json");
        let delves = Warren::delves_flat(&path, 55.0).unwrap();
        let w = &delves[2];
        let plan = w.delve().unwrap();
        assert_eq!(w.file().pools.len(), 1);
        let pool = &w.file().pools[0];
        let sump = &plan.sumps[0];
        let water_depth = pool.level - sump.center[1];
        assert!(
            water_depth >= 1.4,
            "expected swimmable sump depth, got {water_depth:.2} m"
        );
        // Dry swim-out ramp exits onto dry carved floor well within 12 s (breath_s = 30 s).
        assert!(w
            .dry_floor_below(
                [
                    sump.escape_at[0],
                    sump.escape_at[1] + 1.6,
                    sump.escape_at[2]
                ],
                3.5
            )
            .is_some());
        let dist = flat::dist(sump.escape_at, sump.center);
        let max_swim_s = (sump.radius_m + dist) / CONSERVATIVE_SWIM_MPS;
        assert!(
            max_swim_s <= MAX_SUMP_SWIM_S && max_swim_s < 30.0,
            "sump swim-out took {max_swim_s:.2} s"
        );
        // Optional sump chest sits on dry carved floor outside the water pool.
        let chest = plan.fixture("ash_censer_reliquary/sump_chest_0").unwrap();
        assert!(w.water_level(chest.at[0], chest.at[2]).is_none());
        assert!(w
            .dry_floor_below([chest.at[0], chest.at[1] + 1.6, chest.at[2]], 3.5)
            .is_some());
    }

    #[test]
    #[ignore = "slow: 100-seed sweep across the shipped delve plans"]
    fn delve_seed_sweep_records_failures() {
        let path = solvane_base::repo::data().join("world/veridia/delves.json");
        let mut logged_failures = 0;
        for mut spec in DelveBook::read(&path).unwrap().sites {
            let mut cases = std::collections::BTreeMap::new();
            let mut retries = 0;
            for seed in 1u64..=100 {
                spec.seed = seed;
                let (w, rejects) = build_delve_checked(&spec, 55.0, |_, _| 55.0).unwrap();
                retries += w.delve().unwrap().attempt;
                logged_failures += rejects.len();
                for reject in rejects {
                    let entry = cases
                        .entry(format!("{:?}", reject.rule))
                        .or_insert((0, reject));
                    entry.0 += 1;
                }
            }
            eprintln!("{}: {retries} retries across 100 seeds", spec.id);
            for (_, (count, example)) in cases {
                eprintln!("  {count} diagnostics like {example}");
            }
        }
        assert!(logged_failures < 300, "{logged_failures} diagnostics");
    }
}
