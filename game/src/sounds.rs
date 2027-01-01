//! Every sound of the game that is not music: the fight, spells, steps, the
//! HUD, animals and the air of a place.
//!
//! `data/sounds.json` (the [`SoundBook`]) says what is heard. A *set* is one
//! kind of sound in several variants (`assets/sounds/<set>_<n>.ogg`, made by
//! `tools/sounds`), so nothing plays the same file twice in a row; the
//! tables say which set a sword, a gnoll, a fire spell, a step on gravel or
//! a click of the HUD plays.
//!
//! Two layers:
//! - [`SoundBook::cues`] turns one staged [`Event`] into [`Cue`]s (which
//!   set, where, how loud). It asks a [`Cast`] who the units are. No Engine,
//!   no chance: tested without a sound device.
//! - [`Sounds`] plays cues through Engine (`World::play_sound`), keeps the
//!   loops (a held cast, an open portal, a forge, the bed of a place) and
//!   lets animals call. Files are decoded on a worker thread: the short
//!   ones while the loading screen is up, the long beds when a place first
//!   wants them.
//!
//! Mixing: everything here is on Engine's Effects, Ambience and Ui buses;
//! music (soundtrack, the bard, town bands) is on the Music bus. The four
//! bus volumes are `mix` in the data.

mod treads;
pub use treads::{Footfall, Tread, Treads};

use crate::fx::damage_key as dtype_key;
use crate::host::crew::CrewWord;
use crate::host::{Event, Host};
use crate::intent::PlayerId;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::dungeon::{DoorLook, Thing};
use solvane_base::flat;
use solvane_rules::data::{Ability, DamageType, StatMod, StatusDef, TargetKind, Who};
use solvane_rules::fight::{Cause, Fight, FightEvent, MissKind, MoveKind, Side};
use solvane_rules::inventory::{paperdoll_index, MAIN_HAND, OFF_HAND};
use solvane_rules::items::Slot;
use solvane_rules::{Rules, UnitId};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

// ------------------------------------------------------------------ data

/// The four bus volumes (Engine's `Bus`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mix {
    pub effects: f32,
    pub ambience: f32,
    pub ui: f32,
    pub music: f32,
}

/// How far sounds carry when a set says nothing else, and how soon the
/// same set may sound again (so an area spell is one blow, not twelve).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hearing {
    pub near_m: f32,
    pub range_m: f32,
    pub same_set_gap_s: f32,
    /// How often a swing comes with a voice, and a hit with a cry.
    pub attack_voice: f32,
    pub hurt_voice: f32,
}

/// One set: `n` variants named `<set>_<1..n>.ogg`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SetDef {
    pub n: u32,
    #[serde(default = "one")]
    pub volume: f32,
    /// Each play is tuned at random inside this range.
    #[serde(default = "pitch_range")]
    pub pitch: [f32; 2],
    #[serde(default)]
    pub near_m: Option<f32>,
    #[serde(default)]
    pub range_m: Option<f32>,
    /// A loop (a bed, a fire, a held spell): decoded when first wanted.
    #[serde(default)]
    pub looped: bool,
    /// Instead of `hearing.same_set_gap_s`: hoofbeats of a gallop, and of
    /// several horses, fall closer together than one doubled hit.
    #[serde(default)]
    pub gap_s: Option<f32>,
}

fn one() -> f32 {
    1.0
}

fn pitch_range() -> [f32; 2] {
    [0.96, 1.04]
}

/// What a weapon sounds like: through the air, and (for claws, jaws and
/// fists) what it always lands as, whatever it hits.
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct WeaponSounds {
    pub swing: String,
    #[serde(default)]
    pub hit: Option<String>,
    /// Drawn or readied when a fight starts.
    #[serde(default)]
    pub ready: Option<String>,
    /// How it sounds when it parries a blow, if not like steel (`misses.parry`).
    #[serde(default)]
    pub parry: Option<String>,
}

/// What a blow sounds like on one surface, by the weapon's damage type.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SurfaceHits {
    pub slash: String,
    pub pierce: String,
    pub blunt: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Misses {
    pub dodge: String,
    pub parry: String,
    pub resist: String,
    pub immune: String,
    pub passes_through: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Moves {
    pub charge: String,
    pub retreat: String,
    pub behind: String,
    pub pulled: String,
    pub knockback: String,
}

/// A player's voice (by body: "f", "m").
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PersonVoice {
    pub effort: String,
    pub hurt: String,
    pub death: String,
    pub shout: String,
}

/// How a family of creatures fights and sounds (`bestiary.json` families).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FamilySounds {
    pub swing: String,
    #[serde(default)]
    pub hit: Option<String>,
    /// What a blow lands on (`surfaces`).
    pub surface: String,
    #[serde(default)]
    pub attack: Option<String>,
    #[serde(default)]
    pub hurt: Option<String>,
    #[serde(default)]
    pub death: Option<String>,
    /// What it calls to its own from far off: a howl, a whoop (a crew that `calls`, an alarm).
    #[serde(default)]
    pub far: Option<String>,
    /// When it turns on someone.
    #[serde(default)]
    pub aggro: Option<String>,
    pub fall: String,
    /// The steps of one so heavy that they are heard from afar.
    #[serde(default)]
    pub tread: Option<Tread>,
    #[serde(default = "one")]
    pub pitch: f32,
}

/// One creature that differs from its family (a pup's high voice).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreatureSounds {
    /// Sound like this family instead of its own.
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub pitch: Option<f32>,
    /// What it calls with over a distance, instead of its family's howl (a horn blower's horn).
    #[serde(default)]
    pub far: Option<String>,
}

/// A bow's shot: the string at release and the arrow striking.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ShotSounds {
    pub cast: String,
    pub impact: String,
    /// The arrow striking a surface of this kind (`surfaces`), else `impact`.
    #[serde(default)]
    pub impact_on: BTreeMap<String, String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SpellSounds {
    /// By damage type: the spell gathering, striking, and one tick of it.
    pub cast: BTreeMap<String, String>,
    pub impact: BTreeMap<String, String>,
    pub tick: BTreeMap<String, String>,
    /// A held cast's loop, by damage type (only casts of `channel_min_s` or longer).
    pub channel: BTreeMap<String, String>,
    pub channel_min_s: f32,
    /// A spell without damage: a heal, a blessing, a curse.
    pub cast_heal: String,
    pub cast_other: String,
    pub heal: String,
    /// A heal of this share of the target's health or more.
    pub heal_big: String,
    pub heal_big_share: f32,
    pub tick_heal: String,
    /// An ability that cleanses, one that summons, and someone brought back.
    pub cure: String,
    pub summon: String,
    pub revive: String,
    /// A status coming on, by its first tag in this list.
    pub tags: Vec<(String, String)>,
    pub shield: String,
    pub buff: String,
    pub debuff: String,
    /// Statuses with one of these tags come on silently (songs have their own music).
    pub quiet_tags: Vec<String>,
    pub fizzle: String,
    /// What an ability does that gives it a release of its own at the user
    /// (never an ability's id; see `release`).
    pub shot: ShotSounds,
    /// A wave from the caster, by its kind (damage type or school).
    pub caster_pulses: BTreeMap<DamageType, String>,
    /// A shout that reaches all round (an area call).
    pub shout_wave: String,
    /// Playing dead: a skill that drops all hate and puts nothing on anyone.
    pub feign: String,
    /// A skill that springs the user away.
    pub leap: String,
    /// A status the ability gives that changes a stat: the first rule one
    /// of its changes meets.
    pub mods: Vec<crate::fx::ModLook>,
}

impl SpellSounds {
    /// The one release at the user on Used that an ability's effects call
    /// for, if any; else it sounds as a spell or a blow.
    fn release(&self, a: &AbilityInfo) -> Option<&str> {
        if a.shot {
            return Some(&self.shot.cast);
        }
        if a.pulse {
            if let Some(s) = a.dtype.and_then(|t| self.caster_pulses.get(&t)) {
                return Some(s);
            }
        }
        if a.shouts && a.aoe {
            return Some(&self.shout_wave);
        }
        if a.feigns {
            return Some(&self.feign);
        }
        let rule = self.mods.iter().find(|r| a.mods.iter().any(|m| r.meets(m)));
        if let Some(r) = rule {
            return Some(&r.look);
        }
        a.leaps.then_some(self.leap.as_str())
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StepSounds {
    /// By ground: grass, dirt, gravel, stone, wood, sand, mud, water, snow, leaves.
    pub grounds: BTreeMap<String, String>,
    /// What worn armour adds to each step, by armour weight.
    pub gear: BTreeMap<String, String>,
    pub jump: String,
    pub land_soft: String,
    pub land_hard: String,
    /// Falls from this height land hard, m.
    pub hard_fall_m: f32,
    /// Swimming: in, each stroke, under, up.
    pub water: WaterSounds,
    /// A ridden horse's hoofbeats.
    pub hooves: HoofSounds,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HoofSounds {
    /// By ground, as for footsteps ([`GROUNDS`]).
    pub grounds: BTreeMap<String, String>,
    /// How loud a hoof lands in each gait ([`HOOF_GAITS`]): a gallop
    /// strikes harder than a walk.
    pub gaits: BTreeMap<String, f32>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WaterSounds {
    pub splash_in: String,
    pub stroke: String,
    pub dive: String,
    pub surface: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PortalSounds {
    /// While a portal is being cast.
    pub channel: String,
    /// While a doorway stands open, by its look (`ley`, `grove`).
    pub hum: BTreeMap<String, String>,
    pub fizzle: String,
    /// Someone steps through a doorway.
    pub step: String,
}

/// Something that calls now and then: farm stock, a cat, an idle gnoll.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Call {
    pub set: String,
    /// Calls a minute, for each one of them in earshot.
    pub per_min: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AnimalSounds {
    /// Who calls: `stock/<key>` (animals.json), `cat/<activity>`, `wild/<kind>`
    /// (wildlife.json), `mob/<family>` (an idle mob, overridden by `creature/<id>`);
    /// `/loud` after a stock or mob key is its rarer far call. No line, no call.
    pub calls: BTreeMap<String, Call>,
    pub hear_m: f32,
    /// The shortest and longest pause between any two calls, s.
    pub gap_s: [f32; 2],
}

/// A sound now and then from somewhere round the listener (a bird, an owl).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    pub set: String,
    pub every_s: [f32; 2],
    #[serde(default = "spot_distance")]
    pub distance_m: [f32; 2],
    #[serde(default = "spot_height")]
    pub height_m: [f32; 2],
    /// Only between these hours (start may be after end: over midnight).
    #[serde(default)]
    pub hours: Option<[f32; 2]>,
}

fn spot_distance() -> [f32; 2] {
    [12.0, 45.0]
}

fn spot_height() -> [f32; 2] {
    [2.0, 9.0]
}

/// The bed of a place: one loop and what is heard over it now and then.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BedDef {
    pub set: String,
    #[serde(default)]
    pub spots: Vec<Spot>,
}

/// Something in the world that sounds where it stands (a forge, an oven).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EmitterDef {
    #[serde(default)]
    pub r#loop: Option<String>,
    /// The loop plays inside this distance, m.
    pub hear_m: f32,
    /// Only between these hours (a smith works by day).
    #[serde(default)]
    pub hours: Option<[f32; 2]>,
    #[serde(default)]
    pub spots: Vec<Spot>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ambience {
    /// Beds cross over this long, s.
    pub fade_s: f32,
    /// A bed swaps to another variant of itself after this long, s.
    pub swap_s: [f32; 2],
    /// Hours: [dawn starts, day starts, dusk starts, night starts].
    pub hours: [f32; 4],
    pub beds: BTreeMap<String, BedDef>,
    /// Which bed a place has: `cave`, `indoors/<inn|temple|other>`,
    /// `town/<day|night>`, `wild/<dawn|day|dusk|night>/<open|wood|shore|water>`.
    pub scenes: BTreeMap<String, String>,
    /// By kind: `forge`, `oven` (town fixtures), `campfire`.
    pub emitters: BTreeMap<String, EmitterDef>,
    /// What a landmark does now and then (a clock's whistles): name to set.
    pub landmarks: BTreeMap<String, String>,
}

/// World events, set by moment.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EventSounds {
    pub star_falls: String,
    pub star_lands: String,
    pub tide_leaves: String,
    pub tide_returns: String,
    pub herd_comes: String,
    pub herd_passes: String,
    pub moons_meet: String,
    pub stag_calls: String,
    pub stag_goes: String,
    pub whales_pass: String,
    pub whale_blows: String,
    pub whale_dives: String,
    pub whale_falls: String,
    pub ship_comes: String,
    pub ship_goes: String,
    pub volcano_erupts: String,
    pub volcano_throws: String,
}

impl EventSounds {
    fn sets(&self) -> Vec<(&'static str, &String)> {
        vec![
            ("events.star_falls", &self.star_falls),
            ("events.star_lands", &self.star_lands),
            ("events.tide_leaves", &self.tide_leaves),
            ("events.tide_returns", &self.tide_returns),
            ("events.herd_comes", &self.herd_comes),
            ("events.herd_passes", &self.herd_passes),
            ("events.moons_meet", &self.moons_meet),
            ("events.stag_calls", &self.stag_calls),
            ("events.stag_goes", &self.stag_goes),
            ("events.whales_pass", &self.whales_pass),
            ("events.whale_blows", &self.whale_blows),
            ("events.whale_dives", &self.whale_dives),
            ("events.whale_falls", &self.whale_falls),
            ("events.ship_comes", &self.ship_comes),
            ("events.ship_goes", &self.ship_goes),
            ("events.volcano_erupts", &self.volcano_erupts),
            ("events.volcano_throws", &self.volcano_throws),
        ]
    }
}

impl PortalSounds {
    /// Each single set with its place in the file (the hums are named apart).
    fn sets(&self) -> Vec<(&'static str, &String)> {
        vec![
            ("portals.channel", &self.channel),
            ("portals.fizzle", &self.fizzle),
            ("portals.step", &self.step),
        ]
    }
}

/// `data/sounds.json`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundBook {
    #[serde(default)]
    pub note: String,
    pub mix: Mix,
    pub hearing: Hearing,
    pub sets: BTreeMap<String, SetDef>,
    /// By item base kind (`sword`), or `<kind>:two_hand` for a two-hander
    /// that sounds different.
    pub weapons: BTreeMap<String, WeaponSounds>,
    pub unarmed: WeaponSounds,
    pub surfaces: BTreeMap<String, SurfaceHits>,
    /// Armour weight worn on the chest (`cloth`..`plate`, `none`) to surface.
    pub armour: BTreeMap<String, String>,
    pub block: String,
    /// Shields that do not sound like `block`, by item base id.
    pub shields: BTreeMap<String, String>,
    pub crit: String,
    pub misses: Misses,
    pub moves: Moves,
    pub people: BTreeMap<String, PersonVoice>,
    pub person_fall: String,
    pub families: BTreeMap<String, FamilySounds>,
    /// The steps of single creatures and named enemies so heavy that they are heard from afar.
    #[serde(default)]
    pub treads: BTreeMap<String, Tread>,
    #[serde(default)]
    pub creatures: BTreeMap<String, CreatureSounds>,
    pub spells: SpellSounds,
    pub steps: StepSounds,
    /// The HUD's sounds, by name ([`UI_SOUNDS`]).
    pub ui: BTreeMap<String, String>,
    pub portals: PortalSounds,
    /// Doors of dungeons, by what they are made of. Every look has a line.
    pub doors: BTreeMap<DoorLook, DoorSounds>,
    /// Ordinary things one tries in a dungeon ([`crate::dungeon::things`]). Every sort has a line.
    pub things: BTreeMap<Thing, ThingSound>,
    /// What enemies come out of, by `mobs.json` `sources`.
    pub sources: BTreeMap<String, SourceSounds>,
    /// A dead captain's pipe, that gets his crew out of their graves.
    pub captain_pipes: String,
    /// Pits and snares of the open land.
    pub traps: TrapSounds,
    /// World events, by the moment ([`crate::events`]).
    pub events: EventSounds,
    pub animals: AnimalSounds,
    pub ambience: Ambience,
}

/// A dungeon door as it opens, and under a blow that does not open it yet.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoorSounds {
    pub gives: String,
    pub struck: String,
}

