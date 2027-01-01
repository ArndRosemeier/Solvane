//! World fixtures. Dungeon progress belongs to the world. The book in
//! the shallows stays in place and each diver keeps a personal impression.
//! Sluices and pyres can cycle. Latches stay open until a fresh world, so a live leaf
//! cannot descend onto an occupant or strand the other half of a party.

use super::{interaction_distance, Event, Host, PlayerId, Pos, Refused, Space};
use crate::{
    dungeon::{ladder, underways::cheese},
    nav::WalkMap,
    space::{cover_hides, eye, TownCover},
};
use engine::{glam::Vec3, settlement::solids::SolidBox};
use solvane_areas::dungeon::{DoorOpens, DoorSide, DoorSpec, HazardKind, HazardPhase, HazardZone, TownEntry};
use solvane_base::flat::{self, Frame};
use solvane_rules::inventory::Thing;
use solvane_rules::sluice::Cycle;
use std::{borrow::Cow, collections::BTreeMap, sync::Arc};

#[path = "host_door_stands.rs"]
mod door_stands;
#[path = "host_cache.rs"]
mod cache;
#[path = "host_doors.rs"]
mod doors;
#[path = "host_door_users.rs"]
mod door_users;
pub(super) use door_users::door_key;
pub(crate) use door_users::DOOR_KEY;
#[path = "host_secrets.rs"]
mod secrets;
#[path = "host_underways.rs"]
mod underways;

/// Static wall index and walk raster. Prepare on the same worker as the geometry.
#[derive(Clone, engine_shelf::Keep)]
pub struct BuiltCover {
    walls: Arc<TownCover>,
    walk: Arc<WalkMap>,
    floor: f32,
}

impl BuiltCover {
    #[cfg(test)]
    pub(crate) fn test_path(&self, from: Vec3, to: Vec3) -> Option<Vec<[f32; 2]>> {
        self.walk.path([from.x, from.z], [to.x, to.z], 40_000)
    }

    /// Segment in world coordinates, shared by combat and discovery sight.
    pub(crate) fn blocks(&self, a: Vec3, b: Vec3) -> bool {
        self.walls.blocks(a, b)
    }

    /// Walls contain ground hazards. Test above the planter or brazier,
    /// on the same segment for the prepared rim, warning and hit.
    pub(crate) fn contains_spread(&self, source: Pos, at: Pos) -> bool {
        !self.blocks(eye(source),eye(at))
    }

    /// Only accept points within this site's footprint. Outside it the
    /// absence of walls says nothing about an unrelated cave's bedrock.
    pub(crate) fn air_at(&self, p: Vec3, margin: f32) -> bool {
        p.y > self.floor + margin
            && self.walk.inside(p.x, p.z)
            && !self.blocks(p - Vec3::Y * margin, p + Vec3::Y * margin)
    }

    pub fn new(solids: Vec<SolidBox>, floor_y: f32) -> Self {
        let walk = WalkMap::town(&solids, |_, _| floor_y);
        Self::from_walk(solids, floor_y, walk)
    }

    /// A connected stepped floor has one height per cell. Overlapping floors
    /// retain separate maps, as in the multi-storey carved delves.
    pub(crate) fn stepped(
        solids: Vec<SolidBox>,
        floor_y: f32,
        floor: impl Fn(f32, f32) -> f32,
    ) -> Self {
        let walk = WalkMap::town(&solids, &floor).with_surface(floor);
        Self::from_walk(solids, floor_y, walk)
    }

    fn from_walk(solids: Vec<SolidBox>, floor_y: f32, walk: WalkMap) -> Self {
        Self {
            walls: Arc::new(TownCover::new(solids)),
            walk: Arc::new(walk),
            floor: floor_y,
        }
    }
}

struct Leaf {
    at: Pos,
    yaw: f32,
    width: f32,
    height: f32,
    half_depth: f32,
    /// Width and height of the passage it shuts together with the masonry round
    /// it, where that is more than the leaf.
    passage: Option<[f32; 2]>,
}

impl Leaf {
    /// All that is shut while the leaf is: nobody goes past beside it either.
    fn shuts(&self) -> SolidBox {
        let mut all = self.bounds();
        if let Some([width, height]) = self.passage {
            const FOOT_M: f64 = 0.5;
            all.half[0] = all.half[0].max(width as f64 * 0.5);
            all.half[1] = all.half[1].max((height as f64 + FOOT_M) * 0.5);
            all.center[1] = self.at[1] as f64 - FOOT_M + all.half[1];
        }
        all
    }

    fn bounds(&self) -> SolidBox {
        let [x, y, z] = self.at;
        SolidBox {
            center: [x as f64, (y + self.height * 0.5) as f64, z as f64],
            half: [
                self.width as f64 * 0.5,
                self.height as f64 * 0.5,
                self.half_depth as f64,
            ],
            yaw_deg: self.yaw as f64,
            pitch_deg: 0.,
        }
    }

    /// Metres from `p` to the leaf (0 on or in it).
    fn distance(&self, p: Pos) -> f32 {
        // Across the opening and through the leaf.
        let [across, through] = Frame::new(self.at, self.yaw).to_own(p);
        let across = across.abs() - self.width * 0.5;
        let through = through.abs() - self.half_depth;
        let up = (p[1] - self.at[1] - self.height * 0.5).abs() - self.height * 0.5;
        Vec3::new(across.max(0.), up.max(0.), through.max(0.)).length()
    }

    fn side(&self, p: Pos) -> f32 {
        Frame::new(self.at, self.yaw).to_own(p)[1]
    }
}

type Alternatives = &'static [(&'static str, &'static str)];

enum Action {
    /// A remote lever, reachable only on the inside (+Z after yaw).
    Raise(Leaf, &'static str),
    Hatch(Leaf),
    /// Permanent iron grate: admits sight, blocks crossing and reaching, never opens.
    Grate(Leaf),
    /// A consequence at another site, readable but never directly actuated.
    Evidence,
    /// Personal finds can precede their quests. A siphon remains usable after discovery.
    Find { label: &'static str, reading: Option<&'static str>, wet: bool, passage: Option<Pos> },
    /// Dedicated shared world-progress key source (never touches player inventory).
    KeySource {
        label: String,
        key_name: String,
        /// Prerequisite fixture and action offered when available, in priority order.
        /// Empty for a discovery that can always be made.
        alternatives: Alternatives,
        /// All required latches, each with a hint for the first missing one.
        requires: &'static [(&'static str, &'static str)],
        /// Mutually exclusive controls write the same record. Once recorded,
        /// no other control can change it, even on a delayed guest intent.
        record: Option<&'static str>,
        /// Visible centre when the prop stands away from the reach point.
        display: Pos,
        /// A lever pulled for the party rather than a key taken from an altar.
        lever: bool,
    },
    /// A door that opens once, in the way its [`DoorSpec`] says.
    ProgressDoor {
        leaf: Leaf,
        /// `shut` is never empty here.
        spec: DoorSpec,
        /// Pulling its source opens it: there is nothing left to do at the door.
        by_lever: bool,
        /// Opens without the key from behind (against its yaw): a sealed
        /// room never shuts in whoever stands in it.
        from_behind: bool,
    },
    Sluice {
        blocked: bool,
    },
    Pyre,
    /// Rings for a while, then anyone may strike it again.
    Gong,
    /// The palace's proving cupboard: who knocks is asked to a party.
    Cupboard,
    /// A ring of ice before a realm beyond the Veil (`host_realm.rs`).
    Ring { keyed: bool },
    Cache {
        after_drain: bool,
        /// A dungeon's own great chest: what it holds is always enchanted.
        great: bool,
        label: Cow<'static, str>,
        rewards: Vec<Thing>,
    },
    /// Whoever walks through it is heard; a hand on it cuts it (`host_secrets.rs`).
    Tripwire { label: String },
}

const WAR_GONG: &str = "grom_vash/war_gong";
/// How long the gong rings before it can be struck again, seconds.
pub(crate) const GONG_RINGS_S: f32 = 12.;

const CUPBOARD: &str = "thirteenth_hour/cupboard";
/// How long what comes of a knock at the cupboard lasts, and when in it a warm
/// bun reaches the hands of everybody this near, seconds and metres.
pub(crate) const CUPBOARD_PARTY_S: f32 = 18.;
pub(crate) const CUPBOARD_BUN_S: f32 = 5.9;
const CUPBOARD_FEEDS_M: f32 = 6.;

/// A hand works a fixture at most so far from the middle of it: the edge of a broad door leaf, the
/// rock before a false wall (m).
const FAR_HANDLE_M: f32 = 5.;

/// A click on the world names a fixture this near its handle or leaf, metres.
pub const CLICK_SLACK_M: f32 = 1.2;

/// The prompt at a shut barred return seen from the side without its lever.
pub const BARRED_OUTSIDE: &str = "Barred: opened from the other side";

/// The prompt before a ring of ice for whoever has no Loom-Key.
pub const RING_SHUT: &str = "The ring is shut. It has a keyhole of four parts";

/// Host-installed data. Clients send only the stable site/object id.
pub struct Mechanism {
    id: String,
    at: Pos,
    action: Action,
}

impl Mechanism {
    pub(crate) fn reading(id: &str, at: Pos, label: &'static str, text: &'static str) -> Self {
        Self { id: id.into(), at, action: Action::Find { label, reading: Some(text), wet: false, passage: None } }
    }
    pub(crate) fn fixture_id(&self) -> &str {
        &self.id
    }
    /// Half the leaf thickness in metres for the body, route raster and reach checks.
    pub const HALF_DEPTH: f32 = 0.1;

    /// Centred on the opening, y at floor level. Place the handle on the inside.
    pub fn barred(id: &str, at: Pos, yaw_deg: f32, width: f32, height: f32, lever: Pos) -> Self {
        Self {
            id: id.into(),
            at: lever,
            action: Action::Raise(
                Leaf {
                    at,
                    yaw: yaw_deg,
                    width,
                    half_depth: Self::HALF_DEPTH,
                    height,
                    passage: None,
                },
                "Pull lever",
            ),
        }
    }

    /// Name the inside handle of a barred return without changing its reach.
    pub fn with_hint(mut self, hint: &'static str) -> Self {
        if let Action::Raise(_, label) = &mut self.action {
            *label = hint;
        }
        self
    }

    /// The gate or door stands in a passage of this width and height, and the
    /// masonry round it fills the rest.
    pub fn across(mut self, passage: Option<[f32; 2]>) -> Self {
        if let Action::Raise(leaf, _) | Action::Grate(leaf) | Action::ProgressDoor { leaf, .. } = &mut self.action {
            leaf.passage = passage;
        }
        self
    }

    /// Permanent iron grate: no prompt, cannot open, admits sight, blocks
    /// crossing and reaching through.
    pub fn grate(id: &str, at: Pos, yaw_deg: f32, width: f32, height: f32) -> Self {
        Self {
            id: id.into(),
            at,
            action: Action::Grate(Leaf {
                at,
                yaw: yaw_deg,
                width,
                half_depth: Self::HALF_DEPTH,
                height,
                passage: None,
            }),
        }
    }

    /// Dedicated delve progression key source. Records its stable fixture ID
    /// in `opened_fixtures` once and notifies the party; never touches player bags.
    pub fn key_source(
        id: &str,
        at: Pos,
        label: impl Into<String>,
        key_name: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            at,
            action: Action::KeySource {
                label: label.into(),
                key_name: key_name.into(),
                alternatives: &[],
                requires: &[],
                record: None,
                display: at,
                lever: false,
            },
        }
    }

    pub(super) fn ring(id: &str, at: Pos, keyed: bool) -> Self {
        Self { id: id.into(), at, action: Action::Ring { keyed } }
    }

    fn evidence(id: &str, at: Pos) -> Self {
        Self { id: id.into(), at, action: Action::Evidence }
    }

    fn records(mut self, evidence: &'static str, needed: &'static [(&'static str, &'static str)]) -> Self {
        if let Action::KeySource { record, requires, .. } = &mut self.action {
            *record = Some(evidence);
            *requires = needed;
        }
        self
    }

    /// Picking the prop still checks reach and sight at the approach.
    fn displayed_at(mut self, centre: Vec3) -> Self {
        if let Action::KeySource { display, .. } = &mut self.action {
            *display = centre.to_array();
        }
        self
    }

    /// Each prerequisite unlocks a different action at the same shared object.
    fn after_any(mut self, paths: Alternatives) -> Self {
        if let Action::KeySource { alternatives, .. } = &mut self.action {
            *alternatives = paths;
        }
        self
    }

    /// Make a key source a lever on the wall: the party is told it was pulled,
    /// not found.
    pub fn pulled(mut self) -> Self {
        if let Action::KeySource { lever, .. } = &mut self.action {
            *lever = true;
        }
        self
    }

    /// A progress door worked by the lever `lever_name`: its words name the
    /// lever instead of a key, and pulling it opens the door.
    pub fn opened_by_lever(mut self, lever_name: &str) -> Self {
        if let Action::ProgressDoor { spec, by_lever, .. } = &mut self.action {
            spec.shut = format!("Opened by the {lever_name}");
            *by_lever = true;
        }
        self
    }

    /// A progress door that opens without its key from behind (the side its
    /// yaw faces away from): whoever is inside the room it seals (put there
    /// by the Gate, a save from another world, a portal) can always leave.
    pub fn opens_from_behind(mut self) -> Self {
        if let Action::ProgressDoor { from_behind, .. } = &mut self.action {
            *from_behind = true;
        }
        self
    }

    /// The door `spec`: blocks sight and crossing while closed, then stays open.
    pub fn door(id: &str, at: Pos, yaw_deg: f32, [width, height]: [f32; 2], spec: &DoorSpec, by_lever: bool) -> Self {
        let mut spec = spec.clone();
        if let (DoorOpens::Key { name, .. }, true) = (&spec.opens, spec.shut.is_empty()) {
            spec.shut = if by_lever { format!("Opened by the {name}") } else { format!("Requires {name}") };
        }
        Self {
            id: id.into(),
            at: spec.handle.as_ref().map_or(at, |h| h.at),
            action: Action::ProgressDoor {
                leaf: Leaf {
                    at,
                    yaw: yaw_deg,
                    width,
                    half_depth: Self::HALF_DEPTH,
                    height,
                    passage: None,
                },
                spec,
                by_lever,
                from_behind: false,
            },
        }
    }

    /// A door that a nearby player unlocks once `key_source_id` is recorded
    /// in `opened_fixtures`.
    pub fn progress_door(
        id: &str,
        at: Pos,
        yaw_deg: f32,
        width: f32,
        height: f32,
        key_source_id: &str,
        key_name: &str,
    ) -> Self {
        let spec = DoorSpec::keyed(key_source_id.into(), key_name.into());
        Self::door(id, at, yaw_deg, [width, height], &spec, false)
    }

    pub fn chest(id: &str, at: Pos, reward: Thing) -> Self {
        Self {
            id: id.into(),
            at,
            action: Action::Cache {
                after_drain: false,
                great: false,
                label: "Open chest".into(),
                rewards: vec![reward],
            },
        }
    }

    /// A find of its own for whoever does what `label` says: one piece of loot, rolled when it is
    /// installed (`cache::prepare_rewards`), the same on every seat.
    pub fn treasure(id: &str, at: Pos, label: impl Into<std::borrow::Cow<'static, str>>) -> Self {
        Self::find(id, at, label, vec![])
    }

    /// The great chest of a dungeon: like [`Mechanism::treasure`], and always enchanted.
    pub fn great_treasure(id: &str, at: Pos, label: impl Into<std::borrow::Cow<'static, str>>) -> Self {
        let mut m = Self::treasure(id, at, label);
        if let Action::Cache { great, .. } = &mut m.action {
            *great = true;
        }
        m
    }

    /// What a world event leaves (a fallen star's shell, a chest on the
    /// sea's bed), for whoever does what `label` says.
    /// The proving cupboard of the Thirteenth Hour, `at` where one knocks.
    pub(crate) fn cupboard(at: Pos) -> Self {
        Self { id: CUPBOARD.into(), at, action: Action::Cupboard }
    }

    pub(crate) fn find(id: &str, at: Pos, label: impl Into<std::borrow::Cow<'static, str>>, rewards: Vec<Thing>) -> Self {
        Self {
            id: id.into(),
            at,
            action: Action::Cache {
                after_drain: false,
                great: false,
                label: label.into(),
                rewards,
            },
        }
    }

    fn leaf(&self) -> Option<&Leaf> {
        match &self.action {
            Action::Raise(l, _)
            | Action::Hatch(l)
            | Action::Grate(l)
            | Action::ProgressDoor { leaf: l, .. } => Some(l),
            Action::KeySource { .. }
            | Action::Evidence
            | Action::Find { .. }
            | Action::Cache { .. }
            | Action::Tripwire { .. }
            | Action::Sluice { .. }
            | Action::Pyre
            | Action::Ring { .. }
            | Action::Cupboard
            | Action::Gong => None,
        }
    }

    /// The fixture a door waits for.
    fn waits_for(&self) -> Option<&String> {
        match &self.action {
            Action::ProgressDoor { spec: DoorSpec { opens: DoorOpens::Key { source, .. }, .. }, .. } => Some(source),
            _ => None,
        }
    }

    fn waits_for_a_boss(&self) -> bool {
        matches!(&self.action, Action::ProgressDoor { spec, .. } if spec.opens == DoorOpens::Boss)
    }

    fn valid(&self) -> bool {
        !self.id.trim().is_empty()
            && self.at.into_iter().all(f32::is_finite)
            && self.leaf().is_none_or(|l| {
                l.at.into_iter().all(f32::is_finite)
                    && l.yaw.is_finite()
                    && (0.25..=64.).contains(&l.width)
                    && l.half_depth.is_finite() && l.half_depth > 0.
                    && if matches!(self.action, Action::Hatch(_)) {
                        l.height == 2. * ladder::LID_HALF
                    } else {
                        (0.25..=64.).contains(&l.height)
                    }
            })
            && match &self.action {
                Action::Raise(l, hint) => {
                    !hint.trim().is_empty() && l.side(self.at) > Self::HALF_DEPTH
                }
                Action::Grate(_) | Action::Hatch(_) | Action::Evidence | Action::Find { .. } => true,
                Action::KeySource {
                    label, key_name, display, ..
                } => {
                    !label.trim().is_empty() && !key_name.trim().is_empty()
                        && Vec3::from_array(*display).is_finite()
                }
                Action::ProgressDoor { spec, .. } => {
                    let source = !matches!(&spec.opens, DoorOpens::Key { source, .. } if source.trim().is_empty());
                    let free = matches!(spec.opens, DoorOpens::Hand { from: None, .. } | DoorOpens::Mimic { from: None });
                    source && !spec.open.trim().is_empty() && (free || !spec.shut.trim().is_empty())
                }
                Action::Tripwire { label } => !label.trim().is_empty(),
                Action::Cache { .. } | Action::Sluice { .. } | Action::Pyre | Action::Ring { .. } | Action::Gong | Action::Cupboard => true,
            }
    }

