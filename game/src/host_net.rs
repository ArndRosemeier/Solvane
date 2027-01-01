//! Co-op (alpha M6): the host's world on its guests' screens.
//!
//! The host runs the world; a guest runs a copy of the same [`Host`] that
//! never ticks (`mirror`). Both build every unit from the same data (a mob
//! from the bestiary, a player from their class and things, a pet from its
//! template), so only what changes travels:
//!
//! - [`WorldSnap`]: the whole world, when a guest arrives (and when the relay
//!   asks for one). [`Host::from_snapshot`] builds the guest's copy from it.
//! - [`NetTick`]: one rules tick: the event stream (the same one that drives
//!   animation, effects, sound and the log on the host), units born, the fight
//!   state of units that changed ([`UnitMirror`]), where bodies are
//!   ([`Seen`]), and players' things, mobs' deaths and corpses' loot when
//!   they change. [`Publisher`] makes them on the host from what it last
//!   sent; [`Host::apply_tick`] puts them on the guest's copy.
//!
//! A guest moves its own character (`session.json` net: guests predict only
//! their own movement) and says where it went ([`crate::intent::Intent::Moved`]);
//! everything else it asks for goes to the host as intents. The host's word
//! on its own character comes back as events: put at home after dying
//! ([`Event::PutAt`]), a knockback or charge (`FightEvent::Moved`).
//!
//! Units far from every player (`session.json` net.near_radius) are sent
//! less often (snapshot_hz_far); near ones every tick.

use super::mechanisms::DoorSignal;
use super::{
    Avatar, Corpse, Doorway, Event, Host, Kit, Mob, MobOrder, PlayerLook, Stamped, WildWay,
};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_areas::Site;
use solvane_base::flat;
use solvane_rules::fight::mirror::UnitMirror;
use solvane_rules::fight::{FightEvent, Space};
use solvane_rules::inventory::Inventory;
use solvane_rules::happenings::EventsState;
use solvane_rules::sluice::Cycle;
use solvane_rules::world_rules::LifeAct;
use solvane_rules::{Rules, Side, UnitId};
use std::collections::{BTreeMap, BTreeSet};

/// A body further than this from where the host last said it is jumps there
/// instead of running (metres).
pub const FOLLOW_JUMP_M: f32 = 8.0;

/// A player as other players need them: who they are, what they carry and
/// wear, how they look.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AvatarNet {
    pub name: String,
    pub kit: Kit,
    #[serde(default)]
    pub ride: super::riding::Ride,
    pub inventory: Inventory,
    pub home: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dead_since: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// The region of the map they stand in.
    #[serde(default)]
    pub region: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<PlayerLook>,
    /// The held move forward (backing up shows on other screens).
    #[serde(default)]
    pub forward: f32,
    /// On a wall or pulling up onto a ledge (their clips on other screens).
    #[serde(default, skip_serializing_if = "is_still")]
    pub climb: super::Climbing,
    /// Off the ground: jumping or falling (their clips on other screens).
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_air: bool,
    /// Augments being changed (the bar on their own screen).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub respec: Option<super::host_augments::Respec>,
    /// What they sold lately (their buy-back list at vendors).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buyback: Vec<super::trade::Sold>,
    /// A trade with another player (both avatars carry the same table).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exchange: Option<super::exchange::Exchange>,
}

fn is_still(c: &super::Climbing) -> bool {
    !c.holding()
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A mob as a guest needs it besides its fight state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MobNet {
    pub unit: UnitId,
    pub creature: String,
    pub level: u32,
    pub camp: usize,
    pub variant: usize,
    pub home: [f32; 3],
    pub home_yaw: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dead_since: Option<f32>,
    #[serde(default)]
    pub gone: bool,
    #[serde(default)]
    pub returning: bool,
    #[serde(default)]
    pub respawn_at: f32,
    /// A wild animal (the host's herds move it), and how it meets people.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wild: Option<WildWay>,
    /// What it is doing in its camp (sitting, sleeping, on watch).
    #[serde(default, skip_serializing_if = "LifeAct::is_idle")]
    pub act: LifeAct,
    /// A veteran: the seed the guest makes its name and sheet from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub veteran: Option<u64>,
    /// The seed of the weapon it carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arms: Option<u64>,
    /// How far its body reaches from its middle (m), when it is not a person's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub girth_m: Option<f32>,
    /// On the wing to another place (host_flight.rs).
    #[serde(default, skip_serializing_if = "is_false")]
    pub aloft: bool,
    /// High over the land on its way across it (host_overflight.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wing: Option<super::overflight::Wing>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub underground: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub perched: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub lantern: bool,
    /// It waits under the roof, or came down from there (host_hangs.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hangs: Option<super::hangs::Hangs>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub watch: bool,
    /// The side it fights for in a place with two (host_sides.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<super::sides::SideId>,
}

/// How a unit came into the world, so a guest makes the same one (in unit
/// order: ids never move).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum Born {
    Mob {
        mob: MobNet,
    },
    Player {
        who: PlayerId,
        avatar: Box<AvatarNet>,
    },
    /// A player who has left: the unit stays (dead), the player is gone.
    Departed {
        avatar: Box<AvatarNet>,
    },
    Pet {
        owner: UnitId,
        kind: String,
    },
    /// A mob unit slot currently parked in the free pool (empty placeholder).
    Parked,
}

/// Where a body stands, which way it faces and how fast it moves: x, y, z,
/// yaw (degrees), speed (m/s).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seen(pub [f32; 5]);

impl Seen {
    pub(super) fn new(feet: [f32; 3], yaw: f32, speed: f32) -> Self {
        let q = |v: f32, s: f32| (v / s).round() * s;
        Seen([
            q(feet[0], 0.01),
            q(feet[1], 0.01),
            q(feet[2], 0.01),
            q(yaw.rem_euclid(360.0), 1.0),
            q(speed, 0.1),
        ])
    }
    pub fn feet(&self) -> [f32; 3] {
        [self.0[0], self.0[1], self.0[2]]
    }
    pub fn yaw(&self) -> f32 {
        self.0[3]
    }
    pub fn speed(&self) -> f32 {
        self.0[4]
    }
}

/// The whole world, for a guest arriving.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldSnap {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) lane: Option<super::apprentice::Lane>,
    #[serde(
        default,
        skip_serializing_if = "solvane_rules::data::Challenge::is_normal"
    )]
    pub difficulty: solvane_rules::data::Challenge,
    /// The host's XP multiplier (`Host::xp_rate`), for what a guest is shown.
    pub xp_rate: f32,
    pub tick: u64,
    pub fight_s: f32,
    pub born: Vec<Born>,
    pub units: Vec<UnitMirror>,
    pub seen: Vec<(UnitId, Seen)>,
    pub corpses: Vec<(UnitId, Vec<Corpse>)>,
    pub doorways: Vec<Doorway>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opened_fixtures: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub door_stands: BTreeMap<String, solvane_rules::save::DoorStand>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fronts: Vec<super::front::FrontNet>,
    /// Which sides of a place lost somebody to the players (host_sides.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sides: Vec<[bool; 2]>,
    /// Who is home in the places that change hands (host_holders.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holders: Vec<super::holders::Home>,
    /// What birds circle over (host_birds.rs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub carrion: Vec<super::birds::Carrion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hoist_runs: Vec<crate::dungeon::hoist::clock::Run>,
    /// Full pulse checkpoint for a new guest, including an already drained site.
    #[serde(default)]
    pub sluice: Cycle,
    /// Absolute host ticks. The existing tick stream drives the guest's view.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pyre_deadlines: BTreeMap<String, u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) door_signals: Vec<DoorSignal>,
    /// The world clock (seconds of world time), for the sky.
    pub clock_s: f64,
    /// One weather everywhere, where the host's world has it so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forced_weather: Option<crate::weather::WeatherOverride>,
    /// What players bought off the vendors' tables today.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sold_off: Vec<solvane_rules::trade::SoldOff>,
    /// The world event under way and the craters of fallen stars.
    #[serde(default, skip_serializing_if = "EventsState::is_empty")]
    pub events_state: EventsState,
}