/// An ordinary thing that somebody tries.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThingSound {
    pub set: String,
    pub gain: f32,
}

/// The branches over a pit break, somebody lands in it, a snare snaps shut.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrapSounds {
    pub breaks: String,
    pub lands: String,
    pub snaps: String,
    pub tears: String,
}

impl TrapSounds {
    /// A loop snaps shut, a web tears; a cover breaks, and a moment later somebody lands.
    fn sprung(&self, unit: UnitId, is: solvane_areas::dungeon::Hides) -> Vec<Cue> {
        use solvane_areas::dungeon::Hides;
        match is {
            Hides::Snare => vec![Cue::at(&self.snaps, unit)],
            Hides::Web => vec![Cue::at(&self.tears, unit)],
            _ => vec![Cue::at(&self.breaks, unit), Cue::at(&self.lands, unit).after(0.45)],
        }
    }
}

/// A nest, a grave or a loose wall before something comes out of it, and as it does.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSounds {
    pub stirs: String,
    pub opens: String,
}

/// What a world event sounds like, and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventMoment {
    StarFalls,
    StarLands,
    TideLeaves,
    TideReturns,
    /// A great herd sets out, and its hooves close by.
    HerdComes,
    HerdPasses,
    /// Both moons stand together, and the flowers open.
    MoonsMeet,
    /// The white stag shows itself, and goes on when followed.
    StagCalls,
    StagGoes,
    /// Whales sing as they come, blow, dive and fall back from a leap.
    WhalesPass,
    WhaleBlows,
    WhaleDives,
    WhaleFalls,
    /// A merchant ship comes to anchor, and sets sail again.
    ShipComes,
    ShipGoes,
    /// A volcano breaks out, and throws a handful of bombs.
    VolcanoErupts,
    VolcanoThrows,
}

/// Every HUD sound the game asks for by name.
pub const UI_SOUNDS: &[&str] = &[
    "click",
    "open",
    "close",
    "error",
    "shutter",
    "lever",
    "ratchet",
    "not_ready",
    "target",
    "coins",
    "item_pick",
    "loot_open",
    "loot_uncommon",
    "loot_rare",
    "loot_exquisite",
    "loot_mythic",
    "equip_none",
    "equip_cloth",
    "equip_leather",
    "equip_chain",
    "equip_plate",
    "quest_accept",
    "quest_progress",
    "quest_complete",
    "said",
    "learn",
    "attune",
    "discover",
    "combat_start",
    "light_turns",
    "light_returns",
    "water_rises",
    "water_falls",
    "death",
    "revive",
];

/// The grounds a step can fall on.
pub const GROUNDS: &[&str] = &[
    "grass", "dirt", "gravel", "stone", "wood", "sand", "mud", "water", "snow", "leaves",
];

impl HoofSounds {
    /// Pushes what is missing or never asked for onto `out`; gives the
    /// sets named, by where they are named.
    fn check(&self, out: &mut Vec<String>) -> Vec<(String, &String)> {
        let mut sets = vec![];
        for g in GROUNDS {
            match self.grounds.get(*g) {
                Some(s) => sets.push((format!("steps.hooves.grounds.{g}"), s)),
                None => out.push(format!("steps.hooves.grounds: no line for `{g}`")),
            }
        }
        for g in HOOF_GAITS {
            match self.gaits.get(*g) {
                Some(v) if (0.0..=2.0).contains(v) => {}
                Some(v) => out.push(format!("steps.hooves.gaits.{g}: {v} is not 0..2")),
                None => out.push(format!("steps.hooves.gaits: no line for `{g}`")),
            }
        }
        for k in self.grounds.keys().filter(|k| !GROUNDS.contains(&k.as_str())) {
            out.push(format!("steps.hooves.grounds.{k}: the game never asks for it"));
        }
        for k in self.gaits.keys().filter(|k| !HOOF_GAITS.contains(&k.as_str())) {
            out.push(format!("steps.hooves.gaits.{k}: the game never asks for it"));
        }
        sets
    }
}

/// The riding gaits whose clips carry hoofbeats (`bodies::riding`).
pub const HOOF_GAITS: &[&str] = &["ride_walk", "ride_trot", "ride_gallop"];

/// The places a bed is chosen for.
pub const WILD_TIMES: &[&str] = &["dawn", "day", "dusk", "night"];
pub const WILD_LANDS: &[&str] = &["open", "wood", "shore", "water", "lake"];

/// Within this of a lake's shore the listener is at the lake, m.
pub const LAKE_M: f32 = 45.0;
/// Within this of the sea's coast (and nearer it than any lake) the
/// listener is on the sea shore, m.
pub const SHORE_M: f32 = 60.0;

/// What kind of wild land the listener is in, for the bed: `lake` near a
/// lake (whatever the sea does: a lake never sounds of surf), `shore` near
/// the sea, `water` in a river, else `wood` or `open`. `lake_m` is the
/// distance to the nearest lake (0 on it), `coast_m` the signed distance to
/// the sea's coast (positive on land).
pub fn wild_land(in_water: bool, wooded: bool, lake_m: f32, coast_m: f32) -> &'static str {
    if lake_m < LAKE_M && lake_m <= coast_m.max(0.0) {
        "lake"
    } else if coast_m < SHORE_M {
        "shore"
    } else if in_water {
        "water"
    } else if wooded {
        "wood"
    } else {
        "open"
    }
}
pub const ROOMS: &[&str] = &["inn", "temple", "other"];

fn physical(d: DamageType) -> bool {
    matches!(
        d,
        DamageType::Slash | DamageType::Pierce | DamageType::Blunt
    )
}

/// All damage types, for the checks.
const DTYPES: [DamageType; 15] = [
    DamageType::Slash,
    DamageType::Pierce,
    DamageType::Blunt,
    DamageType::Fire,
    DamageType::Cold,
    DamageType::Poison,
    DamageType::Disease,
    DamageType::Arcane,
    DamageType::Shadow,
    DamageType::Radiant,
    DamageType::Nature,
    DamageType::Lightning,
    DamageType::Astral,
    DamageType::Psychic,
    DamageType::Spirit,
];