    /// Metres from a click on the world at `point` to this fixture: to its
    /// handle (a lever, a pyre, a cache), or to the leaf of a door.
    fn click_distance(&self, point: Pos, feet: Pos) -> f32 {
        let handle = Vec3::from_array(self.handle(feet)).distance(Vec3::from_array(point));
        match &self.action {
            Action::Hatch(l) | Action::ProgressDoor { leaf: l, .. } => handle.min(l.distance(point)),
            Action::KeySource { display, .. } => {
                handle.min(Vec3::from_array(*display).distance(Vec3::from_array(point)))
            }
            _ => handle,
        }
    }

    fn handle(&self, feet: Pos) -> Pos {
        match &self.action {
            Action::ProgressDoor { leaf: l, spec, .. } if spec.handle.is_none() => {
                // Reach the handle on this side of the solid door, never its centre.
                let d = (Self::HALF_DEPTH + 0.05).copysign(l.side(feet));
                flat::ahead(l.at, l.yaw, d)
            }
            _ => self.at,
        }
    }
}

/// A cheap snapshot for the fight. Hosts and guest mirrors never share mutable latches.
#[derive(Clone)]
pub(super) struct Interior {
    base: Arc<dyn Space>,
    rooms: Vec<BuiltCover>,
    opaque: Arc<TownCover>,
}

impl Space for Interior {
    fn passages(&self) -> solvane_rules::passage::Passages {
        self.base.passages()
    }
    fn ground_y(&self, p: Pos) -> f32 {
        self.base.ground_y(p)
    }
    fn depths(&self, p: Pos, tall: f32) -> solvane_rules::fight::Depths {
        self.base.depths(p, tall)
    }
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        self.base.distance(a, b)
    }
    fn in_lava(&self, feet: Pos) -> bool {
        self.base.in_lava(feet)
    }
    fn sees(&self, a: Pos, b: Pos) -> bool {
        !cover_hides(a, b, |p, q| {
            self.opaque.blocks(p, q) || self.rooms.iter().any(|room| room.blocks(p, q))
        }) && self.base.sees(a, b)
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Pyre {
    radius_m: f32,
    height_m: f32,
    duration_s: f32,
    warning_s: f32,
    damage_per_tick: f32,
}

static PYRE: std::sync::LazyLock<Pyre> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/pyre.json")).expect("pyre.json")
});

impl Pyre {
    fn ticks(&self) -> u64 {
        (self.duration_s * super::TICK_HZ).round() as u64
    }

    fn remaining(deadline: u64, tick: u64) -> f32 {
        deadline.saturating_sub(tick) as f32 / super::TICK_HZ
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Mist {
    keeper: String,
    radius_m: f32,
    height_m: f32,
    cycle_s: f32,
    warning_s: f32,
    warning_margin_m: f32,
    damage_per_tick: f32,
}

static MIST: std::sync::LazyLock<Mist> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/veyn_mist.json")).expect("veyn_mist.json")
});

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Votive {
    matron: String,
    attendants: [String; 2],
    radius_m: f32,
    lit_s: f32,
    warning_s: f32,
}

static VOTIVE: std::sync::LazyLock<Votive> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/veyn_votive.json")).expect("veyn_votive.json")
});

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Prayer {
    keeper: String,
    inner_cm: u16,
    outer_m: f32,
    height_m: f32,
    cycle_s: f32,
    warning_s: f32,
    flare_s: f32,
    damage_per_tick: f32,
}
static PRAYER: std::sync::LazyLock<Prayer> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/veyn_prayer.json")).expect("veyn_prayer.json")
});

struct Keepers {
    mist: Option<solvane_rules::UnitId>,
    prayer: Option<solvane_rules::UnitId>,
    /// Whoever is the doing of a lurker (`host_lurker.rs`), if it is out in the water.
    lurkers: Vec<String>,
}

#[derive(Clone, Copy)]
struct HazardSource {
    owner: Option<solvane_rules::UnitId>,
    cause: &'static str,
}

impl Keepers {
    /// Resolve ownership and the log name together. An absent keeper
    /// silences its field instead of turning it into an unowned hazard.
    /// `sweeper`: who flies over a spot of kind `Swoop`, if it is free to.
    fn source(&self, zone: &HazardZone, sweeper: Option<solvane_rules::UnitId>) -> Option<HazardSource> {
        let (owner, cause) = match zone.kind {
            HazardKind::ThermalFissure => (None, "thermal_fissure"),
            HazardKind::Steam => (None, "steam"),
            HazardKind::Gas => (None, "foul_gas"),
            HazardKind::Dust => (None, "dust_in_the_eyes"),
            HazardKind::Gust => (None, "gust"),
            HazardKind::Current => (None, "current"),
            HazardKind::Censer => (None, "blight_censer"),
            // (Nobody's blow, so that no pet runs off after a beast in the air.)
            HazardKind::Swoop => sweeper.map(|_| (None, "swoop"))?,
            HazardKind::Mire => (None, "deep_mud"),
            HazardKind::Orbit { .. } => (None, "circling_stone"),
            // Its bite counts as the water's: whoever it caught is not in a fight with it yet.
            HazardKind::Lurker => {
                let keeper = zone.keeper.as_deref()?;
                self.lurkers.iter().find(|creature| *creature == keeper)?;
                (None, "lurker")
            }
            HazardKind::PyreAsh => (None, "choking_ash"),
            HazardKind::BlightMist => (Some(self.mist?), "glasshouse_mist"),
            HazardKind::FalseSanctuary { .. } => (Some(self.prayer?), "false_sanctuary"),
        };
        Some(HazardSource { owner, cause })
    }
}

const PLAGUE: &str = "matron_plague";

/// Damage interval (seconds) while standing inside an active hazard.
const HAZARD_DAMAGE_TICK_S: f32 = 0.5;
/// Extra radius beyond a hazard within which nearby players receive
/// the pre-flare warning cue.
const HAZARD_WARN_MARGIN_M: f32 = 14.0;
/// Steam and dust are told only to whoever stands there or nearly: everybody hears them,
/// and there are several of them in one place.
const STEAM_WARN_MARGIN_M: f32 = 1.5;
/// A sweep is told to whoever is about to walk into it as well.
const SWOOP_WARN_MARGIN_M: f32 = 5.;

/// Who besides the players stands in a blast that knows no sides: their pets, and
/// enemies in a fight, with the harm for each. One who does not fight knows the
/// beat and keeps off, so that no place empties itself while nobody is there.
fn caught_fighting(
    fight: &solvane_rules::Fight,
    live: &[(PlayerId, solvane_rules::UnitId, Pos)],
    mobs: impl Iterator<Item = solvane_rules::UnitId>,
    zone: &HazardZone,
    [friend, foe]: [f32; 2],
) -> Vec<(solvane_rules::UnitId, f32)> {
    let pets: Vec<_> = live.iter().filter_map(|&(_, unit, _)| fight.pet_of(unit)).collect();
    let inside = |id: &solvane_rules::UnitId| {
        let u = fight.unit(*id);
        u.alive() && u.engaged() && zone.contains(u.pos())
    };
    let foes = mobs.filter(|id| !pets.contains(id)).filter(inside).map(|id| (id, foe)).collect::<Vec<_>>();
    let mut caught: Vec<_> = pets.iter().copied().filter(inside).map(|id| (id, friend)).collect();
    caught.extend(foes);
    caught
}

/// Mutate only via Host::register_hazards and Host::hazard_tick.
struct InstalledHazard {
    spec: HazardZone,
    last_warn_cycle: Option<u64>,
    damage_accum_s: f32,
    /// Whom a circling stone struck a moment ago, and when.
    struck: Vec<(solvane_rules::UnitId, f32)>,
}

impl InstalledHazard {
    /// A fire's deadline identifies this lighting, just as a period identifies
    /// one fissure flare. Both hits and presentation use this phase.
    fn phase(
        &self,
        mut now: f32,
        tick: u64,
        fires: &BTreeMap<String, u64>,
        source: Option<HazardSource>,
    ) -> (HazardPhase, u64) {
        if source.is_none() {
            return (HazardPhase::Dormant, 0);
        }
        let z = &self.spec;
        if z.kind == HazardKind::PyreAsh {
            let end = fires.get(&z.id).copied().unwrap_or_default();
            let left = Pyre::remaining(end, tick);
            if left > PYRE.warning_s {
                return (HazardPhase::Dormant, end);
            }
            if left > 0.0 {
                return (HazardPhase::Warning(1.0 - left / PYRE.warning_s), end);
            }
        }
        // Shift the warning serial with the flare itself. No per-client clocks.
        let first = match z.kind {
            HazardKind::BlightMist => z.id == Host::GLASSHOUSE_BEDS[0],
            HazardKind::FalseSanctuary { inner_cm } => inner_cm == 0,
            _ => false,
        };
        if first {
            now += z.period_s * 0.5;
        }
        (z.phase_at(now), (now / z.period_s).floor().max(0.0) as u64)
    }
}

struct HazardSite {
    site: String,
    center: Pos,
    radius_m: f32,
    zones: Vec<InstalledHazard>,
}

/// A transient request for a streamed door. Never a fixture unlock or a save entry.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct DoorSignal {
    who: PlayerId,
    at: Pos,
    from: Pos,
    until: u64,
}

/// Mutate only via Host::interact and the Host restore, sync and clock methods.
pub(super) struct Mechanisms {
    /// Mutate only via Host::open_door and Host::sync_doors, in arrival order.
    doors: Vec<DoorSignal>,
    /// Mutate only via Host::install_town_entries.
    town_entries: Vec<TownEntry>,
    by_id: BTreeMap<String, Mechanism>,
    boss_keys: BTreeMap<String, (String, String)>,
    // Camp-specific keys never drop from unrelated creatures of the same kind.
    camp_keys: BTreeMap<&'static str, (String, String)>,
    handles: cache::HandleIndex,
    opened: Vec<String>,
    /// How the doors stand that somebody shut again. Mutate only in `host_door_stands.rs`.
    stands: BTreeMap<String, solvane_rules::save::DoorStand>,
    /// How often one of them moved.
    turns: usize,
    /// The tick from which a bar can be struck again.
    bar_struck: BTreeMap<String, u64>,
    /// Who of those who live here is at which door. Mutate only in `host_door_users.rs`.
    hands: door_users::Hands,
    /// What the dungeons hide. Mutate only in `host_secrets.rs`.
    hidden: secrets::Hidden,
    sluice: Cycle,
    /// Mutate only via Host::interact, restore_pyres and sync_pyres.
    pyre_deadlines: BTreeMap<String, u64>,
    space: Interior,
    /// Every shut gate, door and grate with the masonry round it. Reaching and
    /// walking through is forbidden even where sight is clear (`host_shut.rs`).
    closed: Arc<TownCover>,
    /// Timed delve hazards grouped by site bounding sphere (skipped entirely
    /// when no live player is within site radius).
    hazard_sites: Vec<HazardSite>,
    hazard_ticks: u64,
    /// Mutate only via Host::install_votives.
    votives: Option<[Pos; 2]>,
    /// Mutate only via Host::bind_fixture_actor and Host::unbind_fixture_actor.
    votive_actors: [Option<solvane_rules::UnitId>; 3],
    /// Mutate only via Host::bind_fixture_actor and Host::unbind_fixture_actor.
    mist_keeper: Option<solvane_rules::UnitId>,
    /// Mutate only via Host::bind_fixture_actor and Host::unbind_fixture_actor.
    lurkers: BTreeMap<String, solvane_rules::UnitId>,
    /// Mutate only via Host::bind_fixture_actor and Host::unbind_fixture_actor.
    abbot: Option<solvane_rules::UnitId>,
}

impl Mechanisms {
    pub(super) fn new(base: impl Space + 'static) -> Self {
        Self {
            doors: vec![],
            town_entries: vec![],
            by_id: BTreeMap::new(),
            boss_keys: BTreeMap::new(),
            camp_keys: BTreeMap::new(),
            handles: cache::HandleIndex::default(),
            opened: vec![],
            stands: BTreeMap::new(),
            turns: 0,
            bar_struck: BTreeMap::new(),
            hands: Default::default(),
            hidden: Default::default(),
            sluice: Cycle::default(),
            pyre_deadlines: BTreeMap::new(),
            closed: Arc::default(),
            space: Interior {
                base: Arc::new(base),
                rooms: vec![],
                opaque: Arc::default(),
            },
            hazard_sites: vec![],
            hazard_ticks: 0,
            mist_keeper: None,
            lurkers: BTreeMap::new(),
            abbot: None,
            votives: None,
            votive_actors: [None; 3],
        }
    }

    pub(super) fn shut(&self) -> &TownCover {
        &self.closed
    }

    pub(super) fn space(&self) -> Interior {
        self.space.clone()
    }
}

impl Host {
    // Initial spawn, lazy materialization and guest mirrors all use this binding.
    // No world scan when a bed changes phase or an attendant falls.
    pub(super) fn bind_fixture_actor(&mut self, creature: &str, unit: solvane_rules::UnitId) {
        if creature == MIST.keeper {
            self.mechanisms.mist_keeper = Some(unit);
        } else if creature == PRAYER.keeper {
            self.mechanisms.abbot = Some(unit);
        } else if creature == VOTIVE.matron {
            self.mechanisms.votive_actors[0] = Some(unit);
        } else if let Some(i) = VOTIVE.attendants.iter().position(|id| id == creature) {
            self.mechanisms.votive_actors[1 + i] = Some(unit);
        }
        let zones = self.mechanisms.hazard_sites.iter().flat_map(|s| &s.zones);
        if zones.into_iter().any(|z| z.spec.keeper.as_deref() == Some(creature)) {
            self.mechanisms.lurkers.insert(creature.into(), unit);
        }
    }

    /// Releases any fixture actor binding held by `unit` before its slot is
    /// parked or recycled into a different creature.
    pub(super) fn unbind_fixture_actor(&mut self, unit: solvane_rules::UnitId) {
        if self.mechanisms.mist_keeper == Some(unit) {
            self.mechanisms.mist_keeper = None;
        }
        if self.mechanisms.abbot == Some(unit) {
            self.mechanisms.abbot = None;
        }
        self.mechanisms.lurkers.retain(|_, u| *u != unit);
        for slot in &mut self.mechanisms.votive_actors {
            if *slot == Some(unit) {
                *slot = None;
            }
        }
    }

    pub fn install_votives(&mut self, centers: [Pos; 2]) -> Result<(), String> {
        let v = &*VOTIVE;
        if self.mechanisms.votives.is_some()
            || !centers.into_iter().flatten().all(f32::is_finite)
            || v.radius_m <= 0.
            || flat::dist(centers[0], centers[1]) <= v.radius_m
            || v.warning_s <= 0.
            || v.warning_s >= v.lit_s
            || v.attendants[0] == v.attendants[1]
            || v.attendants
                .iter()
                .any(|id| self.rules.creature(id).is_err())
            || self.rules.boss(&v.matron).is_err()
        {
            return Err("invalid or duplicate votive stands".into());
        }
        self.mechanisms.votives = Some(centers);
        Ok(())
    }

    pub fn votive_radius() -> f32 {
        VOTIVE.radius_m
    }

    /// The flickering lamp still cures until the other catches. If either
    /// attendant or the Matron falls, both stay lit until all three return.
    /// The host and every mirror already share the tick and those lives.
    pub fn votive_phases(&self) -> [HazardPhase; 2] {
        let lit = HazardPhase::Active(1.);
        if self.mechanisms.votives.is_none() {
            return [HazardPhase::Dormant; 2];
        }
        if !self
            .mechanisms
            .votive_actors
            .iter()
            .all(|actor| actor.is_some_and(|id| self.fight.unit(id).alive()))
        {
            return [lit; 2];
        }
        let v = &*VOTIVE;
        let elapsed = self.time_s().rem_euclid(2. * v.lit_s);
        let side = usize::from(elapsed >= v.lit_s);
        let left = (side + 1) as f32 * v.lit_s - elapsed;
        let mut phases = [HazardPhase::Dormant; 2];
        phases[side] = if left <= v.warning_s {
            HazardPhase::Warning(1. - left / v.warning_s)
        } else {
            lit
        };
        phases
    }

    fn tend_votives(&mut self, live: &[(PlayerId, solvane_rules::UnitId, Pos)]) {
        let Some(stands) = self.mechanisms.votives else {
            return;
        };
        let radius = Self::votive_radius();
        for &(_, unit, feet) in live {
            for (i, at) in stands.into_iter().enumerate() {
                // In the rest of the world stop at two cheap bounds checks.
                if (feet[0] - at[0]).abs() <= radius
                    && (feet[2] - at[2]).abs() <= radius
                    && self.fight.status_remaining(unit, PLAGUE).is_some()
                    && interaction_distance(feet, at) <= radius
                    && self.votive_phases()[i] != HazardPhase::Dormant
                    && self.fixture_clear(feet, at)
                {
                    self.fight.end_tagged(unit, &[PLAGUE]);
                    break;
                }
            }
        }
    }

    pub fn install_built_cover(&mut self, cover: BuiltCover) {
        self.mechanisms.space.rooms.push(cover);
        self.refresh_mechanisms();
    }

    /// Install a site-scoped group of timed delve hazards. Sites with no live
    /// player inside `(center, radius_m)` perform zero hazard ticks.
    pub fn install_hazard_site(
        &mut self,
        site: impl Into<String>,
        center: Pos,
        radius_m: f32,
        zones: Vec<HazardZone>,
    ) -> Result<(), String> {
        if zones.iter().any(|z| !z.kind.is_vent()) {
            return Err("a controlled hazard needs its own installer".into());
        }
        self.register_hazards(site.into(), center, radius_m, zones, None)
    }