/// One rules tick of the host's world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct NetTick {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) lane: Option<super::apprentice::Lane>,
    /// The war fronts, when one of them changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) fronts: Option<Vec<super::front::FrontNet>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) sides: Option<Vec<[bool; 2]>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) holders: Option<Vec<super::holders::Home>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) carrion: Option<Vec<super::birds::Carrion>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hoist_runs: Option<Vec<crate::dungeon::hoist::clock::Run>>,
    #[serde(
        default,
        skip_serializing_if = "solvane_rules::data::Challenge::is_normal"
    )]
    pub difficulty: solvane_rules::data::Challenge,
    #[serde(rename = "n")]
    pub tick: u64,
    #[serde(rename = "t")]
    pub fight_s: f32,
    #[serde(rename = "ev", default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Stamped>,
    #[serde(rename = "b", default, skip_serializing_if = "Vec::is_empty")]
    pub born: Vec<Born>,
    #[serde(rename = "u", default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<(UnitId, UnitMirror)>,
    #[serde(rename = "s", default, skip_serializing_if = "Vec::is_empty")]
    pub seen: Vec<(UnitId, Seen)>,
    #[serde(rename = "m", default, skip_serializing_if = "Vec::is_empty")]
    pub mobs: Vec<MobNet>,
    #[serde(rename = "p", default, skip_serializing_if = "Vec::is_empty")]
    pub players: Vec<(PlayerId, AvatarNet)>,
    #[serde(rename = "l", default, skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<PlayerId>,
    /// Players whose held move changed (and nothing else about them).
    #[serde(rename = "f", default, skip_serializing_if = "Vec::is_empty")]
    pub forward: Vec<(PlayerId, f32)>,
    /// Mounting progress changes every tick. Keep it separate from inventory.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rides: Vec<(PlayerId, super::riding::Ride)>,
    /// Who left the ground, and who came down again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub in_air: Vec<(PlayerId, bool)>,
    #[serde(rename = "c", default, skip_serializing_if = "Vec::is_empty")]
    pub corpses: Vec<(UnitId, Option<Vec<Corpse>>)>,
    /// The list only grows. A door that was shut again says so in `door_stands`.
    #[serde(rename = "o", default, skip_serializing_if = "Vec::is_empty")]
    pub opened_fixtures: Vec<String>,
    /// How the doors that can be shut again stand, all of them, when one of them moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub door_stands: Option<BTreeMap<String, solvane_rules::save::DoorStand>>,
    /// A changed checkpoint, including the final tick of a release.
    #[serde(rename = "w", default, skip_serializing_if = "Option::is_none")]
    pub sluice: Option<Cycle>,
    /// Send only when a taper is lit. Expiration needs no further message.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pyre_deadlines: BTreeMap<String, u64>,
    /// New clicks only. Every seat expires these on the host clock.
    #[serde(rename = "d", default, skip_serializing_if = "Vec::is_empty")]
    pub(super) door_signals: Vec<DoorSignal>,
    /// The world clock, about once a second.
    #[serde(rename = "k", default, skip_serializing_if = "Option::is_none")]
    pub clock_s: Option<f64>,
    /// Beside the clock: one weather everywhere, or none forced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forced_weather: Option<crate::weather::WeatherOverride>,
    /// The world event under way and the craters, when they change.
    #[serde(rename = "e", default, skip_serializing_if = "Option::is_none")]
    pub events_state: Option<EventsState>,
}

pub(super) fn avatar_net(p: &Avatar) -> AvatarNet {
    AvatarNet {
        name: p.name.clone(),
        kit: p.kit.clone(),
        ride: p.ride,
        inventory: p.inventory.clone(),
        home: p.home,
        dead_since: p.dead_since,
        site: p.site.clone(),
        region: p.region.clone(),
        look: p.look.clone(),
        forward: p.forward,
        climb: p.climb,
        in_air: !p.grounded,
        respec: p.respec.clone(),
        buyback: p.buyback.clone(),
        exchange: p.exchange.clone(),
    }
}

pub(super) fn mob_net(host: &Host, m: &Mob) -> MobNet {
    MobNet {
        unit: m.unit,
        creature: m.creature.clone(),
        level: m.level,
        camp: m.camp,
        variant: m.variant,
        // A wild animal's home moves with its herd all the time: a guest
        // has no use for it (its place comes in `seen`).
        home: if m.wild.is_some() { [0.0; 3] } else { m.home },
        home_yaw: if m.wild.is_some() { 0.0 } else { m.home_yaw },
        dead_since: m.dead_since,
        gone: m.gone(),
        returning: m.returning,
        // (Infinite while a wild animal's unit is parked: JSON has no such number.)
        respawn_at: if m.respawn_at.is_finite() {
            m.respawn_at
        } else {
            PARKED
        },
        wild: m.wild,
        act: m.act,
        veteran: m.veteran,
        arms: m.arms,
        girth_m: (m.girth_m != super::host_room::PERSON_M).then_some(m.girth_m),
        aloft: m.aloft,
        wing: m.wing,
        underground: m.underground,
        perched: m.perched,
        lantern: m.lantern,
        hangs: m.hangs,
        watch: host.camps.get(m.camp).is_some_and(|c| c.is_watch()),
        side: host.side_of(m.unit),
    }
}

/// Wire sentinel emitted when a lazy camp mob is dematerialized and parked
/// back into the free-slot pool (empty `creature`, `gone: true`, `PARKED`).
fn parked_mob_net(unit: UnitId, now: f32) -> MobNet {
    MobNet {
        unit,
        creature: String::new(),
        level: 0,
        camp: usize::MAX,
        variant: 0,
        home: [0.0; 3],
        home_yaw: 0.0,
        dead_since: Some(now),
        gone: true,
        returning: false,
        respawn_at: PARKED,
        wild: None,
        act: LifeAct::Idle,
        veteran: None,
        arms: None,
        girth_m: None,
        aloft: false,
        wing: None,
        underground: false,
        perched: false,
        lantern: false,
        hangs: None,
        watch: false,
        side: None,
    }
}

fn is_parked_camp_mob(m: &MobNet) -> bool {
    m.gone && m.respawn_at == PARKED && m.wild.is_none() && m.creature.is_empty()
}

fn mob_identity_changed(old: &MobNet, cur: &Mob) -> bool {
    old.creature != cur.creature
        || old.level != cur.level
        || old.camp != cur.camp
        || old.variant != cur.variant
        || old.wild != cur.wild
        || old.underground != cur.underground
        || old.perched != cur.perched
        || old.lantern != cur.lantern
}

/// `respawn_at` of a parked unit on the wire.
const PARKED: f32 = -1.0;

/// A sent copy is due again: far units every `FAR_EVERY` ticks.
const FAR_EVERY: u64 = 5;

/// The host's side: what each tick sends, from what was sent before.
#[derive(Default)]
pub struct Publisher {
    hoists_sent: Option<Vec<crate::dungeon::hoist::clock::Run>>,
    fronts_sent: Option<Vec<super::front::FrontNet>>,
    sides_sent: Option<Vec<[bool; 2]>>,
    holders_sent: Option<Vec<super::holders::Home>>,
    carrion_sent: Option<Vec<super::birds::Carrion>>,
    born: usize,
    units: Vec<Option<UnitMirror>>,
    seen: BTreeMap<UnitId, Seen>,
    mobs: BTreeMap<UnitId, MobNet>,
    /// Mobs that were awake (`!m.gone`) on the previous snapshot or tick.
    awake_last: BTreeSet<UnitId>,
    /// Non-mob units (players, departed players, pets until their final state).
    non_mobs: BTreeSet<UnitId>,
    /// Gone mobs whose final `UnitMirror` waits for the next `due_far` tick.
    pending_units: BTreeSet<UnitId>,
    players: BTreeMap<PlayerId, AvatarNet>,
    corpses: BTreeMap<UnitId, Vec<Corpse>>,
    clock_sent: Option<u64>,
    /// Mutate only via Publisher::tick after the first snapshot sets the baseline.
    fixtures_sent: Option<(usize, Cycle)>,
    /// `Host::door_turns` when the doors were last sent.
    doors_sent: Option<usize>,
    events_sent: Option<EventsState>,
    pyres_sent: BTreeMap<String, u64>,
    last_door_sent: Option<DoorSignal>,
    /// Bytes sent so far in each part of the ticks (`ev`, `u`, `s`, ...),
    /// and in snapshots (`snap`): where the bandwidth goes.
    pub parts: BTreeMap<&'static str, u64>,
}