impl SoundBook {
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join("../data/sounds.json");
        solvane_base::files::read_json(&path)
    }

    /// The files of a set, relative to `assets/sounds/`.
    pub fn files(&self, set: &str) -> Vec<String> {
        let n = self.sets.get(set).map_or(0, |s| s.n);
        (1..=n).map(|k| format!("{set}_{k}.ogg")).collect()
    }

    /// What landmarks do now and then, with where each is named.
    fn landmark_sounds(&self) -> impl Iterator<Item = (String, &str)> {
        self.ambience.landmarks.iter().map(|(k, s)| (format!("ambience.landmarks.{k}"), s.as_str()))
    }

    /// The sets an ability's effects can call for, with where each is named.
    fn effect_sounds(&self) -> Vec<(String, &str)> {
        let sp = &self.spells;
        let mut v: Vec<(String, &str)> = [&sp.shot.cast, &sp.shot.impact, &sp.shout_wave, &sp.feign, &sp.leap]
            .into_iter()
            .map(|s| ("spells".to_string(), s.as_str()))
            .collect();
        v.extend(sp.shot.impact_on.iter().map(|(k, s)| (format!("spells.shot.impact_on.{k}"), s.as_str())));
        v.extend(sp.caster_pulses.iter().map(|(t, s)| (format!("spells.caster_pulses.{}", dtype_key(*t)), s.as_str())));
        v.extend(sp.mods.iter().map(|r| (format!("spells.mods.{}", r.stat), r.look.as_str())));
        v
    }

    /// The sets of world events, portals, heavy treads, every door look and every source, with their place
    /// in the file. A look or a source without a line is a problem.
    fn placed_sets(&self, rules: &Rules, problems: &mut Vec<String>) -> Vec<(String, &String)> {
        let events = self.events.sets().into_iter().chain(self.portals.sets());
        let mut sets: Vec<(String, &String)> = events.map(|(place, set)| (place.to_owned(), set)).collect();
        for look in DoorLook::ALL {
            match self.doors.get(&look) {
                Some(d) => sets.extend([(format!("doors.{look:?}.gives"), &d.gives), (format!("doors.{look:?}.struck"), &d.struck)]),
                None => problems.push(format!("doors: no line for {look:?}")),
            }
        }
        for thing in Thing::ALL {
            match self.things.get(&thing) {
                Some(s) => sets.push((format!("things.{thing:?}"), &s.set)),
                None => problems.push(format!("things: no line for {thing:?}")),
            }
        }
        for id in rules.mobs.sources.kinds.keys() {
            match self.sources.get(id) {
                Some(s) => sets.extend([(format!("sources.{id}.stirs"), &s.stirs), (format!("sources.{id}.opens"), &s.opens)]),
                None => problems.push(format!("sources: no line for {id}")),
            }
        }
        for (id, tread) in &self.treads {
            if rules.boss(id).is_err() && rules.creature(id).is_err() {
                problems.push(format!("treads.{id}: not in the bestiary"));
            }
            sets.push((format!("treads.{id}"), &tread.set));
        }
        sets.push(("captain_pipes".to_owned(), &self.captain_pipes));
        sets.extend([("traps breaks", &self.traps.breaks), ("traps lands", &self.traps.lands), ("traps snaps", &self.traps.snaps), ("traps tears", &self.traps.tears)].map(|(k, s)| (k.to_owned(), s)));
        sets
    }

    /// What is wrong with the book against the rules and the files in
    /// `assets/sounds/`: unknown sets, missing files, creature families,
    /// weapons, damage types or places without a sound. Empty when sound.
    pub fn problems(&self, rules: &Rules, sounds_dir: Option<&Path>) -> Vec<String> {
        let mut out = Vec::new();
        let want = |place: &str, set: &str, used: &mut BTreeSet<String>, out: &mut Vec<String>| {
            if !self.sets.contains_key(set) {
                out.push(format!("{place}: unknown set `{set}`"));
            }
            used.insert(set.to_string());
        };
        let mut seen: BTreeSet<String> = BTreeSet::new();
        macro_rules! w {
            ($place:expr, $set:expr) => {
                want(&$place, $set, &mut seen, &mut out)
            };
        }
        for (k, ws) in self
            .weapons
            .iter()
            .chain([(&"unarmed".to_string(), &self.unarmed)])
        {
            w!(format!("weapons.{k}.swing"), &ws.swing);
            for s in ws.hit.iter().chain(ws.ready.iter()).chain(ws.parry.iter()) {
                w!(format!("weapons.{k}"), s);
            }
        }
        for (k, s) in &self.surfaces {
            for set in [&s.slash, &s.pierce, &s.blunt] {
                w!(format!("surfaces.{k}"), set);
            }
        }
        for (k, surface) in &self.armour {
            if !self.surfaces.contains_key(surface) {
                out.push(format!("armour.{k}: unknown surface `{surface}`"));
            }
        }
        for k in ["none", "cloth", "leather", "chain", "plate"] {
            if !self.armour.contains_key(k) {
                out.push(format!("armour: no line for `{k}`"));
            }
            if !self.steps.gear.contains_key(k) && k != "none" && k != "cloth" {
                out.push(format!("steps.gear: no line for `{k}`"));
            }
        }
        w!("block", &self.block);
        for (k, set) in &self.shields {
            w!(format!("shields.{k}"), set);
            if !rules.base(k).is_ok_and(|b| b.shield.is_some()) {
                out.push(format!("shields.{k}: not a shield in data/items.json"));
            }
        }
        w!("crit", &self.crit);
        w!("person_fall", &self.person_fall);
        let m = &self.misses;
        for s in [&m.dodge, &m.parry, &m.resist, &m.immune, &m.passes_through] {
            w!("misses", s);
        }
        let m = &self.moves;
        for s in [&m.charge, &m.retreat, &m.behind, &m.pulled, &m.knockback] {
            w!("moves", s);
        }
        for body in ["f", "m"] {
            match self.people.get(body) {
                Some(p) => {
                    for s in [&p.effort, &p.hurt, &p.death, &p.shout] {
                        w!(format!("people.{body}"), s);
                    }
                }
                None => out.push(format!("people: no voice for body `{body}`")),
            }
        }
        for (k, f) in &self.families {
            w!(format!("families.{k}.swing"), &f.swing);
            w!(format!("families.{k}.fall"), &f.fall);
            for s in [&f.hit, &f.attack, &f.hurt, &f.death, &f.aggro, &f.far, &f.tread.as_ref().map(|t| t.set.clone())]
                .into_iter()
                .flatten()
            {
                w!(format!("families.{k}"), s);
            }
            if !self.surfaces.contains_key(&f.surface) {
                out.push(format!("families.{k}: unknown surface `{}`", f.surface));
            }
        }
        for (k, c) in &self.creatures {
            if let Some(f) = c.family.as_ref().filter(|f| !self.families.contains_key(*f)) {
                out.push(format!("creatures.{k}: unknown family `{f}`"));
            }
            c.far.iter().for_each(|far| w!(format!("creatures.{k}.far"), far));
            if rules.creature(k).is_err() && rules.pet(k).is_err() && rules.boss(k).is_err() {
                out.push(format!("creatures.{k}: unknown creature, summon or boss"));
            }
        }
        for pet in &rules.mobs.pets {
            if self.creature_voice(&pet.id, "").is_none() {
                out.push(format!("creatures.{}: summon needs a sound family", pet.id));
            }
        }
        // Every creature of the bestiary sounds like some family here.
        let mut families: BTreeSet<&str> = BTreeSet::new();
        for c in &rules.bestiary.creatures {
            families.insert(self.family_of(&c.id, &c.family));
        }
        for b in &rules.bestiary.bosses {
            families.insert(&b.family);
        }
        for f in families {
            if !self.families.contains_key(f) {
                out.push(format!("families: no line for the bestiary family `{f}`"));
            }
        }
        // Every weapon a hand can hold has a line.
        for b in &rules.items.bases {
            if b.weapon.is_some()
                && matches!(b.slot, Slot::MainHand | Slot::TwoHand)
                && self.weapon(&b.kind, b.slot).is_none()
            {
                out.push(format!("weapons: no line for `{}` ({})", b.kind, b.id));
            }
        }
        let sp = &self.spells;
        for d in DTYPES {
            let k = dtype_key(d);
            if physical(d) {
                continue;
            }
            for (name, table) in [
                ("cast", &sp.cast),
                ("impact", &sp.impact),
                ("tick", &sp.tick),
                ("channel", &sp.channel),
            ] {
                if !table.contains_key(&k) {
                    out.push(format!("spells.{name}: no line for `{k}`"));
                }
            }
        }
        for (name, table) in [
            ("cast", &sp.cast),
            ("impact", &sp.impact),
            ("tick", &sp.tick),
            ("channel", &sp.channel),
        ] {
            for (k, s) in table {
                w!(format!("spells.{name}.{k}"), s);
            }
        }
        for d in ["slash", "pierce", "blunt"] {
            if !sp.tick.contains_key(d) {
                out.push(format!("spells.tick: no line for `{d}` (bleeds)"));
            }
        }
        for s in [
            &sp.cast_heal,
            &sp.cast_other,
            &sp.heal,
            &sp.heal_big,
            &sp.tick_heal,
            &sp.cure,
            &sp.summon,
            &sp.revive,
            &sp.shield,
            &sp.buff,
            &sp.debuff,
            &sp.fizzle,
        ] {
            w!("spells", s);
        }
        for (t, s) in &sp.tags {
            w!(format!("spells.tags.{t}"), s);
        }
        for (place, s) in self.effect_sounds().into_iter().chain(self.landmark_sounds()) {
            w!(place, s);
        }
        for k in sp.shot.impact_on.keys().filter(|k| !self.surfaces.contains_key(*k)) {
            out.push(format!("spells.shot.impact_on: no surface `{k}`"));
        }
        for g in GROUNDS {
            match self.steps.grounds.get(*g) {
                Some(s) => w!(format!("steps.grounds.{g}"), s),
                None => out.push(format!("steps.grounds: no line for `{g}`")),
            }
        }
        let gear = self.steps.gear.iter().map(|(k, s)| (format!("steps.gear.{k}"), s));
        gear.chain(self.steps.hooves.check(&mut out)).for_each(|(k, s)| w!(k, s));
        for s in [
            &self.steps.jump,
            &self.steps.land_soft,
            &self.steps.land_hard,
            &self.steps.water.splash_in,
            &self.steps.water.stroke,
            &self.steps.water.dive,
            &self.steps.water.surface,
        ] {
            w!("steps", s);
        }
        for name in UI_SOUNDS {
            match self.ui.get(*name) {
                Some(s) => w!(format!("ui.{name}"), s),
                None => out.push(format!("ui: no line for `{name}`")),
            }
        }
        for k in self.ui.keys() {
            if !UI_SOUNDS.contains(&k.as_str()) {
                out.push(format!("ui.{k}: the game never asks for it"));
            }
        }
        for (place, set) in self.placed_sets(rules, &mut out) {
            w!(place, set);
        }
        for look in ["ley", "grove"] {
            match self.portals.hum.get(look) {
                Some(s) => w!(format!("portals.hum.{look}"), s),
                None => out.push(format!("portals.hum: no line for `{look}`")),
            }
        }
        for (k, c) in &self.animals.calls {
            w!(format!("animals.calls.{k}"), &c.set);
        }
        let a = &self.ambience;
        for (k, b) in &a.beds {
            w!(format!("ambience.beds.{k}"), &b.set);
            // Beds are plain air, named so: never a sound with an event in it.
            if !b.set.starts_with("ambience/bed_") {
                out.push(format!(
                    "ambience.beds.{k}: `{}` is not a bed (beds are ambience/bed_<place>)",
                    b.set
                ));
            }
            if self.sets.get(&b.set).is_some_and(|s| !s.looped) {
                out.push(format!("ambience.beds.{k}: `{}` is not a loop", b.set));
            }
            for s in &b.spots {
                w!(format!("ambience.beds.{k}.spots"), &s.set);
            }
        }
        for key in scene_keys() {
            match a.scenes.get(&key) {
                Some(b) if a.beds.contains_key(b) => {}
                Some(b) => out.push(format!("ambience.scenes.{key}: unknown bed `{b}`")),
                None => out.push(format!("ambience.scenes: no line for `{key}`")),
            }
        }
        for (k, e) in &a.emitters {
            for s in e.r#loop.iter() {
                w!(format!("ambience.emitters.{k}.loop"), s);
            }
            for s in &e.spots {
                w!(format!("ambience.emitters.{k}.spots"), &s.set);
            }
        }
        for k in ["forge", "oven", "campfire", "hearth", "bell"] {
            if !a.emitters.contains_key(k) {
                out.push(format!("ambience.emitters: no line for `{k}`"));
            }
        }
        // Loop sets are the ones played as loops.
        for name in [&self.portals.channel]
            .into_iter()
            .chain(self.portals.hum.values())
            .chain(sp.channel.values())
        {
            if self.sets.get(name).is_some_and(|s| !s.looped) {
                out.push(format!(
                    "`{name}` is played as a loop but is not marked `looped`"
                ));
            }
        }
        for (name, def) in &self.sets {
            if def.n == 0 {
                out.push(format!("sets.{name}: n is 0"));
            }
            if !seen.contains(name) {
                out.push(format!("sets.{name}: nothing plays it"));
            }
        }
        if let Some(dir) = sounds_dir {
            let missing = self.missing_files(dir);
            if !missing.is_empty() {
                out.push(format!(
                    "{} sound files are missing, the first: {}",
                    missing.len(),
                    missing[0].display()
                ));
            }
        }
        out
    }

    /// The files the sets name that are not in `dir` (`assets/sounds`).
    pub fn missing_files(&self, dir: &Path) -> Vec<PathBuf> {
        self.sets
            .keys()
            .flat_map(|s| self.files(s))
            .map(|f| dir.join(f))
            .filter(|p| !p.is_file())
            .collect()
    }

    /// The family a creature sounds like.
    pub fn family_of<'a>(&'a self, creature: &str, family: &'a str) -> &'a str {
        self.creatures
            .get(creature)
            .and_then(|c| c.family.as_deref())
            .unwrap_or(family)
    }

    /// A weapon's sounds by its base kind and slot.
    pub fn weapon(&self, kind: &str, slot: Slot) -> Option<&WeaponSounds> {
        if slot == Slot::TwoHand {
            if let Some(w) = self.weapons.get(&format!("{kind}:two_hand")) {
                return Some(w);
            }
        }
        self.weapons.get(kind)
    }

    /// How a creature of the bestiary sounds.
    pub fn creature_voice(&self, creature: &str, family: &str) -> Option<Voice> {
        let f = self.families.get(self.family_of(creature, family))?;
        let own = self.creatures.get(creature);
        let pitch = own.and_then(|c| c.pitch).unwrap_or(f.pitch);
        Some(Voice {
            swing: f.swing.clone(),
            hit: f.hit.clone(),
            ready: None,
            parry: None,
            block: None,
            surface: f.surface.clone(),
            attack: f.attack.clone(),
            hurt: f.hurt.clone(),
            death: f.death.clone(),
            aggro: f.aggro.clone(),
            far: own.and_then(|c| c.far.clone()).or(f.far.clone()),
            shout: f.aggro.clone().or(f.attack.clone()),
            fall: f.fall.clone(),
            pitch,
            player: false,
            armour: "none".into(),
        })
    }

    /// How a player sounds: their body's voice, the weapon in their hand
    /// (`kind` and slot of its base) and the armour on their chest.
    pub fn player_voice(
        &self,
        body: &str,
        weapon: Option<(&str, Slot)>,
        shield: Option<&str>,
        armour: &str,
    ) -> Option<Voice> {
        let p = self.people.get(body)?;
        let w = match weapon {
            Some((kind, slot)) => self.weapon(kind, slot)?,
            None => &self.unarmed,
        };
        Some(Voice {
            swing: w.swing.clone(),
            hit: w.hit.clone(),
            ready: w.ready.clone(),
            parry: w.parry.clone(),
            block: shield.and_then(|id| self.shields.get(id)).cloned(),
            surface: self.armour.get(armour)?.clone(),
            attack: Some(p.effort.clone()),
            hurt: Some(p.hurt.clone()),
            death: Some(p.death.clone()),
            aggro: None,
            far: None,
            shout: Some(p.shout.clone()),
            fall: self.person_fall.clone(),
            pitch: 1.0,
            player: true,
            armour: armour.to_string(),
        })
    }

    /// The bed of a place.
    pub fn bed(&self, place: &Place) -> Option<&str> {
        self.ambience
            .scenes
            .get(&place.key(&self.ambience.hours))
            .map(String::as_str)
    }

    fn idle_calls(&self, creature: &str, family: &str) -> [String; 2] {
        let mut key = format!("creature/{creature}");
        if !self.animals.calls.contains_key(&key) {
            key = format!("mob/{}", self.family_of(creature, family));
        }
        let loud = format!("{key}/loud");
        [key, loud]
    }

    /// An arrow striking, if the blow was a bow's shot: by the surface hit.
    fn arrow(&self, cast: &dyn Cast, user: UnitId, id: &str, target: &Voice) -> Option<&str> {
        let shot = &self.spells.shot;
        cast.ability(user, id).filter(|a| a.shot)?;
        Some(shot.impact_on.get(&target.surface).unwrap_or(&shot.impact))
    }

    // Both halves of the warning use the same school. Leave hit sounds to
    // the damage that actually landed, including resisted and split attacks.
    fn gathering(&self, a: &AbilityInfo) -> (&str, Option<&str>) {
        let sp = &self.spells;
        let key = a.dtype.filter(|d| a.spell || !physical(*d)).map(dtype_key);
        let cast = match &key {
            Some(k) => sp.cast.get(k).unwrap_or(&sp.cast_other),
            None if a.heals => &sp.cast_heal,
            None => &sp.cast_other,
        };
        let channel = key
            .and_then(|k| sp.channel.get(&k))
            .or_else(|| sp.channel.get(if a.heals { "radiant" } else { "arcane" }));
        (cast, channel.map(String::as_str))
    }

    /// The sounds of one staged event. `own` is the player at this screen.
    pub fn cues(&self, e: &Event, cast: &dyn Cast, own: PlayerId) -> Vec<Cue> {
        let mut out = Vec::new();
        let ui = |name: &str| Cue::ui(self.ui.get(name).map_or("", |s| s));
        let at_player = |who: PlayerId, set: &str| cast.unit_of(who).map(|u| Cue::at(set, u));
        match e {
            Event::Fight(fe) => self.fight_cues(fe, cast, own, &mut out),
            Event::AlarmRaised { by, .. } | Event::CrewSays { by, word: CrewWord::FindsBody | CrewWord::Calls | CrewWord::Scents | CrewWord::Rings } => {
                let voice = cast.voice(*by).filter(|v| !v.player);
                out.extend(voice.and_then(|v| Some(Cue::at(v.far.as_ref().or(v.aggro.as_ref())?, *by).tuned(v.pitch))));
            }
            Event::CrewSays { by, word: word @ (CrewWord::Stirs | CrewWord::Hatches) } => {
                let of = cast.source(*by).and_then(|id| self.sources.get(&id));
                out.extend(of.map(|s| Cue::at(if *word == CrewWord::Stirs { &s.stirs } else { &s.opens }, *by)));
            }
            Event::TrapSprung { unit, is, .. } => out.extend(self.traps.sprung(*unit, *is)),
            Event::CrewSays { by, word: CrewWord::Pounds } => out.push(Cue::at(&self.doors[&DoorLook::Planks].struck, *by)),
            Event::CrewSays { by, word: CrewWord::Pipes } => out.push(Cue::at(&self.captain_pipes, *by)),
            Event::CrewSays { by, word: CrewWord::RunsHome | CrewWord::Drops | CrewWord::GetsUp | CrewWord::Wakes | CrewWord::Springs | CrewWord::FliesOn | CrewWord::ComesOut } => {
                let voice = cast.voice(*by).filter(|v| !v.player);
                out.extend(voice.and_then(|v| Some(Cue::at(v.aggro.as_deref()?, *by).tuned(v.pitch))));
            }
            Event::Jumped { who } => out.extend(at_player(*who, &self.steps.jump)),
            Event::Water { who, change } => {
                use crate::host::WaterChange as W;
                let w = &self.steps.water;
                let set = match change {
                    W::Entered => Some(&w.splash_in),
                    W::Dived => Some(&w.dive),
                    W::Surfaced => Some(&w.surface),
                    W::Left => None,
                };
                out.extend(set.and_then(|s| at_player(*who, s)));
            }
            Event::Landed { who, fall_m } if *fall_m > 0.2 => {
                let set = if *fall_m >= self.steps.hard_fall_m {
                    &self.steps.land_hard
                } else {
                    &self.steps.land_soft
                };
                out.extend(at_player(*who, set));
            }
            Event::Refused { who, why } if *who == own => {
                use crate::host::Refused as R;
                out.push(ui(if matches!(why, R::NotReady | R::Casting) {
                    "not_ready"
                } else {
                    "error"
                }));
            }
            Event::DoorShut { who, .. } if *who == own => out.push(ui("not_ready")),
            Event::DoorStruck { who, look, .. } => out.extend(at_player(*who, &self.doors[look].struck)),
            // (The same for one that opens something: what opens makes its own sound.)
            Event::Tried { who, thing, .. } => {
                let of = &self.things[thing];
                out.extend(at_player(*who, &of.set).map(|c| c.gain(of.gain)));
            }
            // One that opened by itself is heard by nobody in particular.
            Event::DoorGave { who: Some(who), look, bites: false, .. } => {
                out.extend(at_player(*who, &self.doors[look].gives));
            }
            Event::DoorSwung { by: Some(by), look, barred, .. } => {
                let of = &self.doors[look];
                out.push(Cue::at(&of.gives, *by).gain(0.8));
                // The bar drops into its brackets.
                out.extend(barred.then(|| Cue::at(&of.struck, *by).after(0.6)));
            }
            Event::ItemRefused { who, .. } | Event::QuestRefused { who, .. } if *who == own => {
                out.push(ui("error"));
            }
            Event::Targeted {
                who,
                target: Some(_),
            } if *who == own => out.push(ui("target")),
            Event::LootReady { who, best, .. } if *who == own => {
                // A find worth a chime, else the bag opening.
                let name = best.map(|r| format!("loot_{}", format!("{r:?}").to_lowercase()));
                out.push(match name.filter(|n| self.ui.contains_key(n)) {
                    Some(n) => ui(&n),
                    None => ui("loot_open"),
                });
            }
            Event::CacheLooted { who, .. } if *who == own => {
                out.push(ui("loot_open"));
                out.push(ui("item_pick").after(0.12));
            }
            Event::ProgressKeyFound { who, fixture_id, .. } if fixture_id.starts_with("coast/") => {
                if *who == own {
                    out.extend(self.coast_keys(fixture_id));
                }
            }
            Event::ProgressKeyFound { pulled: false, .. } => {
                out.push(ui("item_pick"));
            }
            Event::LightTurns { who, dark, .. } if *who == own => {
                out.push(ui(if *dark { "light_turns" } else { "light_returns" }));
            }
            // The two strokes of high water, and the water after them.
            Event::WaterTurns { who, rises, .. } if *who == own => {
                if *rises {
                    out.extend([0., 1.1].map(|s| Cue::ui("ambience/bell").tuned(0.7).after(s)));
                }
                out.push(ui(if *rises { "water_rises" } else { "water_falls" }));
            }
            Event::HazardWarning { who, .. } if *who == own => {
                out.push(ui("deny"));
            }
            Event::Looted {
                who, coin, things, ..
            } if *who == own => {
                if *coin > 0 {
                    out.push(ui("coins"));
                }
                if !things.is_empty() {
                    out.push(ui("item_pick").after(0.12));
                }
            }
            Event::Equipped { who } if *who == own => {
                let armour = cast
                    .unit_of(own)
                    .and_then(|u| cast.voice(u))
                    .map_or("none".to_string(), |v| v.armour);
                out.push(ui(&format!("equip_{armour}")));
            }
            Event::LevelUp { who, learned, .. } if *who == own && !learned.is_empty() => {
                out.push(ui("learn").after(1.6));
            }
            Event::Trained { who, .. } | Event::Scribed { who, .. } if *who == own => {
                out.push(ui("learn"))
            }
            Event::Said { who, .. } if *who == own => out.push(ui("said")),
            Event::PartyChat { who, .. } if *who != own => out.push(ui("said")),
            Event::Quest { who, news } if *who == own => {
                use solvane_rules::quests::News;
                out.push(ui(match news {
                    News::Accepted { .. } => "quest_accept",
                    News::Progress { .. } | News::Advanced { .. } => "quest_progress",
                    News::Completed { .. } => "quest_complete",
                    News::Abandoned { .. } | News::LeadDismissed { .. } => "close",
                }));
            }
            Event::Attuned { who, .. } if *who == own => out.push(ui("attune")),
            Event::EnteredRegion { who, .. } if *who == own => out.push(ui("discover")),
            Event::PortalFizzled { who } => out.extend(at_player(*who, &self.portals.fizzle)),
            _ => {}
        }
        out.retain(|c| !c.set.is_empty());
        out
    }

    /// The bell under the coast, its echo, and whatever else is found there.
    fn coast_keys(&self, id: &str) -> Vec<Cue> {
        let bell = |delay: f32, pitch: f32| Cue::ui("ambience/bell").tuned(pitch).after(delay);
        match id {
            "coast/bell" => vec![bell(0., 0.74)],
            "coast/echo" => vec![bell(0., 0.74), bell(0.86, 0.74), bell(2.12, 1.08)],
            _ => vec![Cue::ui(self.ui.get("item_pick").map_or("", |s| s))],
        }
    }

    fn fight_cues(&self, fe: &FightEvent, cast: &dyn Cast, own: PlayerId, out: &mut Vec<Cue>) {
        let own_unit = cast.unit_of(own);
        let is_own = |u: UnitId| own_unit == Some(u);
        let h = &self.hearing;
        let sp = &self.spells;
        match fe {
            FightEvent::Engaged { unit } => {
                let Some(v) = cast.voice(*unit) else { return };
                if is_own(*unit) {
                    out.extend(self.ui.get("combat_start").map(|s| Cue::ui(s)));
                    out.extend(v.ready.as_deref().map(|s| Cue::at(s, *unit).after(0.25)));
                } else if !v.player {
                    out.extend(v.aggro.as_deref().map(|s| Cue::at(s, *unit).tuned(v.pitch)));
                }
            }
            FightEvent::Swing { unit, .. } => {
                let Some(v) = cast.voice(*unit) else { return };
                out.push(Cue::at(&v.swing, *unit));
                out.extend(
                    v.attack
                        .as_deref()
                        .map(|s| Cue::at(s, *unit).tuned(v.pitch).sometimes(h.attack_voice)),
                );
            }
            FightEvent::CastStarted { unit, ability, .. } => {
                // A spell gathers; a bow drawn or a blow wound up is heard at its release.
                if let Some(a) = cast.ability(*unit, ability).filter(|a| a.spell) {
                    out.push(Cue::at(self.gathering(&a).0, *unit));
                }
            }
            FightEvent::Used { unit, ability, .. } => {
                let (Some(a), Some(v)) = (cast.ability(*unit, ability), cast.voice(*unit)) else {
                    return;
                };
                if a.shouts {
                    out.extend(v.shout.as_deref().map(|s| Cue::at(s, *unit).tuned(v.pitch)));
                }
                if a.summons {
                    out.push(Cue::at(&sp.summon, *unit));
                }
                if a.cleanses {
                    out.push(Cue::at(&sp.cure, *unit));
                }
                if let Some(set) = sp.release(&a) {
                    out.push(Cue::at(set, *unit));
                } else if a.spell {
                    if a.cast_s <= 0.0 {
                        out.push(Cue::at(self.gathering(&a).0, *unit));
                    } // else heard when the cast began
                } else if a.hits {
                    // A martial blow: the weapon through the air, with effort.
                    out.push(Cue::at(&v.swing, *unit).gain(1.15));
                    out.extend(
                        v.attack
                            .as_deref()
                            .map(|s| Cue::at(s, *unit).tuned(v.pitch).sometimes(0.7)),
                    );
                }
            }
            FightEvent::Hit {
                user,
                target,
                crit,
                blocked,
                cause,
                dtype,
                ..
            } => {
                let (Some(uv), Some(tv)) = (cast.voice(*user), cast.voice(*target)) else {
                    return;
                };
                let key = dtype_key(*dtype);
                let blow = |out: &mut Vec<Cue>, gain: f32| {
                    let set = match (&uv.hit, self.surfaces.get(&tv.surface)) {
                        (Some(s), _) => s.as_str(),
                        (None, Some(s)) => match dtype {
                            DamageType::Slash => &s.slash,
                            DamageType::Pierce => &s.pierce,
                            _ => &s.blunt,
                        },
                        (None, None) => return,
                    };
                    if *blocked {
                        out.push(Cue::at(tv.block.as_ref().unwrap_or(&self.block), *target));
                    }
                    out.push(Cue::at(set, *target).gain(if *blocked { 0.5 * gain } else { gain }));
                    if *crit {
                        out.push(Cue::at(&self.crit, *target));
                    }
                };
                match cause {
                    Cause::Status(_) => {
                        out.extend(sp.tick.get(&key).map(|s| Cue::at(s, *target)));
                        return;
                    }
                    Cause::Swing if physical(*dtype) => blow(out, 1.0),
                    Cause::Swing => {
                        out.extend(sp.impact.get(&key).map(|s| Cue::at(s, *target).gain(0.7)))
                    }
                    Cause::Ability(id) => {
                        match (self.arrow(cast, *user, id, &tv), physical(*dtype)) {
                            (Some(s), _) => out.push(Cue::at(s, *target)),
                            (None, true) => blow(out, 1.1),
                            (None, false) => {
                                out.extend(sp.impact.get(&key).map(|s| Cue::at(s, *target)))
                            }
                        }
                    }
                }
                let chance = if *crit { 1.0 } else { h.hurt_voice };
                out.extend(tv.hurt.as_deref().map(|s| {
                    Cue::at(s, *target)
                        .tuned(tv.pitch)
                        .sometimes(chance)
                        .after(0.05)
                }));
            }
            FightEvent::Missed { target, kind, .. } => {
                let m = &self.misses;
                let set = match kind {
                    MissKind::Miss => return,
                    MissKind::Dodge => &m.dodge,
                    MissKind::Parry => {
                        let with = cast.voice(*target).and_then(|v| v.parry);
                        out.push(Cue::at(with.as_ref().unwrap_or(&m.parry), *target));
                        return;
                    }
                    MissKind::Resist => &m.resist,
                    MissKind::Immune | MissKind::InterruptHardened => &m.immune,
                    MissKind::PassesThrough => &m.passes_through,
                };
                out.push(Cue::at(set, *target));
            }
            FightEvent::Healed {
                target,
                amount,
                cause,
                ..
            } => {
                let set = match cause {
                    Cause::Status(_) => &sp.tick_heal,
                    _ if *amount >= sp.heal_big_share * cast.max_hp(*target) => &sp.heal_big,
                    _ => &sp.heal,
                };
                out.push(Cue::at(set, *target));
            }
            FightEvent::StatusOn { unit, status, from } => {
                let Some(s) = cast.status(*unit, status) else {
                    return;
                };
                if s.tags.iter().any(|t| sp.quiet_tags.contains(t)) {
                    return;
                }
                let set = match sp.tags.iter().find(|(t, _)| s.tags.contains(t)) {
                    Some((_, set)) => set,
                    None if s.absorbs => &sp.shield,
                    None if cast.foes(*from, *unit) => &sp.debuff,
                    None => &sp.buff,
                };
                out.push(Cue::at(set, *unit).once_per(format!("{unit}/{status}"), 3.0));
            }
            FightEvent::Interrupted { unit, .. } => out.push(Cue::at(&sp.fizzle, *unit)),
            FightEvent::Moved { unit, kind } => {
                let m = &self.moves;
                let set = match kind {
                    MoveKind::Charge => &m.charge,
                    MoveKind::Retreat => &m.retreat,
                    MoveKind::Behind => &m.behind,
                    MoveKind::Pulled => &m.pulled,
                    MoveKind::Knockback => &m.knockback,
                };
                out.push(Cue::at(set, *unit));
            }
            FightEvent::Died { unit, .. } => {
                let Some(v) = cast.voice(*unit) else { return };
                out.extend(v.death.as_deref().map(|s| Cue::at(s, *unit).tuned(v.pitch)));
                out.push(Cue::at(&v.fall, *unit).after(0.45));
                if is_own(*unit) {
                    out.extend(self.ui.get("death").map(|s| Cue::ui(s).after(0.6)));
                }
            }
            FightEvent::Revived { unit } => {
                out.push(Cue::at(&sp.revive, *unit));
                if is_own(*unit) {
                    out.extend(self.ui.get("revive").map(|s| Cue::ui(s)));
                }
            }
            // The rest makes no sound, or another one: ground through its timeline, a raised one by `Revived`.
            _ => {}
        }
    }
}