    fn register_hazards(
        &mut self,
        site: String,
        center: Pos,
        radius_m: f32,
        zones: Vec<HazardZone>,
        taper: Option<Pos>,
    ) -> Result<(), String> {
        if site.trim().is_empty() || !radius_m.is_finite() || radius_m <= 0.0 {
            return Err(format!("invalid hazard site {site:?}"));
        }
        if self.mechanisms.hazard_sites.iter().any(|s| s.site == site) {
            return Err(format!("duplicate hazard site {site}"));
        }
        for z in &zones {
            if z.id.trim().is_empty()
                || (z.kind == HazardKind::PyreAsh) != taper.is_some()
                || self.hazard_phase(&z.id).is_some()
                || !z.period_s.is_finite()
                || z.period_s <= 0.0
                || z.radius_m <= 0.0
                || z.damage_per_tick < 0.0
            {
                return Err(format!("invalid hazard zone {}", z.id));
            }
        }
        if let Some(at) = taper {
            self.install_mechanism(Mechanism {
                id: site.clone(),
                at,
                action: Action::Pyre,
            })?;
        }
        self.mechanisms.hazard_sites.push(HazardSite {
            site,
            center,
            radius_m,
            zones: zones
                .into_iter()
                .map(|spec| InstalledHazard {
                    spec,
                    last_warn_cycle: None,
                    damage_accum_s: HAZARD_DAMAGE_TICK_S,
                    struck: vec![],
                })
                .collect(),
        });
        // Whoever stands there already as the doing of one of them.
        let here: Vec<_> = self.mobs.iter().map(|(unit, m)| (*unit, m.creature.clone())).collect();
        for (unit, creature) in here {
            self.bind_fixture_actor(&creature, unit);
        }
        Ok(())
    }

    /// West then east in the local road frame.
    pub const GLASSHOUSE_BEDS: [&str; 2] = ["saint_veyn/west_bed", "saint_veyn/east_bed"];

    pub fn mist_radius() -> f32 {
        MIST.radius_m
    }

    fn keepers(&self) -> Keepers {
        let alive = |&id: &solvane_rules::UnitId| self.fight.unit(id).alive();
        Keepers {
            mist: self.mechanisms.mist_keeper.filter(alive),
            prayer: self.mechanisms.abbot.filter(alive),
            lurkers: (self.mechanisms.lurkers.iter())
                .filter(|(_, u)| self.out_swimming(**u))
                .map(|(creature, _)| creature.clone())
                .collect(),
        }
    }

    /// The split sun and its surrounding aisle share one clock and one edge.
    pub const PRAYER_RINGS: [&str; 2] = ["saint_veyn/sanctuary", "saint_veyn/aisle"];

    pub(crate) fn prayer_radii() -> [f32; 2] {
        [PRAYER.inner_cm as f32 / 100., PRAYER.outer_m]
    }

    pub fn install_prayer(&mut self, center: Pos) -> Result<(), String> {
        let p = &*PRAYER;
        let radii = Self::prayer_radii();
        if !center.into_iter().all(f32::is_finite)
            || radii[0] <= 0.
            || radii[0] >= radii[1]
            || p.height_m <= 0.
            || p.warning_s <= 0.
            || p.flare_s <= 0.
            || p.warning_s + p.flare_s > 0.5 * p.cycle_s
            || self.rules.boss(&p.keeper).is_err()
        {
            return Err("invalid sanctuary".into());
        }
        let site = "saint_veyn/reliquary";
        let zones = Self::PRAYER_RINGS
            .into_iter()
            .enumerate()
            .map(|(i, id)| {
                let mut escape_at = center;
                if i == 0 {
                    escape_at[0] += 0.5 * (radii[0] + radii[1]);
                }
                HazardZone {
                    id: id.into(),
                    site: site.into(),
                    room: 0,
                    kind: HazardKind::FalseSanctuary {
                        inner_cm: if i == 0 { 0 } else { p.inner_cm },
                    },
                    center,
                    radius_m: radii[i],
                    height_m: p.height_m,
                    period_s: p.cycle_s,
                    warn_frac: p.warning_s / p.cycle_s,
                    active_frac: p.flare_s / p.cycle_s,
                    damage_per_tick: p.damage_per_tick,
                    foes_per_tick: None, push: None, flies: None,
                    escape_at,
                    swims: vec![],
                    keeper: None,
                }
            })
            .collect();
        self.register_hazards(site.into(), center, radii[1] + p.height_m, zones, None)
    }

    /// The warning and release together occupy half a cycle. One player
    /// can always cross to the other bed before any damage lands.
    pub fn install_glasshouse(&mut self, beds: [Pos; 2]) -> Result<(), String> {
        let p = &*MIST;
        let span = flat::dist(beds[0], beds[1]);
        if !beds.into_iter().flatten().all(f32::is_finite)
            || span <= p.radius_m
            || p.height_m <= 0.0
            || p.warning_s <= 0.0
            || p.warning_s >= p.cycle_s * 0.5
            || p.warning_margin_m < 0.0
            || self.rules.boss(&p.keeper).is_err()
        {
            return Err("invalid glasshouse mist".into());
        }
        let site = "saint_veyn/glasshouse";
        let warn_frac = p.warning_s / p.cycle_s;
        let zones = Self::GLASSHOUSE_BEDS
            .into_iter()
            .enumerate()
            .map(|(i, id)| HazardZone {
                id: id.into(),
                site: site.into(),
                room: 0,
                kind: HazardKind::BlightMist,
                center: beds[i],
                radius_m: p.radius_m,
                height_m: p.height_m,
                period_s: p.cycle_s,
                warn_frac,
                active_frac: 0.5 - warn_frac,
                damage_per_tick: p.damage_per_tick,
                foes_per_tick: None, push: None, flies: None,
                escape_at: beds[1 - i],
                swims: vec![],
                keeper: None,
            })
            .collect();
        let center = std::array::from_fn(|i| (beds[0][i] + beds[1][i]) * 0.5);
        self.register_hazards(
            site.into(),
            center,
            span * 0.5 + p.radius_m + p.warning_margin_m,
            zones,
            None,
        )
    }

    /// The taper is the only interaction point. The distant ash circle never
    /// acts as a second handle, even while the player stands inside it.
    pub fn install_pyre(&mut self, id: &str, taper: Pos, center: Pos) -> Result<(), String> {
        let p = &*PYRE;
        if !center.into_iter().all(f32::is_finite)
            || p.ticks() == 0
            || p.warning_s <= 0.0
            || p.warning_s >= p.duration_s
            || p.height_m <= 0.0
        {
            return Err(format!("invalid pyre {id}"));
        }
        let zone = HazardZone {
            id: id.into(),
            site: id.into(),
            room: 0,
            kind: HazardKind::PyreAsh,
            center,
            radius_m: p.radius_m,
            height_m: p.height_m,
            period_s: p.duration_s,
            warn_frac: p.warning_s / p.duration_s,
            active_frac: 0.0,
            damage_per_tick: p.damage_per_tick,
            foes_per_tick: None, push: None, flies: None,
            escape_at: taper,
            swims: vec![],
            keeper: None,
        };
        self.register_hazards(
            id.into(),
            center,
            p.radius_m + HAZARD_WARN_MARGIN_M,
            vec![zone],
            Some(taper),
        )
    }