impl Publisher {
    fn count(&mut self, part: &'static str, v: &impl Serialize) {
        *self.parts.entry(part).or_default() += solvane_coop::json_size(v);
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn has_baseline(&self) -> bool {
        self.clock_sent.is_some()
    }

    /// The whole world now. What follows is sent from here on.
    pub fn snapshot(&mut self, host: &Host, clock_s: f64) -> WorldSnap {
        let n = host.fight.units().len();
        let born: Vec<Born> = (0..n).map(|u| host.born_of(u)).collect();
        let units: Vec<UnitMirror> = (0..n).map(|u| host.fight.mirror(u)).collect();
        let seen: Vec<(UnitId, Seen)> = (0..n)
            .filter_map(|u| host.seen_of(u).map(|s| (u, s)))
            .collect();
        self.born = n;
        self.units = (0..n)
            .map(|u| {
                if host.parked_slots.contains_key(&u) {
                    None
                } else {
                    Some(units[u].clone())
                }
            })
            .collect();
        self.seen = seen.iter().copied().collect();
        self.mobs = host
            .mobs
            .values()
            .map(|m| (m.unit, mob_net(host, m)))
            .collect();
        self.awake_last.clone_from(host.mobs.awake());
        self.non_mobs = (0..n)
            .filter(|u| !host.mobs.contains_key(u) && !host.parked_slots.contains_key(u))
            .collect();
        self.pending_units.clear();
        self.players = host
            .players
            .iter()
            .map(|(w, p)| (*w, avatar_net(p)))
            .collect();
        self.corpses = host.corpses.clone();
        self.clock_sent = Some(host.tick);
        let snap = WorldSnap {
            lane: host.hunt.lane,
            difficulty: host.fight.difficulty(),
            xp_rate: host.xp_rate,
            tick: host.tick,
            fight_s: host.fight.time(),
            born,
            units,
            seen,
            corpses: host.corpses.iter().map(|(u, c)| (*u, c.clone())).collect(),
            doorways: host.doorways().to_vec(),
            opened_fixtures: host.opened_fixtures().to_vec(),
            door_stands: host.door_stands().clone(),
            fronts: host.fronts_net(),
            sides: host.sides_net(),
            holders: host.holders_net(),
            carrion: host.carrion().to_vec(),
            hoist_runs: host.hoist_runs.clone(),
            sluice: host.sluice(),
            pyre_deadlines: host.pyre_deadlines().clone(),
            door_signals: host.door_signals().to_vec(),
            clock_s,
            forced_weather: host.forced_weather(),
            sold_off: host.sold_off(),
            events_state: host.events().clone(),
        };
        // A later snapshot may be for one new guest only. Do not consume
        // a pending cache claim or the final drain for existing guests.
        if self.fixtures_sent.is_none() {
            self.pyres_sent.clone_from(&snap.pyre_deadlines);
            self.last_door_sent = snap.door_signals.last().copied();
        }
        self.hoists_sent.get_or_insert_with(|| snap.hoist_runs.clone());
        self.fronts_sent.get_or_insert_with(|| snap.fronts.clone());
        self.sides_sent.get_or_insert_with(|| snap.sides.clone());
        self.holders_sent.get_or_insert_with(|| snap.holders.clone());
        self.carrion_sent.get_or_insert_with(|| snap.carrion.clone());
        self.events_sent.get_or_insert_with(|| snap.events_state.clone());
        self.fixtures_sent
            .get_or_insert((snap.opened_fixtures.len(), snap.sluice));
        self.doors_sent.get_or_insert(host.door_turns());
        snap
    }

    fn publish_fixtures(&mut self, host: &Host, t: &mut NetTick) {
        if self.events_sent.as_ref() != Some(host.events()) {
            self.events_sent = Some(host.events().clone());
            t.events_state.clone_from(&self.events_sent);
            self.count("e", &t.events_state);
        }
        let sent = self.hoists_sent.get_or_insert_with(Vec::new);
        if *sent != host.hoist_runs {
            sent.clone_from(&host.hoist_runs);
            t.hoist_runs = Some(sent.clone());
        }
        let fronts = host.fronts_net();
        if self.fronts_sent.as_ref() != Some(&fronts) {
            self.fronts_sent = Some(fronts.clone());
            t.fronts = Some(fronts);
        }
        let sides = host.sides_net();
        if self.sides_sent.as_ref() != Some(&sides) {
            self.sides_sent = Some(sides.clone());
            t.sides = Some(sides);
        }
        let holders = host.holders_net();
        if self.holders_sent.as_ref() != Some(&holders) {
            self.holders_sent = Some(holders.clone());
            t.holders = Some(holders);
        }
        if self.carrion_sent.as_deref() != Some(host.carrion()) {
            self.carrion_sent = Some(host.carrion().to_vec());
            t.carrion.clone_from(&self.carrion_sent);
        }
        let turns = host.door_turns();
        if self.doors_sent.replace(turns).unwrap_or_default() != turns {
            t.door_stands = Some(host.door_stands().clone());
            self.count("door_stands", &t.door_stands);
        }
        let opened = host.opened_fixtures();
        let sluice = host.sluice();
        let (sent, previous) = self
            .fixtures_sent
            .replace((opened.len(), sluice))
            .unwrap_or_default();
        t.opened_fixtures
            .extend_from_slice(opened.get(sent..).unwrap_or(opened));
        for (id, &end) in host.pyre_deadlines() {
            if self.pyres_sent.get(id) != Some(&end) {
                self.pyres_sent.insert(id.clone(), end);
                t.pyre_deadlines.insert(id.clone(), end);
            }
        }
        if !t.pyre_deadlines.is_empty() {
            self.count("pyre_deadlines", &t.pyre_deadlines);
        }
        // Signals are appended in order and all last the same time. If our
        // watermark has expired, every remaining signal is new.
        let doors = host.door_signals();
        let start = self
            .last_door_sent
            .and_then(|last| doors.iter().rposition(|d| *d == last))
            .map_or(0, |i| i + 1);
        t.door_signals.extend_from_slice(&doors[start..]);
        self.last_door_sent = doors.last().copied();
        if !t.door_signals.is_empty() {
            self.count("d", &t.door_signals);
        }
        if sluice != previous {
            t.sluice = Some(sluice);
            self.count("w", &sluice);
        }
    }

    /// Units whose state may have changed this tick: players, pets, awake mobs,
    /// newly born units, transitions to gone, pending far-sleep flushes, and
    /// mobs named in this tick's events. Unchanged sleeping/parked slots cost O(0).
    fn active_units(&self, host: &Host, old_born: usize, events: &[Stamped]) -> BTreeSet<UnitId> {
        let n = host.fight.units().len();
        let mut check = BTreeSet::new();
        check.extend(self.non_mobs.iter().copied());
        check.extend(host.mobs.awake().iter().copied());
        check.extend(self.awake_last.iter().copied());
        check.extend(self.pending_units.iter().copied());
        check.extend(old_born..n);
        for s in events {
            match s.event {
                Event::MobGone { unit } | Event::MobSpawned { unit } | Event::MobLeashed { unit } => {
                    check.insert(unit);
                }
                _ => {}
            }
        }
        check
    }

    fn publish_unit(
        &mut self,
        host: &Host,
        u: UnitId,
        players: &[[f32; 3]],
        near_r: f32,
        due_far: bool,
        t: &mut NetTick,
    ) {
        let m = host.fight.mirror(u);
        let near = players.iter().any(|p| flat::dist(*p, m.pos) <= near_r);
        let fresh = self.units[u].is_none();
        // Mobs and players have a separate body position in `seen`.
        // Pets move only through their mirror, so send it at the full
        // rate, even across a teleport or a departing owner's last tick.
        let pet = m.owner.is_some();
        // Each summon gets a new id. Keep the final state for snapshots, but
        // never rebuild a mirror every tick for a long-gone procession.
        if pet && m.dead && host.fight.unit(u).pet_kind().is_some() {
            self.non_mobs.remove(&u);
        }
        let moved_only = !pet
            && self.units[u].as_ref().is_some_and(|o| {
                o.pos != m.pos
                    && UnitMirror {
                        pos: m.pos,
                        ..o.clone()
                    } == m
            });
        let near = pet || (near && !moved_only);
        if self.units[u].as_ref() != Some(&m) {
            if near || due_far || fresh {
                self.units[u] = Some(m.clone());
                t.units.push((u, m));
                self.pending_units.remove(&u);
            } else if !host.mobs.awake().contains(&u) && host.mobs.contains_key(&u) {
                self.pending_units.insert(u);
            }
        } else {
            self.pending_units.remove(&u);
        }
        if let Some(s) = host.seen_of(u) {
            let near = players.iter().any(|p| flat::dist(*p, s.feet()) <= near_r);
            if (near || due_far || fresh) && self.seen.get(&u) != Some(&s) {
                self.seen.insert(u, s);
                t.seen.push((u, s));
            }
        }
    }

    fn publish_mob(&mut self, host: &Host, u: UnitId, old_born: usize, t: &mut NetTick) {
        let Some(m) = host.mobs.get(&u) else {
            return;
        };
        let net = mob_net(host, m);
        if let Some(last) = self.mobs.get_mut(&m.unit) {
            // A patrol's home moves even while the mob sleeps. Only
            // births and snapshots need it. `apply_mob` ignores it,
            // and the body's actual position and yaw travel in `seen`.
            if !mob_identity_changed(last, m) {
                last.home = net.home;
                last.home_yaw = net.home_yaw;
                if *last == net {
                    return;
                }
            }
        }
        self.mobs.insert(m.unit, net.clone());
        // A mob born this tick comes whole in `born`.
        if u < old_born {
            t.mobs.push(net);
        }
    }

    fn publish_players(&mut self, host: &Host, t: &mut NetTick) {
        for (w, p) in &host.players {
            let net = avatar_net(p);
            // The held move changes often and alone: it goes by itself,
            // the rest (kit, things worn) only when it changes.
            let sent = self.players.get(w);
            if sent.is_some_and(|s| s.forward != net.forward) {
                t.forward.push((*w, net.forward));
            }
            if sent.is_some_and(|s| s.ride != net.ride) {
                t.rides.push((*w, net.ride));
            }
            if sent.is_some_and(|s| s.in_air != net.in_air) {
                t.in_air.push((*w, net.in_air));
            }
            let same = sent.is_some_and(|s| {
                AvatarNet {
                    ride: net.ride,
                    forward: net.forward,
                    in_air: net.in_air,
                    ..s.clone()
                } == net
            });
            if !same {
                t.players.push((*w, net.clone()));
            }
            self.players.insert(*w, net);
        }
    }

    /// This tick: `events` (the host's stream since the last tick) and what
    /// changed.
    pub fn tick(&mut self, host: &Host, events: &[Stamped], clock_s: f64) -> NetTick {
        let mut t = NetTick {
            lane: host.hunt.lane,
            difficulty: host.fight.difficulty(),
            tick: host.tick,
            fight_s: host.fight.time(),
            events: events.to_vec(),
            ..NetTick::default()
        };
        let n = host.fight.units().len();
        self.publish_fixtures(host, &mut t);
        let old_born = self.born;
        for u in old_born..n {
            t.born.push(host.born_of(u));
            if !host.mobs.contains_key(&u) && !host.parked_slots.contains_key(&u) {
                self.non_mobs.insert(u);
            }
        }
        self.born = n;
        self.units.resize(n, None);
        let near_r = host.rules.session.net.near_radius;
        let players: Vec<[f32; 3]> = host.players.values().map(|p| p.feet).collect();
        let due_far = host.tick.is_multiple_of(FAR_EVERY);
        let check = self.active_units(host, old_born, events);
        for &u in &check {
            if host.parked_slots.contains_key(&u) {
                if self.mobs.remove(&u).is_some() && u < old_born {
                    t.mobs.push(parked_mob_net(u, host.time_s()));
                }
                self.units[u] = None;
                self.seen.remove(&u);
                self.pending_units.remove(&u);
                continue;
            }
            if self
                .mobs
                .get(&u)
                .is_some_and(|old| host.mobs.get(&u).is_some_and(|cur| mob_identity_changed(old, cur)))
            {
                self.units[u] = None;
                self.seen.remove(&u);
            }
            self.publish_unit(host, u, &players, near_r, due_far, &mut t);
            self.publish_mob(host, u, old_born, &mut t);
        }
        self.awake_last.clone_from(host.mobs.awake());
        self.publish_players(host, &mut t);
        let gone: Vec<PlayerId> = self
            .players
            .keys()
            .filter(|w| !host.players.contains_key(w))
            .copied()
            .collect();
        for w in gone {
            self.players.remove(&w);
            t.left.push(w);
        }
        for (u, c) in &host.corpses {
            if self.corpses.get(u) != Some(c) {
                self.corpses.insert(*u, c.clone());
                t.corpses.push((*u, Some(c.clone())));
            }
        }
        let emptied: Vec<UnitId> = self
            .corpses
            .keys()
            .filter(|u| !host.corpses.contains_key(u))
            .copied()
            .collect();
        for u in emptied {
            self.corpses.remove(&u);
            t.corpses.push((u, None));
        }
        if self
            .clock_sent
            .is_none_or(|at| host.tick >= at + super::TICK_HZ as u64)
        {
            self.clock_sent = Some(host.tick);
            t.clock_s = Some(clock_s);
            t.forced_weather = host.forced_weather();
        }
        self.count("ev", &t.events);
        self.count("b", &t.born);
        self.count("u", &t.units);
        self.count("s", &t.seen);
        self.count("m", &t.mobs);
        self.count("p", &t.players);
        self.count("f", &t.forward);
        if !t.rides.is_empty() {
            self.count("rides", &t.rides);
        }
        if !t.in_air.is_empty() {
            self.count("in_air", &t.in_air);
        }
        self.count("c", &t.corpses);
        t
    }
}

impl Host {
    /// Whether this is a co-op guest's copy of a host's world.
    pub fn is_mirror(&self) -> bool {
        self.mirror
    }