/// Every place key a bed must exist for.
pub fn scene_keys() -> Vec<String> {
    let mut v = vec!["cave".to_string(), "town/day".into(), "town/night".into()];
    v.extend(ROOMS.iter().map(|r| format!("indoors/{r}")));
    for t in WILD_TIMES {
        for l in WILD_LANDS {
            v.push(format!("wild/{t}/{l}"));
        }
    }
    v
}

/// Is `hour` inside `[from, to)`, which may run over midnight?
pub fn in_hours(hour: f32, span: [f32; 2]) -> bool {
    if span[0] <= span[1] {
        (span[0]..span[1]).contains(&hour)
    } else {
        hour >= span[0] || hour < span[1]
    }
}

/// Where the listener is, as far as the bed goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub hour: f32,
    /// Somebody lies in wait near by: no bird sings, and nothing else calls.
    pub hushed: bool,
    /// A roof overhead.
    pub roofed: bool,
    /// Inside a town's streets.
    pub town: bool,
    /// The room of an open building (`inn`, `temple`, `other`), when in one.
    pub room: Option<&'static str>,
    /// The land outside: `open`, `wood`, `shore`, `water`.
    pub land: &'static str,
}

impl Place {
    fn key(&self, hours: &[f32; 4]) -> String {
        if let Some(room) = self.room {
            return format!("indoors/{room}");
        }
        if self.roofed && !self.town {
            return "cave".into();
        }
        let time = if in_hours(self.hour, [hours[0], hours[1]]) {
            "dawn"
        } else if in_hours(self.hour, [hours[1], hours[2]]) {
            "day"
        } else if in_hours(self.hour, [hours[2], hours[3]]) {
            "dusk"
        } else {
            "night"
        };
        if self.town {
            return format!("town/{}", if time == "night" { "night" } else { "day" });
        }
        format!("wild/{time}/{}", self.land)
    }
}

// ------------------------------------------------------------------ cues

/// How a unit sounds in a fight.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Voice {
    pub swing: String,
    pub hit: Option<String>,
    pub ready: Option<String>,
    /// A parry with what it holds, a block with its shield, where they do
    /// not sound like steel.
    pub parry: Option<String>,
    pub block: Option<String>,
    pub surface: String,
    pub attack: Option<String>,
    pub hurt: Option<String>,
    pub death: Option<String>,
    pub aggro: Option<String>,
    pub far: Option<String>,
    pub shout: Option<String>,
    pub fall: String,
    pub pitch: f32,
    pub player: bool,
    /// The armour weight on a player's chest (`none` for creatures).
    pub armour: String,
}

/// What the sounds need to know about an ability.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AbilityInfo {
    pub id: String,
    pub spell: bool,
    pub cast_s: f32,
    pub dtype: Option<DamageType>,
    pub heals: bool,
    /// It strikes (damage), as opposed to a stance or a call.
    pub hits: bool,
    pub cleanses: bool,
    pub summons: bool,
    /// A bow's shot (`fx::Delivery::Shot`).
    pub shot: bool,
    /// A wave from the caster (`fx::Delivery::Pulse`).
    pub pulse: bool,
    pub aoe: bool,
    /// The user calls out: a taunt, a threat skill without a blow, a charge,
    /// or a skill that rallies the party.
    pub shouts: bool,
    /// Drops all hate and puts nothing on anyone (playing dead).
    pub feigns: bool,
    /// A skill that springs the user away.
    pub leaps: bool,
    /// The stat changes of the statuses it gives that are heard (not songs).
    pub mods: Vec<StatMod>,
}

impl AbilityInfo {
    /// What the sounds read of an ability: its effects, never its id.
    pub fn of(fight: &Fight, user: UnitId, a: &Ability, quiet_tags: &[String]) -> Self {
        let fx = &a.effects;
        let delivery = crate::fx::delivery(fight, user, a);
        let threat = fx.threat.as_ref();
        let moves = fx.movement.as_ref().map_or(0.0, |m| m.self_move);
        let skill = !a.spell;
        let rallies = skill && fx.statuses.iter().any(|s| s.on == Who::Party);
        let calls = threat.is_some_and(|t| t.taunt || (skill && fx.damage.is_none()));
        let heard = |s: &&StatusDef| !s.tags.iter().any(|t| quiet_tags.contains(t));
        AbilityInfo {
            id: a.id.clone(),
            spell: a.spell,
            cast_s: a.cast,
            dtype: delivery.element(),
            heals: fx.heal.is_some(),
            hits: fx.damage.is_some(),
            cleanses: fx.cleanse.is_some(),
            summons: fx.summon.is_some(),
            shot: matches!(delivery, crate::fx::Delivery::Shot(_)),
            pulse: matches!(delivery, crate::fx::Delivery::Pulse(_)),
            aoe: a.aoe.is_some(),
            shouts: calls || rallies || (skill && moves > 0.0),
            feigns: skill
                && a.target == TargetKind::Caster
                && threat.is_some_and(|t| t.wipe)
                && fx.statuses.is_empty(),
            leaps: skill && moves < 0.0,
            mods: fx.statuses.iter().filter(heard).flat_map(|s| s.mods.clone()).collect(),
        }
    }
}

/// What the sounds need to know about a status.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StatusInfo {
    pub tags: Vec<String>,
    pub absorbs: bool,
}

/// Who is who, for [`SoundBook::cues`].
pub trait Cast {
    fn unit_of(&self, who: PlayerId) -> Option<UnitId>;
    fn voice(&self, unit: UnitId) -> Option<Voice>;
    fn ability(&self, user: UnitId, id: &str) -> Option<AbilityInfo>;
    fn status(&self, unit: UnitId, id: &str) -> Option<StatusInfo>;
    fn max_hp(&self, unit: UnitId) -> f32;
    /// Are the two on different sides?
    fn foes(&self, a: UnitId, b: UnitId) -> bool;
    /// Which of `mobs.json` `sources` it is, if it is one.
    fn source(&self, unit: UnitId) -> Option<String>;
}

/// Where a cue sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    /// Straight to the speakers (the HUD).
    Ui,
    /// At a unit's body.
    Unit(UnitId),
}

/// One sound to play.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub set: String,
    pub at: At,
    pub gain: f32,
    pub pitch: f32,
    /// Played this often (1 = always).
    pub chance: f32,
    pub delay_s: f32,
    /// Not again within the seconds for this key (a status refreshed every pulse).
    pub once: Option<(String, f32)>,
}