    fn pyre(&self, id: &str) -> Option<&'static Pyre> {
        matches!(self.mechanisms.by_id.get(id)?.action, Action::Pyre).then_some(&*PYRE)
    }

    pub fn pyre_duration(&self, id: &str) -> f32 {
        self.pyre(id).map_or(0.0, |p| p.duration_s)
    }

    pub fn pyre_warning(&self, id: &str) -> f32 {
        self.pyre(id).map_or(0.0, |p| p.warning_s)
    }

    pub(crate) fn ash_radius() -> f32 {
        PYRE.radius_m
    }

    pub fn pyre_radius(&self, id: &str) -> f32 {
        self.pyre(id).map_or(0.0, |p| p.radius_m)
    }

    pub fn pyre_remaining(&self, id: &str) -> f32 {
        self.pyre_deadlines()
            .get(id)
            .map_or(0.0, |&end| Pyre::remaining(end, self.tick))
    }

    /// The war gong of Grom-Vash. Its deadline travels with the pyres', so a
    /// guest hears it too.
    pub fn install_war_gong(&mut self, at: Pos) -> Result<(), String> {
        self.install_mechanism(Mechanism { id: WAR_GONG.into(), at, action: Action::Gong })
    }

    /// Seconds since the war gong was struck, while it rings.
    pub fn gong_rings(&self) -> Option<f32> {
        self.since_begun(WAR_GONG, GONG_RINGS_S)
    }

    /// Seconds since somebody knocked at the palace's cupboard, while the
    /// party in it lasts, and a number that says which of their dances it is.
    pub fn cupboard_party(&self) -> Option<(f32, u32)> {
        let since = self.since_begun(CUPBOARD, CUPBOARD_PARTY_S)?;
        let end = self.mechanisms.pyre_deadlines.get(CUPBOARD)?;
        Some((since, (end / super::TICK_HZ as u64 % 3) as u32))
    }

    /// The bun is caught: whoever stands near has eaten as well as at an inn.
    pub(super) fn cupboard_tick(&mut self) {
        let left = ((CUPBOARD_PARTY_S - CUPBOARD_BUN_S) * super::TICK_HZ) as u64;
        if self.mechanisms.pyre_deadlines.get(CUPBOARD) != Some(&(self.tick + left)) {
            return;
        }
        let Some(at) = self.mechanisms.by_id.get(CUPBOARD).map(|m| m.at) else { return };
        let near = |p: &super::Avatar| interaction_distance(p.feet, at) < CUPBOARD_FEEDS_M;
        let fed: Vec<_> = self.players.iter().filter(|(_, p)| near(p)).map(|(who, p)| (*who, p.unit)).collect();
        let meal = self.rules.services.meal.status.clone();
        for (who, unit) in fed {
            if self.fight.unit(unit).alive() {
                self.fight.give_status(unit, &meal);
                self.emit(Event::WarmBun { who });
            }
        }
    }

    /// Something the whole party sees begins and lasts `lasts_s` seconds.
    pub(super) fn begin(&mut self, id: &str, lasts_s: f32) {
        let end = self.tick.saturating_add((lasts_s * super::TICK_HZ) as u64);
        self.mechanisms.pyre_deadlines.insert(id.into(), end);
    }

    /// Seconds since it [began](Host::begin), while it lasts.
    pub(super) fn since_begun(&self, id: &str, lasts_s: f32) -> Option<f32> {
        let left = self.pyre_remaining(id);
        (left > 0.).then(|| (lasts_s - left).max(0.))
    }

    pub(super) fn pyre_deadlines(&self) -> &BTreeMap<String, u64> {
        &self.mechanisms.pyre_deadlines
    }

    pub(super) fn sync_pyres(&mut self, ends: &BTreeMap<String, u64>) {
        if self.mirror {
            for (id, &end) in ends {
                let prior = self
                    .mechanisms
                    .pyre_deadlines
                    .entry(id.clone())
                    .or_default();
                *prior = (*prior).max(end);
            }
        }
    }

    pub(super) fn saved_pyres(&self) -> BTreeMap<String, u64> {
        self.pyre_deadlines()
            .iter()
            .filter(|&(_, &end)| end > self.tick)
            .map(|(id, &end)| (id.clone(), end - self.tick))
            .collect()
    }

    /// The world can be restored before its fixtures are installed.
    pub(super) fn restore_pyres(&mut self, ticks: &BTreeMap<String, u64>) {
        self.mechanisms.pyre_deadlines = ticks
            .iter()
            .map(|(id, &left)| (id.clone(), self.tick.saturating_add(left.min(PYRE.ticks()))))
            .collect();
    }

    /// Deterministic phase of an installed hazard driven by the single
    /// authoritative `host.time_s()` clock (identical on host, clients, and
    /// late joiners synced via `WorldSnap`/`NetTick`).
    pub fn hazard_phase(&self, id: &str) -> Option<HazardPhase> {
        let now = self.time_s();
        self.mechanisms
            .hazard_sites
            .iter()
            .flat_map(|s| s.zones.iter())
            .find(|z| z.spec.id == id)
            .map(|z| {
                let source = self.keepers().source(&z.spec, z.spec.flies.as_ref().and_then(|f| self.sweeper(f)));
                z.phase(now, self.tick, self.pyre_deadlines(), source).0
            })
    }

    /// The lurker that is the doing of `unit`, one of the `creature`s.
    pub(super) fn lurker_kept_by(&self, unit: solvane_rules::UnitId, creature: &str) -> Option<&HazardZone> {
        (self.mechanisms.lurkers.get(creature) == Some(&unit)).then_some(())?;
        let mut zones = self.mechanisms.hazard_sites.iter().flat_map(|s| &s.zones).map(|z| &z.spec);
        zones.find(|z| z.keeper.as_deref() == Some(creature))
    }

    /// The spots that somebody sweeps over, each with who it is.
    pub(super) fn swept_spots(&self) -> impl Iterator<Item = (&HazardZone, &solvane_areas::dungeon::Flies)> {
        let zones = self.mechanisms.hazard_sites.iter().flat_map(|s| &s.zones).map(|z| &z.spec);
        zones.filter_map(|z| Some((z, z.flies.as_ref()?)))
    }

    /// What kind of hazard `id` is, if one is installed under that name.
    pub fn hazard_kind(&self, id: &str) -> Option<HazardKind> {
        let zones = self.mechanisms.hazard_sites.iter().flat_map(|s| &s.zones);
        zones.map(|z| &z.spec).find(|z| z.id == id).map(|z| z.kind)
    }

    /// The places that blow, burn or hold one's feet with their rim within `far` m of `at`, on the same storey.
    pub fn hazards_near(&self, at: Pos, far: f32) -> impl Iterator<Item = &HazardZone> {
        let zones = self.mechanisms.hazard_sites.iter().flat_map(|s| &s.zones).map(|z| &z.spec);
        zones.filter(move |z| (z.center[1] - at[1]).abs() < 6.0 && flat::dist(z.center, at) - z.radius_m < far)
    }

    /// Total hazard zone evaluations performed across active sites (zero while
    /// all players remain outside every hazard site's bounding radius).
    pub fn hazard_ticks_processed(&self) -> u64 {
        self.mechanisms.hazard_ticks
    }

    /// Site-local hazard tick: skips any site with no live player inside its
    /// bounding sphere, emits clear warning cues before flare, and damages
    /// players standing inside an active zone while sparing dry escape rims.
    pub(super) fn hazard_tick(&mut self, now: f32, dt: f32) {
        if self.mirror
            || (self.mechanisms.hazard_sites.is_empty() && self.mechanisms.votives.is_none())
        {
            return;
        }
        let live: Vec<(PlayerId, solvane_rules::UnitId, Pos)> = self
            .players
            .iter()
            .filter(|(_, p)| p.dead_since.is_none() && self.fight.unit(p.unit).alive())
            .map(|(w, p)| (*w, p.unit, p.feet))
            .collect();
        if live.is_empty() {
            return;
        }
        self.tend_votives(&live);
        let mut warnings: Vec<(PlayerId, String, String)> = Vec::new();
        let mut hits = Vec::new();
        let mut muddy = Vec::new();
        let mut evaluated = 0u64;

        let keepers = self.keepers();
        let sweepers = self.sweepers(self.swept_spots().map(|(z, _)| z));
        let walls = &self.mechanisms.space.rooms;
        for site in &mut self.mechanisms.hazard_sites {
            let r2 = site.radius_m * site.radius_m;
            let active_site = live.iter().any(|(_, _, feet)| {
                let dx = feet[0] - site.center[0];
                let dy = feet[1] - site.center[1];
                let dz = feet[2] - site.center[2];
                dx * dx + dy * dy + dz * dz <= r2
            });
            if !active_site {
                continue;
            }
            for zone in &mut site.zones {
                evaluated += 1;
                let source = keepers.source(&zone.spec, sweepers.get(&zone.spec.id).copied());
                let (phase, cycle) =
                    zone.phase(now, self.tick, &self.mechanisms.pyre_deadlines, source);
                let reaches = |feet| {
                    zone.spec.kind.is_vent()
                        || walls
                            .iter()
                            .all(|room| room.contains_spread(zone.spec.center, feet))
                };
                match phase {
                    solvane_areas::dungeon::HazardPhase::Dormant => {
                        zone.damage_accum_s = HAZARD_DAMAGE_TICK_S;
                    }
                    solvane_areas::dungeon::HazardPhase::Warning(_) => {
                        zone.damage_accum_s = HAZARD_DAMAGE_TICK_S;
                        if zone.last_warn_cycle != Some(cycle) {
                            zone.last_warn_cycle = Some(cycle);
                            let warn_r = match zone.spec.kind {
                                HazardKind::FalseSanctuary { .. } => PRAYER.outer_m + 1.,
                                HazardKind::BlightMist => {
                                    zone.spec.radius_m + MIST.warning_margin_m
                                }
                                HazardKind::Steam | HazardKind::Gas | HazardKind::Dust | HazardKind::Current | HazardKind::Gust | HazardKind::Censer | HazardKind::Lurker => zone.spec.radius_m + STEAM_WARN_MARGIN_M,
                                HazardKind::Swoop => zone.spec.radius_m + SWOOP_WARN_MARGIN_M,
                                _ => zone.spec.radius_m + HAZARD_WARN_MARGIN_M,
                            };
                            // A lurker is told where the water swells, not in the middle of its lake.
                            let at = if zone.spec.kind == HazardKind::Lurker { zone.spec.lurker_spot(now) } else { zone.spec.center };
                            for &(who, _, feet) in &live {
                                let d = flat::dist(feet, at);
                                if d <= warn_r
                                    && reaches(feet)
                                    && (feet[1] - at[1]).abs()
                                        <= zone.spec.height_m + 3.0
                                {
                                    warnings.push((who, zone.spec.id.clone(), site.site.clone()));
                                }
                            }
                        }
                    }
                    // A gust carries people (`host_gust.rs`) and hurts nobody.
                    solvane_areas::dungeon::HazardPhase::Active(_) if zone.spec.push.is_some() => {}
                    // A stone that circles strikes once as it comes by, a lurker as it comes up (`host_orbit.rs`).
                    solvane_areas::dungeon::HazardPhase::Active(_) if zone.spec.stones() > 0 || zone.spec.kind == HazardKind::Lurker => {
                        let Some(source) = source.filter(|_| zone.spec.damage_per_tick > 0.) else { continue };
                        let mobs = self.mobs.keys().copied();
                        let struck = blows(&self.fight, &live, mobs, (&zone.spec, &mut zone.struck), now);
                        hits.extend(struck.into_iter().map(|(unit, harm)| (unit, harm, source)));
                    }
                    // Deep mud holds people back (`host_mire.rs`) and hurts nobody.
                    solvane_areas::dungeon::HazardPhase::Active(_) if zone.spec.kind == HazardKind::Mire => {
                        muddy.extend(wading(&self.fight, &live, &zone.spec));
                    }
                    solvane_areas::dungeon::HazardPhase::Active(_) => {
                        zone.damage_accum_s += dt;
                        if zone.damage_accum_s >= HAZARD_DAMAGE_TICK_S {
                            zone.damage_accum_s -= HAZARD_DAMAGE_TICK_S;
                            let Some(source) = source else { continue };
                            for &(_, unit, feet) in &live {
                                if zone.spec.contains(feet) && reaches(feet) {
                                    hits.push((unit, zone.spec.damage_per_tick, source));
                                }
                            }
                            if let Some(foes) = zone.spec.foes_per_tick {
                                let harm = [zone.spec.damage_per_tick, foes];
                                let caught = caught_fighting(&self.fight, &live, self.mobs.keys().copied(), &zone.spec, harm);
                                hits.extend(caught.into_iter().map(|(unit, harm)| (unit, harm, source)));
                            }
                        }
                    }
                }
            }
        }
        self.mechanisms.hazard_ticks += evaluated;
        self.hold_in_mud(&muddy);
        for (who, hazard_id, site) in warnings {
            self.emit(Event::HazardWarning {
                who,
                hazard_id,
                site,
            });
        }
        if !hits.is_empty() {
            let dust = self.rules.ai.vents.dust.clone();
            for (unit, dmg, source) in hits {
                if source.cause == dust.id {
                    self.fight.give_status(unit, &dust);
                }
                self.fight.harm_from(
                    source.owner,
                    unit,
                    dmg,
                    solvane_rules::fight::Cause::Status(source.cause.into()),
                );
            }
            self.drain_fight();
        }
    }

    /// One Ossuary basin per world. Install the two handles together so no
    /// second lever can spend this reservoir or mint a new cache on a replay.
    pub fn install_sluice(
        &mut self,
        lever: (&str, Pos),
        reliquary: (&str, Pos),
        blocked: bool,
    ) -> Result<(), String> {
        let handle = Mechanism {
            id: lever.0.into(),
            at: lever.1,
            action: Action::Sluice { blocked },
        };
        let cache = Mechanism {
            id: reliquary.0.into(),
            at: reliquary.1,
            action: Action::Cache {
                after_drain: true,
                great: true,
                label: "Open reliquary".into(),
                rewards: vec![], // filled there
            },
        };
        self.register_fixtures([handle, cache], None)
    }

    /// The local water projection can read a copy but never move host time.
    pub fn sluice(&self) -> Cycle {
        self.mechanisms.sluice
    }

    pub(super) fn restore_sluice(&mut self, state: Cycle) {
        self.mechanisms.sluice = state;
    }

    pub(super) fn sync_sluice(&mut self, state: Cycle) {
        self.mechanisms.sluice.accept(state);
    }

    pub(super) fn sluice_tick(&mut self) {
        const _: () = assert!(super::TICK_HZ == solvane_rules::sluice::HZ as f32);
        if self.mechanisms.sluice.active() {
            self.mechanisms.sluice.advance();
        }
    }

    pub fn install_mechanism(&mut self, m: Mechanism) -> Result<(), String> {
        self.register_fixtures([m], None)
    }

    /// Take a cache away again: a passing event's, when it is over.
    pub(crate) fn remove_cache(&mut self, id: &str) {
        if let Some(m) = self.mechanisms.by_id.remove(id) {
            debug_assert!(m.leaf().is_none(), "{id} is no cache");
            self.mechanisms.handles.remove(&m);
        }
    }

    pub(crate) fn has_fixture(&self, id: &str) -> bool {
        self.mechanisms.by_id.contains_key(id)
    }

    /// The dungeon's level takes precedence over the country above it.
    pub(crate) fn install_key_drop(
        &mut self,
        boss: &str,
        id: &str,
        name: &str,
    ) -> Result<(), String> {
        if self.rules.boss(boss).is_err()
            || self.mechanisms.boss_keys.contains_key(boss)
            || self.mechanisms.by_id.get(id).is_some_and(|m| !m.waits_for_a_boss())
        {
            return Err(format!("invalid key {id} on {boss}"));
        }
        self.mechanisms
            .boss_keys
            .insert(boss.into(), (id.into(), name.into()));
        Ok(())
    }

    /// Whether `m` carries the key of a door.
    pub(super) fn carries_key(&self, m: &super::Mob) -> bool {
        self.key_on(m).is_some()
    }

    fn key_on(&self, m: &super::Mob) -> Option<&(String, String)> {
        self.mechanisms.boss_keys.get(&m.creature).or_else(|| {
            let camp = self.camps.get(m.camp)?;
            self.mechanisms.camp_keys.get(camp.id.as_str())
        })
    }

    pub(super) fn drop_progress_key(&mut self, unit: solvane_rules::UnitId, who: PlayerId) {
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let key = self.key_on(m).cloned();
        self.mimic_slain(unit);
        let Some((id, key_name)) = key else {
            return;
        };
        if self.mechanism_open(&id) || cheese::retired(&id, |key| self.mechanism_open(key)) {
            return;
        }
        if self.has_fixture(&id) {
            // No key: the door itself lets go.
            return self.door_opens(&id, None);
        }
        let Some(p) = self.players.get(&who) else {
            return;
        };
        let event = Event::ProgressKeyFound {
            who,
            finder: p.name.clone(),
            fixture_id: id.clone(),
            key_name,
            pulled: false,
        };
        self.mechanisms.opened.push(id);
        self.emit(event);
    }

    pub(crate) fn install_delve_fixture(&mut self, m: Mechanism, level: u32) -> Result<(), String> {
        self.register_fixtures([m], Some(level))
    }

    /// Validate the entire installation before publishing any handle.
    fn register_fixtures<const N: usize>(
        &mut self,
        mut fixtures: [Mechanism; N],
        treasure_level: Option<u32>,
    ) -> Result<(), String> {
        for m in &mut fixtures {
            cache::prepare_rewards(self, m, treasure_level)?;
        }
        let installed = &mut self.mechanisms.by_id;
        for (i, m) in fixtures.iter().enumerate() {
            if !m.valid()
                || installed.contains_key(&m.id)
                || fixtures[..i].iter().any(|other| other.id == m.id)
            {
                return Err(format!("invalid or duplicate dungeon fixture {}", m.id));
            }
            let mut prior = installed.values().chain(&fixtures[..i]);
            match &m.action {
                Action::KeySource { record: Some(id), .. }
                    if !prior.any(|other| other.id == *id && matches!(other.action, Action::Evidence)) => {
                    return Err(format!("missing evidence {id} for {}", m.id));
                }
                Action::Sluice { .. } if prior.any(|other| matches!(other.action, Action::Sluice { .. })) => {
                    return Err("duplicate Ossuary sluice".into());
                }
                Action::ProgressDoor { spec: DoorSpec { opens: DoorOpens::Key { source, .. }, .. }, .. }
                    if prior.any(|other| other.waits_for() == Some(source)) => {
                    return Err(format!("progression key source {source} is already bound to another door"));
                }
                _ => {}
            }
        }
        let refresh = fixtures.iter().any(|m| m.leaf().is_some());
        let ids = fixtures.each_ref().map(|m| m.id.clone());
        for m in fixtures {
            self.mechanisms.handles.insert(&m);
            installed.insert(m.id.clone(), m);
        }
        if refresh {
            self.refresh_mechanisms();
        }
        self.settle_half_taken(&ids);
        Ok(())
    }

    /// Use the same lid for picking, line of sight and the saved party latch.
    /// The handle is at the climber's feet on the last few rungs.
    pub fn install_town_entries(&mut self, entries: &[TownEntry]) -> Result<(), String> {
        let height = 2. * ladder::LID_HALF;
        for e in entries.iter().filter(|e| e.barred) {
            let [x, y, z] = e.at;
            let lid = Leaf {
                at: [x, y - height, z],
                yaw: e.yaw_deg,
                width: e.width_m,
                height,
                half_depth: e.depth_m * 0.5,
                passage: None,
            };
            self.register_fixtures([Mechanism {
                id: e.pin.clone(),
                at: [x, y - ladder::CLEARANCE, z],
                action: Action::Hatch(lid),
            }], None)?;
        }
        self.mechanisms.town_entries = entries.to_vec();
        Ok(())
    }

    pub fn town_entries(&self) -> &[TownEntry] {
        &self.mechanisms.town_entries
    }

    pub fn town_hatch_open(&self, pin: &str) -> bool {
        self.mechanism_open(pin)
    }

    pub fn mechanism_open(&self, id: &str) -> bool {
        match self.mechanisms.stands.get(id) {
            Some(stand) => *stand == solvane_rules::save::DoorStand::Open,
            None => self.was_opened(id),
        }
    }

    /// A formation slot across a railing or door is not next to the leader.
    pub(crate) fn clear_offset(&self, feet: Pos, target: Pos) -> bool {
        self.routes.clear_offset(feet, target)
    }

    /// Steer one step across installed built covers and closed mechanism leaves.
    pub fn route_steer(&mut self, unit: solvane_rules::UnitId, from: Pos, to: Pos) -> Pos {
        self.route_steer_below(unit, from, to, false)
    }

    /// [`Self::route_steer`] for a walker that may be below the land (in a
    /// cave), where the maps of the land's solids do not hold.
    pub fn route_steer_below(
        &mut self,
        unit: solvane_rules::UnitId,
        from: Pos,
        to: Pos,
        underground: bool,
    ) -> Pos {
        self.routes.steer(unit, from, to, to, underground)
    }

    /// Immutable snapshot for the map worker, including the full width of false walls.
    pub(crate) fn closed_doors(&self) -> Arc<TownCover> {
        self.mechanisms.closed.clone()
    }

    /// Whether a door that is shut now stands between two spots.
    pub(crate) fn shut_between(&self, a: Pos, b: Pos) -> bool {
        self.mechanisms.closed.blocks(a.into(), b.into())
    }

    /// Changes whenever a door does: the latch log only grows, and so does the count of turns.
    pub(crate) fn doors_open(&self) -> usize {
        self.mechanisms.opened.len() + self.mechanisms.turns
    }

    /// Append-only latch log for world saves, guest deltas and visual changes.
    pub(crate) fn opened_fixtures(&self) -> &[String] {
        &self.mechanisms.opened
    }

    pub(super) fn restore_fixtures(&mut self, ids: &[String]) {
        let mut changed = false;
        for id in ids {
            if !self.was_opened(id) {
                self.mechanisms.opened.push(id.clone());
                // Caches and other non-door fixtures cannot alter any route.
                changed |= self.mechanisms.by_id.get(id).is_some_and(|m| m.leaf().is_some());
            }
        }
        if changed {
            self.refresh_mechanisms();
        }
    }

    /// The heavy work (static wall index and raster) is done once on a worker.
    /// Only small closed-leaf overlays change when a mechanism opens.
    pub(super) fn refresh_mechanisms(&mut self) {
        let (mut closed, mut opaque, mut shut) = (vec![], vec![], vec![]);
        for m in self.mechanisms.leaves() {
            let permanent = matches!(m.action, Action::Grate(_));
            if !permanent && self.mechanism_open(&m.id) {
                continue;
            }
            if let Some(l) = m.leaf() {
                closed.push(l.bounds());
                shut.push(l.shuts());
                if matches!(m.action, Action::Hatch(_) | Action::ProgressDoor { .. }) {
                    opaque.push(l.bounds());
                }
            }
        }
        let maps = self
            .mechanisms
            .space
            .rooms
            .iter()
            .map(|room| {
                let gates = closed.iter().filter_map(|b| {
                    let p = b.center.map(|v| v as f32);
                    if !room.walk.inside(p[0], p[2]) {
                        return None;
                    }
                    let s = engine::solids::Solid::cuboid(
                        p,
                        b.half.map(|v| v as f32),
                        b.yaw_deg as f32,
                    );
                    s.stops_feet_at(room.walk.floor_at(p[0], p[2], room.floor)).then_some(s)
                });
                (room.floor, Arc::new(room.walk.with_gates(gates)))
            })
            .collect();
        self.routes.set_built(maps);
        self.list_owned_doors();
        self.routes.caves.set_shut(shut.iter().map(crate::nav::caves::leaf).collect());
        self.mechanisms.closed = Arc::new(TownCover::new(shut));
        self.mechanisms.space.opaque = Arc::new(TownCover::new(opaque));
        self.fight.set_space(self.mechanisms.space());
    }

    /// Use the same stacked floors as walkers without copying the room index.
    pub(super) fn fixture_floor(&self, at: Pos) -> f32 {
        self.mechanisms.space.ground_y(at)
    }

    /// The same with the water over it.
    pub(super) fn fixture_depths(&self, at: Pos) -> solvane_rules::fight::Depths {
        self.mechanisms.space.depths(at, solvane_rules::fight::PET_TALL_M)
    }

    /// Lava, or a place that burns, bites or chokes from time to time.
    pub(super) fn harmful(&self, at: Pos) -> bool {
        self.mechanisms.space.in_lava(at)
            || (self.mechanisms.hazard_sites.iter().flat_map(|s| &s.zones)).any(|z| z.spec.contains(at))
    }

    // Tinctures and handles both require a clear path, including through bars
    // that admit light but keep hands out.
    pub(super) fn fixture_clear(&self, feet: Pos, at: Pos) -> bool {
        !self.mechanisms.closed.blocks(eye(feet), eye(at)) && self.mechanisms.space.sees(feet, at)
    }

    /// Shared reach check for a streamed leaf and a fixed fixture's handle.
    fn reach_handle(
        &self,
        who: PlayerId,
        handle: impl FnOnce(Pos) -> Pos,
    ) -> Result<(Pos, Pos, f32), Refused> {
        let p = self.players.get(&who).ok_or(Refused::UnknownPlayer)?;
        if p.dead_since.is_some() || !self.fight.unit(p.unit).alive() {
            return Err(Refused::Dead);
        }
        let at = handle(p.feet);
        let d = interaction_distance(p.feet, at);
        if d > super::LOOT_RANGE_M || !d.is_finite() {
            return Err(Refused::TooFar);
        }
        Ok((p.feet, at, d))
    }

    /// The headless host has no streamed leaves. Only a Doors entry at this
    /// centre can respond. Locks, bars and other fixtures still require interact.
    pub(super) fn open_door(&mut self, who: PlayerId, at: Pos) {
        if self.mirror {
            return;
        }
        let Ok((from, _, _)) = self.reach_handle(who, |_| at) else {
            return;
        };
        let until = self.tick + (3.0 * super::TICK_HZ) as u64;
        // Bound signals to one per seat per tick and keep the first swing side.
        if self.door_opener(at).is_none()
            && !self
                .door_signals()
                .iter()
                .any(|d| d.who == who && d.until == until)
        {
            self.mechanisms.doors.push(DoorSignal {
                who,
                at,
                from,
                until,
            });
        }
    }

    /// Original feet, even after the opener walks through. Allow centimetres
    /// of rounding when streamed geometry is built on another machine.
    pub fn door_opener(&self, at: Pos) -> Option<Pos> {
        self.door_signals()
            .iter()
            .find(|d| {
                d.until > self.tick
                    && Vec3::from(d.at).distance_squared(Vec3::from(at)) <= 0.05 * 0.05
            })
            .map(|d| d.from)
    }

    pub(super) fn door_signals(&self) -> &[DoorSignal] {
        &self.mechanisms.doors
    }

    pub(super) fn sync_doors(&mut self, incoming: &[DoorSignal]) {
        let doors = &mut self.mechanisms.doors;
        doors.retain(|d| d.until > self.tick);
        if self.mirror {
            // A guest may already have the pending tick's clicks in its snapshot.
            for d in incoming {
                if d.until > self.tick && !doors.contains(d) {
                    doors.push(*d);
                }
            }
        }
    }

    /// The same point on the brass cover drives the prompt and quest bearing.
    pub fn install_waterproof_book(&mut self, at: Pos) -> Result<(), String> {
        self.install_mechanism(Mechanism {
            id: solvane_rules::quests::fixtures::WATERPROOF_BOOK.into(),
            at,
            action: Action::Find { label: "Inspect the brass-bound book", reading: None, wet: true, passage: None },
        })
    }

    pub(crate) fn install_find(&mut self, f: &'static solvane_rules::quests::dives::Find, at: Pos, passage: Option<Pos>) -> Result<(), String> {
        self.install_mechanism(Mechanism {
            id: f.id.clone(), at, action: Action::Find { label: &f.label, reading: None, wet: f.wet, passage },
        })
    }

    /// An evidence stand is a destination only after somebody has set
    /// the shared outcome. Never point at the gauge to choose a valve.
    pub(crate) fn quest_fixture(&self, id: &str) -> Option<Pos> {
        let m = self.mechanisms.by_id.get(id)?;
        match m.action {
            Action::KeySource { .. } | Action::Raise(..) | Action::Find { .. } | Action::ProgressDoor { .. } => Some(m.at),
            Action::Evidence if self.mechanism_open(id) => Some(m.at),
            _ => None,
        }
    }

    /// An already shared discovery remains readable at its stand for a late arrival.
    pub(super) fn can_study(&self, who: PlayerId, id: &str) -> bool {
        let Some(m) = self.mechanisms.by_id.get(id) else {
            return false;
        };
        // An impression taken before hearing about the job is still good in town.
        if matches!(m.action, Action::Find { .. }) {
            return self.players.get(&who).is_some_and(|p| p.kit.discovered.contains(id));
        }
        self.mechanism_open(id)
            && matches!(m.action, Action::KeySource { .. } | Action::Evidence | Action::Raise(..) | Action::ProgressDoor { .. })
            && self
                .reach_handle(who, |p| m.handle(p))
                .is_ok_and(|(feet, at, _)| self.fixture_clear(feet, at))
    }

    fn inactive_handle(&self, m: &Mechanism) -> bool {
        matches!(m.action, Action::Grate(_) | Action::Evidence)
            || self.lies_under(&m.id).is_some_and(|chest| !self.mechanism_open(chest))
            || cheese::retired(&m.id, |key| self.mechanism_open(key))
            || matches!(m.action, Action::KeySource { record: Some(id), .. } if self.mechanism_open(id))
    }

    /// Physical reach, including line of sight to the handle and the correct side.
    fn reach_fixture(&self, who: PlayerId, m: &Mechanism) -> Result<f32, Refused> {
        if self.inactive_handle(m) {
            return Err(Refused::CantNow);
        }
        let (feet, at, d) = self.reach_handle(who, |feet| self.handle_of(m, feet))?;
        let ready = match &m.action {
            Action::Find { wet, passage, .. } => {
                let p = &self.players[&who];
                (!wet || p.swim.under) && d <= if *wet { solvane_rules::quests::dives::survey_reach(&p.kit.quests) } else { 2. }
                    && (passage.is_some() || !p.kit.discovered.contains(&m.id))
                    && (m.id != "coast/echo" || self.mechanism_open(solvane_rules::quests::fixtures::SHUTTER))
                    && (m.id != "coast/hatch" || !self.fight.unit(p.unit).engaged())
            }
            Action::Hatch(_) => (feet[1] - at[1]).abs() <= 0.85
                && self.town_entries().iter().any(|e| e.pin == m.id && e.contains(feet[0], feet[2])),
            Action::Sluice { .. } => self.sluice().can_pull(),
            Action::Pyre | Action::Gong | Action::Cupboard => self.pyre_remaining(&m.id) == 0.0,
            Action::Ring { .. } => !self.ring_open(&m.id),
            Action::Cache {
                after_drain: true, ..
            } => self.sluice().revealed(),
            _ => true,
        };
        if !ready || self.mechanism_open(&m.id) && !m.can_shut() {
            return Err(Refused::NotReady);
        }
        if matches!(&m.action, Action::Raise(l, _) if l.side(feet) <= 0.)
            || !self.fixture_clear(feet, at)
        {
            return Err(Refused::CantSee);
        }
        Ok(d)
    }

    /// Whether `m` has a lock to pick: a door whose key lies somewhere in the
    /// dungeon. What a lever, a puzzle or a boss opens has none.
    fn has_a_lock(&self, m: &Mechanism) -> bool {
        m.is_key_carried()
            || m.waits_for()
                .and_then(|key| self.mechanisms.by_id.get(key))
                .is_some_and(|key| matches!(key.action, Action::KeySource { lever: false, .. }))
    }

    /// The nearest lock `who` can reach that is still shut (Pick Locks).
    pub(super) fn lock_near(&self, who: PlayerId) -> Option<String> {
        self.mechanisms
            .leaves()
            .filter(|m| self.has_a_lock(m) && self.door_stand(&m.id).is_none_or(|s| s == solvane_rules::save::DoorStand::Shut))
            .filter_map(|m| Some((self.reach_fixture(who, m).ok()?, m.id.clone())))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    /// Opens lock `id` without its key (Pick Locks; reach checked by the caller).
    pub(super) fn pick_lock(&mut self, who: PlayerId, id: String) {
        self.emit(Event::LockPicked { who });
        // The door's own words tell of its key.
        self.door_gives(&id, Some(who), String::new());
        self.quest_items(who);
    }

    pub fn near_mechanism(&self, who: PlayerId) -> Option<&str> {
        self.nearest_fixture(who).map(|(_, m)| m.id.as_str())
    }

    /// The reading the Talk key would offer without a nearby person.
    /// A fixed mechanism takes precedence over a note. Only a discovery
    /// should draw the key away from a conversation, never a nearby door.
    pub fn inspection_distance(&self, who: PlayerId, note: Option<[f32; 2]>) -> Option<f32> {
        if let Some((d, m)) = self.nearest_fixture(who) {
            return matches!(m.action, Action::Find { .. }).then_some(d);
        }
        Some(flat::dist(self.players.get(&who)?.feet, note?))
    }

    fn nearest_fixture(&self, who: PlayerId) -> Option<(f32, &Mechanism)> {
        let feet = self.players.get(&who)?.feet;
        // A door handle lies just to one side of the leaf's centre.
        self.mechanisms.near(feet, super::LOOT_RANGE_M + FAR_HANDLE_M)
            .filter(|m| !self.hides(who, &m.id))
            .filter_map(|m| Some((self.reach_fixture(who, m).ok()?, m)))
            // An open door that could be shut comes after whatever else is in reach.
            .min_by(|a, b| {
                let idle = |m: &Mechanism| m.can_shut() && self.mechanism_open(&m.id);
                idle(a.1).cmp(&idle(b.1)).then(a.0.total_cmp(&b.0)).then_with(|| a.1.id.cmp(&b.1.id))
            })
    }

    /// The fixture a click on the world at `point` lands on: the nearest whose
    /// handle or door leaf lies within [`CLICK_SLACK_M`] of it, and whether
    /// `who` can work it from where they stand. Out of reach it is still
    /// named, so the host's refusal says why. A grate, and a fixture already
    /// worked (an emptied cache excepted: it says it is empty), take no clicks.
    pub fn mechanism_at(&self, who: PlayerId, point: Pos) -> Option<(&str, bool)> {
        let feet = self.players.get(&who)?.feet;
        if !point.iter().all(|v| v.is_finite()) {
            return None;
        }
        // Wide enough for the far edge of a broad door leaf.
        (self.mechanisms.near(point, CLICK_SLACK_M + FAR_HANDLE_M))
            .filter(|m| !self.inactive_handle(m) && !self.looks_like_wall(who, &m.id))
            .filter(|m| matches!(m.action, Action::Cache { .. }) || m.can_shut() || !self.mechanism_open(&m.id))
            .map(|m| (self.click_off(m, point, feet), m))
            .filter(|(d, _)| *d <= CLICK_SLACK_M)
            .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.id.cmp(&b.1.id)))
            .map(|(_, m)| (m.id.as_str(), self.reach_fixture(who, m).is_ok()))
    }

    /// The available action, or the hint explaining its unmet prerequisite.
    fn key_action<'a>(&self, m: &'a Mechanism) -> Result<&'a str, &'a str> {
        let Action::KeySource { label, alternatives, requires, .. } = &m.action else {
            unreachable!("key source checked by caller")
        };
        if let Some((_, hint)) = requires.iter().find(|(id, _)| !self.mechanism_open(id)) {
            return Err(hint);
        }
        if alternatives.is_empty() {
            return Ok(label);
        }
        alternatives.iter().find_map(|(id, action)| self.mechanism_open(id).then_some(*action))
            .ok_or(label)
    }

    pub fn mechanism_hint(&self, who: PlayerId) -> Option<&str> {
        let Some(id) = self.near_mechanism(who) else {
            return self.barred_outside(who).then_some(BARRED_OUTSIDE).or_else(|| self.worked_beside(who));
        };
        let m = &self.mechanisms.by_id[id];
        if let Some(words) = self.shutting_prompt(who, m) {
            return Some(words);
        }
        Some(match &m.action {
            Action::Grate(_) | Action::Evidence => return None,
            Action::Find { label, .. } => label,
            Action::Hatch(_) => "Unbar the hatch",
            Action::Raise(_, hint) => *hint,
            Action::Sluice { .. } => "Release the sluice",
            Action::Pyre => "Light the pyre",
            Action::Gong => "Strike the war gong",
            Action::Cupboard => "Knock",
            Action::Ring { keyed: true } if !self.players[&who].inventory.has_loom_key() => RING_SHUT,
            Action::Ring { keyed: true } => "Turn the Loom-Key",
            Action::Ring { keyed: false } => "Open the ring from this side",
            Action::KeySource { .. } => self.key_action(m).unwrap_or_else(|hint| hint),
            Action::ProgressDoor { spec, .. } if self.progress_door_usable(who, m) => &spec.open,
            Action::ProgressDoor { spec, .. } => &spec.shut,
            Action::Cache { label, .. } => label,
            Action::Tripwire { label } => label,
        })
    }

    /// Whether `who` may work `m` now: anything but a progress door always;
    /// a progress door as its [`DoorOpens`] says, or from behind when it
    /// [opens from behind](Mechanism::opens_from_behind).
    fn progress_door_usable(&self, who: PlayerId, m: &Mechanism) -> bool {
        let Action::ProgressDoor { leaf, spec, from_behind, .. } = &m.action else {
            return true;
        };
        // Shutting it, lifting its bar and throwing oneself against that ask for no key, and
        // the lock turns freely where the bar is laid.
        if self.shutting_prompt(who, m).is_some() || self.players.get(&who).is_some_and(|p| m.beside_bar(p.feet)) {
            return true;
        }
        let on = |side: DoorSide| self.players.get(&who).is_some_and(|p| side.holds(leaf.side(p.feet)));
        match &spec.opens {
            // A door that shuts by itself or by others never locks anybody in.
            DoorOpens::Key { source, .. } => self.mechanism_open(source) || ((*from_behind || spec.shuts()) && on(DoorSide::Behind)),
            DoorOpens::Hand { from, .. } | DoorOpens::Mimic { from } => from.is_none_or(on),
            DoorOpens::Boss => false,
        }
    }

    /// Standing at a shut barred return on the side without the lever: the
    /// bars can't be worked from here, and the prompt says so instead of
    /// leaving the player to guess (its lever stays out of reach).
    fn barred_outside(&self, who: PlayerId) -> bool {
        let Some(p) = self.players.get(&who) else {
            return false;
        };
        self.mechanisms.leaves().any(|m| match &m.action {
            Action::Hatch(l) if !self.mechanism_open(&m.id) => {
                p.feet[1] >= l.at[1] && l.distance(p.feet) < 1.2
            }
            Action::Raise(l, _) if !self.mechanism_open(&m.id) => {
                let side = l.side(p.feet);
                let d = interaction_distance(p.feet, l.at);
                side < 0. && d <= super::LOOT_RANGE_M && self.mechanisms.space.sees(p.feet, l.at)
            }
            _ => false,
        })
    }

    pub(super) fn interact(&mut self, who: PlayerId, id: &str) {
        if self.mirror {
            return;
        }
        let Some(m) = self.mechanisms.by_id.get(id) else {
            return self.emit(Event::Refused {
                who,
                why: Refused::UnknownPlace,
            });
        };
        // Nobody works what looks like bare wall to them.
        if self.looks_like_wall(who, id) {
            return self.emit(Event::Refused { who, why: Refused::UnknownPlace });
        }
        if matches!(m.action, Action::Cache { .. }) {
            let id = self.next_in(id);
            return self.loot_cache(who, &id, None);
        }
        if let Err(why) = self.reach_fixture(who, m) {
            return self.emit(Event::Refused { who, why });
        }
        // The hint and the host use the same evidence, including for a guest
        // who sent an interaction before the prerequisite reached their mirror.
        let record = if let Action::KeySource { record, .. } = m.action {
            if self.key_action(m).is_err() {
                return self.emit(Event::Refused { who, why: Refused::NotReady });
            }
            record
        } else {
            None
        };
        let has_progress_key = self.progress_door_usable(who, m);
        let p = self.players.get_mut(&who).expect("reachable player");
        if p.exchange.is_some() {
            return self.emit(Event::Refused {
                who,
                why: Refused::CantNow,
            });
        }
        let finder_name = p.name.clone();
        let mut found_key = None;
        match &m.action {
            Action::Grate(_) | Action::Evidence => {
                return self.emit(Event::Refused {
                    who,
                    why: Refused::CantNow,
                });
            }
            Action::Find { passage, label, reading, .. } => {
                let (passage, label) = (*passage, reading.unwrap_or(label));
                p.kit.discovered.insert(id.to_owned());
                if let Some(to) = passage {
                    self.clear_threshold(who, to);
                    self.water_report(who, false, false);
                }
                return self.emit(Event::ProgressKeyFound {
                    who,
                    finder: finder_name,
                    fixture_id: id.to_owned(),
                    key_name: label.into(),
                    pulled: false,
                });
            }
            Action::Pyre => {
                self.mechanisms
                    .pyre_deadlines
                    .insert(id.into(), self.tick.saturating_add(PYRE.ticks()));
                return;
            }
            Action::Gong => {
                return self.begin(id, GONG_RINGS_S);
            }
            Action::Cupboard => {
                return self.begin(id, CUPBOARD_PARTY_S);
            }
            Action::Ring { keyed } => {
                if *keyed && !p.inventory.has_loom_key() {
                    return self.emit(Event::Refused { who, why: Refused::NeedsKey });
                }
                return self.open_ring(who, id);
            }
            Action::Sluice { blocked } => {
                // Reach, line of sight, exchange and readiness were checked
                // above. A pulse never enters the permanent fixture list.
                self.mechanisms.sluice.pull(*blocked);
                return;
            }
            Action::Raise(..) | Action::Hatch(_) | Action::Tripwire { .. } => (),
            Action::KeySource {
                key_name, lever, ..
            } => {
                found_key = Some((key_name.clone(), *lever));
            }
            Action::ProgressDoor { spec, .. } => {
                if !has_progress_key {
                    let words = spec.shut.clone();
                    return self.emit(Event::DoorShut { who, words });
                }
                return self.work_door(who, id);
            }
            // Taken by loot_cache before the reach checks.
            Action::Cache { .. } => return,
        }
        // A trap of the open land is laid out again some day (host_traps.rs).
        if self.spring(id) {
            return;
        }
        if let Some(record) = record {
            self.restore_fixtures(&[id.to_owned(), record.to_owned()]);
        } else {
            self.restore_fixtures(&[id.to_owned()]);
        }
        let opens = found_key.as_ref().filter(|(_, pulled)| *pulled).and_then(|_| self.door_of_lever(id));
        if let Some((key_name, pulled)) = found_key {
            self.emit(Event::ProgressKeyFound {
                who,
                finder: finder_name,
                fixture_id: id.to_owned(),
                key_name,
                pulled,
            });
        }
        if let Some(door) = opens {
            self.door_opens(&door, Some(who));
        }
        self.quest_items(who);
    }
}