    /// How unit `u` came into the world.
    pub(super) fn born_of(&self, u: UnitId) -> Born {
        if let Some(m) = self.mobs.get(&u) {
            return Born::Mob {
                mob: mob_net(self, m),
            };
        }
        if let Some((w, p)) = self.players.iter().find(|(_, p)| p.unit == u) {
            return Born::Player {
                who: *w,
                avatar: Box::new(avatar_net(p)),
            };
        }
        if let Some(a) = self.departed.get(&u) {
            return Born::Departed {
                avatar: Box::new(a.clone()),
            };
        }
        if self.parked_slots.contains_key(&u) {
            return Born::Parked;
        }
        let unit = self.fight.unit(u);
        match (unit.owner(), unit.pet_kind()) {
            (Some(owner), Some(kind)) => Born::Pet {
                owner,
                kind: kind.to_string(),
            },
            // Every unit the host makes is one of the above.
            _ => panic!("unit {u} ({}) has no recipe", unit.sheet().name),
        }
    }

    /// Where unit `u`'s body is, if it has one (mobs and players).
    fn seen_of(&self, u: UnitId) -> Option<Seen> {
        if let Some(m) = self.mobs.get(&u) {
            if m.gone() {
                return None;
            }
            let speed = if m.dead_since.is_some() {
                0.0
            } else {
                m.speed_mps
            };
            return Some(Seen::new(m.feet, m.yaw_deg, speed));
        }
        self.players
            .values()
            .find(|p| p.unit == u)
            .map(|p| Seen::new(p.feet, p.yaw_deg, p.speed_mps))
    }

    /// A guest goes home: their player leaves the world. Their unit stays
    /// (dead, so nobody fights it) and mobs that fought them give up.
    pub fn leave(&mut self, who: PlayerId) -> bool {
        self.landings.remove(&who);
        // What the fight still has to tell is told; only the end of the
        // leaver's own body below goes unsaid.
        self.drain_fight();
        let Some(p) = self.players.remove(&who) else {
            return false;
        };
        self.companions.remove(&who);
        let unit = p.unit;
        // The fight dismisses any living summon with its owner.
        self.fight.lay_dead(unit);
        for &mob in self.mobs.awake() {
            if self.fight.unit(mob).target() == Some(unit) {
                self.fight.clear_target(mob);
            }
        }
        self.corpses.retain(|_, piles| {
            piles.retain(|c| c.owner != who);
            !piles.is_empty()
        });
        self.departed.insert(unit, avatar_net(&p));
        let _ = self.fight.take_events();
        self.emit(Event::PlayerLeft { who, name: p.name });
        true
    }

    /// The feet, facing and speed the world last saw of player `who` (for
    /// drawing other players: a guest on the host, everyone else on a guest).
    pub fn seen_player(&self, who: PlayerId) -> Option<([f32; 3], f32, f32)> {
        self.players
            .get(&who)
            .map(|p| (p.feet, p.yaw_deg, p.speed_mps))
    }

    // -------------------------------------------------------------- guest