impl Cue {
    pub fn at(set: &str, unit: UnitId) -> Cue {
        Cue {
            set: set.to_string(),
            at: At::Unit(unit),
            gain: 1.0,
            pitch: 1.0,
            chance: 1.0,
            delay_s: 0.0,
            once: None,
        }
    }
    pub fn ui(set: &str) -> Cue {
        Cue {
            at: At::Ui,
            ..Cue::at(set, 0)
        }
    }
    fn gain(mut self, g: f32) -> Cue {
        self.gain = g;
        self
    }
    fn tuned(mut self, pitch: f32) -> Cue {
        self.pitch = pitch;
        self
    }
    fn sometimes(mut self, chance: f32) -> Cue {
        self.chance = chance;
        self
    }
    fn after(mut self, s: f32) -> Cue {
        self.delay_s = s;
        self
    }
    fn once_per(mut self, key: String, s: f32) -> Cue {
        self.once = Some((key, s));
        self
    }
}

/// The [`Cast`] of a running game: the host's players and mobs.
pub struct HostCast<'a> {
    pub host: &'a Host,
    pub book: &'a SoundBook,
}

impl Cast for HostCast<'_> {
    fn unit_of(&self, who: PlayerId) -> Option<UnitId> {
        self.host.player(who).map(|p| p.unit)
    }

    fn voice(&self, unit: UnitId) -> Option<Voice> {
        let rules = self.host.rules();
        if let Some(who) = self.host.player_of(unit) {
            let p = self.host.player(who)?;
            let body = p.look.as_ref().map_or("m", |l| l.look.body.id());
            let base_of = |i: u8| {
                let item = p.inventory.worn_at(i)?.thing.gear()?;
                rules.base(&item.base).ok()
            };
            let weapon = base_of(MAIN_HAND).filter(|b| b.weapon.is_some());
            let armour = base_of(paperdoll_index(Slot::Chest))
                .and_then(|b| b.armor_weight)
                .map_or("none".to_string(), |w| format!("{w:?}").to_lowercase());
            let shield = base_of(OFF_HAND).filter(|b| b.shield.is_some());
            return self.book.player_voice(
                body,
                weapon.map(|b| (b.kind.as_str(), b.slot)),
                shield.map(|b| b.id.as_str()),
                &armour,
            );
        }
        if let Some(kind) = self.host.fight().units().get(unit)?.pet_kind() {
            if let Some((creature, _)) = rules.minion(kind) {
                let family = rules.creature(creature).map_or("", |c| c.family.as_str());
                return self.book.creature_voice(creature, family);
            }
            return self.book.creature_voice(kind, "");
        }
        let mob = self.host.mob(unit)?;
        let family = mob.family(rules)?;
        self.book.creature_voice(&mob.creature, family)
    }

    fn ability(&self, user: UnitId, id: &str) -> Option<AbilityInfo> {
        let fight = self.host.fight();
        let unit = fight.units().get(user)?;
        let a = unit.ability(id)?;
        Some(AbilityInfo::of(fight, user, a, &self.book.spells.quiet_tags))
    }

    fn status(&self, unit: UnitId, id: &str) -> Option<StatusInfo> {
        let fight = self.host.fight();
        let (s, ..) = fight.units().get(unit)?.statuses(fight.time())
            .find(|(s, ..)| s.id == id)?;
        Some(StatusInfo { tags: s.tags.clone(), absorbs: s.absorb.is_some() })
    }

    fn max_hp(&self, unit: UnitId) -> f32 {
        self.host.fight().max_hp(unit)
    }

    fn foes(&self, a: UnitId, b: UnitId) -> bool {
        let f = self.host.fight();
        let side = |u: UnitId| f.units().get(u).map(|u| u.side() == Side::Players);
        side(a) != side(b)
    }

    fn source(&self, unit: UnitId) -> Option<String> {
        self.host.mob(unit).filter(|m| m.source).map(|m| m.creature.clone())
    }
}

// ---------------------------------------------------------------- playing

/// Decodes sound files on a worker thread.
struct Bank {
    dir: PathBuf,
    ask: Sender<String>,
    got: Receiver<(String, Result<Sound, String>)>,
    sounds: HashMap<String, Option<Sound>>,
    pending: usize,
}

impl Bank {
    fn new(dir: PathBuf) -> Bank {
        let (ask, asked) = channel::<String>();
        let (give, got) = channel();
        let from = dir.clone();
        // Decoding must never take a core from the frame.
        engine::parallel::spawn_background("sounds", move || {
            for file in asked {
                let r = Sound::load(from.join(&file)).map_err(|e| e.to_string());
                if give.send((file, r)).is_err() {
                    break;
                }
            }
        })
        .expect("the sound loader thread starts");
        Bank {
            dir,
            ask,
            got,
            sounds: HashMap::new(),
            pending: 0,
        }
    }

    /// Asks for a file (once).
    fn want(&mut self, file: &str) {
        if !self.sounds.contains_key(file) {
            self.sounds.insert(file.to_string(), None);
            self.pending += 1;
            // The worker lives as long as the bank: a send cannot fail.
            let _ = self.ask.send(file.to_string());
        }
    }

    /// Takes what the worker has decoded. A file that does not decode is
    /// an error: the game stops and says which.
    fn poll(&mut self) -> EngineResult<()> {
        while let Ok((file, r)) = self.got.try_recv() {
            self.pending -= 1;
            match r {
                Ok(s) => {
                    self.sounds.insert(file, Some(s));
                }
                Err(e) => {
                    return Err(EngineError::Audio(format!(
                        "{}: {e}",
                        self.dir.join(file).display()
                    )))
                }
            }
        }
        Ok(())
    }

    fn get(&self, file: &str) -> Option<&Sound> {
        self.sounds.get(file).and_then(|s| s.as_ref())
    }
}

/// An animal (or an idle mob) in earshot that may call.
#[derive(Clone, Debug, PartialEq)]
pub struct Caller {
    /// The key of its line in `animals.calls`.
    pub kind: String,
    pub at: Vec3,
    pub pitch: f32,
}

struct Bed {
    name: String,
    file: String,
    sound: Option<SoundId>,
    swap_at: f32,
    /// When each spot of the bed sounds next.
    spots: Vec<f32>,
}

struct Emitter {
    owner: Option<Arc<TownSounds>>,
    kind: String,
    at: Vec3,
    file: Option<String>,
    sound: Option<SoundId>,
    spots: Vec<f32>,
}

/// One open building of a town, for "which room am I in".
struct Room {
    kind: &'static str,
    centre: [f32; 2],
    u: [f32; 2],
    v: [f32; 2],
    half: [f32; 2],
}

pub(crate) struct TownSounds {
    sources: Vec<(&'static str, Vec3)>,
    centre: [f32; 2],
    radius: f32,
    rooms: Vec<Room>,
}

impl TownSounds {
    /// Plan once with the town on the terrain or town worker. Only audible
    /// fixtures need a terrain sample, even in a densely dressed capital.
    pub(crate) fn prepare(
        plan: &engine::settlement::town::TownPlan,
        ground: impl Fn(f32, f32) -> f32,
    ) -> Option<Arc<Self>> {
        use engine::settlement::town::{BuildingKind as K, FixtureKind as F};
        let mut rooms = Vec::new();
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for b in &plan.buildings {
            let (x, z) = (b.cx as f32, b.cz as f32);
            lo = [lo[0].min(x), lo[1].min(z)];
            hi = [hi[0].max(x), hi[1].max(z)];
        }
        for b in crate::towns::open_buildings(plan) {
            rooms.push(Room {
                kind: match b.kind {
                    K::Inn => "inn",
                    K::Temple => "temple",
                    _ => "other",
                },
                centre: [b.cx as f32, b.cz as f32],
                u: [b.angle.cos() as f32, b.angle.sin() as f32],
                v: [b.vx as f32, b.vz as f32],
                half: [b.hu as f32, b.hv as f32],
            });
        }
        if lo[0] > hi[0] {
            return None;
        }
        let centre = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
        let radius = flat::dist(hi, lo) * 0.5 + 10.0;
        let mut sources = Vec::new();
        for f in &plan.fixtures {
            let (x, z) = (f.x as f32, f.z as f32);
            let kind = match f.kind {
                F::Forge => "forge",
                F::Oven => "oven",
                _ => continue,
            };
            sources.push((kind, Vec3::new(x, ground(x, z) + 1.0, z)));
        }
        for b in plan.buildings.iter().filter(|b| b.kind == K::Temple) {
            let (x, z) = (b.cx as f32, b.cz as f32);
            sources.push(("bell", Vec3::new(x, ground(x, z) + BELL_M, z)));
        }
        Some(Arc::new(Self {
            centre,
            radius,
            rooms,
            sources,
        }))
    }
}

/// A temple's bell hangs this high over the ground, m.
const BELL_M: f32 = 14.0;

/// What [`Sounds`] did, for reports and checks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundStats {
    pub played: u32,
    pub ui: u32,
    pub steps: u32,
    pub hooves: u32,
    pub calls: u32,
    pub spots: u32,
    pub loops: u32,
    pub beds: u32,
    /// Sounds the fight's events asked for.
    pub fight: u32,
    /// Things that sound where they stand (fires, forges, temple bells).
    pub sources: u32,
}

/// Plays the game's sounds.
pub struct Sounds {
    book: SoundBook,
    bank: Bank,
    rng: u64,
    now: f32,
    /// Per set: the variant last played and when.
    last: HashMap<String, (u32, f32)>,
    waiting: Vec<(f32, Cue, Option<Vec3>)>,
    once: HashMap<String, f32>,
    casts: BTreeMap<UnitId, SoundId>,
    treads: Treads,
    doors: BTreeMap<u32, Vec<SoundId>>,
    portal_casts: BTreeMap<PlayerId, SoundId>,
    bed: Option<Bed>,
    emitters: Vec<Emitter>,
    towns: Vec<Arc<TownSounds>>,
    next_call: f32,
    call_clock: f32,
    pub stats: SoundStats,
}

impl Sounds {
    /// Preload short sounds and explicit cast warnings. The first cast
    /// can be the party's only warning. Other loops decode on demand.
    pub fn load(root: &Path) -> EngineResult<Sounds> {
        let book = SoundBook::load(root).map_err(EngineError::InvalidValue)?;
        let mut bank = Bank::new(sounds_dir(root));
        for (name, def) in &book.sets {
            if !def.looped {
                for f in book.files(name) {
                    bank.want(&f);
                }
            }
        }
        for set in book
            .spells
            .caster_pulses
            .keys()
            .filter_map(|d| book.spells.channel.get(&dtype_key(*d)))
        {
            for f in book.files(set) {
                bank.want(&f);
            }
        }
        Ok(Sounds {
            book,
            bank,
            rng: 0x5eed_50f7_a11d_0001,
            now: 0.0,
            last: HashMap::new(),
            waiting: Vec::new(),
            once: HashMap::new(),
            casts: BTreeMap::new(),
            treads: Treads::default(),
            doors: BTreeMap::new(),
            portal_casts: BTreeMap::new(),
            bed: None,
            emitters: Vec::new(),
            towns: Vec::new(),
            next_call: 4.0,
            call_clock: 0.0,
            stats: SoundStats::default(),
        })
    }

    pub fn book(&self) -> &SoundBook {
        &self.book
    }

    /// Sets the four bus volumes from the book's mix times the player's
    /// levels (Settings, `options::Levels`), and the master volume. At the
    /// start and whenever the player moves a slider.
    pub fn mix(&self, world: &mut World, user: &crate::options::Levels) {
        let m = self.book.mix;
        let g = crate::options::Levels::gain;
        let audio = world.audio_mut();
        audio.set_master_volume(g(user.master));
        audio.set_bus_volume(Bus::Effects, m.effects * g(user.effects));
        audio.set_bus_volume(Bus::Ambience, m.ambience * g(user.ambience));
        audio.set_bus_volume(Bus::Ui, m.ui * g(user.interface));
        // The music bus carries the soundtrack and the bards, each with
        // its own level on its voices (soundtrack.rs, bard_music.rs).
        audio.set_bus_volume(Bus::Music, m.music);
    }

    /// Are the short sounds all decoded? (The loading screen waits for it.)
    /// Returns how much is left to do, 0..1 done.
    pub fn loading(&mut self) -> EngineResult<Option<f32>> {
        self.bank.poll()?;
        if self.bank.pending == 0 {
            return Ok(None);
        }
        let total = self.bank.sounds.len().max(1) as f32;
        Ok(Some(1.0 - self.bank.pending as f32 / total))
    }

    fn rand(&mut self) -> f32 {
        engine::rng::unit_of_u64(crate::rng::xorshift64_star(&mut self.rng))
    }

    fn between(&mut self, r: [f32; 2]) -> f32 {
        r[0] + (r[1] - r[0]) * self.rand()
    }

    /// Picks a variant of a set, not the one played last.
    fn pick(&mut self, set: &str, n: u32) -> u32 {
        let last = self.last.get(set).map(|l| l.0);
        let mut k = 1 + (self.rand() * n as f32) as u32 % n.max(1);
        if n > 1 && Some(k) == last {
            k = 1 + k % n;
        }
        k
    }

    fn def(&self, set: &str) -> EngineResult<SetDef> {
        self.book.sets.get(set).cloned().ok_or_else(|| {
            EngineError::InvalidValue(format!("sounds: unknown set `{set}` (data/sounds.json)"))
        })
    }

    /// Plays one variant of `set` at a point (`None`: straight to the
    /// speakers). Too soon after the same set, or not decoded yet: nothing.
    fn play(
        &mut self,
        world: &mut World,
        set: &str,
        at: Option<Vec3>,
        gain: f32,
        pitch: f32,
    ) -> EngineResult<bool> {
        self.play_on(world, set, at, gain, pitch, false)
    }

    /// [`Sounds::play`], on the ambience bus when `ambient` (life round
    /// the player: birds, animals, work; quieter than the fight, under one
    /// knob with the beds).
    fn play_on(
        &mut self,
        world: &mut World,
        set: &str,
        at: Option<Vec3>,
        gain: f32,
        pitch: f32,
        ambient: bool,
    ) -> EngineResult<bool> {
        let def = self.def(set)?;
        if let Some((_, t)) = self.last.get(set) {
            if self.now - t < def.gap_s.unwrap_or(self.book.hearing.same_set_gap_s) {
                return Ok(false);
            }
        }
        let k = self.pick(set, def.n);
        let file = format!("{set}_{k}.ogg");
        let Some(sound) = self.bank.get(&file).cloned() else {
            self.bank.want(&file);
            return Ok(false);
        };
        let volume = def.volume * gain * (0.88 + 0.12 * self.rand());
        let pitch = pitch * self.between(def.pitch);
        let play = match at {
            Some(p) => {
                let play = PlaySound::at(p).range(
                    def.near_m.unwrap_or(self.book.hearing.near_m),
                    def.range_m.unwrap_or(self.book.hearing.range_m),
                );
                if ambient {
                    play.bus(Bus::Ambience)
                } else {
                    play
                }
            }
            None => PlaySound::ui(),
        };
        world.play_sound(&sound, play.volume(volume).pitch(pitch));
        self.last.insert(set.to_string(), (k, self.now));
        self.stats.played += 1;
        Ok(true)
    }