#[path = "host_gust.rs"]
mod gust;
#[path = "host_mire.rs"]
mod mire;
use mire::wading;
#[path = "host_orbit.rs"]
mod orbit;
use orbit::blows;

#[cfg(test)]
#[path = "host_steam_tests.rs"]
mod steam_tests;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        host::{OpenGround, Publisher},
        intent::Intent,
    };
    use solvane_rules::{
        inventory::{Goods, Inventory, ItemOp, Loc},
        save::WorldSave,
    };

    fn host() -> Host {
        let r = solvane_rules::test_rules();
        Host::new(r, OpenGround, "Keep", vec![])
    }
    const BAR: &str = "keep/portcullis";
    fn barred() -> Mechanism {
        Mechanism::barred(BAR, [0.; 3], 0., 4., 3., [0., 0., 1.])
    }
    fn panel(x: f64, y: f64, z: f64) -> SolidBox {
        SolidBox {
            center: [x, y, z],
            half: [1., 1.5, 0.1],
            yaw_deg: 0.,
            pitch_deg: 0.,
        }
    }
    #[test]
    fn drifting_lights_stay_above_the_floor_and_out_of_solids() {
        let cover = BuiltCover::new(vec![panel(0., 1.5, 0.), panel(0., 1.5, 4.)], 0.);
        assert!(cover.air_at(Vec3::new(0., 1.5, 2.), 0.35));
        assert!(!cover.air_at(Vec3::new(0., 1.5, 4.), 0.35));
        assert!(!cover.air_at(Vec3::new(0., 0.2, 2.), 0.35));
        assert!(!cover.air_at(Vec3::new(100., 1.5, 2.), 0.35));
    }

    fn carried_key(inv: &Inventory, key: &str) -> Option<Loc> {
        inv.cells().into_iter().find_map(|(loc, slot)| {
            matches!(&slot?.thing, Thing::Goods(g) if g.id == key).then_some(loc)
        })
    }

    fn goods(id: &str) -> Thing {
        Thing::Goods(Goods {
            id: id.into(),
            name: id.into(),
            kind: "quest".into(),
            value: 0,
            weight: 0.,
        })
    }

    #[test]
    fn a_click_names_the_lever_or_door_under_it_and_says_if_it_is_in_reach() {
        let mut h = host();
        let who = h.join("Ada", [0., 0., 2.], 0.);
        h.install_mechanism(barred()).unwrap();
        h.install_mechanism(Mechanism::progress_door("keep/door", [6., 0., 0.], 0., 2., 3., "keep/key", "iron key")).unwrap();
        h.install_mechanism(Mechanism::grate("keep/grate", [-6., 0., 0.], 0., 2., 3.)).unwrap();
        // The lever, from inside: named and in reach.
        assert_eq!(h.mechanism_at(who, [0.3, 0.6, 1.2]), Some((BAR, true)));
        // A click on the door's leaf far from its handle names the door, out of reach.
        assert_eq!(h.mechanism_at(who, [6.9, 2.5, 0.]), Some(("keep/door", false)));
        // Open ground, a grate and a bad point name nothing.
        for miss in [[3., 0., 3.], [-6., 1., 0.], [f32::NAN, 0., 0.]] {
            assert_eq!(h.mechanism_at(who, miss), None);
        }
    }

    #[test]
    fn ordinary_door_clicks_expire_together_and_never_raise_the_bars() {
        let mut h = host();
        let from = [0., 0., -5.];
        let at = [0.; 3];
        let who = h.join("Ada", from, 0.);
        h.install_mechanism(barred()).unwrap();
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut g =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, who).unwrap();
        g.apply_intent(who, Intent::OpenDoor(at));
        assert_eq!(g.door_opener(at), None);
        for bad in [[0., 0., 0.1], [0., 2.1, -5.], [f32::NAN, 0., 0.]] {
            h.apply_intent(who, Intent::OpenDoor(bad));
            assert!(h.door_signals().is_empty());
        }
        h.apply_intent(who, Intent::OpenDoor(at));
        assert!(!h.mechanism_open(BAR));
        assert_eq!(h.door_opener(at), Some(from));
        assert_eq!(h.door_opener([0.1, 0., 0.]), None);
        h.put_player(who, [0., 0., 1.], 0.);
        h.tick();
        h.apply_intent(who, Intent::OpenDoor(at));
        // A second snapshot must not swallow a click for a connected peer.
        let late = net.snapshot(&h, 0.);
        let late =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &late, who).unwrap();
        assert_eq!(late.door_opener(at), Some(from));
        let tick = net.tick(&h, &[], 0.);
        g.apply_tick(&tick, who).unwrap();
        assert_eq!(g.door_opener(at), Some(from));
        assert!(!g.mechanism_open(BAR));
        h.tick = (3. * super::super::TICK_HZ) as u64 - 1;
        let tick = net.tick(&h, &[], 0.);
        assert!(serde_json::to_value(&tick).unwrap().get("d").is_none());
        g.apply_tick(&tick, who).unwrap();
        assert_eq!(g.door_opener(at), Some(from));
        h.tick();
        g.apply_tick(&net.tick(&h, &[], 0.), who).unwrap();
        assert!(h.door_signals().is_empty() && g.door_signals().is_empty());
        h.fight.lay_dead(h.players[&who].unit);
        h.apply_intent(who, Intent::OpenDoor(at));
        assert_eq!(h.door_opener(at), None);
    }

    #[test]
    fn bars_admit_sight_but_reject_reach_and_open_only_from_inside() {
        let mut h = host();
        let a = [0., 0., -1.];
        let b = [0., 0., 2.];
        let outside = h.join("Ada", a, 0.);
        let inside = h.join("Bea", b, 180.);
        let p = h.players[&outside].unit;
        let q = h.players[&inside].unit;
        h.install_mechanism(barred()).unwrap();
        assert!(h.install_mechanism(barred()).is_err());
        let cover = BuiltCover::new(
            vec![panel(-3., 1.5, 0.), panel(3., 1.5, 0.), panel(0., 5., 0.)],
            0.,
        );
        h.install_built_cover(cover);
        assert!(h.fight.sees(p, q), "bars transmit sight");
        assert_ne!(
            h.routes.steer(p, a, b, b, false),
            b,
            "barrier blocks the straight walk"
        );
        assert_eq!(h.near_mechanism(outside), None);
        assert_eq!(h.mechanism_hint(outside), Some(BARRED_OUTSIDE), "say why it won't open");
        h.apply_intent(outside, Intent::Interact(BAR.into()));
        assert!(!h.mechanism_open(BAR));
        assert_eq!(h.mechanism_hint(inside), Some("Pull lever"));
        h.apply_intent(inside, Intent::Interact(BAR.into()));
        assert!(h.mechanism_open(BAR));
        assert_eq!(
            h.routes.steer(p, a, b, b, false),
            b,
            "overhead masonry must not block a return"
        );
        assert_eq!(h.near_mechanism(inside), None);
        assert_eq!(h.mechanism_hint(outside), None, "an open return needs no word");
        h.put_player(outside, [0.; 3], 0.);
        h.apply_intent(inside, Intent::Interact(BAR.into()));
        assert!(h.mechanism_open(BAR), "never close on the second player");
    }

    #[test]
    fn underways_hatch_opens_from_the_rungs_for_the_whole_world() {
        let dir = solvane_base::repo::data().join("dungeons");
        let w = solvane_areas::dungeon::Warren::load(&dir, "underways").unwrap();
        let entries = w.town_entries();
        let e = entries.iter().find(|e| e.barred).unwrap();
        let id = e.pin.as_str();
        let [x, y, z] = e.at;
        let mut h = host();
        h.install_town_entries(entries).unwrap();
        let who = h.join("Ash", e.at, 0.);
        let pull = Intent::Interact(e.pin.clone());
        assert!(!h.mechanisms.space.sees(e.landing(), e.at));
        assert_eq!(h.mechanism_hint(who), Some(BARRED_OUTSIDE));
        let [u, v] = e.world_xz(e.width_m * 0.5 + 0.1, 0.);
        for bad in [e.at, e.landing(), [u, y - 3.2, v], [x, y - 4.5, z]] {
            h.put_player(who, bad, 0.);
            h.apply_intent(who, pull.clone());
            assert!(!h.town_hatch_open(id));
        }
        let [u, v] = e.world_xz(0., 0.5 * e.depth_m - ladder::GRIP_INSET);
        h.put_player(who, [u, y - ladder::CLEARANCE, v], e.yaw_deg);
        assert_eq!(h.mechanism_hint(who), Some("Unbar the hatch"));
        assert_eq!(h.mechanism_at(who, e.at), Some((id, true)));
        let mut net = Publisher::new();
        let mirror = |h: &Host, net: &mut Publisher| {
            let snap = net.snapshot(h, 0.);
            let mut guest = Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, who).unwrap();
            guest.install_town_entries(entries).unwrap();
            guest
        };
        let mut guest = mirror(&h, &mut net);
        assert!(!guest.town_hatch_open(id));
        h.apply_intent(who, pull);
        assert!(h.town_hatch_open(id));
        assert!(h.mechanisms.space.sees(e.landing(), e.at));
        assert_eq!(h.mechanism_hint(who), None);
        guest.apply_tick(&net.tick(&h, &[], 0.), who).unwrap();
        assert!(guest.town_hatch_open(id));
        assert!(mirror(&h, &mut net).town_hatch_open(id));

        let save = h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test");
        let mut restored = host();
        restored.install_town_entries(entries).unwrap();
        restored.restore_world(&WorldSave::from_json(&save.to_json(), "test").unwrap());
        assert!(restored.town_hatch_open(id));
        assert!(!host().town_hatch_open(id));
    }

    #[test]
    fn ship_burial_return_and_reward_are_shared_only_after_boarding() {
        use crate::dungeon::delves::DelveRules;
        use solvane_areas::dungeon::{FixtureKind, Warren};

        let path =
            solvane_base::repo::data().join("world/veridia/delves.json");
        let tomb = Arc::new(
            Warren::delves_flat(&path, 55.)
                .unwrap()
                .into_iter()
                .find(|w| w.id() == "old_mariners_barrow_delve")
                .unwrap(),
        );
        let site = DelveRules::from_warrens(std::slice::from_ref(&tomb));
        let plan = tomb.delve().unwrap();
        let gate = plan
            .fixture("old_mariners_barrow_delve/barred_return_0")
            .unwrap();
        let cache = plan
            .fixture("old_mariners_barrow_delve/climax_reliquary")
            .unwrap();
        let FixtureKind::BarredReturn { lever, .. } = gate.kind else {
            panic!("missing deck lever")
        };
        let pull = Intent::Interact(gate.id.clone());
        let claim = Intent::Interact(cache.id.clone());
        let offset = |at: Pos, d: f32| flat::ahead(at, gate.yaw_deg, d);
        let outside = offset(gate.at, -1.5);
        let inside = offset(gate.at, 1.5);
        let reload = |h: &Host| {
            let saved = h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test");
            let mut restored = host();
            restored.restore_world(&WorldSave::from_json(&saved.to_json(), "test").unwrap());
            site.install(&mut restored).unwrap();
            restored
        };

        // A save just before boarding still offers the view, never the shortcut.
        let mut start = host();
        site.install(&mut start).unwrap();
        let mut h = reload(&start);
        let visitor = h.join("Ash", plan.rooms[plan.graph.entrance].center, gate.yaw_deg);
        let sailor = h.join("Bea", plan.rooms[plan.graph.goal].center, 0.);
        let floor = crate::world_map::Floor::at(&h, outside, Some(&tomb), false, &Default::default()).unwrap();
        assert!(floor.same_storey(cache.at) && floor.same_storey(lever));
        assert!(!floor.shows(cache.at), "a new map must not disclose the cache");
        assert!(!floor.same_storey([cache.at[0], cache.at[1] + 14., cache.at[2]]));
        let unit = h.players[&visitor].unit;
        assert!(h.fight.sees(unit, h.players[&sailor].unit));
        assert!(tomb.clear_line(
            eye(h.players[&visitor].feet).to_array(),
            eye(h.players[&sailor].feet).to_array()
        ));
        h.put_player(visitor, outside, gate.yaw_deg);
        assert_ne!(h.route_steer(unit, outside, inside), inside);
        assert_eq!(h.near_mechanism(visitor), None);
        h.apply_intent(visitor, pull.clone());
        h.apply_intent(visitor, claim.clone());
        assert!(!h.mechanism_open(&gate.id) && !h.mechanism_open(&cache.id));

        // Use the real deck handles. A second player can cross but cannot
        // take a second reward, even after the world is reloaded.
        h.put_player(sailor, offset(lever, 0.8), gate.yaw_deg);
        assert_eq!(h.near_mechanism(sailor), Some(gate.id.as_str()));
        h.apply_intent(sailor, pull);
        assert!(h.mechanism_open(&gate.id));
        assert_eq!(h.route_steer(unit, outside, inside), inside);
        assert!(!h.mechanism_open(&cache.id));
        let by_cache = offset(cache.at, 0.8);
        h.put_player(sailor, by_cache, gate.yaw_deg);
        assert_eq!(h.near_mechanism(sailor), Some(cache.id.as_str()));
        let things = |h: &Host, who: PlayerId| h.players[&who].inventory.cells().into_iter().filter(|(_, s)| s.is_some()).count();
        let had = [things(&h, sailor), things(&h, visitor)];
        h.apply_intent(sailor, claim.clone());
        assert_eq!(things(&h, sailor), had[0] + 1);
        h.put_player(visitor, by_cache, 0.);
        h.apply_intent(visitor, claim.clone());
        assert_eq!(things(&h, visitor), had[1]);

        // Wipe on deck. Releasing both players must preserve world progress.
        for who in [visitor, sailor] {
            h.set_home(who, outside);
            h.apply_intent(who, Intent::Cheat(crate::intent::Cheat::Die));
            assert!(h.players[&who].dead_since.is_some());
        }
        for who in [visitor, sailor] {
            h.apply_intent(who, Intent::Release);
            assert_eq!(h.players[&who].feet, outside);
        }
        assert_eq!(h.route_steer(unit, outside, inside), inside);
        assert!(h.mechanism_open(&cache.id));
        let snap = Publisher::new().snapshot(&h, 0.);
        let mut late =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, visitor).unwrap();
        site.install(&mut late).unwrap();
        let mut restored = reload(&h);
        for id in [&gate.id, &cache.id] {
            assert!(late.mechanism_open(id) && restored.mechanism_open(id));
        }
        let newcomer = restored.join("Cai", by_cache, 0.);
        let had = things(&restored, newcomer);
        restored.apply_intent(newcomer, claim);
        assert_eq!(things(&restored, newcomer), had);
    }

    #[test]
    fn reject_hidden_remote_and_wrong_floor_handles() {
        let mut h = host();
        let a = h.join("Ava", [0., 0., 10.], 0.);
        h.install_mechanism(barred()).unwrap();
        h.install_built_cover(BuiltCover::new(vec![panel(0., 1.5, 2.)], 0.));
        for feet in [[0., 0., 10.], [0., 3., 1.], [0., 0., 3.]] {
            h.put_player(a, feet, 0.);
            assert_eq!(h.mechanism_hint(a), None);
            h.apply_intent(a, Intent::Interact(BAR.into()));
            assert!(!h.mechanism_open(BAR));
        }
        h.put_player(a, [0., 0., 1.], 0.);
        h.fight.lay_dead(h.players[&a].unit);
        h.apply_intent(a, Intent::Interact(BAR.into()));
        assert!(!h.mechanism_open(BAR));
    }

    fn fill_pack(h: &mut Host, a: PlayerId) -> Loc {
        let inv = &mut h.players.get_mut(&a).unwrap().inventory;
        for i in 0..=inv.cells().len() {
            if super::super::items::take_loot(h.rules, inv, goods(&format!("filler{i}")), 1)
                .is_err()
            {
                break;
            }
        }
        carried_key(inv, "filler0").expect("a spare slot")
    }

    #[test]
    fn a_cache_opens_a_loot_window_and_is_shared_thing_by_thing() {
        use crate::loot_click::{Clicked, Fixture, LootClick, LootFrom};
        let source = solvane_rules::LootSource::Treasure { level: 1, region: "", great: false };
        let gear = solvane_rules::test_rules().loot(&source, 1).and_then(|d| d.one()).unwrap();
        let chest = || Mechanism::find("box", [-0.5, 0., 0.], "Open chest", vec![goods("prism"), Thing::Gear(Box::new(gear.clone()))]);
        let mut h = host();
        h.install_mechanism(chest()).unwrap();
        let feet = [0.5, 0., 0.];
        let a = h.join("Ada", feet, 0.);
        let b = h.join("Bea", feet, 0.);
        assert_eq!(h.near_mechanism(a), Some("box"));
        assert_eq!(h.treasure_distance(feet, 1.), Some(1.));
        assert_eq!(h.treasure_distance([0.5, 20., 0.], 2.), None);
        // Working the chest opens its window and hands nothing over.
        let mut click = LootClick::default();
        let before = h.players[&a].inventory.clone();
        let open = click.fixture(&h, a, Intent::Interact("box".into()));
        assert_eq!(open, Fixture::Window(Clicked::Opened));
        assert_eq!(click.open(), Some(&LootFrom::Cache("box".into())));
        assert_eq!(h.players[&a].inventory, before);
        let view = crate::item_view::loot(&h, a, &LootFrom::Cache("box".into())).unwrap();
        assert_eq!((view.title.as_str(), view.places.as_slice()), ("Chest", &[0, 1][..]));
        let bar = Intent::Interact(BAR.into());
        assert_eq!(click.fixture(&h, a, bar.clone()), Fixture::Send(bar));
        // A pack with one free cell takes the prism and leaves the gear.
        let from = fill_pack(&mut h, a);
        h.apply_intent(a, Intent::Item(ItemOp::Destroy { from }));
        h.apply_intent(a, Intent::Interact("box".into()));
        assert!(carried_key(&h.players[&a].inventory, "prism").is_some());
        for e in h.take_events() {
            click.toast_event(&h, &e.event, a);
        }
        assert_eq!(click.toasts(3.), [("prism", "from the chest", 0.)]);
        assert!(!h.mechanism_open("box"));
        assert_eq!(h.cache_pile("box").map(|left| left.len()), Some(1));
        assert_eq!(h.treasure_distance(feet, 1.), Some(1.));
        let view = crate::item_view::loot(&h, a, &LootFrom::Cache("box".into())).unwrap();
        assert_eq!(view.places, [1]);
        assert_eq!(view.from.take(Some(1)), Intent::LootCache { id: "box".into(), index: Some(1) });
        // Half a chest is saved, reloaded and sent to a guest as it is.
        let saved = h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test");
        let mut resumed = host();
        resumed.restore_world(&WorldSave::from_json(&saved.to_json(), "test").unwrap());
        resumed.install_mechanism(chest()).unwrap();
        assert_eq!(resumed.cache_pile("box").map(|left| left[0].0), Some(1));
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, b).unwrap();
        guest.install_mechanism(chest()).unwrap();
        assert_eq!(guest.cache_pile("box").map(|left| left.len()), Some(1));
        assert_eq!(guest.treasure_distance(feet, 1.), Some(1.));
        // The prism is gone for everyone; the gear goes to whoever takes it.
        let gear_before = h.players[&b].inventory.clone();
        h.apply_intent(b, Intent::LootCache { id: "box".into(), index: Some(0) });
        assert_eq!(h.players[&b].inventory, gear_before);
        h.apply_intent(b, Intent::LootCache { id: "box".into(), index: Some(1) });
        h.apply_intent(a, Intent::Interact("box".into()));
        guest.apply_tick(&net.tick(&h, &[], 0.), b).unwrap();
        assert_eq!(guest.treasure_distance(feet, 1.), None);
        assert!(guest.cache_pile("box").is_none() && guest.mechanism_open("box"));
        assert!(h.mechanism_open("box"));
        let inv = &h.players[&b].inventory;
        assert!(inv.cells().into_iter().any(|(_, slot)| slot
            .and_then(|s| s.thing.gear()).is_some_and(|i| i.aspect.is_some())));
        assert_eq!(h.treasure_distance(feet, 50.), None);
        // An empty chest opens no window: the host says there is nothing to loot.
        let mut late = LootClick::default();
        let again = Intent::Interact("box".into());
        assert_eq!(late.fixture(&h, a, again.clone()), Fixture::Send(again.clone()));
        assert_eq!(late.open(), None);
        assert_eq!((h.near_mechanism(a), h.emptied_cache_near(a)), (None, Some("box")));
        h.take_events();
        h.apply_intent(a, again);
        assert!(h.take_events().iter().any(|e| matches!(e.event,
            Event::Refused { who, why: Refused::NothingToLoot } if who == a)));
        let saved = h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test");
        let mut resumed = host();
        resumed.restore_world(&WorldSave::from_json(&saved.to_json(), "test").unwrap());
        resumed.install_mechanism(chest()).unwrap();
        assert_eq!(resumed.treasure_distance(feet, 50.), None);
    }

    /// What somebody left in a chest before save format 11 was a keepsake (the first thing) or the gear.
    #[test]
    fn a_chest_holds_one_piece_of_loot_and_an_old_world_gives_none_twice() {
        for (mark, gives) in [(None, true), (Some("box#0"), true), (Some("box#1"), false)] {
            for first in [true, false] {
                let mut h = host();
                let mut old = WorldSave::new("Keep", "test", 0);
                old.opened_fixtures.extend(mark.map(str::to_owned));
                let chest = || Mechanism::treasure("box", [0.; 3], "Open chest");
                if first {
                    h.install_mechanism(chest()).unwrap();
                }
                h.restore_world(&old);
                if !first {
                    h.install_mechanism(chest()).unwrap();
                }
                let pile = h.cache_pile("box").map(|p| p.into_iter().map(|(_, t)| t.gear().is_some()).collect::<Vec<_>>());
                assert_eq!(pile, gives.then(|| vec![true]), "{mark:?}");
                assert_eq!(h.mechanism_open("box"), !gives);
            }
        }
    }

    #[test]
    fn a_full_pack_leaves_a_world_cache_unclaimed() {
        let mut h = host();
        let a = h.join("Ada", [0.; 3], 0.);
        h.install_mechanism(Mechanism::chest("box", [1., 0., 0.], goods("prism")))
            .unwrap();
        let from = fill_pack(&mut h, a);
        h.apply_intent(a, Intent::Interact("box".into()));
        assert!(!h.mechanism_open("box"));
        h.apply_intent(a, Intent::Item(ItemOp::Destroy { from }));
        h.apply_intent(a, Intent::Interact("box".into()));
        assert!(h.mechanism_open("box"));
        assert!(carried_key(&h.players[&a].inventory, "prism").is_some());
    }

    #[test]
    fn votives_cleanse_only_the_matrons_plague_in_reach_on_the_host() {
        let mut h = host();
        let stands = [[0.; 3], [6., 0., 0.]];
        h.install_votives(stands).unwrap();
        assert!(h.install_votives(stands).is_err());
        h.install_built_cover(BuiltCover::new(vec![panel(0., 1.5, 1.)], 0.));
        let v = &*VOTIVE;
        let [matron, left, right] = [&v.matron, &v.attendants[0], &v.attendants[1]]
            .map(|id| h.spawn_mob(id, 31, [0., 0., 75.], 0., 0, 0).unwrap());
        let lit = HazardPhase::Active(1.);
        let dark = HazardPhase::Dormant;
        assert_eq!(h.votive_phases(), [lit, dark]);

        let plague = h
            .rules
            .boss(&v.matron)
            .unwrap()
            .abilities
            .iter()
            .flat_map(|ab| &ab.effects.statuses)
            .find(|s| s.id == PLAGUE)
            .unwrap()
            .clone();
        let afflicted = |h: &Host, unit| h.fight.status_remaining(unit, PLAGUE).is_some();
        let solo = h.join("Ash", [0., 0., 2.], 0.);
        let a = h.players[&solo].unit;
        h.fight.give_status(a, &plague);
        h.tick();
        assert!(afflicted(&h, a), "tincture crossed a wall");
        h.put_player(solo, [v.radius_m + 0.01, 0., 0.], 0.);
        h.tick();
        assert!(afflicted(&h, a), "tincture escaped the lit pool");
        h.put_player(solo, [v.radius_m, 0., 0.], 0.);
        let mut other = plague.clone();
        other.id = "unrelated_disease".into();
        h.fight.give_status(a, &other);
        h.tick = ((v.lit_s - v.warning_s) * super::super::TICK_HZ) as u64 - 1;
        h.tick();
        assert_eq!(h.votive_phases(), [HazardPhase::Warning(0.), dark]);
        assert!(!afflicted(&h, a), "flickering lamp must still work");
        assert!(
            h.fight.end_tagged(a, &[&other.id]),
            "another disease was cured"
        );

        let friend = h.join("Rowan", stands[1], 0.);
        let b = h.players[&friend].unit;
        h.fight.give_status(b, &plague);
        h.fight.give_status(b, &plague);
        h.tick();
        assert!(afflicted(&h, b), "the dark lamp cured a guest");
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, friend).unwrap();
        guest.install_votives(stands).unwrap();
        assert_eq!(guest.votive_phases(), h.votive_phases());
        guest.put_player(friend, stands[0], 0.);
        guest.hazard_tick(guest.time_s(), 0.05);
        assert!(afflicted(&guest, b), "mirror invented a cure");
        h.tick = (v.lit_s * super::super::TICK_HZ) as u64 - 1;
        h.tick();
        assert_eq!(h.votive_phases(), [dark, lit]);
        assert!(!afflicted(&h, b));
        guest.apply_tick(&net.tick(&h, &[], 0.), friend).unwrap();
        assert!(!afflicted(&guest, b));
        assert_eq!(guest.votive_phases(), h.votive_phases());

        for actor in [left, right, matron] {
            h.fight.lay_dead(actor);
            assert_eq!(h.votive_phases(), [lit; 2]);
            guest.apply_tick(&net.tick(&h, &[], 0.), friend).unwrap();
            assert_eq!(guest.votive_phases(), [lit; 2]);
            h.fight.revive(actor, 1.);
            assert_eq!(h.votive_phases(), [dark, lit]);
        }
    }

    #[test]
    fn prayer_marks_the_dangerous_half_and_spares_the_approach() {
        let mut h = host();
        h.install_prayer([0.; 3]).unwrap();
        assert!(h.install_prayer([0.; 3]).is_err());
        let [sun, aisle] = Host::PRAYER_RINGS;
        let [inner, outer] = Host::prayer_radii();
        let phases = |h: &Host| Host::PRAYER_RINGS.map(|id| h.hazard_phase(id).unwrap());
        let quiet = HazardPhase::Dormant;
        let keeper = h
            .spawn_mob(&PRAYER.keeper, 34, [0., 0., 75.], 0., 0, 0)
            .unwrap();
        let a = h.join("Ash", [inner, 0., 0.], 0.);
        let b = h.join("Rowan", [inner + 0.02, 0., 0.], 0.);
        let c = h.join("Ivy", [0., 0., -outer - 0.5], 0.);
        let hp = |h: &Host| [a, b, c].map(|id| h.fight.unit(h.players[&id].unit).hp());
        let before = hp(&h);
        let half = PRAYER.cycle_s * 0.5;
        let release = half - PRAYER.flare_s;
        let tick_at = |s: f32| (s * super::super::TICK_HZ) as u64;
        h.tick = tick_at(release - PRAYER.warning_s) - 1;
        h.tick();
        assert_eq!(phases(&h), [HazardPhase::Warning(0.), quiet]);
        let warning = |h: &mut Host, id: &str| {
            let e = h.take_events().into_iter().find(|e| matches!(
                &e.event, Event::HazardWarning { who, hazard_id, .. } if *who == a && hazard_id == id
            )).unwrap();
            crate::view::log_line(h, a, &e.event).unwrap().0
        };
        assert!(warning(&mut h, sun).contains("out to the aisle"));
        assert_eq!(hp(&h), before);
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut visitor =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, b).unwrap();
        visitor.install_prayer([0.; 3]).unwrap();
        assert_eq!(phases(&visitor), phases(&h));

        h.tick = tick_at(release) - 1;
        h.tick();
        let first = hp(&h);
        assert!(first[0] < before[0]);
        assert_eq!(first[1..], before[1..]);
        h.tick = tick_at(half + release - PRAYER.warning_s) - 1;
        h.tick();
        assert_eq!(phases(&h), [quiet, HazardPhase::Warning(0.)]);
        assert!(warning(&mut h, aisle).contains("inside the sun"));
        h.tick = tick_at(half + release) - 1;
        h.tick();
        let second = hp(&h);
        assert!(second[0] >= first[0] && second[1] < first[1]);
        assert_eq!(second[2], before[2]);
        visitor.apply_tick(&net.tick(&h, &[], 0.), b).unwrap();
        assert_eq!(phases(&visitor), phases(&h));
        h.fight.lay_dead(keeper);
        assert_eq!(phases(&h), [quiet; 2]);
        visitor.apply_tick(&net.tick(&h, &[], 0.), b).unwrap();
        assert_eq!(phases(&visitor), [quiet; 2]);
        h.fight.revive(keeper, 1.);
        assert!(matches!(phases(&h)[1], HazardPhase::Active(_)));

        // The artwork must read the gameplay radius and time, including on guests.
        let art = include_str!("dungeon/veyn/prayer.rs");
        assert!(art.contains("Host::prayer_radii()") && art.contains("host.hazard_phase(id)"));
        assert!(!art.contains("phase_at(") && !art.contains("veyn_prayer.json"));
    }

    #[test]
    fn boss_fields_respect_aggro_off_per_player_and_tick() {
        use crate::intent::Cheat;
        use solvane_rules::fight::{Cause, FightEvent};
        for (keeper, level, release, cause) in [
            (&MIST.keeper, 28, MIST.warning_s, "glasshouse_mist"),
            (
                &PRAYER.keeper,
                34,
                PRAYER.cycle_s * 0.5 - PRAYER.flare_s,
                "false_sanctuary",
            ),
        ] {
            let mut h = host();
            h.install_glasshouse([[0.; 3], [6., 0., 0.]]).unwrap();
            h.install_prayer([0.; 3]).unwrap();
            let boss = h.spawn_mob(keeper, level, [0., 0., 75.], 0., 0, 0).unwrap();
            let a = h.join("Ash", [0.; 3], 0.);
            let b = h.join("Rowan", [0.; 3], 0.);
            let quiet = h.players[&a].unit;
            let exposed = h.players[&b].unit;
            let full = h.fight.unit(quiet).hp();
            h.apply_intent(a, Intent::Cheat(Cheat::AggroOff(true)));
            h.hazard_tick(release + 0.01, HAZARD_DAMAGE_TICK_S);
            assert_eq!(h.fight.unit(quiet).hp(), full);
            assert!(h.take_events().iter().any(|e| matches!(
                &e.event,
                Event::Fight(FightEvent::Hit { user, target, cause: Cause::Status(id), .. })
                    if *user == boss && *target == exposed && id == cause
            )));
            h.apply_intent(a, Intent::Cheat(Cheat::AggroOff(false)));
            h.hazard_tick(release + 0.51, HAZARD_DAMAGE_TICK_S);
            assert!(h.fight.unit(quiet).hp() < full);
        }
    }

    #[test]
    fn glasshouse_mist_alternates_and_stops_for_every_seat() {
        let beds = [[-2.3, 0., 0.], [3.3, 0., 0.]];
        let [west, east] = Host::GLASSHOUSE_BEDS;
        let mut h = host();
        h.install_glasshouse(beds).unwrap();
        assert_eq!(h.hazard_phase(west), Some(HazardPhase::Dormant));
        assert!(h.install_glasshouse(beds).is_err());
        let mut copy = h.mechanisms.hazard_sites[0].zones[0].spec.clone();
        copy.id = "orphan".into();
        assert!(h
            .install_hazard_site("other", beds[0], 10., vec![copy])
            .is_err());

        // Outside aggro range so only a bed can hurt a player. On a mirror
        // the boss is reconstructed before the beds, unlike on this host.
        let keeper = h
            .spawn_mob(&MIST.keeper, 28, [0., 0., 75.], 0., 0, 0)
            .unwrap();
        h.install_built_cover(BuiltCover::new(vec![panel(-2.3, 1.5, 1.0)], 0.));
        let a = h.join("Ash", [0., 0., -40.], 0.);
        h.tick();
        assert_eq!(h.hazard_ticks_processed(), 0);
        h.put_player(a, beds[0], 0.);
        h.tick();
        assert!(matches!(
            h.hazard_phase(west),
            Some(HazardPhase::Warning(_))
        ));
        assert_eq!(h.hazard_phase(east), Some(HazardPhase::Dormant));
        let events = h.take_events();
        let warning = events
            .iter()
            .find(|e| {
                matches!(&e.event,
                    Event::HazardWarning { who, hazard_id, .. } if *who == a && hazard_id == west
                )
            })
            .unwrap();
        assert!(crate::view::log_line(&h, a, &warning.event)
            .unwrap()
            .0
            .contains("blooms"));

        let b = h.join("Rowan", beds[1], 0.);
        let behind = h.join("Sheltered", [-2.3, 0., 2.], 0.);
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, b).unwrap();
        guest.install_glasshouse(beds).unwrap();
        assert_eq!(guest.hazard_phase(west), h.hazard_phase(west));
        let hp = |h: &Host, who| h.fight.unit(h.players[&who].unit).hp();
        let sheltered = hp(&h, behind);
        let (dry_a, dry_b) = (hp(&h, a), hp(&h, b));
        h.tick = (MIST.warning_s * super::super::TICK_HZ) as u64 - 2;
        h.tick();
        assert_eq!(hp(&h, a), dry_a);
        h.tick();
        assert!(matches!(h.hazard_phase(west), Some(HazardPhase::Active(_))));
        assert!(hp(&h, a) < dry_a);
        assert_eq!(hp(&h, behind), sheltered, "mist crossed the herb store wall");
        assert_eq!(hp(&h, b), dry_b);
        guest.apply_tick(&net.tick(&h, &[], 0.), b).unwrap();
        assert_eq!(guest.hazard_phase(west), h.hazard_phase(west));
        let wet_a = hp(&h, a);
        h.tick += (MIST.cycle_s * 0.5 * super::super::TICK_HZ) as u64 - 1;
        h.tick();
        assert_eq!(h.hazard_phase(west), Some(HazardPhase::Dormant));
        assert!(hp(&h, a) >= wet_a);
        assert!(hp(&h, b) < dry_b);

        h.fight
            .harm(keeper, f32::MAX, solvane_rules::fight::Cause::Swing);
        let wet_b = hp(&h, b);
        h.tick();
        guest.apply_tick(&net.tick(&h, &[], 0.), b).unwrap();
        for id in Host::GLASSHOUSE_BEDS {
            assert_eq!(h.hazard_phase(id), Some(HazardPhase::Dormant));
            assert_eq!(guest.hazard_phase(id), h.hazard_phase(id));
        }
        assert!(hp(&h, b) >= wet_b);
    }

    const PYRE_ID: &str = "abbey/pyre";
    const TAPER: Pos = [0., 0., 1.];
    const SUN: Pos = [0., 0., 12.];

    #[test]
    fn everyone_hears_the_war_gong_and_it_is_struck_again_once_it_is_still() {
        const STAND: Pos = [3., 0., 3.];
        let mut h = host();
        h.install_war_gong(STAND).unwrap();
        let ada = h.join("Ada", STAND, 0.);
        let far = h.join("Rowan", [30., 0., 0.], 0.);
        let strike = Intent::Interact(WAR_GONG.into());
        h.apply_intent(far, strike.clone());
        assert_eq!(h.gong_rings(), None, "out of reach");
        assert_eq!(h.mechanism_hint(ada), Some("Strike the war gong"));
        h.apply_intent(ada, strike.clone());
        assert_eq!(h.gong_rings(), Some(0.));
        assert!(h.opened_fixtures().is_empty(), "nothing the world keeps");
        let snap = Publisher::new().snapshot(&h, 0.);
        let mut guest = Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, far).unwrap();
        guest.install_war_gong(STAND).unwrap();
        assert_eq!(guest.gong_rings(), h.gong_rings(), "a guest hears it");
        let ticks = (GONG_RINGS_S * super::super::TICK_HZ) as u64;
        h.tick += ticks / 2;
        h.apply_intent(ada, strike.clone());
        assert!(h.gong_rings().unwrap() > 5., "not while it rings");
        h.tick += ticks;
        assert_eq!(h.gong_rings(), None);
        h.apply_intent(ada, strike);
        assert_eq!(h.gong_rings(), Some(0.));
    }

    #[test]
    fn a_knock_at_the_cupboard_feeds_everybody_who_stands_there() {
        const FRONT: Pos = [0., 1.2, 0.];
        let mut h = host();
        h.install_mechanism(Mechanism::cupboard(FRONT)).unwrap();
        let ada = h.join("Ada", [0., 0., -1.5], 0.);
        let friend = h.join("Rowan", [1., 0., -3.], 0.);
        let far = h.join("Pip", [30., 0., 0.], 0.);
        assert_eq!(h.mechanism_hint(ada), Some("Knock"));
        h.apply_intent(ada, Intent::Interact(CUPBOARD.into()));
        let (since, which) = h.cupboard_party().unwrap();
        assert_eq!(since, 0.);
        let fed = |h: &Host, who| h.fight().has_tag(h.player(who).unwrap().unit, "well_fed");
        let ticks = |s: f32| (s * super::super::TICK_HZ) as u64;
        for _ in 0..ticks(CUPBOARD_BUN_S) - 2 {
            h.tick();
        }
        assert!(!fed(&h, ada), "the bun is still in the air");
        for _ in 0..4 {
            h.tick();
        }
        assert!(fed(&h, ada) && fed(&h, friend) && !fed(&h, far));
        assert_eq!(h.cupboard_party().unwrap().1, which, "one dance to the end");
        assert_eq!(h.mechanism_hint(ada), None, "not while they dance");
        for _ in 0..ticks(CUPBOARD_PARTY_S) {
            h.tick();
        }
        assert_eq!((h.cupboard_party(), h.mechanism_hint(ada)), (None, Some("Knock")));
    }

    #[test]
    fn pyre_clears_ash_for_every_seat_until_the_host_deadline() {
        let mut h = host();
        h.install_built_cover(BuiltCover::new(vec![panel(0., 1.5, 0.)], 0.));
        h.install_pyre(PYRE_ID, TAPER, SUN).unwrap();
        assert!(h.install_pyre(PYRE_ID, TAPER, SUN).is_err());
        let visitor = h.join("Ash", [0., 0., -1.], 0.);
        let walker = h.join("Rowan", SUN, 0.);
        let unit = h.players[&walker].unit;
        let light = Intent::Interact(PYRE_ID.into());
        assert_eq!(h.near_mechanism(visitor), None);
        h.apply_intent(visitor, light.clone()); // through the wall
        h.apply_intent(walker, light.clone()); // at the sun, not the taper
        assert_eq!(h.pyre_remaining(PYRE_ID), 0.);
        let hp = h.fight.unit(unit).hp();
        // Choking ash has no enemy owner. Only God Mode stops it.
        h.apply_intent(walker, Intent::Cheat(crate::intent::Cheat::AggroOff(true)));
        h.tick();
        assert!(h.fight.unit(unit).hp() < hp);
        h.apply_intent(walker, Intent::Cheat(crate::intent::Cheat::AggroOff(false)));
        h.put_player(visitor, TAPER, 0.);
        assert_eq!(h.mechanism_hint(visitor), Some("Light the pyre"));
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, visitor).unwrap();
        guest.install_pyre(PYRE_ID, TAPER, SUN).unwrap();
        guest.apply_intent(visitor, light.clone());
        assert_eq!(guest.pyre_remaining(PYRE_ID), 0., "mirror cannot light it");

        h.apply_intent(visitor, light.clone());
        assert_eq!(h.pyre_remaining(PYRE_ID), 14.);
        assert_eq!(h.pyre_radius(PYRE_ID), 4.8);
        assert!(h.opened_fixtures().is_empty());
        h.tick();
        h.apply_intent(visitor, light.clone());
        assert!(h.pyre_remaining(PYRE_ID) < 14., "cannot top up");
        assert_eq!(h.near_mechanism(visitor), None);
        assert_eq!(h.hazard_phase(PYRE_ID), Some(HazardPhase::Dormant));
        let snap = net.snapshot(&h, 0.);
        let mut late =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, walker).unwrap();
        late.install_pyre(PYRE_ID, TAPER, SUN).unwrap();
        guest.apply_tick(&net.tick(&h, &[], 0.), visitor).unwrap();
        guest.tick();
        for mirror in [&late, &guest] {
            assert_eq!(mirror.pyre_remaining(PYRE_ID), h.pyre_remaining(PYRE_ID));
        }

        // Skip the quiet middle and sample the exact warning and expiry ticks.
        h.tick += 218;
        h.tick();
        assert_eq!(h.pyre_remaining(PYRE_ID), h.pyre_warning(PYRE_ID));
        assert_eq!(h.hazard_phase(PYRE_ID), Some(HazardPhase::Warning(0.)));
        let tick = net.tick(&h, &[], 0.);
        assert!(
            tick.pyre_deadlines.is_empty(),
            "only ignition needs a payload"
        );
        guest.apply_tick(&tick, visitor).unwrap();
        assert_eq!(guest.hazard_phase(PYRE_ID), h.hazard_phase(PYRE_ID));
        let hp = h.fight.unit(unit).hp();
        h.tick += 58;
        h.tick();
        assert!(h.fight.unit(unit).hp() >= hp);
        let warnings = h
            .take_events()
            .into_iter()
            .filter(|e| {
                matches!(&e.event, Event::HazardWarning { who, hazard_id, .. }
                if *who == walker && hazard_id == PYRE_ID)
            })
            .count();
        assert_eq!(warnings, 1);
        h.put_player(visitor, [4.81, 0., 12.], 0.);
        let dry = h.fight.unit(h.players[&visitor].unit).hp();
        h.tick();
        assert_eq!(h.pyre_remaining(PYRE_ID), 0.);
        assert!(h.fight.unit(unit).hp() < hp, "ash returns on expiry");
        assert_eq!(h.fight.unit(h.players[&visitor].unit).hp(), dry);
        guest.apply_tick(&net.tick(&h, &[], 0.), visitor).unwrap();
        assert_eq!(guest.pyre_remaining(PYRE_ID), 0.);
        h.put_player(visitor, TAPER, 0.);
        h.apply_intent(visitor, light);
        assert_eq!(h.pyre_remaining(PYRE_ID), h.pyre_duration(PYRE_ID));
    }

    #[test]
    fn a_wipe_keeps_the_garden_bolt_but_never_refills_the_pyre() {
        let install = |h: &mut Host| {
            h.install_mechanism(
                Mechanism::barred(BAR, [10., 0., 0.], 0., 4., 3., [10., 0., 1.])
                    .with_hint("Slide garden bolt"),
            )
            .unwrap();
            h.install_pyre(PYRE_ID, TAPER, SUN).unwrap();
        };
        let mut h = host();
        install(&mut h);
        let a = h.join("Ash", [10., 0., 1.], 0.);
        let b = h.join("Rowan", SUN, 0.);
        assert_eq!(h.mechanism_hint(a), Some("Slide garden bolt"));
        h.apply_intent(a, Intent::Interact(BAR.into()));
        h.put_player(a, TAPER, 0.);
        h.apply_intent(a, Intent::Interact(PYRE_ID.into()));
        h.tick += 230;
        h.tick();
        assert!(matches!(
            h.hazard_phase(PYRE_ID),
            Some(HazardPhase::Warning(_))
        ));
        for who in [a, b] {
            h.set_home(who, [0., 0., -100.]);
            h.apply_intent(who, Intent::Cheat(crate::intent::Cheat::Die));
            assert!(h.players[&who].dead_since.is_some());
        }
        let left = h.pyre_remaining(PYRE_ID);
        h.tick();
        assert!(h.players.values().all(|p| p.dead_since.is_none()));
        assert!(h.pyre_remaining(PYRE_ID) < left);
        let w = h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test");
        let mut resumed = host();
        resumed.restore_world(&WorldSave::from_json(&w.to_json(), "test").unwrap());
        install(&mut resumed);
        assert_eq!(resumed.pyre_remaining(PYRE_ID), h.pyre_remaining(PYRE_ID));
        assert_eq!(resumed.hazard_phase(PYRE_ID), h.hazard_phase(PYRE_ID));
        assert!(resumed.mechanism_open(BAR));
        resumed.tick += 48;
        assert!(resumed.saved_pyres().is_empty());
        let back = resumed.join("Bea", TAPER, 0.);
        resumed.apply_intent(back, Intent::Interact(PYRE_ID.into()));
        assert_eq!(resumed.pyre_remaining(PYRE_ID), 14.);
        assert_eq!(resumed.opened_fixtures(), &[BAR]);
    }

    #[test]
    fn a_sluice_survives_rejoin_without_rearming_its_cache() {
        use solvane_rules::sluice::END;
        const HANDLE: &str = "ossuary/release";
        const CACHE: &str = "ossuary/memory";
        let install = |h: &mut Host| {
            h.install_sluice(
                (HANDLE, [0.; 3]),
                (CACHE, [10., 0., 0.]),
                true,
            )
            .unwrap()
        };
        let mut h = host();
        install(&mut h);
        assert!(h
            .install_sluice(("other", [0.; 3]), ("box", [1.; 3]), false)
            .is_err());
        let me = h.join("Ash", [0.; 3], 0.);
        let other = h.join("Rowan", [10., 0., 0.], 0.);
        let pull = Intent::Interact(HANDLE.into());
        let claim = Intent::Interact(CACHE.into());
        h.apply_intent(other, pull.clone());
        assert_eq!(h.sluice(), Cycle::default(), "remote pull");
        assert_eq!(h.mechanism_hint(me), Some("Release the sluice"));
        h.apply_intent(me, pull.clone());
        h.tick();
        h.apply_intent(me, pull.clone());
        h.apply_intent(other, claim.clone());
        assert!(h.opened_fixtures().is_empty());
        assert_eq!(h.sluice().tick(), 1);
        assert_eq!(h.near_mechanism(me), None);
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, other).unwrap();
        install(&mut guest);
        guest.tick();
        assert_eq!(guest.sluice(), h.sluice(), "mirror must not advance");
        let save = |h: &Host| {
            h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test")
                .to_json()
        };
        let mut resumed = host();
        resumed.restore_world(&WorldSave::from_json(&save(&h), "test").unwrap());
        install(&mut resumed);
        assert_eq!(resumed.sluice(), h.sluice());
        h.tick();
        let wet = net.tick(&h, &[], 0.);
        guest.apply_tick(&wet, other).unwrap();
        assert_eq!(guest.sluice(), h.sluice());
        for _ in 2..END {
            h.sluice_tick();
        }
        assert!(h.sluice().revealed());
        h.apply_intent(other, claim.clone());
        let late = net.snapshot(&h, 0.);
        assert_eq!(late.sluice, h.sluice());
        let finished = net.tick(&h, &[], 0.);
        assert_eq!(finished.sluice, Some(h.sluice()));
        assert_eq!(finished.opened_fixtures, [CACHE]);
        guest.apply_tick(&finished, other).unwrap();
        guest.sync_sluice(wet.sluice.unwrap());
        assert_eq!(guest.sluice(), h.sluice());
        assert!(guest.mechanism_open(CACHE));
        assert!(net.tick(&h, &[], 0.).sluice.is_none());
        h.apply_intent(me, pull);
        assert_eq!(h.sluice().release(), 2);
        let mut reloaded = host();
        install(&mut reloaded);
        reloaded.restore_world(&WorldSave::from_json(&save(&h), "test").unwrap());
        let visitor = reloaded.join("Bea", [10., 0., 0.], 0.);
        let had = reloaded.players[&visitor].inventory.clone();
        reloaded.apply_intent(visitor, claim);
        assert_eq!(reloaded.sluice(), h.sluice());
        assert_eq!(reloaded.players[&visitor].inventory, had);
        assert_eq!(reloaded.opened_fixtures(), &[CACHE]);
    }

    #[test]
    fn fixture_changes_stay_authoritative() {
        let mut h = host();
        let me = h.join("Ava", [1., 0., 0.], 0.);
        let other = h.join("Bea", [-1., 0., 0.], 0.);
        let keyed = || Mechanism::progress_door("vault", [0.; 3], 90., 3., 3., "box", "brass key");
        h.install_mechanism(keyed()).unwrap();
        let p = h.players[&me].unit;
        let q = h.players[&other].unit;
        assert!(!h.fight.sees(p, q), "solid door");
        h.apply_intent(me, Intent::Interact("vault".into()));
        assert!(!h.mechanism_open("vault"));
        h.install_mechanism(Mechanism::key_source("box", [1., 0., 1.], "Take brass key", "brass key"))
            .unwrap();
        h.install_mechanism(Mechanism::chest("urn", [1., 0., 2.], goods("pearl")))
            .unwrap();
        h.apply_intent(other, Intent::Interact("box".into()));
        assert!(!h.mechanism_open("box"), "no key through a door");
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut mirror =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, other).unwrap();
        mirror.install_mechanism(keyed()).unwrap();
        mirror.apply_intent(other, Intent::Interact("vault".into()));
        assert!(!mirror.mechanism_open("vault"));
        h.apply_intent(me, Intent::Interact("box".into()));
        h.apply_intent(me, Intent::Interact("box".into()));
        for who in [me, other, me] {
            h.apply_intent(who, Intent::Interact("vault".into()));
            h.apply_intent(who, Intent::Interact("urn".into()));
        }
        assert!(h.fight.sees(p, q));
        assert_eq!(h.opened_fixtures(), &["box", "vault", "urn"]);
        assert!(carried_key(&h.players[&me].inventory, "pearl").is_some());
        assert!(carried_key(&h.players[&other].inventory, "pearl").is_none());
        let tick = net.tick(&h, &[], 0.);
        mirror.apply_tick(&tick, other).unwrap();
        assert_eq!(h.opened_fixtures(), mirror.opened_fixtures());
        assert!(mirror.fight.sees(p, q));
        assert!(net.tick(&h, &[], 0.).opened_fixtures.is_empty());
        assert!(h.leave(other));
        let snap = net.snapshot(&h, 0.);
        let late =
            Host::from_snapshot(h.rules, OpenGround, "Keep", vec![], None, &snap, me).unwrap();
        assert_eq!(h.opened_fixtures(), late.opened_fixtures());
        let world = h.world_save(WorldSave::new("Keep", "test", 0), 0., 0, "test");
        let mut resumed = host();
        resumed.restore_world(&WorldSave::from_json(&world.to_json(), "test").unwrap());
        resumed.install_mechanism(keyed()).unwrap();
        assert!(resumed.mechanism_open("vault"));
        assert!(!host().mechanism_open("vault"));
        let src = include_str!("host.rs");
        assert!(src.contains("Intent::Interact(id) => self.interact(who, &id)"));
        let controls = concat!(include_str!("main.rs"), include_str!("play_loop.rs"));
        assert!(controls.contains("Intent::Interact(id.into())"));
        assert!(controls.contains("s.clicked(entity)") && controls.contains("hinges.request("));
        assert!(include_str!("doors.rs").contains("Intent::OpenDoor("));
        for sibling in [
            src,
            include_str!("host_net.rs"),
            include_str!("host_save.rs"),
            concat!(include_str!("main.rs"), include_str!("play_loop.rs")),
            include_str!("doors.rs"),
        ] {
            assert!(
                !sibling.contains(".mechanisms."),
                "a sibling reached past the fixture API"
            );
        }
    }

    #[test]
    fn grate_admits_sight_blocks_crossing_and_reach_and_never_opens() {
        let mut h = host();
        let outside_pos = [0., 0., -1.0];
        let inside_pos = [0., 0., 1.2];
        let ada = h.join("Ada", outside_pos, 0.);
        let bea = h.join("Bea", inside_pos, 180.);
        let p = h.players[&ada].unit;
        let q = h.players[&bea].unit;

        // 2.5 m portcullis grate fitted between solid masonry jamb piers.
        h.install_mechanism(Mechanism::grate("delve/grate", [0.; 3], 0., 2.6, 3.1))
            .unwrap();
        h.install_mechanism(Mechanism::chest(
            "delve/behind_bars",
            [0., 0., 1.0],
            goods("relic"),
        ))
        .unwrap();
        let jambs = BuiltCover::new(
            vec![
                SolidBox {
                    center: [-2.75, 1.5, 0.],
                    half: [1.5, 2.0, 0.6],
                    yaw_deg: 0.,
                    pitch_deg: 0.,
                },
                SolidBox {
                    center: [2.75, 1.5, 0.],
                    half: [1.5, 2.0, 0.6],
                    yaw_deg: 0.,
                    pitch_deg: 0.,
                },
            ],
            0.,
        );
        h.install_built_cover(jambs);

        assert!(h.fight.sees(p, q), "permanent grate must transmit sight");
        assert_eq!(h.near_mechanism(ada), None, "grate shows no prompt and blocks reach behind it");
        assert_eq!(h.mechanism_hint(ada), None);
        assert_ne!(
            h.routes.steer(p, outside_pos, inside_pos, inside_pos, false),
            inside_pos,
            "grate blocks direct crossing"
        );
        // Attempting to interact with the grate or reach through it fails cleanly.
        h.apply_intent(ada, Intent::Interact("delve/grate".into()));
        h.apply_intent(ada, Intent::Interact("delve/behind_bars".into()));
        assert!(!h.mechanism_open("delve/grate"));
        assert!(!h.mechanism_open("delve/behind_bars"));

        // Even if restored data contained the grate ID, the grate stays closed.
        h.restore_fixtures(&["delve/grate".into()]);
        assert_ne!(
            h.routes.steer(p, outside_pos, inside_pos, inside_pos, false),
            inside_pos,
            "permanent grate must never open"
        );
    }

    #[test]
    fn progress_key_shared_lifecycle_and_one_to_one_binding() {
        const SRC: &str = "amber_weir_cistern/key_source_0";
        const DOOR: &str = "amber_weir_cistern/keyed_door_0";
        const RET: &str = "amber_weir_cistern/barred_return_0";
        const RELIQ: &str = "amber_weir_cistern/climax_reliquary";

        let install = |h: &mut Host| {
            h.install_mechanism(Mechanism::key_source(
                SRC,
                [10., 0., 0.],
                "Take Sluice Gate Key",
                "Sluice Gate Key",
            ))
            .unwrap();
            h.install_mechanism(Mechanism::progress_door(
                DOOR,
                [0., 0., 0.],
                0.,
                2.6,
                3.1,
                SRC,
                "Sluice Gate Key",
            ))
            .unwrap();
            h.install_mechanism(Mechanism::barred(
                RET,
                [0., 0., -8.],
                0.,
                2.6,
                3.1,
                [0., 0., -6.5],
            ))
            .unwrap();
            h.install_mechanism(Mechanism::chest(
                RELIQ,
                [0., 0., 2.0],
                goods("sluice_glass_seal"),
            ))
            .unwrap();
        };

        let mut h = host();
        install(&mut h);
        // 1-to-1 binding: binding a second door to the same key source fails.
        assert!(h
            .install_mechanism(Mechanism::progress_door(
                "amber_weir_cistern/second_door",
                [5., 0., 0.],
                0.,
                2.6,
                3.1,
                SRC,
                "Sluice Gate Key",
            ))
            .is_err());

        let finder = h.join("Ada", [10., 0., -1.0], 0.);
        let opener = h.join("Bea", [0., 0., -1.0], 0.);
        let inside_watch = h.join("Cid", [0., 0., 1.5], 180.);
        let u_open = h.players[&opener].unit;
        let u_in = h.players[&inside_watch].unit;

        // Fresh world: door locked & opaque, barred return shut, key unfound.
        assert!(!h.mechanism_open(SRC));
        assert!(!h.mechanism_open(DOOR));
        assert!(!h.mechanism_open(RET));
        assert!(!h.fight.sees(u_open, u_in), "locked progress door blocks sight");
        assert_eq!(h.mechanism_hint(opener), Some("Requires Sluice Gate Key"));
        h.apply_intent(opener, Intent::Interact(DOOR.into()));
        assert!(!h.mechanism_open(DOOR));

        // Fill finder's bag completely to prove progression keys never fail on full packs.
        {
            let inv = &mut h.players.get_mut(&finder).unwrap().inventory;
            for i in 0..=inv.cells().len() {
                if super::super::items::take_loot(h.rules, inv, goods(&format!("junk{i}")), 1)
                    .is_err()
                {
                    break;
                }
            }
        }

        // 1. Finder claims key source (party notified) and LEAVES before unlocking.
        assert_eq!(h.mechanism_hint(finder), Some("Take Sluice Gate Key"));
        h.apply_intent(finder, Intent::Interact(SRC.into()));
        assert!(h.mechanism_open(SRC));
        let found_events: Vec<_> = h
            .take_events()
            .into_iter()
            .filter(|e| {
                matches!(
                    &e.event,
                    Event::ProgressKeyFound {
                        who,
                        finder: name,
                        fixture_id,
                        key_name,
                        ..
                    } if *who == finder && name == "Ada" && fixture_id == SRC && key_name == "Sluice Gate Key"
                )
            })
            .collect();
        assert_eq!(found_events.len(), 1, "party must be notified once");

        // Replay / double-interact on key source is idempotent and emits no duplicate event.
        h.apply_intent(finder, Intent::Interact(SRC.into()));
        assert!(h
            .take_events()
            .iter()
            .all(|e| !matches!(e.event, Event::ProgressKeyFound { .. })));
        assert_eq!(
            h.opened_fixtures().iter().filter(|id| id.as_str() == SRC).count(),
            1
        );

        // Finder disconnects before anyone opens the door!
        assert!(h.leave(finder));

        // 2. Player B walks up to the bound door and opens it cleanly.
        assert_eq!(h.mechanism_hint(opener), Some("Unlock door"));
        h.apply_intent(opener, Intent::Interact(DOOR.into()));
        assert!(h.mechanism_open(DOOR));
        assert!(h.fight.sees(u_open, u_in), "opened progress door admits sight");

        // 3. Replay / double-interact on door and reliquary cannot duplicate rewards.
        h.apply_intent(opener, Intent::Interact(DOOR.into()));
        h.put_player(opener, [0., 0., 1.8], 0.);
        h.apply_intent(opener, Intent::Interact(RELIQ.into()));
        h.apply_intent(opener, Intent::Interact(RELIQ.into()));
        h.apply_intent(inside_watch, Intent::Interact(RELIQ.into()));
        assert!(carried_key(&h.players[&opener].inventory, "sluice_glass_seal").is_some());
        assert!(carried_key(&h.players[&inside_watch].inventory, "sluice_glass_seal").is_none());

        // Pull barred return lever from inside.
        h.put_player(opener, [0., 0., -6.5], 0.);
        h.apply_intent(opener, Intent::Interact(RET.into()));
        assert!(h.mechanism_open(RET));

        // 4. Late joiner sees key source, door, reliquary and barred return already open.
        let mut net = Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut late =
            Host::from_snapshot(h.rules, OpenGround, "Cistern", vec![], None, &snap, opener)
                .unwrap();
        install(&mut late);
        for id in [SRC, DOOR, RELIQ, RET] {
            assert!(late.mechanism_open(id), "late joiner missing {id}");
        }

        // 5. Save & reload preserves all opened progression fixtures.
        let saved = h.world_save(WorldSave::new("Cistern", "test", 0), 0., 0, "test");
        let mut reloaded = host();
        reloaded.restore_world(&WorldSave::from_json(&saved.to_json(), "test").unwrap());
        install(&mut reloaded);
        for id in [SRC, DOOR, RELIQ, RET] {
            assert!(reloaded.mechanism_open(id), "reload lost {id}");
        }

        // 6. Fresh world starts locked, key unfound, barred return shut.
        let mut fresh = host();
        install(&mut fresh);
        for id in [SRC, DOOR, RELIQ, RET] {
            assert!(!fresh.mechanism_open(id), "fresh world leaked {id}");
        }
    }
}