    /// A guest's copy of the host's world from a snapshot. `me` is the
    /// guest's own player: their character stands where the host put it
    /// (taken as a teleport on the first move order).
    #[allow(clippy::too_many_arguments)]
    pub fn from_snapshot(
        rules: &'static Rules,
        space: impl Space + 'static,
        region: impl Into<String>,
        sites: Vec<Site>,
        continent: Option<String>,
        snap: &WorldSnap,
        me: PlayerId,
    ) -> Result<Host, String> {
        let mut h = Host::new(rules, space, region, sites).with_continent(continent);
        h.mirror = true;
        h.fight.set_difficulty(snap.difficulty);
        h.xp_rate = snap.xp_rate;
        h.sync_clock(snap.tick, Some(&snap.hoist_runs));
        h.fight.set_time(snap.fight_s);
        let seen: BTreeMap<UnitId, Seen> = snap.seen.iter().copied().collect();
        for b in &snap.born {
            h.add_born(b, &seen)?;
        }
        if snap.units.len() != h.fight.units().len() {
            return Err(format!(
                "the snapshot has {} unit states for {} units",
                snap.units.len(),
                h.fight.units().len()
            ));
        }
        for (u, m) in snap.units.iter().enumerate() {
            if !h.parked_slots.contains_key(&u) {
                h.fight.apply_mirror(u, m)?;
            }
        }
        h.corpses = snap.corpses.iter().cloned().collect();
        h.hunt.lane = snap.lane;
        h.sync_fronts(&snap.fronts);
        h.sync_sides(&snap.sides);
        h.sync_holders(&snap.holders);
        h.sync_carrion(&snap.carrion);
        h.restore_sluice(snap.sluice);
        h.sync_pyres(&snap.pyre_deadlines);
        h.sync_doors(&snap.door_signals);
        h.sync_door_stands(&snap.door_stands);
        h.restore_fixtures(&snap.opened_fixtures);
        h.force_weather(snap.forced_weather);
        h.set_clock(snap.clock_s);
        h.mirror_sold_off(&snap.sold_off);
        h.restore_events(&snap.events_state);
        let _ = h.fight.take_events();
        h.journal.clear();
        // The world as it stands: doorways open now show (their events came
        // before this guest did).
        for d in snap.doorways.clone() {
            h.mirror_door(d.id, Some(&d));
            h.emit(Event::DoorOpened(d));
        }
        let p = h
            .players
            .get_mut(&me)
            .ok_or_else(|| format!("the host's world has no player {}", me.0))?;
        p.teleport = Some(p.feet);
        Ok(h)
    }

    /// After a second snapshot: the guest's own character keeps moving as
    /// it did in `old` (where it stands, the held keys, the facing).
    pub fn keep_local(&mut self, old: &Host, me: PlayerId) {
        let (Some(p), Some(o)) = (self.players.get_mut(&me), old.players.get(&me)) else {
            return;
        };
        p.yaw_deg = o.yaw_deg;
        p.forward = o.forward;
        p.right = o.right;
        p.walk = o.walk;
        p.auto_run = o.auto_run;
        p.feet = o.feet;
        p.climb = o.climb;
        p.grip = o.grip;
        p.swim = o.swim;
        p.grounded = o.grounded;
        p.speed_mps = o.speed_mps;
        p.peak_y = o.peak_y;
        p.jump = o.jump;
        p.teleport = o.teleport;
        p.forced = o.forced;
        let unit = p.unit;
        let feet = p.feet;
        self.fight.set_pos(unit, feet);
        // The new copy says every open door opened. The old one already told
        // of those it had, and of none that closed in between.
        self.journal.clear();
        self.journal.carry_on(&old.journal);
        let now = self.doorways().to_vec();
        for d in old.doorways() {
            if !now.contains(d) {
                self.emit(Event::DoorClosed { id: d.id });
            }
        }
        for d in now {
            if !old.doorways().contains(&d) {
                self.emit(Event::DoorOpened(d));
            }
        }
    }

    /// Adds the unit `b` describes; it must get the next unit id.
    pub(super) fn add_born(&mut self, b: &Born, seen: &BTreeMap<UnitId, Seen>) -> Result<(), String> {
        // Nothing the copy does on its own is news: the host's events say it.
        let aside = self.journal.hush();
        let added = self.put_born(b, seen);
        self.journal.unhush(aside);
        let _ = self.fight.take_events();
        added
    }

    fn put_born(&mut self, b: &Born, seen: &BTreeMap<UnitId, Seen>) -> Result<(), String> {
        let id = self.fight.units().len();
        match b {
            Born::Mob { mob } => {
                if mob.unit != id {
                    return Err(format!("mob unit {} arrived as unit {id}", mob.unit));
                }
                match mob.wild {
                    Some(way) => {
                        self.wild_unit(
                            None,
                            &mob.creature,
                            mob.level,
                            mob.home,
                            mob.home_yaw,
                            way,
                        )?;
                    }
                    None => {
                        self.spawn_mob(
                            &mob.creature,
                            mob.level,
                            mob.home,
                            mob.home_yaw,
                            mob.camp,
                            mob.variant,
                        )?;
                        let faction = self.mobs.get(&id).and_then(|m| m.faction.clone());
                        let team = self.team_for(faction.as_deref(), mob.watch, mob.side);
                        self.fight.set_team(id, team);
                        if let Some(m) = self.mobs.get_mut(&id) {
                            m.underground = mob.underground;
                            m.perched = mob.perched;
                            m.lantern = mob.lantern;
                        }
                    }
                }
                self.mirror_veteran(id, mob.veteran)?;
                if let Some(m) = self.mobs.get_mut(&id) {
                    apply_mob(m, mob);
                    if let Some(s) = seen.get(&id) {
                        m.feet = s.feet();
                        m.yaw_deg = s.yaw();
                        m.speed_mps = s.speed();
                    }
                }
                self.take_girth(id, mob.girth_m.unwrap_or(super::host_room::PERSON_M));
                self.mobs.set_gone(id, mob.gone);
            }
            Born::Player { who, avatar } => {
                let s = seen.get(&id);
                let feet = s.map_or(avatar.home, |s| s.feet());
                let yaw = s.map_or(0.0, |s| s.yaw());
                let unit = self.add_player_unit(avatar, feet)?;
                let mut p = avatar_from_net(avatar, unit, feet, yaw);
                p.speed_mps = s.map_or(0.0, |s| s.speed());
                self.players.insert(*who, p);
            }
            Born::Departed { avatar } => {
                let unit = self.add_player_unit(avatar, avatar.home)?;
                self.departed.insert(unit, (**avatar).clone());
            }
            Born::Pet { owner, kind } => {
                if *owner >= id {
                    return Err(format!("pet {kind} of unit {owner}, which is not there"));
                }
                self.fight.add_pet_mirror(*owner, kind)?;
            }
            Born::Parked => {
                let unit = self.fight.add_parked_unit();
                self.parked_slots.insert(unit, Default::default());
            }
        }
        Ok(())
    }

    fn add_player_unit(&mut self, a: &AvatarNet, feet: [f32; 3]) -> Result<UnitId, String> {
        let sheet = super::sheet_for(self.rules, &a.inventory, &a.kit, &a.name, false)?;
        let unit = self.fight.add_unit_at(sheet, Side::Players, feet);
        self.fight.set_controlled(unit, true);
        Ok(unit)
    }

    pub(super) fn park_mirror_mob(&mut self, unit: UnitId) {
        self.unbind_fixture_actor(unit);
        if let Some(old) = self.mobs.remove(unit) {
            if let Some(list) = self.camp_mobs.get_mut(&old.camp) {
                list.retain(|&id| id != unit);
                if list.is_empty() {
                    self.camp_mobs.remove(&old.camp);
                }
            }
        }
        self.corpses.remove(&unit);
        self.park_unit(unit);
    }

    fn recycle_mirror_camp_mob(&mut self, m: &MobNet) -> Result<(), String> {
        let u = m.unit;
        let (sheet, name, rank, faction, boss, seabed) = self.build_mob_sheet(&m.creature, m.level)?;
        let level = sheet.level;
        let team = self.team_for(faction.as_deref(), m.watch, m.side);
        self.parked_slots.remove(&u);
        self.fight.recycle_unit(u, sheet, Side::Mobs, m.home);
        self.fight.set_team(u, team);
        self.mobs.insert(Mob {
            source: self.rules.mobs.sources.kinds.contains_key(&m.creature),
            creature: m.creature.clone(),
            name,
            level,
            rank,
            boss,
            seabed,
            underground: m.underground,
            perched: m.perched,
            lantern: m.lantern,
            hangs: m.hangs,
            unit: u,
            camp: m.camp,
            variant: m.variant,
            home: m.home,
            home_yaw: m.home_yaw,
            feet: m.home,
            yaw_deg: m.home_yaw,
            returning: m.returning,
            dead_since: m.dead_since,
            gone: super::mobs::Gone::from_the_start(m.gone),
            respawn_at: m.respawn_at,
            hurt_at: -1e9,
            fight_from: m.home,
            speed_mps: 0.0,
            wild: None,
            act: m.act,
            life: None,
            faction,
            veteran: None,
            arms: m.arms,
            aloft: m.aloft,
            wing: m.wing,
            water: None,
            flung: false,
            girth_m: super::host_room::PERSON_M,
            aside: Default::default(),
            snag: Default::default(),
        });
        if m.camp != usize::MAX {
            self.camp_mobs.entry(m.camp).or_default().push(u);
        }
        self.bind_fixture_actor(&m.creature, u);
        self.take_girth(u, m.girth_m.unwrap_or(super::host_room::PERSON_M));
        Ok(())
    }