    /// Starts a loop of `set` at a point (`None`: all round, a bed) once
    /// its file is decoded; `None` until then.
    fn start_loop(
        &mut self,
        world: &mut World,
        file: &str,
        set: &str,
        at: Option<Vec3>,
        fade_s: f32,
    ) -> EngineResult<Option<SoundId>> {
        let def = self.def(set)?;
        let Some(sound) = self.bank.get(file).cloned() else {
            self.bank.want(file);
            return Ok(None);
        };
        let play = match at {
            Some(p) => PlaySound::at(p)
                .range(
                    def.near_m.unwrap_or(self.book.hearing.near_m),
                    def.range_m.unwrap_or(self.book.hearing.range_m),
                )
                .bus(Bus::Ambience),
            None => PlaySound::ambient(),
        };
        self.stats.loops += 1;
        Ok(Some(world.play_sound(
            &sound,
            play.looped().volume(def.volume).fade_in(fade_s),
        )))
    }

    /// A HUD sound by name ([`UI_SOUNDS`]).
    pub fn ui(&mut self, world: &mut World, name: &str) -> EngineResult<()> {
        let set = self.book.ui.get(name).cloned().ok_or_else(|| {
            EngineError::InvalidValue(format!("sounds: no ui sound `{name}` (data/sounds.json)"))
        })?;
        if self.play(world, &set, None, 1.0, 1.0)? {
            self.stats.ui += 1;
        }
        Ok(())
    }

    /// A landmark at `at` does what it does now and then (a clock's
    /// whistles): a name of `ambience.landmarks`.
    pub fn landmark(&mut self, world: &mut World, name: &str, at: Vec3) -> EngineResult<()> {
        let set = self.book.ambience.landmarks.get(name).cloned().ok_or_else(|| {
            EngineError::InvalidValue(format!("sounds: no landmark `{name}` (data/sounds.json)"))
        })?;
        self.play_on(world, &set, Some(at), 1.0, 1.0, true).map(|_| ())
    }

    /// A moment of a world event, heard from the side it happens on however
    /// far away it is: the ear is at `ear`, the thing at `at`.
    pub fn event(&mut self, world: &mut World, moment: EventMoment, ear: Vec3, at: Vec3) -> EngineResult<()> {
        let set = match moment {
            EventMoment::StarFalls => &self.book.events.star_falls,
            EventMoment::StarLands => &self.book.events.star_lands,
            EventMoment::TideLeaves => &self.book.events.tide_leaves,
            EventMoment::TideReturns => &self.book.events.tide_returns,
            EventMoment::HerdComes => &self.book.events.herd_comes,
            EventMoment::HerdPasses => &self.book.events.herd_passes,
            EventMoment::MoonsMeet => &self.book.events.moons_meet,
            EventMoment::StagCalls => &self.book.events.stag_calls,
            EventMoment::StagGoes => &self.book.events.stag_goes,
            EventMoment::WhalesPass => &self.book.events.whales_pass,
            EventMoment::WhaleBlows => &self.book.events.whale_blows,
            EventMoment::WhaleDives => &self.book.events.whale_dives,
            EventMoment::WhaleFalls => &self.book.events.whale_falls,
            EventMoment::ShipComes => &self.book.events.ship_comes,
            EventMoment::ShipGoes => &self.book.events.ship_goes,
            EventMoment::VolcanoErupts => &self.book.events.volcano_erupts,
            EventMoment::VolcanoThrows => &self.book.events.volcano_throws,
        }
        .clone();
        let from = ear + (at - ear).normalize_or(Vec3::Y) * 12.0;
        self.play_on(world, &set, Some(from), 1.0, 1.0, true).map(|_| ())
    }

    /// Someone stepped through a doorway at `at`.
    pub fn portal_step(&mut self, world: &mut World, at: Vec3) -> EngineResult<()> {
        let set = self.book.portals.step.clone();
        self.play(world, &set, Some(at), 1.0, 1.0).map(|_| ())
    }

    /// A footstep on `ground` ([`GROUNDS`]), with what the armour adds.
    pub fn step(
        &mut self,
        world: &mut World,
        at: Vec3,
        ground: &str,
        armour: &str,
        gain: f32,
    ) -> EngineResult<()> {
        let set = self
            .book
            .steps
            .grounds
            .get(ground)
            .cloned()
            .ok_or_else(|| {
                EngineError::InvalidValue(format!(
                    "sounds: no steps on `{ground}` (data/sounds.json)"
                ))
            })?;
        if self.play(world, &set, Some(at), gain, 1.0)? {
            self.stats.steps += 1;
        }
        if let Some(gear) = self.book.steps.gear.get(armour).cloned() {
            self.play(world, &gear, Some(at + Vec3::Y), gain, 1.0)?;
        }
        Ok(())
    }

    /// One hoof of a ridden horse landing on `ground` ([`GROUNDS`]) at
    /// `at`, in `gait` ([`HOOF_GAITS`]).
    pub fn hoof(&mut self, world: &mut World, at: Vec3, ground: &str, gait: &str) -> EngineResult<()> {
        let hooves = &self.book.steps.hooves;
        let (Some(set), Some(&gain)) = (hooves.grounds.get(ground), hooves.gaits.get(gait)) else {
            return Err(EngineError::InvalidValue(format!(
                "sounds: no hoofbeat on `{ground}` in gait `{gait}` (data/sounds.json steps.hooves)"
            )));
        };
        let set = set.clone();
        // Ambience, not a fight sound (Arnd, 2026-12-17): quiet, under the
        // ambience knob, never in the way.
        if self.play_on(world, &set, Some(at), gain, 1.0, true)? {
            self.stats.hooves += 1;
        }
        Ok(())
    }

    /// One swimming stroke at `at` (the swim clips' `stroke` events).
    pub fn stroke(&mut self, world: &mut World, at: Vec3, gain: f32) -> EngineResult<()> {
        let set = self.book.steps.water.stroke.clone();
        self.play(world, &set, Some(at), gain, 1.0)?;
        Ok(())
    }

    /// The sounds of one staged event. `place` says where a unit's body is.
    pub fn on_event(
        &mut self,
        world: &mut World,
        e: &Event,
        host: &Host,
        own: PlayerId,
        place: &dyn Fn(UnitId) -> Option<Vec3>,
    ) -> EngineResult<()> {
        let cues = self.book.cues(
            e,
            &HostCast {
                host,
                book: &self.book,
            },
            own,
        );
        for c in cues {
            let at = match c.at {
                At::Ui => None,
                At::Unit(u) => match place(u) {
                    Some(p) => Some(p),
                    None => continue, // no body in this world (not drawn here)
                },
            };
            if matches!(e, Event::Fight(_)) {
                self.stats.fight += 1;
            }
            if c.delay_s > 0.0 {
                self.waiting.push((self.now + c.delay_s, c, at));
            } else {
                self.cue(world, c, at)?;
            }
        }
        // The loops an event starts or ends.
        match e {
            Event::Fight(FightEvent::CastStarted {
                unit,
                ability,
                seconds,
                ..
            }) => {
                let cast = HostCast {
                    host,
                    book: &self.book,
                };
                let set = cast
                    .ability(*unit, ability)
                    .and_then(|a| self.book.gathering(&a).1)
                    .map(str::to_owned);
                if let (Some(set), Some(at), true) = (
                    set,
                    place(*unit),
                    *seconds >= self.book.spells.channel_min_s,
                ) {
                    self.stop_cast(world, *unit);
                    let file = format!("{set}_{}.ogg", self.pick(&set, self.def(&set)?.n));
                    if let Some(id) = self.start_loop(world, &file, &set, Some(at), 0.3)? {
                        self.casts.insert(*unit, id);
                    }
                }
            }
            Event::Fight(
                FightEvent::CastStopped { unit, .. }
                | FightEvent::Used { unit, .. }
                | FightEvent::Interrupted { unit, .. }
                | FightEvent::Died { unit, .. },
            ) => self.stop_cast(world, *unit),
            Event::PortalChannel { who, .. } => {
                let at = host.player(*who).and_then(|p| place(p.unit));
                let set = self.book.portals.channel.clone();
                let file = format!("{set}_{}.ogg", self.pick(&set, self.def(&set)?.n));
                if let Some(old) = self.portal_casts.remove(who) {
                    world.stop_sound(old, 0.3);
                }
                if let (Some(at), Some(id)) = (at, self.start_loop(world, &file, &set, at, 0.4)?) {
                    let _ = at;
                    self.portal_casts.insert(*who, id);
                }
            }
            Event::PortalFizzled { who } => {
                if let Some(old) = self.portal_casts.remove(who) {
                    world.stop_sound(old, 0.2);
                }
            }
            Event::DoorOpened(door) => {
                if let Some(who) = door.by {
                    if let Some(old) = self.portal_casts.remove(&who) {
                        world.stop_sound(old, 0.6);
                    }
                }
                let look = format!("{:?}", door.look).to_lowercase();
                if let Some(set) = self.book.portals.hum.get(&look).cloned() {
                    let n = self.def(&set)?.n;
                    let mut ids = Vec::new();
                    for end in [&door.near, &door.far] {
                        let file = format!("{set}_{}.ogg", self.pick(&set, n));
                        let at = Vec3::from(end.at) + Vec3::Y * 1.5;
                        ids.extend(self.start_loop(world, &file, &set, Some(at), 1.5)?);
                    }
                    self.doors.insert(door.id, ids);
                }
            }
            Event::DoorClosed { id } => {
                for s in self.doors.remove(id).unwrap_or_default() {
                    world.stop_sound(s, 0.8);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn stop_cast(&mut self, world: &mut World, unit: UnitId) {
        if let Some(id) = self.casts.remove(&unit) {
            world.stop_sound(id, 0.25);
        }
    }

    fn cue(&mut self, world: &mut World, c: Cue, at: Option<Vec3>) -> EngineResult<()> {
        if c.chance < 1.0 && self.rand() >= c.chance {
            return Ok(());
        }
        if let Some((key, s)) = &c.once {
            if self.once.get(key).is_some_and(|t| self.now - t < *s) {
                return Ok(());
            }
            self.once.insert(key.clone(), self.now);
        }
        let ui = at.is_none();
        if self.play(world, &c.set, at, c.gain, c.pitch)? && ui {
            self.stats.ui += 1;
        }
        Ok(())
    }

    /// Attach the cached rooms and sources, plus the fires in this build's interiors.
    pub fn town_drawn(
        &mut self,
        planned: &crate::towns::Planned,
        fires: &[Vec3],
        voices: &[(&'static str, Vec3)],
    ) {
        let Some(town) = &planned.sounds else { return };
        for &(kind, at) in &town.sources {
            self.attach(kind, at, Some(town.clone()));
        }
        for &at in fires {
            self.attach("hearth", at, Some(town.clone()));
        }
        for &(kind, at) in voices {
            self.attach(kind, at, Some(town.clone()));
        }
        self.towns.push(town.clone());
    }

    /// Retire only this town's emitters. A nearby camp or overlapping town
    /// keeps playing even if it lies within the same bounding circle.
    pub fn town_gone(&mut self, world: &mut World, planned: &crate::towns::Planned) {
        let Some(town) = &planned.sounds else { return };
        self.towns.retain(|t| !Arc::ptr_eq(t, town));
        self.emitters.retain_mut(|e| {
            let owned = e.owner.as_ref().is_some_and(|t| Arc::ptr_eq(t, town));
            if owned {
                if let Some(id) = e.sound.take() {
                    world.stop_sound(id, 1.5);
                }
            }
            !owned
        });
    }

    /// Place a persistent source such as a campfire or travel node.
    pub fn add_emitter(&mut self, kind: &str, at: Vec3) {
        self.attach(kind, at, None);
    }

    fn attach(&mut self, kind: &str, at: Vec3, owner: Option<Arc<TownSounds>>) {
        self.stats.sources += 1;
        self.emitters.push(Emitter {
            owner,
            kind: kind.to_string(),
            at,
            file: None,
            sound: None,
            spots: Vec::new(),
        });
    }

    /// Is `at` inside a town drawn here, and in which room of it?
    pub fn town_at(&self, at: Vec3) -> (bool, Option<&'static str>) {
        for t in &self.towns {
            let d = [at.x - t.centre[0], at.z - t.centre[1]];
            if d[0].hypot(d[1]) > t.radius {
                continue;
            }
            let room = t.rooms.iter().find(|r| {
                let d = [at.x - r.centre[0], at.z - r.centre[1]];
                (d[0] * r.u[0] + d[1] * r.u[1]).abs() <= r.half[0]
                    && (d[0] * r.v[0] + d[1] * r.v[1]).abs() <= r.half[1]
            });
            return (true, room.map(|r| r.kind));
        }
        (false, None)
    }

    /// Once a frame: delayed cues, the bed of the place, what stands and
    /// sounds near `ear`.
    pub fn update(
        &mut self,
        world: &mut World,
        ear: Vec3,
        place: &Place,
        dt: f32,
    ) -> EngineResult<()> {
        self.now += dt;
        self.bank.poll()?;
        let now = self.now;
        // Cues whose time has come.
        let mut due = Vec::new();
        self.waiting.retain(|(t, c, at)| {
            if *t <= now {
                due.push((c.clone(), *at));
                false
            } else {
                true
            }
        });
        for (c, at) in due {
            self.cue(world, c, at)?;
        }
        self.update_bed(world, ear, place)?;
        self.update_emitters(world, ear, place.hour)?;
        if self.once.len() > 256 {
            self.once.retain(|_, t| now - *t < 10.0);
        }
        Ok(())
    }

    fn update_bed(&mut self, world: &mut World, ear: Vec3, place: &Place) -> EngineResult<()> {
        let a = self.book.ambience.clone();
        let want = self.book.bed(place).map(str::to_string).ok_or_else(|| {
            EngineError::InvalidValue(format!(
                "sounds: no bed for `{}` (data/sounds.json ambience.scenes)",
                place.key(&a.hours)
            ))
        })?;
        let def = a.beds.get(&want).cloned().ok_or_else(|| {
            EngineError::InvalidValue(format!("sounds: unknown bed `{want}` (data/sounds.json)"))
        })?;
        let swap = self
            .bed
            .as_ref()
            .is_some_and(|b| b.name == want && b.sound.is_some() && self.now >= b.swap_at);
        if self.bed.as_ref().is_none_or(|b| b.name != want) || swap {
            if let Some(old) = self.bed.take() {
                if let Some(id) = old.sound {
                    world.stop_sound(id, a.fade_s);
                }
            }
            let n = self.def(&def.set)?.n;
            let file = format!("{}_{}.ogg", def.set, self.pick(&def.set, n));
            self.bank.want(&file);
            let spots = def
                .spots
                .iter()
                .map(|s| {
                    self.now + 0.5 * s.every_s[0] + (s.every_s[1] - s.every_s[0]) * self.rand()
                })
                .collect();
            let swap_at = self.now + self.between(a.swap_s);
            self.bed = Some(Bed {
                name: want,
                file,
                sound: None,
                swap_at,
                spots,
            });
        }
        // The bed starts when its file is decoded.
        if let Some((file, true)) = self
            .bed
            .as_ref()
            .map(|b| (b.file.clone(), b.sound.is_none()))
        {
            if let Some(id) = self.start_loop(world, &file, &def.set, None, a.fade_s)? {
                self.last
                    .insert(def.set.clone(), (variant_of(&file), self.now));
                self.stats.beds += 1;
                if let Some(b) = self.bed.as_mut() {
                    b.sound = Some(id);
                }
            }
        }
        // Birds and the like, now and then, from somewhere around.
        let times: Vec<f32> = self
            .bed
            .as_ref()
            .map(|b| b.spots.clone())
            .unwrap_or_default();
        for (i, spot) in def.spots.iter().enumerate() {
            if times.get(i).is_none_or(|t| self.now < *t) {
                continue;
            }
            let next = self.now + self.between(spot.every_s);
            if let Some(b) = self.bed.as_mut() {
                b.spots[i] = next;
            }
            if place.hushed || spot.hours.is_some_and(|h| !in_hours(place.hour, h)) {
                continue;
            }
            let bearing = self.rand() * std::f32::consts::TAU;
            let d = self.between(spot.distance_m);
            let at = ear
                + Vec3::new(
                    bearing.sin() * d,
                    self.between(spot.height_m),
                    bearing.cos() * d,
                );
            if self.play_on(world, &spot.set, Some(at), 1.0, 1.0, true)? {
                self.stats.spots += 1;
            }
        }
        Ok(())
    }

    fn update_emitters(&mut self, world: &mut World, ear: Vec3, hour: f32) -> EngineResult<()> {
        for i in 0..self.emitters.len() {
            let (kind, at) = (&self.emitters[i].kind, self.emitters[i].at);
            let def = self
                .book
                .ambience
                .emitters
                .get(kind)
                .ok_or_else(|| {
                    EngineError::InvalidValue(format!(
                        "sounds: unknown emitter `{kind}` (data/sounds.json)"
                    ))
                })?;
            let d = at.distance(ear);
            let on = d < def.hear_m && def.hours.is_none_or(|h| in_hours(hour, h));
            if !on {
                if d > def.hear_m * 1.15 || !def.hours.is_none_or(|h| in_hours(hour, h)) {
                    if let Some(id) = self.emitters[i].sound.take() {
                        world.stop_sound(id, 1.5);
                    }
                }
                continue;
            }
            // Most emitters belong to distant towns and dungeons.
            let def = def.clone();
            if let (Some(set), None) = (&def.r#loop, self.emitters[i].sound) {
                let file = match self.emitters[i].file.clone() {
                    Some(f) => f,
                    None => {
                        let f = format!("{set}_{}.ogg", 1 + (i as u32) % self.def(set)?.n);
                        self.emitters[i].file = Some(f.clone());
                        f
                    }
                };
                self.emitters[i].sound = self.start_loop(world, &file, set, Some(at), 1.5)?;
            }
            if self.emitters[i].spots.len() != def.spots.len() {
                self.emitters[i].spots =
                    def.spots.iter().map(|s| self.now + s.every_s[0]).collect();
            }
            for (k, spot) in def.spots.iter().enumerate() {
                if self.now < self.emitters[i].spots[k] {
                    continue;
                }
                self.emitters[i].spots[k] = self.now + self.between(spot.every_s);
                if spot.hours.is_some_and(|h| !in_hours(hour, h)) {
                    continue;
                }
                if self.play_on(world, &spot.set, Some(at), 1.0, 1.0, true)? {
                    self.stats.spots += 1;
                }
            }
        }
        Ok(())
    }

    /// Is it time to look who may call? (Twice a second: gathering the
    /// animals in earshot every frame would be wasted work.)
    pub fn calls_due(&mut self, dt: f32) -> bool {
        self.call_clock += dt;
        if self.call_clock < 0.5 {
            return false;
        }
        self.call_clock = 0.0;
        true
    }

    /// Lets one of `callers` call, if it is time and chance has it. Call
    /// it when [`Sounds::calls_due`] says so.
    pub fn calls(&mut self, world: &mut World, ear: Vec3, callers: &[Caller]) -> EngineResult<()> {
        let a = self.book.animals.clone();
        if self.now < self.next_call {
            return Ok(());
        }
        for c in callers {
            let Some(call) = a.calls.get(&c.kind) else {
                continue; // no line: this kind keeps quiet
            };
            if c.at.distance(ear) > a.hear_m {
                continue;
            }
            // Half a second has passed since the last look.
            if self.rand() >= call.per_min * 0.5 / 60.0 {
                continue;
            }
            if self.play_on(world, &call.set, Some(c.at), 1.0, c.pitch, true)? {
                self.stats.calls += 1;
                self.next_call = self.now + self.between(a.gap_s);
                break;
            }
        }
        Ok(())
    }
}

/// Who may call near `ear`: farm stock, the towns' cats, wild herds and
/// mobs standing idle. `height` is the land's.
pub fn callers(
    host: &Host,
    towns: &crate::towns::NearTowns,
    wildlife: &crate::wildlife::Wildlife,
    book: &SoundBook,
    ear: Vec3,
    height: &dyn Fn(f32, f32) -> f32,
) -> Vec<Caller> {
    use engine::cats::CatActivity;
    use engine::herd::AnimalState;
    let hear = book.animals.hear_m;
    let near = |x: f32, z: f32| flat::dist([x, z], ear) < hear;
    let mut out = Vec::new();
    if let Some(l) = towns.livestock() {
        let herds = l.herds();
        for id in herds.herd_ids() {
            for a in herds.animals(id) {
                if !near(a.at.x, a.at.y) || a.state == AnimalState::Resting {
                    continue;
                }
                let Some(stock) = l.stock_of(a.kind) else {
                    continue;
                };
                let at = Vec3::new(a.at.x, height(a.at.x, a.at.y) + 0.8, a.at.y);
                // Small animals of a kind sound higher.
                let pitch = (1.0 / a.scale.max(0.1)).clamp(0.8, 1.3);
                for kind in [
                    format!("stock/{}", stock.key()),
                    format!("stock/{}/loud", stock.key()),
                ] {
                    out.push(Caller { kind, at, pitch });
                }
            }
        }
    }
    if let Some(c) = towns.cats() {
        for v in c.cats().cats() {
            let kind = match v.activity {
                CatActivity::Sleeping => continue,
                CatActivity::Greeting => "cat/greeting",
                CatActivity::Fleeing => "cat/fleeing",
                _ => "cat/idle",
            };
            if near(v.at.x, v.at.z) {
                out.push(Caller {
                    kind: kind.into(),
                    at: v.at + Vec3::Y * 0.2,
                    pitch: 1.0,
                });
            }
        }
    }
    for (kind, at) in wildlife.groups() {
        if near(at.x, at.z) {
            out.push(Caller {
                kind: format!("wild/{kind}"),
                at: at + Vec3::Y * 0.8,
                pitch: 1.0,
            });
        }
    }
    let rules = host.rules();
    let fight = host.fight();
    for m in host.mobs() {
        let u = fight.unit(m.unit);
        if m.gone() || m.wild.is_some() || !u.alive() || u.engaged() || !near(m.feet[0], m.feet[2]) {
            continue;
        }
        let Some(family) = m.family(rules) else {
            continue;
        };
        let pitch = book
            .creature_voice(&m.creature, family)
            .map_or(1.0, |v| v.pitch);
        // Its idle noises, and now and then a call that carries (a howl).
        for kind in book.idle_calls(&m.creature, family) {
            out.push(Caller {
                kind,
                at: Vec3::from_array(m.feet) + Vec3::Y * 1.2,
                pitch,
            });
        }
    }
    out
}

fn variant_of(file: &str) -> u32 {
    file.rsplit('_')
        .next()
        .and_then(|s| s.strip_suffix(".ogg"))
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
}

/// Where the sound files are (`assets/sounds` of the repository).
pub fn sounds_dir(root: &Path) -> PathBuf {
    root.join("../assets/sounds")
}

/// One interface sound (`ui.<name>` in data/sounds.json) for a screen that
/// plays it without the whole sound module: the screenshot shutter, the
/// title's density lever. Its takes are decoded on a background thread.
pub struct UiSound {
    loading: Option<engine::parallel::Job<Result<UiTakes, String>>>,
    takes: Option<UiTakes>,
    plays: u32,
}

/// A set's takes, decoded, with its volume and pitch range.
struct UiTakes {
    takes: Vec<Sound>,
    volume: f32,
    pitch: [f32; 2],
}

impl UiSound {
    /// Starts decoding `ui.<name>` (the game folder is `root`).
    pub fn start(root: &Path, name: &'static str) -> EngineResult<Self> {
        let root = root.to_path_buf();
        let loading = engine::parallel::Job::start("ui sound", move || UiTakes::load(&root, name))
            .map_err(|e| EngineError::InvalidValue(format!("ui sound `{name}` thread: {e}")))?;
        Ok(UiSound {
            loading: Some(loading),
            takes: None,
            plays: 0,
        })
    }

    /// Picks up the decoded takes. A file that will not load is an error.
    pub fn poll(&mut self) -> EngineResult<()> {
        let Some(job) = &self.loading else {
            return Ok(());
        };
        if let Some(done) = job.poll() {
            self.loading = None;
            self.takes = Some(done.and_then(|r| r).map_err(EngineError::InvalidValue)?);
        }
        Ok(())
    }

    /// The next take by turns on the interface bus, at `gain` times the
    /// set's volume, tuned at `tune` (0 .. 1) inside the set's pitch range.
    /// Nothing plays before the takes are decoded.
    pub fn play(&mut self, world: &mut World, gain: f32, tune: f32) {
        let Some(set) = &self.takes else {
            return;
        };
        if let Some(take) = set.takes.get(self.plays as usize % set.takes.len().max(1)) {
            let pitch = set.pitch[0] + (set.pitch[1] - set.pitch[0]) * tune.clamp(0.0, 1.0);
            world.play_sound(take, PlaySound::ui().volume(set.volume * gain).pitch(pitch));
        }
        self.plays = self.plays.wrapping_add(1);
    }

    /// How many times it was asked to play.
    pub fn plays(&self) -> u32 {
        self.plays
    }
}

impl UiTakes {
    fn load(root: &Path, name: &str) -> Result<UiTakes, String> {
        let book = SoundBook::load(root)?;
        let set = book
            .ui
            .get(name)
            .ok_or_else(|| format!("data/sounds.json: no ui sound `{name}`"))?;
        let def = book
            .sets
            .get(set)
            .ok_or_else(|| format!("data/sounds.json: unknown set `{set}`"))?;
        let dir = sounds_dir(root);
        let takes = book
            .files(set)
            .iter()
            .map(|f| Sound::load(dir.join(f)).map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(UiTakes {
            takes,
            volume: def.volume,
            pitch: def.pitch,
        })
    }
}

/// The sound files the book names that are missing, for the start check.
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    match SoundBook::load(root) {
        Ok(book) => book.missing_files(&sounds_dir(root)),
        Err(_) => vec![root.join("../data/sounds.json")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    

    #[test]
    #[ignore = "slow: prepares a full town and opens the sound bank"]
    fn town_audio_reuses_the_plan_and_only_retires_its_own_sources() {
        use solvane_areas::{continent::Continent, world::WorldMap};
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let towns = crate::towns::MapTowns::new(Arc::new(Continent::new(map, None, 16.0)));
        let oak = towns.plan_of("oakhaven").unwrap();
        let town = oak.sounds.as_ref().unwrap();
        let room = town.rooms.first().unwrap();
        let at = Vec3::new(room.centre[0], 0., room.centre[1]);
        let mut sounds = Sounds::load(solvane_base::repo::game()).unwrap();
        let mut world = World::new();
        sounds.add_emitter("campfire", at);
        for _ in 0..2 {
            sounds.town_drawn(&oak, &[at], &[]);
            assert_eq!(sounds.town_at(at), (true, Some(room.kind)));
            assert_eq!(sounds.emitters.len(), town.sources.len() + 2);
            let plan = towns.plan_of("oakhaven").unwrap();
            assert!(Arc::ptr_eq(town, plan.sounds.as_ref().unwrap()));
            sounds.town_gone(&mut world, &plan);
            assert_eq!(sounds.town_at(at), (false, None));
            assert_eq!(sounds.emitters.len(), 1);
            assert_eq!(sounds.emitters[0].kind, "campfire");
        }
    }

    use solvane_rules::test_rules as rules;

    fn book() -> SoundBook {
        SoundBook::load(solvane_base::repo::game()).expect("data/sounds.json reads")
    }

    /// A fight of a few known units.
    struct Table {
        book: SoundBook,
    }

    const ME: UnitId = 1;
    const KNIGHT: UnitId = 2;
    const GNOLL: UnitId = 3;
    const PUP: UnitId = 4;
    const GHOST: UnitId = 5;

    impl Cast for Table {
        fn unit_of(&self, who: PlayerId) -> Option<UnitId> {
            (who == PlayerId(0)).then_some(ME)
        }
        fn voice(&self, unit: UnitId) -> Option<Voice> {
            let b = &self.book;
            match unit {
                ME => b.player_voice(
                    "f",
                    Some(("sword", Slot::MainHand)),
                    Some("buckler"),
                    "leather",
                ),
                KNIGHT => b.player_voice("m", Some(("hammer", Slot::TwoHand)), None, "plate"),
                GNOLL => b.creature_voice("redjaw_scout", "gnoll"),
                PUP => b.creature_voice("redjaw_pup", "gnoll"),
                GHOST => b.creature_voice("some_ghost", "spectral"),
                _ => None,
            }
        }
        fn ability(&self, _: UnitId, id: &str) -> Option<AbilityInfo> {
            let a = |spell, cast_s, dtype, heals| AbilityInfo {
                id: id.to_string(),
                spell,
                cast_s,
                dtype,
                heals,
                hits: dtype.is_some(),
                ..AbilityInfo::default()
            };
            Some(match id {
                "fireball" => a(true, 2.5, Some(DamageType::Fire), false),
                "smite" => a(true, 0.0, Some(DamageType::Radiant), false),
                "mend" => a(true, 2.0, None, true),
                "cleave" => a(false, 0.0, Some(DamageType::Slash), false),
                "piercing_volley" => AbilityInfo {
                    shot: true,
                    aoe: true,
                    ..a(false, 1.4, Some(DamageType::Pierce), false)
                },
                "warlords_roar" => AbilityInfo {
                    shouts: true,
                    aoe: true,
                    ..a(false, 0.0, None, false)
                },
                _ => return None,
            })
        }
        fn status(&self, _: UnitId, id: &str) -> Option<StatusInfo> {
            Some(StatusInfo {
                tags: match id {
                    "daze" => vec!["stun".into()],
                    "tune" => vec!["song".into(), "buff".into()],
                    _ => vec![],
                },
                absorbs: id == "bubble",
            })
        }
        fn max_hp(&self, _: UnitId) -> f32 {
            1000.0
        }
        fn foes(&self, a: UnitId, b: UnitId) -> bool {
            (a <= KNIGHT) != (b <= KNIGHT)
        }

        fn source(&self, _: UnitId) -> Option<String> {
            None
        }
    }

    fn sets(cues: &[Cue]) -> Vec<&str> {
        cues.iter().map(|c| c.set.as_str()).collect()
    }

    fn heard(e: FightEvent) -> Vec<Cue> {
        let t = Table { book: book() };
        t.book.cues(&Event::Fight(e), &t, PlayerId(0))
    }

    fn hit(user: UnitId, target: UnitId, cause: Cause, dtype: DamageType) -> FightEvent {
        FightEvent::Hit {
            user,
            target,
            amount: 40.0,
            crit: false,
            blocked: false,
            cause,
            dtype,
            resisted: 0.0,
        }
    }

    #[test]
    fn the_book_names_only_what_exists_and_leaves_nothing_silent() {
        let dir = sounds_dir(solvane_base::repo::game());
        let wrong = book().problems(rules(), Some(&dir));
        assert!(
            wrong.is_empty(),
            "data/sounds.json:\n  {}",
            wrong.join("\n  ")
        );
    }

    #[test]
    fn a_blow_sounds_like_the_weapon_on_what_it_lands_on() {
        // My sword on a gnoll's hide, a gnoll's blade on my leather, a hammer on a ghost.
        let c = heard(hit(ME, GNOLL, Cause::Swing, DamageType::Slash));
        assert_eq!(sets(&c)[0], "combat/hit_slash_leather");
        assert_eq!(c[1].set, "voice/gnoll_hurt");
        assert!(c[1].chance < 1.0, "not every hit draws a cry");
        let c = heard(hit(KNIGHT, GHOST, Cause::Swing, DamageType::Blunt));
        assert_eq!(sets(&c)[0], "combat/hit_spectral");
        let c = heard(hit(GNOLL, KNIGHT, Cause::Swing, DamageType::Slash));
        assert_eq!(sets(&c), ["combat/hit_slash_plate", "voice/human_m_hurt"]);
        // A crit adds its crunch and always a cry; a block is heard on the shield.
        let c = heard(FightEvent::Hit {
            user: GNOLL,
            target: ME,
            amount: 90.0,
            crit: true,
            blocked: true,
            cause: Cause::Swing,
            dtype: DamageType::Slash,
            resisted: 0.0,
        });
        assert_eq!(
            sets(&c),
            [
                "combat/block_wood",
                "combat/hit_slash_leather",
                "combat/crit",
                "voice/human_f_hurt"
            ]
        );
        assert!(c[1].gain < 1.0 && c[3].chance >= 1.0);
    }

    #[test]
    fn swings_and_voices_follow_weapon_and_creature() {
        let c = heard(FightEvent::Swing {
            unit: KNIGHT,
            target: GNOLL,
        });
        assert_eq!(
            sets(&c),
            ["combat/swing_blunt_heavy", "voice/human_m_effort"]
        );
        let c = heard(FightEvent::Swing {
            unit: PUP,
            target: ME,
        });
        assert_eq!(c[1].set, "voice/gnoll_attack");
        assert!(c[1].pitch > 1.2, "a pup yaps higher than a grown gnoll");
        // A gnoll that turns on someone barks; my own fight starts with a sting and a drawn blade.
        assert_eq!(
            sets(&heard(FightEvent::Engaged { unit: GNOLL })),
            ["voice/gnoll_aggro"]
        );
        let c = heard(FightEvent::Engaged { unit: ME });
        assert_eq!(sets(&c), ["ui/combat_start", "combat/draw_blade"]);
        assert_eq!(c[0].at, At::Ui);
        // Dying: the voice, then the body.
        let c = heard(FightEvent::Died {
            unit: GNOLL,
            killer: ME,
        });
        assert_eq!(sets(&c), ["voice/gnoll_death", "combat/body_fall"]);
        assert!(c[1].delay_s > 0.0);
    }

    #[test]
    fn elemental_bolt_follows_each_casters_pet_in_fx_rifts_and_sound() {
        use crate::fx::FxTable;
        use crate::host::{Kit, OpenGround};
        use crate::intent::Intent;
        use crate::rifts::PlanesTable;

        let book = book();
        let fx = FxTable::load(&solvane_base::repo::data().join("fx.json")).unwrap();
        let planes = PlanesTable::load(&solvane_base::repo::data().join("planes.json")).unwrap();
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let cases = [
            (
                "summon_elemental",
                "call_earth",
                "stone_bolt",
                "stone",
                "spell/cast_nature",
            ),
            (
                "summon_fire_elemental",
                "call_fire",
                "fire_bolt",
                "flame",
                "spell/cast_fire",
            ),
            (
                "summon_air_elemental",
                "call_air",
                "lightning",
                "gale",
                "spell/cast_lightning",
            ),
            (
                "summon_water_elemental",
                "call_water",
                "water_bolt",
                "tide",
                "spell/cast_frost",
            ),
            ("", "", "fire_bolt", "flame", "spell/cast_fire"),
        ];
        let mut owners = Vec::new();
        for (spell, ..) in cases {
            let who = h
                .join_as("Ava", Kit::new("magician", "elf", 2), [0.0; 3], 0.0)
                .unwrap();
            if !spell.is_empty() {
                h.apply_intent(who, Intent::UseAbility(spell.into()));
            }
            owners.push(who);
        }
        for _ in 0..62 {
            h.tick();
        }
        let cast = HostCast {
            host: &h,
            book: &book,
        };
        for (who, (spell, charge, effect, plane, sound)) in owners.into_iter().zip(cases) {
            let user = h.player(who).unwrap().unit;
            let fight = h.fight();
            let check = |id: &str, expected: &str| {
                let a = fight
                    .unit(user)
                    .sheet()
                    .abilities
                    .iter()
                    .find(|a| a.id == id)
                    .unwrap();
                assert_eq!(fx.spell(fight, user, a), Some(expected), "{id}");
                assert_eq!(planes.plane_of(fight, user, a), Some(plane), "{id}");
            };
            if !spell.is_empty() {
                let pet = fight.pet_of(user).unwrap();
                assert!(cast.voice(pet).is_some());
                check(spell, charge);
                let used = Event::Fight(FightEvent::Used {
                    unit: user,
                    ability: spell.into(),
                    target: user,
                    distance: 0.0,
                });
                assert_eq!(sets(&book.cues(&used, &cast, who)), ["spell/summon"]);
            }
            check("elemental_bolt", effect);
            let start = Event::Fight(FightEvent::CastStarted {
                unit: user,
                ability: "elemental_bolt".into(),
                target: user,
                seconds: 1.6,
            });
            assert_eq!(sets(&book.cues(&start, &cast, who)), [sound]);
        }
    }

    #[test]
    fn isolde_warns_then_tolls_once_only_if_the_cast_finishes() {
        use crate::host::OpenGround;
        let mut host = Host::new(rules(), OpenGround, "Keep", vec![]);
        let unit = host
            .spawn_mob("lady_isolde", 23, [0.0; 3], 0.0, 0, 0)
            .unwrap();
        let book = book();
        let cast = HostCast {
            host: &host,
            book: &book,
        };
        let cues = |e| book.cues(&Event::Fight(e), &cast, PlayerId(0));
        let ability = || "tolling_bell".to_string();
        let a = cast.ability(unit, &ability()).unwrap();
        assert_eq!(a.cast_s, 2.5);
        assert_eq!(book.gathering(&a).1, Some("spell/channel_dark"));
        assert_eq!(
            cues(FightEvent::CastStarted {
                unit,
                ability: ability(),
                target: ME,
                seconds: a.cast_s,
            }),
            [Cue::at("spell/cast_spirit", unit)]
        );
        assert!(cues(FightEvent::CastStopped {
            unit,
            reason: solvane_rules::fight::CastStop::Cancelled,
            ability: ability(),
        })
        .is_empty());
        assert_eq!(
            sets(&cues(FightEvent::Interrupted {
                unit,
                status: None,
                by: ME,
                cause: None,
                ability: ability(),
            })),
            ["spell/fizzle"]
        );
        assert_eq!(
            cues(FightEvent::Used {
                unit,
                ability: ability(),
                target: ME,
                distance: 12.0,
            }),
            [Cue::at("ambience/bell", unit)]
        );
        let mob = host.mob(unit).unwrap();
        let family = mob.family(rules()).unwrap();
        let [idle, _] = book.idle_calls(&mob.creature, family);
        assert_eq!(book.animals.calls[&idle].set, "ambience/bell");
        assert_ne!(book.idle_calls("another_ghost", family)[0], idle);
    }

    #[test]
    fn spells_sound_by_their_element_and_once() {
        let cast = |ability: &str, seconds| FightEvent::CastStarted {
            unit: ME,
            ability: ability.into(),
            target: GNOLL,
            seconds,
        };
        let used = |ability: &str| FightEvent::Used {
            unit: ME,
            ability: ability.into(),
            target: GNOLL,
            distance: 10.0,
        };
        // A cast spell is heard gathering, not again at its release; an instant at once.
        assert_eq!(sets(&heard(cast("fireball", 2.5))), ["spell/cast_fire"]);
        assert!(heard(used("fireball")).is_empty());
        assert_eq!(sets(&heard(used("smite"))), ["spell/cast_radiant"]);
        assert_eq!(sets(&heard(cast("mend", 2.0))), ["spell/cast_radiant"]);
        // It strikes as its element; a tick is the small one.
        let c = heard(hit(
            ME,
            GNOLL,
            Cause::Ability("fireball".into()),
            DamageType::Fire,
        ));
        assert_eq!(sets(&c)[0], "spell/impact_fire");
        let c = heard(hit(
            ME,
            GNOLL,
            Cause::Status("burn".into()),
            DamageType::Fire,
        ));
        assert_eq!(sets(&c), ["spell/tick_fire"]);
        // A martial ability is the weapon; a bow is heard at the release, not the draw.
        assert_eq!(
            sets(&heard(used("cleave"))),
            ["combat/swing_blade", "voice/human_f_effort"]
        );
        assert!(heard(cast("piercing_volley", 1.4)).is_empty());
        assert_eq!(sets(&heard(used("piercing_volley"))), ["combat/bow_shot"]);
        assert_eq!(
            sets(&heard(used("warlords_roar"))),
            ["voice/human_f_shout", "spell/shout"]
        );
        // Heals: small, big, and the tick of one over time.
        let heal = |amount, cause| FightEvent::Healed {
            user: ME,
            target: KNIGHT,
            amount,
            crit: false,
            cause,
        };
        assert_eq!(
            sets(&heard(heal(80.0, Cause::Ability("mend".into())))),
            ["spell/heal"]
        );
        assert_eq!(
            sets(&heard(heal(500.0, Cause::Ability("mend".into())))),
            ["spell/heal_big"]
        );
        assert_eq!(
            sets(&heard(heal(20.0, Cause::Status("regrowth".into())))),
            ["spell/tick_heal"]
        );
    }

    #[test]
    fn statuses_and_misses_have_their_sounds() {
        let on = |unit, status: &str, from| FightEvent::StatusOn {
            unit,
            status: status.into(),
            from,
        };
        assert_eq!(sets(&heard(on(GNOLL, "daze", ME))), ["spell/stun"]);
        assert_eq!(sets(&heard(on(ME, "bubble", ME))), ["spell/shield_on"]);
        assert_eq!(sets(&heard(on(GNOLL, "hex", ME))), ["spell/debuff"]);
        assert_eq!(sets(&heard(on(KNIGHT, "bless", ME))), ["spell/buff"]);
        assert!(
            heard(on(ME, "tune", ME)).is_empty(),
            "songs are the bard's music"
        );
        let miss = |kind| FightEvent::Missed {
            user: GNOLL,
            target: ME,
            kind,
            cause: Cause::Swing,
            status: None,
        };
        assert!(
            heard(miss(MissKind::Miss)).is_empty(),
            "a miss is only the swing"
        );
        assert_eq!(sets(&heard(miss(MissKind::Parry))), ["combat/parry"]);
        assert_eq!(sets(&heard(miss(MissKind::Dodge))), ["combat/dodge"]);
    }

    #[test]
    fn the_hud_sounds_only_for_the_player_at_this_screen() {
        let t = Table { book: book() };
        let own = PlayerId(0);
        let looted = |who| Event::Looted {
            who,
            corpse: GNOLL,
            coin: 12,
            things: vec!["Fang".into()],
        };
        assert_eq!(
            sets(&t.book.cues(&looted(own), &t, own)),
            ["ui/coins", "ui/item_pick"]
        );
        assert!(t.book.cues(&looted(PlayerId(1)), &t, own).is_empty());
        let ready = |best| Event::LootReady {
            who: own,
            corpse: GNOLL,
            best,
        };
        use solvane_rules::data::Rarity;
        assert_eq!(
            sets(&t.book.cues(&ready(Some(Rarity::Rare)), &t, own)),
            ["ui/loot_rare"]
        );
        assert_eq!(
            sets(&t.book.cues(&ready(Some(Rarity::Common)), &t, own)),
            ["ui/loot_open"]
        );
        assert_eq!(sets(&t.book.cues(&ready(None), &t, own)), ["ui/loot_open"]);
        assert_eq!(
            sets(&t.book.cues(&Event::Equipped { who: own }, &t, own)),
            ["ui/equip_leather"]
        );
        // A landing is heard where the player is, soft or hard.
        let land = |fall_m| t.book.cues(&Event::Landed { who: own, fall_m }, &t, own);
        assert_eq!(sets(&land(0.8)), ["step/land_soft"]);
        assert_eq!(sets(&land(4.0)), ["step/land_hard"]);
        assert!(land(0.1).is_empty());
    }

    #[test]
    fn a_lake_never_sounds_of_the_sea() {
        // Mirrormere's south bank is 54 m from the sea (Arnd heard surf there).
        assert_eq!(wild_land(false, false, 5.0, 54.0), "lake");
        assert_eq!(wild_land(true, false, 0.0, 54.0), "lake");
        assert_eq!(wild_land(false, true, 30.0, 400.0), "lake");
        assert_eq!(wild_land(false, false, 500.0, 20.0), "shore");
        assert_eq!(wild_land(true, false, f32::MAX, -10.0), "shore");
        assert_eq!(wild_land(true, false, f32::MAX, 900.0), "water");
        assert_eq!(wild_land(false, true, 200.0, 900.0), "wood");
        let b = book();
        for t in WILD_TIMES {
            let bed = &b.ambience.scenes[&format!("wild/{t}/lake")];
            let set = &b.ambience.beds[bed].set;
            assert!(set != "ambience/bed_shore", "the lake at {t} plays the sea");
            for s in &b.ambience.beds[bed].spots {
                assert!(s.set != "animal/gull", "gulls over the lake at {t}");
            }
        }
    }

    #[test]
    fn every_place_has_a_bed() {
        let b = book();
        let place = |hour, roofed, town, room, land| Place { hushed: false,
            hour,
            roofed,
            town,
            room,
            land,
        };
        assert_eq!(
            b.bed(&place(12.0, false, false, None, "open")),
            Some("open_day")
        );
        assert_eq!(
            b.bed(&place(12.0, false, false, None, "wood")),
            Some("wood_day")
        );
        assert_eq!(
            b.bed(&place(23.0, false, false, None, "open")),
            Some("night")
        );
        assert_eq!(
            b.bed(&place(2.0, false, false, None, "water")),
            Some("night_water")
        );
        assert_eq!(
            b.bed(&place(6.0, false, false, None, "open")),
            Some("dawn_open")
        );
        assert_eq!(
            b.bed(&place(12.0, false, true, None, "open")),
            Some("town_day")
        );
        assert_eq!(
            b.bed(&place(23.0, false, true, None, "open")),
            Some("town_night")
        );
        assert_eq!(
            b.bed(&place(12.0, true, true, Some("inn"), "open")),
            Some("room")
        );
        assert_eq!(b.bed(&place(12.0, true, false, None, "wood")), Some("cave"));
        assert!(
            in_hours(23.0, [20.5, 5.0])
                && in_hours(3.0, [20.5, 5.0])
                && !in_hours(12.0, [20.5, 5.0])
        );
    }

    #[test]
    fn every_player_weapon_and_bestiary_creature_has_a_voice() {
        let b = book();
        for base in &rules().items.bases {
            if base.weapon.is_some() && matches!(base.slot, Slot::MainHand | Slot::TwoHand) {
                for body in ["f", "m"] {
                    assert!(
                        b.player_voice(
                            body,
                            Some((&base.kind, base.slot)),
                            Some("kite_shield"),
                            "chain"
                        )
                        .is_some(),
                        "{} has no sound",
                        base.id
                    );
                }
            }
        }
        for c in &rules().bestiary.creatures {
            assert!(
                b.creature_voice(&c.id, &c.family).is_some(),
                "{} has no sound",
                c.id
            );
        }
    }
}