    /// Applies parking or slot recycling for one `MobNet` delta on a guest.
    pub(super) fn apply_mob_makeover(&mut self, m: &MobNet) -> Result<(), String> {
        if is_parked_camp_mob(m) {
            self.park_mirror_mob(m.unit);
            return Ok(());
        }
        let needs_remake = match self.mobs.get(&m.unit) {
            None => true,
            Some(mm) => mob_identity_changed(m, mm),
        };
        if needs_remake {
            self.unbind_fixture_actor(m.unit);
            if let Some(old) = self.mobs.get(&m.unit) {
                let old_camp = old.camp;
                if let Some(list) = self.camp_mobs.get_mut(&old_camp) {
                    list.retain(|&id| id != m.unit);
                    if list.is_empty() {
                        self.camp_mobs.remove(&old_camp);
                    }
                }
            }
            self.parked_slots.remove(&m.unit);
            match m.wild {
                Some(way) => {
                    let aside = self.journal.hush();
                    let made = self.wild_unit(Some(m.unit), &m.creature, m.level, m.home, m.home_yaw, way);
                    self.journal.unhush(aside);
                    made?;
                }
                None => {
                    self.recycle_mirror_camp_mob(m)?;
                }
            }
        }
        self.mirror_veteran(m.unit, m.veteran)
    }

    fn apply_movement_changes(&mut self, t: &NetTick, me: PlayerId) {
        for (w, ride) in &t.rides {
            if let Some(p) = self.players.get_mut(w) {
                p.ride = *ride;
            }
        }
        for (w, f) in &t.forward {
            if let Some(p) = self.players.get_mut(w).filter(|_| *w != me) {
                p.forward = *f;
            }
        }
        for (w, in_air) in &t.in_air {
            if let Some(p) = self.players.get_mut(w).filter(|_| *w != me) {
                p.grounded = !in_air;
            }
        }
    }

    // Deck protection is a function of host time, even between
    // checkpoints. Late join and ordinary deltas use the same ordering.
    fn sync_clock(&mut self, tick: u64, checkpoint: Option<&Vec<crate::dungeon::hoist::clock::Run>>) {
        self.tick = tick;
        if let Some(runs) = checkpoint {
            self.hoist_runs.clone_from(runs);
        }
        if checkpoint.is_some() || !self.hoist_runs.is_empty() {
            self.update_deck_protection();
        }
    }

    /// How the wars and the places with two sides stand and who holds the
    /// others, when that changed.
    fn sync_quarrels(&mut self, t: &NetTick) {
        if let Some(fronts) = &t.fronts {
            self.sync_fronts(fronts);
        }
        if let Some(sides) = &t.sides {
            self.sync_sides(sides);
        }
        if let Some(holders) = &t.holders {
            self.sync_holders(holders);
        }
        if let Some(carrion) = &t.carrion {
            self.sync_carrion(carrion);
        }
    }

    /// One tick of the host's world on this copy. `me`: the guest's own
    /// player, whose movement stays the guest's.
    pub fn apply_tick(&mut self, t: &NetTick, me: PlayerId) -> Result<(), String> {
        if !self.mirror {
            return Err("only a guest's copy takes the host's ticks".into());
        }
        if t.tick < self.tick {
            return Ok(());
        }
        self.fight.set_difficulty(t.difficulty);
        self.sync_clock(t.tick, t.hoist_runs.as_ref());
        self.hunt.lane = t.lane;
        self.sync_quarrels(t);
        if t.clock_s.is_some() {
            self.force_weather(t.forced_weather);
        }
        if let Some(sluice) = t.sluice {
            self.sync_sluice(sluice);
        }
        self.sync_pyres(&t.pyre_deadlines);
        self.sync_doors(&t.door_signals);
        if let Some(stands) = &t.door_stands {
            self.sync_door_stands(stands);
        }
        self.restore_fixtures(&t.opened_fixtures);
        if let Some(events) = &t.events_state {
            self.restore_events(events);
        }
        self.fight.set_time(t.fight_s);
        let seen: BTreeMap<UnitId, Seen> = t.seen.iter().copied().collect();
        self.apply_movement_changes(t, me);
        // Players' things first: their sheets are rebuilt before units are born.
        for (w, a) in &t.players {
            // A player born this tick is made by `born` below.
            if let Some(p) = self.players.get_mut(w) {
                let refit = a.changes_sheet(p);
                p.name = a.name.clone();
                p.kit = a.kit.clone();
                p.ride = a.ride;
                p.inventory = a.inventory.clone();
                p.home = a.home;
                p.dead_since = a.dead_since;
                p.site = a.site.clone();
                p.region = a.region.clone();
                p.look = a.look.clone();
                p.respec = a.respec.clone();
                p.buyback = a.buyback.clone();
                p.exchange = a.exchange.clone();
                if *w != me {
                    p.forward = a.forward;
                    p.climb = a.climb;
                    p.grounded = !a.in_air;
                }
                if refit {
                    let unit = p.unit;
                    let sheet = super::sheet_for(self.rules, &a.inventory, &a.kit, &a.name, false)?;
                    self.fight.set_sheet(unit, sheet);
                }
            }
        }
        for b in &t.born {
            self.add_born(b, &seen)?;
        }
        for w in &t.left {
            if let Some(p) = self.players.remove(w) {
                self.departed.insert(p.unit, avatar_net(&p));
            }
        }
        // Parked / recycled camp and wild slots are made over before applying
        // their fresh fight mirrors.
        for m in &t.mobs {
            self.apply_mob_makeover(m)?;
        }
        for (u, m) in &t.units {
            // My own place is mine: the host's copy of it is a moment old.
            let mine = self.players.get(&me).is_some_and(|p| p.unit == *u);
            if mine {
                let mut m = m.clone();
                m.pos = self.fight.unit(*u).pos();
                self.fight.apply_mirror(*u, &m)?;
            } else {
                self.fight.apply_mirror(*u, m)?;
            }
        }
        for m in &t.mobs {
            if let Some(mm) = self.mobs.get_mut(&m.unit) {
                apply_mob(mm, m);
            }
            self.take_girth(m.unit, m.girth_m.unwrap_or(super::host_room::PERSON_M));
            self.mobs.set_gone(m.unit, m.gone);
        }
        for (u, s) in &t.seen {
            if let Some(m) = self.mobs.get_mut(u) {
                m.feet = s.feet();
                m.yaw_deg = s.yaw();
                m.speed_mps = s.speed();
            } else if let Some((w, p)) = self.players.iter_mut().find(|(_, p)| p.unit == *u) {
                if *w != me {
                    p.feet = s.feet();
                    p.yaw_deg = s.yaw();
                    p.speed_mps = s.speed();
                }
            }
        }
        for (u, c) in &t.corpses {
            match c {
                Some(c) => {
                    self.corpses.insert(*u, c.clone());
                }
                None => {
                    self.corpses.remove(u);
                }
            }
        }
        let my_unit = self.players.get(&me).map(|p| p.unit);
        for e in &t.events {
            match &e.event {
                // My own jumps and landings I saw first.
                Event::Jumped { who } | Event::Landed { who, .. } if *who == me => continue,
                Event::PutAt { who, to } if *who == me => {
                    if let Some(p) = self.players.get_mut(&me) {
                        p.teleport = Some(*to);
                        p.forced = None;
                    }
                }
                Event::Fight(FightEvent::Moved { unit, .. }) if Some(*unit) == my_unit => {
                    let to = self.fight.unit(*unit).pos();
                    // The host's place for me came with this tick's state.
                    if let Some(m) = t.units.iter().find(|(u, _)| *u == *unit) {
                        if let Some(p) = self.players.get_mut(&me) {
                            p.forced = Some(m.1.pos);
                        }
                    } else if let Some(p) = self.players.get_mut(&me) {
                        p.forced = Some(to);
                    }
                }
                Event::DoorOpened(d) => self.mirror_door(d.id, Some(d)),
                Event::DoorClosed { id } => self.mirror_door(*id, None),
                // A ware bought from a vendor leaves this copy's table too.
                Event::Traded {
                    vendor,
                    sold: Some((day, ware, n)),
                    ..
                } => self.ware_sold(vendor, *day, *ware, *n),
                _ => {}
            }
            self.journal.push(e.clone());
        }
        let _ = self.fight.take_events();
        Ok(())
    }

    /// Where a body drawn at `body` should go now to follow unit `unit`'s
    /// place as the host last said (mobs on a guest's screen).
    pub fn follow_order(&self, unit: UnitId, body: [f32; 3], dt: f32) -> Option<MobOrder> {
        let m = self.mobs.get(&unit)?;
        let mut o = follow(body, m.feet, m.yaw_deg, m.speed_mps, dt);
        o.act = m.act;
        Some(o)
    }
}

/// Moves a body drawn at `body` towards `to` (where the world last saw it),
/// at about the speed it was seen moving: smooth between ticks, a jump when
/// far off.
pub fn follow(body: [f32; 3], to: [f32; 3], yaw_deg: f32, speed: f32, dt: f32) -> MobOrder {
    let d = flat::dist(body, to);
    if d > FOLLOW_JUMP_M {
        return MobOrder {
            velocity: [0.0; 3],
            yaw_deg,
            teleport: Some(to),
            act: LifeAct::Idle,
            slip: None,
        };
    }
    // Catch up within about a tick and a half, never slower than it moves.
    let want = (d / 0.075).max(speed).min(d / dt.max(1e-3));
    let v = if d > 0.01 {
        [
            (to[0] - body[0]) / d * want,
            0.0,
            (to[2] - body[2]) / d * want,
        ]
    } else {
        [0.0; 3]
    };
    MobOrder {
        velocity: v,
        yaw_deg,
        teleport: None,
        act: LifeAct::Idle,
        slip: None,
    }
}

fn apply_mob(m: &mut Mob, n: &MobNet) {
    m.act = n.act;
    m.arms = n.arms;
    m.aloft = n.aloft;
    m.wing = n.wing;
    m.hangs = n.hangs;
    m.dead_since = n.dead_since;
    m.returning = n.returning;
    m.respawn_at = if n.wild.is_some() && n.respawn_at == PARKED {
        f32::INFINITY
    } else {
        n.respawn_at
    };
}

impl AvatarNet {
    /// Inputs of sheet_for. Journal ticks and discoveries leave the sheet alone.
    fn changes_sheet(&self, p: &Avatar) -> bool {
        p.inventory != self.inventory || p.name != self.name
            || p.kit.race != self.kit.race || p.kit.gm != self.kit.gm
            || p.kit.mastery() != self.kit.mastery()
            || p.kit.untrained != self.kit.untrained || p.kit.augments != self.kit.augments
            || p.kit.gravestone.is_some() != self.kit.gravestone.is_some()
    }
}

fn avatar_from_net(a: &AvatarNet, unit: UnitId, feet: [f32; 3], yaw_deg: f32) -> Avatar {
    Avatar {
        name: a.name.clone(),
        kit: a.kit.clone(),
        unit,
        yaw_deg,
        forward: a.forward,
        right: 0.0,
        walk: false,
        lantern: true,
        auto_run: false,
        jump: Default::default(),
        feet,
        grounded: !a.in_air,
        speed_mps: 0.0,
        site: a.site.clone(),
        region: a.region.clone(),
        region_from: [feet[0], feet[2]],
        ride: a.ride,
        sheltered: false,
        inventory: a.inventory.clone(),
        home: a.home,
        dead_since: a.dead_since,
        forced: None,
        teleport: None,
        portal: None,
        peak_y: feet[1],
        swim: Default::default(),
        lava_s: 0.0,
        climb: a.climb,
        grip: Default::default(),
        look: a.look.clone(),
        respec: a.respec.clone(),
        buyback: a.buyback.clone(),
        exchange: a.exchange.clone(),
        raising: None,
    }
}

impl WorldSnap {
    /// Whether `who` plays in this world (a snapshot taken before a guest was
    /// seated does not have the guest yet).
    pub fn has_player(&self, who: PlayerId) -> bool {
        self.born
            .iter()
            .any(|b| matches!(b, Born::Player { who: w, .. } if *w == who))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Motion, OpenGround};

    #[test]
    fn a_released_pet_sends_its_last_state_then_leaves_the_tick() {
        let rules = solvane_rules::test_rules();
        let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
        let me = host.join_as("Ava", Kit::new("magician", "elf", 1), [0.; 3], 0.).unwrap();
        let owner = host.player(me).unwrap().unit;
        let older = host.fight.restore_pet(owner, "earth_elemental").unwrap();
        let newer = host.fight.restore_pet(owner, "fire_elemental").unwrap();
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&host, 0.);
        let mut guest = Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        host.fight.release_one(owner, older);
        let tick = publisher.tick(&host, &[], 0.);
        guest.apply_tick(&tick, me).unwrap();
        assert!(!guest.fight.unit(older).alive());
        assert!(!publisher.non_mobs.contains(&older));
        assert!(publisher.non_mobs.contains(&newer));
        let snap = publisher.snapshot(&host, 0.);
        let late = Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        assert_eq!(late.fight.pets_of(owner).collect::<Vec<_>>(), [newer]);
        // Only a casualty starts a death clip, even on another screen.
        host.fight.harm(newer, host.fight.max_hp(newer), solvane_rules::fight::Cause::Swing);
        host.tick();
        let events = host.take_events();
        guest.apply_tick(&publisher.tick(&host, &events, 0.), me).unwrap();
        for screen in [&host, &guest] {
            assert!(!screen.recent_deaths().any(|(_, id)| id == older));
            assert!(screen.recent_deaths().any(|(_, id)| id == newer));
        }
    }

    /// Who jumps or falls is off the ground on the other screens too, and it
    /// costs no resend of all they carry.
    #[test]
    fn a_guest_sees_who_is_in_the_air() {
        let rules = solvane_rules::test_rules();
        let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
        let (ava, bram) = (host.join("Ava", [0.0; 3], 0.0), host.join("Bram", [3.0, 0.0, 0.0], 0.0));
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&host, 0.0);
        let mut guest = Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &snap, bram).unwrap();
        for (y, grounded) in [(0.4, false), (0.8, false), (0.0, true)] {
            host.report_motion(ava, Motion { feet: [0.0, y, 0.0], grounded, ..Default::default() });
            let tick = publisher.tick(&host, &[], 0.0);
            assert!(tick.players.is_empty());
            guest.apply_tick(&tick, bram).unwrap();
            assert_eq!(guest.player(ava).unwrap().grounded, grounded);
            if !grounded {
                let late = Publisher::new().snapshot(&host, 0.0);
                let late = Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &late, bram).unwrap();
                assert!(!late.player(ava).unwrap().grounded, "who arrives in the middle of a jump sees it");
            }
        }
    }

    #[test]
    fn patrol_home_changes_do_not_resend_mobs() {
        let rules = solvane_rules::test_rules();
        let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
        let me = host.join("Ava", [0.0; 3], 0.0);
        let id = host
            .spawn_mob("redjaw_scout", 4, [6.0, 0.0, 0.0], 0.0, 0, 0)
            .unwrap();
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&host, 0.0);
        let mut guest =
            Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        for i in 1..=10 {
            host.tick += 1;
            let mob = host.mobs.get_mut(&id).unwrap();
            mob.home[2] = i as f32;
            mob.home_yaw = i as f32 * 4.0;
            let feet = mob.home;
            host.report_mob(id, feet, false);
            let tick = publisher.tick(&host, &[], 0.0);
            assert!(tick.mobs.is_empty());
            guest.apply_tick(&tick, me).unwrap();
            assert_eq!(guest.mobs[&id].feet, feet);
        }
        host.mobs.get_mut(&id).unwrap().act = LifeAct::Walk;
        let tick = publisher.tick(&host, &[], 0.0);
        assert_eq!(tick.mobs.len(), 1);
        guest.apply_tick(&tick, me).unwrap();
        assert_eq!(guest.mobs[&id].act, LifeAct::Walk);
        let snap = publisher.snapshot(&host, 0.0);
        let Born::Mob { mob } = &snap.born[id] else {
            panic!("missing patrol")
        };
        assert_eq!(mob.home, [6.0, 0.0, 10.0]);
        assert_eq!(mob.home_yaw, 40.0);
    }

    #[test]
    fn publisher_skips_unchanged_dozing_units_and_flushes_transitions() {
        use crate::camps;
        use crate::encounters::{Camp, CreatureLooks};
        static LOOKS: std::sync::OnceLock<CreatureLooks> = std::sync::OnceLock::new();
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let looks = LOOKS.get_or_init(|| {
            CreatureLooks::load(&data.join("looks/creatures.json")).unwrap()
        });

        let mut all_camps = Vec::new();
        // Camp 0: near-ish camp that starts asleep and will be woken, fought, and slept.
        let mut near: Camp = serde_json::from_str(
            r#"{ "id": "near", "name": "Near", "at": [150.0, 0.0],
                 "mobs": [ { "creature": "grey_timber_wolf", "level": 5 },
                           { "creature": "grey_timber_wolf", "level": 5, "at": [2.0, 0.0] } ] }"#,
        )
        .unwrap();
        near.sleeps = true;
        all_camps.push(near);
        // 40 far dozing camps (80 dozing mobs) that stay untouched.
        for i in 0..40 {
            let mut far: Camp = serde_json::from_str(&format!(
                r#"{{ "id": "far_{i}", "name": "Far {i}", "at": [{}, 2000.0],
                     "mobs": [ {{ "creature": "grey_timber_wolf", "level": 5 }},
                               {{ "creature": "grey_timber_wolf", "level": 5, "at": [2.0, 0.0] }} ] }}"#,
                i as f32 * 20.0
            ))
            .unwrap();
            far.sleeps = true;
            all_camps.push(far);
        }

        let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
        camps::spawn(&mut host, all_camps, looks, |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
        let me = host.join("Ava", [600.0, 0.0, 0.0], 0.0);
        host.enable_net_events();
        host.tick();
        assert!(host.awake_mobs().is_empty());

        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&host, 0.0);
        let mut guest =
            Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        assert_eq!(guest.awake_mobs(), host.awake_mobs());

        // Steady ticks with 502 dozing units: nothing resent.
        for _ in 0..5 {
            host.tick();
            let ev = host.take_net_events();
            let tick = publisher.tick(&host, &ev, 0.0);
            assert!(tick.mobs.is_empty(), "steady sleepers must emit no mob deltas");
            assert!(tick.units.is_empty(), "steady sleepers must emit no unit deltas");
            guest.apply_tick(&tick, me).unwrap();
        }

        // Move near camp 0 (within WAKE_M=220, outside near_radius=120 to also test far wake/sleep).
        // First wake grows 2 new units (sent in `tick.born`).
        host.put_player(me, [0.0, 0.0, 0.0], 0.0);
        host.tick();
        assert_eq!(host.awake_mobs().len(), 2);
        let ev = host.take_net_events();
        let tick = publisher.tick(&host, &ev, 0.0);
        assert_eq!(tick.born.len(), 2, "first lazy wake births 2 units");
        guest.apply_tick(&tick, me).unwrap();
        assert_eq!(guest.awake_mobs(), host.awake_mobs());

        // Move far away on a non-FAR_EVERY tick: camp dematerializes and parks
        // its slots immediately via `tick.mobs`.
        if host.tick.is_multiple_of(FAR_EVERY) {
            host.tick();
            let ev = host.take_net_events();
            let tick = publisher.tick(&host, &ev, 0.0);
            guest.apply_tick(&tick, me).unwrap();
        }
        let u0 = *host.awake_mobs().iter().next().unwrap();
        host.put_player(me, [600.0, 0.0, 0.0], 0.0);
        host.tick();
        let ev = host.take_net_events();
        let tick = publisher.tick(&host, &ev, 0.0);
        assert_eq!(tick.mobs.len(), 2, "dematerializing camp parks 2 slots immediately");
        guest.apply_tick(&tick, me).unwrap();
        assert!(host.awake_mobs().is_empty());
        assert_eq!(guest.awake_mobs(), host.awake_mobs());
        assert!(!guest.fight().unit(u0).alive(), "parked unit is dead on guest");
        assert!(guest.mob(u0).is_none(), "parked slot leaves guest.mobs");

        // Second wake recycles the exact same 2 slots (0 new born, 2 remade MobNets).
        host.put_player(me, [0.0, 0.0, 0.0], 0.0);
        host.tick();
        let ev = host.take_net_events();
        let tick = publisher.tick(&host, &ev, 0.0);
        assert!(tick.born.is_empty(), "second wake recycles existing slots");
        assert_eq!(tick.mobs.len(), 2, "recycled camp publishes immediately");
        guest.apply_tick(&tick, me).unwrap();
        assert_eq!(guest.awake_mobs(), host.awake_mobs());
        assert!(guest.fight().unit(u0).alive());
    }

    #[test]
    fn coop_slot_recycling_makeover_and_late_join_snapshot() {
        use crate::camps;
        use crate::encounters::{Camp, CreatureLooks};
        static LOOKS: std::sync::OnceLock<CreatureLooks> = std::sync::OnceLock::new();
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let looks = LOOKS.get_or_init(|| {
            CreatureLooks::load(&data.join("looks/creatures.json")).unwrap()
        });

        let mut camp_a: Camp = serde_json::from_str(
            r#"{ "id": "camp_a", "name": "Camp A", "at": [0.0, 0.0],
                 "mobs": [ { "creature": "redjaw_scout", "level": 3 } ] }"#,
        )
        .unwrap();
        camp_a.sleeps = true;
        let mut camp_b: Camp = serde_json::from_str(
            r#"{ "id": "camp_b", "name": "Camp B", "at": [1000.0, 0.0],
                 "mobs": [ { "creature": "razorback_boar", "level": 9 } ] }"#,
        )
        .unwrap();
        camp_b.sleeps = true;

        let mut host = Host::new(rules, OpenGround, "Downs", vec![]);
        camps::spawn(
            &mut host,
            vec![camp_a, camp_b],
            looks,
            |_, _| 0.0,
            |_, _, _| Ok(0.0),
        )
        .unwrap();
        let me = host.join("Ava", [50.0, 0.0, 0.0], 0.0);
        host.enable_net_events();
        host.tick();

        let u = host.mobs().next().unwrap().unit;
        assert_eq!(host.mob(u).unwrap().creature, "redjaw_scout");
        assert_eq!(host.mob(u).unwrap().level, 3);

        // Sync initial guest while Camp A is awake.
        let mut publisher = Publisher::new();
        let snap1 = publisher.snapshot(&host, 0.0);
        let mut guest =
            Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &snap1, me).unwrap();
        assert_eq!(guest.mob(u).unwrap().creature, "redjaw_scout");
        assert_eq!(guest.mob(u).unwrap().level, 3);

        let first = host.unit_name(u).to_string();
        // Dematerialize Camp A (move to 500 m) -> guest parks slot `u`.
        host.put_player(me, [500.0, 0.0, 0.0], 0.0);
        host.tick();
        let ev = host.take_net_events();
        let t1 = publisher.tick(&host, &ev, 0.0);
        guest.apply_tick(&t1, me).unwrap();
        assert!(host.mobs().next().is_none());
        assert!(guest.mobs().next().is_none());
        assert!(guest.awake_mobs().is_empty());

        for h in [&host, &guest] {
            assert_eq!(h.unit_identity(u), Some((first.as_str(), 3)));
            assert!(h.fight().unit(u).sheet().name.is_empty());
        }

        // Late-joining guest while slot `u` is parked gets Born::Parked cleanly!
        let snap_parked = Publisher::new().snapshot(&host, 0.0);
        assert!(matches!(snap_parked.born[u], Born::Parked));
        let parked_guest =
            Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &snap_parked, me)
                .unwrap();
        assert_eq!(parked_guest.mobs().count(), 0);
        assert_eq!(parked_guest.unit_identity(u), None);
        assert_eq!(parked_guest.fight().units().len(), host.fight().units().len());

        // Materialize Camp B (razorback_boar Lv 9) reusing the EXACT same UnitId `u`!
        host.put_player(me, [1050.0, 0.0, 0.0], 0.0);
        host.tick();
        let u_b = host.mobs().next().unwrap().unit;
        assert_eq!(u_b, u, "Camp B must recycle Camp A's exact UnitId");
        let ev = host.take_net_events();
        let t2 = publisher.tick(&host, &ev, 0.0);
        guest.apply_tick(&t2, me).unwrap();

        let hm = host.mob(u).unwrap();
        let gm = guest.mob(u).unwrap();
        assert_eq!((gm.creature.as_str(), gm.level, gm.camp), ("razorback_boar", 9, 1));
        assert_eq!(gm.name, hm.name);
        for h in [&host, &guest] {
            assert_eq!(h.unit_identity(u), Some((hm.name.as_str(), 9)));
        }
        assert_eq!(guest.awake_mobs(), host.awake_mobs());
        assert_eq!(guest.fight().unit(u).sheet().name, host.fight().unit(u).sheet().name);
        assert!((guest.fight().unit(u).hp() - host.fight().unit(u).hp()).abs() < 0.2);
        assert_eq!(guest.fight().unit(u).pos(), host.fight().unit(u).pos());

        // Fresh late-joining guest snapshot matches after slot makeover!
        let snap2 = Publisher::new().snapshot(&host, 0.0);
        let late =
            Host::from_snapshot(rules, OpenGround, "Downs", vec![], None, &snap2, me).unwrap();
        let lm = late.mob(u).unwrap();
        assert_eq!((lm.creature.as_str(), lm.level, lm.camp), ("razorback_boar", 9, 1));
        assert_eq!(late.awake_mobs(), host.awake_mobs());
        assert!((late.fight().unit(u).hp() - host.fight().unit(u).hp()).abs() < 0.2);
    }
}
