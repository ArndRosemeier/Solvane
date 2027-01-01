//! The host: the one place where intents change the game.
//!
//! Solo play is a host with no guests. The host owns the truth about each
//! player (facing, what they hold, where they are) and the one [`Fight`]
//! every player and mob near them is in, applies their [`Intent`]s, ticks
//! the rules 20 times a second and writes what happened to one event stream.
//! It never moves anything itself: it hands Engine a [`MoveOrder`] per
//! player and a [`MobOrder`] per mob, Engine's character controller carries
//! them out and reports back ([`Host::report_motion`], [`Host::report_mob`]).
//! The fight's own moves (a mob chasing, a charge, a knockback) reach Engine
//! the same way: the fight says where a unit should be, Engine walks it there.
//!
//! Engine-free, so it is tested without a GPU and a guest can run the same
//! code on replayed intents.

use crate::encounters::Camp;
use crate::intent::{Intent, Logged, PlayerId};
use serde::{Deserialize, Serialize};
use solvane_areas::{Site, SiteKind};
use solvane_base::flat;
#[cfg(test)]
use solvane_rules::data::TargetKind;
use solvane_rules::data::Rank;
use solvane_rules::fight::{FightEvent, Pos, Space};
use solvane_rules::inventory::{Inventory, Refusal as ItemRefusal};
use solvane_rules::world_rules::LifeAct;
use solvane_rules::{Fight, Rules, Side, UnitId};
use std::collections::{BTreeMap, BTreeSet};

#[path = "host_apprentice.rs"]
mod apprentice;
#[path = "host_flight.rs"]
mod flight;
#[path = "host_hangs.rs"]
pub mod hangs;
#[path = "host_censers.rs"]
mod censers;
#[path = "host_lurker.rs"]
mod lurker;
#[path = "host_sweeps.rs"]
pub mod sweeps;
#[path = "host_dark_hour.rs"]
mod dark_hour;
#[path = "host_high_water.rs"]
mod high_water;
#[path = "host_arms.rs"]
mod arms;
pub use apprentice::Trail;
#[path = "host_cheat.rs"]
mod cheat;
#[path = "host_mechanisms.rs"]
mod mechanisms;
pub use mechanisms::{BuiltCover, Mechanism};
#[cfg(test)]
pub(crate) use mechanisms::{CUPBOARD_PARTY_S, GONG_RINGS_S};
pub(crate) use mechanisms::CUPBOARD_BUN_S;
pub(crate) use mechanisms::DOOR_KEY;
#[path = "host_climb.rs"]
mod climb;
#[path = "host_pet_ladder.rs"]
mod pet_ladder;
#[path = "host_pet_way.rs"]
mod pet_way;
#[path = "host_factions.rs"]
mod factions;
#[path = "host_jump.rs"]
mod jump;
pub use jump::Jump;
#[path = "host_trades.rs"]
mod host_trades;
#[path = "host_fall.rs"]
mod fall;
#[path = "host_abilities.rs"]
mod abilities;
#[path = "host_augments.rs"]
pub mod host_augments;
#[path = "host_mastery.rs"]
mod mastery;
pub use mastery::{MasteryChoice, MasteryState};
#[path = "host_books.rs"]
mod books;
#[path = "host_bars.rs"]
mod host_bars;
#[path = "host_front.rs"]
pub mod front;
#[path = "host_holders.rs"]
mod holders;
#[path = "host_sides.rs"]
pub mod sides;
#[path = "host_items.rs"]
mod items;
#[path = "host_ground.rs"]
mod ground;
#[path = "host_journal.rs"]
mod journal;
#[path = "host_lava.rs"]
mod lava;
#[path = "host_life.rs"]
mod life;
#[path = "host_mobs.rs"]
mod mobs;
#[path = "host_named.rs"]
mod named;
#[path = "host_net.rs"]
mod net;
#[path = "host_server.rs"]
pub mod server;
#[path = "host_view.rs"]
pub mod view;
#[path = "host_patrol.rs"]
mod patrol;
#[path = "host_roads.rs"]
mod roads;
#[path = "host_pull.rs"]
mod pull;
#[path = "host_alarm.rs"]
mod alarm;
#[path = "host_portal.rs"]
mod portal;
#[path = "host_quests.rs"]
mod quests;
#[path = "host_crew.rs"]
pub mod crew;
#[path = "host_prey.rs"]
mod prey;
#[path = "host_traps.rs"]
pub mod traps;
#[path = "host_birds.rs"]
pub mod birds;
#[path = "host_nests.rs"]
mod nests;
#[path = "host_captives.rs"]
mod captives;
#[path = "host_return.rs"]
mod comeback;
#[path = "host_room.rs"]
pub mod host_room;
#[path = "host_save.rs"]
mod save;
#[path = "host_events.rs"]
pub mod events;
#[path = "host_trails.rs"]
pub mod trails;
#[path = "host_great.rs"]
pub mod great;
#[path = "host_overflight.rs"]
pub mod overflight;
#[path = "host_herd.rs"]
mod herd_way;
#[path = "host_ship_way.rs"]
pub mod ship_way;
#[path = "host_overland.rs"]
pub mod overland;
#[path = "host_population.rs"]
mod population;
#[path = "host_sleep.rs"]
pub mod sleep;
#[path = "host_spawner.rs"]
pub(crate) mod spawner;
#[path = "host_shut.rs"]
mod shut;
#[path = "host_snag.rs"]
mod snag;
#[path = "host_swim.rs"]
mod swim;
#[path = "host_training.rs"]
mod training;
#[path = "host_xp.rs"]
mod xp;
#[path = "host_veterans.rs"]
mod veterans;
#[path = "host_trade.rs"]
pub mod trade;
#[path = "host_riding.rs"]
pub mod riding;
#[path = "host_exchange.rs"]
pub mod exchange;
#[path = "host_death.rs"]
mod death;
#[path = "host_stuck.rs"]
mod stuck;
#[path = "host_depth.rs"]
mod depth;
#[path = "host_weather.rs"]
pub mod weather;
#[path = "host_perception.rs"]
pub mod perception;
#[path = "host_spells.rs"]
mod spells;
pub use spells::{hiding, utility_works, Hiding};
#[path = "host_bank.rs"]
pub mod bank;
pub use bank::BankDoor;
#[path = "host_services.rs"]
pub mod services;
pub use services::{Desk, DeskOffer, Lesson, Lore, ServiceOp};
pub use exchange::{Exchange, ExchangeEnd, ExchangeOp, Offer, Offered};
pub use trade::{Sold, Stall, TradeOp, BUYBACK_KEPT, TRADE_M};
pub use climb::{yaw_into_wall, Climbing, LadderStep};
pub use factions::Stance;
pub use items::{
    player_may, sheet_for, starting_inventory, upgrades, Corpse, ItemAction, CORPSE_LOOT_S, LOOT_RANGE_M,
};
pub use life::{Life, LifeLook, Spot};
pub use nests::CREEPING_ROT;
pub use net::{follow, FOLLOW_JUMP_M, AvatarNet, Born, MobNet, NetTick, Publisher, Seen, WorldSnap};
pub use patrol::PatrolWalk;
pub use veterans::Roam;
pub use portal::dungeonometer::{picture_gates, PictureGate};
pub use portal::realm::Ring;
#[cfg(test)]
pub(crate) use portal::dungeonometer::beside_consulate;
pub use portal::{
    gate_node_id, rest_text, upward, DoorEnd, DoorLook, Doorway, TravelNode, ATTUNE_M, DOOR_AHEAD_M, TO_GRAVE,
    GATE_HERE_M, HERE_M,
};
pub use books::Books;
pub use quests::{interaction_distance, QuestHome, QuestPlace, TALK_M};
pub use swim::{breath_left, breath_step, Swimming, WaterChange, AIM_MOST_DEG};
pub use xp::XpFrom;

/// The rules tick: the host steps 20 times a second (combat.json `tick`).
pub const TICK_HZ: f32 = 20.0;


/// Seconds a corpse without loot stays before it fades ([`CORPSE_LOOT_S`] with loot).
pub const CORPSE_S: f32 = 30.0;

/// How far tab targeting reaches.
pub const TAB_RANGE_M: f32 = 45.0;

/// A player who moves this far from a targeted mob loses the target, metres.
/// Past the click reach (80 m from the camera), so a fresh click never drops.
pub const TARGET_DROP_M: f32 = 100.0;

/// How fast Engine may carry out a forced move (charge, knockback), m/s.
pub const FORCED_MPS: f32 = 24.0;

/// A body a step or two behind its fight place hurries after it by this much;
/// only what a charge, a knockback or a pull moved, or one this far off (m),
/// flies there at [`FORCED_MPS`].
const CATCH_UP: f32 = 1.5;
const LOST_M: f32 = 8.0;
const FORCED_ARRIVAL_M: f32 = 0.3;
/// How fast a mob gathers speed (m/s each second): a run is reached in a
/// few frames, not in one.
const SETS_OFF_MPS2: f32 = 60.0;

/// A body this near its place is there (m).
const THERE_M: f32 = 0.05;
/// A body held back by something solid leads the fight once the fight's
/// place is this far ahead of it (m).
pub const HELD_LEAD_M: f32 = 1.5;

/// How fast players move, from the rules (`combat.json` run_speed and
/// `world.json` movement).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speeds {
    pub run_mps: f32,
    pub walk_mps: f32,
    /// Take-off speed for a jump of `world.json` jump_m.
    pub jump_mps: f32,
}

impl Speeds {
    pub fn from_rules(rules: &Rules) -> Self {
        let m = &rules.world.movement;
        let run = rules.combat.run_speed;
        Speeds {
            run_mps: run,
            walk_mps: run * m.walk_mult,
            jump_mps: (2.0 * 9.81 * m.jump_m).sqrt(),
        }
    }
}

/// Who a player is in the rules: class, race, level, and how far along the
/// level they are. The host keeps it current (XP, level-ups, debt), so a
/// save of the kit keeps the character's progress.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kit {
    pub class: String,
    pub race: String,
    pub level: u32,
    /// XP into the current level.
    #[serde(default)]
    pub xp: f32,
    /// Ashen XP Debt still owed (death.json).
    #[serde(default)]
    pub debt: f32,
    /// Named places already found (each pays discovery XP once).
    #[serde(default)]
    pub discovered: std::collections::BTreeSet<String>,
    /// Personal first rewards, carried in guest snapshots. Mutate only via Host::loot.
    #[serde(default)]
    pub(crate) boss_rewards: items::BossRewards,
    /// Session loot travels with the avatar on the wire, never into a character save.
    /// Mutate only via Host::drop_item, Host::pick_up and Host::expire_drops.
    #[serde(default)]
    pub(crate) ground: ground::Drops,
    #[serde(default)]
    pub mount: Option<String>,
    /// Way-Spires and Star-Circles touched (map place ids): portals go there.
    #[serde(default)]
    pub attuned: std::collections::BTreeSet<String>,
    /// Quests taken and done.
    #[serde(default)]
    pub quests: solvane_rules::quests::QuestLog,
    /// Mutate only via Host::change_standing during play.
    #[serde(default)]
    pub(crate) standing: factions::Standings,
    /// The GM switch: the game master's powers (`gm.json`) are on the bar,
    /// for testing ([`crate::intent::Intent::Gm`]).
    #[serde(default)]
    pub gm: bool,
    /// Ability augments put on (`augments.json`): ability id → picks (a
    /// neutral augment's id, or the id of the rune set into it), a repeat of
    /// one augment being a higher rank (`solvane_rules::augments`).
    #[serde(default)]
    pub augments: solvane_rules::augments::Picks,
    /// Mutate only via Host::choose_mastery during play.
    #[serde(default)]
    pub(crate) mastery: mastery::Path,
    /// Runes waiting for room in the bags (taken out of an ability, or from
    /// an old save's learned book). Mutate only via host_augments.rs.
    #[serde(default)]
    pub owed_runes: Vec<solvane_rules::inventory::Goods>,
    /// The two action bars (`solvane_rules::bars`).
    #[serde(default)]
    pub bars: solvane_rules::bars::ActionBars,
    /// The people they look like under a Racial Illusion (host_spells.rs),
    /// while its status lasts. Mutate only via the host's illusion spell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub illusion: Option<String>,
    /// Where they fell and have not recovered yet (`death.json`): while it
    /// stands they are Tether-Fractured (host_death.rs).
    #[serde(default)]
    pub gravestone: Option<solvane_rules::death::Gravestone>,
    /// Copper owed to each wizard who opened a gate to it on credit (a person's id).
    /// Mutate only via host_grave_gate.rs.
    #[serde(default)]
    pub gate_debts: std::collections::BTreeMap<String, u64>,
    /// Abilities whose level is reached but not yet learned from a hall
    /// master (host_services.rs). Learn only via Host::learn_ability outside the private bench.
    #[serde(default)]
    pub untrained: std::collections::BTreeSet<String>,
    /// Host time (`Host::time_s`) the home stone is ready again (0: ready).
    /// Mutate only via Host::use_home_stone and a saved character's join.
    #[serde(default)]
    pub home_stone_ready_s: f32,
}

impl Kit {
    /// A new character of `class` and `race` at `level`, with no XP yet.
    pub fn new(class: impl Into<String>, race: impl Into<String>, level: u32) -> Self {
        Kit {
            class: class.into(),
            race: race.into(),
            level,
            xp: 0.0,
            debt: 0.0,
            discovered: Default::default(),
            boss_rewards: Default::default(),
            ground: Default::default(),
            mount: None,
            attuned: Default::default(),
            quests: Default::default(),
            standing: Default::default(),
            gm: false,
            augments: Default::default(),
            mastery: Default::default(),
            owed_runes: Default::default(),
            bars: Default::default(),
            gravestone: None,
            gate_debts: Default::default(),
            untrained: Default::default(),
            illusion: None,
            home_stone_ready_s: 0.0,
        }
    }

    /// Level, XP and debt as the rules count them.
    pub fn progress(&self) -> solvane_rules::Progress {
        solvane_rules::Progress {
            level: self.level,
            xp: self.xp,
            debt: self.debt,
        }
    }
}

impl Default for Kit {
    fn default() -> Self {
        Kit::new("paladin", "human", 10)
    }
}

/// Why the host turned an intent down. Each has one short line for the
/// player ([`Refused::message`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refused {
    InTheAir,
    UnknownPlayer,
    NoTarget,
    OutOfRange,
    CantSee,
    NotReady,
    /// Somebody stands where the door would fall shut.
    DoorwayBlocked,
    Casting,
    NoPower,
    CantNow,
    Silenced,
    Dead,
    UnknownAbility,
    NotAFoe,
    NothingToLoot,
    NotYours,
    TooFar,
    UnknownPlace,
    NotAttuned,
    NodeBroken,
    AlreadyThere,
    ChoosePlace,
    NoOne,
    NoFallen,
    NoPet,
    NoHorse,
    RideOutside,
    RidingBusy,
    Meditation,
    NeedsKey,
    NoAlly,
    NoRemains,
    NoLock,
    /// An illusion spell needs a people to look like: Intent::Illusion.
    ChooseLook,
    /// No such people.
    UnknownPeople,
    /// The bags of whoever would get a conjured thing are full.
    BagsFull,
    /// A bow ability on a foe at arm's length (the ranger's blades are for that).
    TooClose,
    EmbassyBusy,
    EmbassyUnsafe,
    /// Only out of a fight (Stuck, host_stuck.rs).
    Fighting,
}

impl Refused {
    pub fn message(self) -> &'static str {
        match self {
            Refused::EmbassyBusy => "Finish fighting or casting before crossing with your companions",
            Refused::EmbassyUnsafe => "The far gate is under threat",
            Refused::Fighting => "Finish the fight first",
            Refused::NoHorse => "Buy a riding horse from a provisioner when you reach riding level",
            Refused::RideOutside => "Call your horse on dry ground outdoors",
            Refused::RidingBusy => "Stand up and finish fighting or casting before riding",
            Refused::Meditation => {
                "Meditate while still, out of combat and between actions"
            }
            Refused::NeedsKey => "You need the key",
            Refused::NoAlly => "Target a party member to call",
            Refused::NoRemains => "There is no gravestone within reach of the spell",
            Refused::NoLock => "There is no lock to pick within reach",
            Refused::ChooseLook => "Choose a people to look like",
            Refused::UnknownPeople => "There is no such people",
            Refused::BagsFull => "Their bags have no room for it",
            Refused::TooClose => "Too close to draw your bow",
            Refused::NoPet => "You need a living pet",
            Refused::NoOne => "There is no one by that name here",
            Refused::NoFallen => "There is no fallen ally near to raise",
            Refused::InTheAir => "You are in the air",
            Refused::UnknownPlayer => "No such player",
            Refused::NoTarget => "You have no target",
            Refused::OutOfRange => "Your target is out of range",
            Refused::CantSee => "You cannot see your target",
            Refused::NotReady => "That is not ready yet",
            Refused::DoorwayBlocked => "Somebody stands in the doorway",
            Refused::Casting => "You are already casting",
            Refused::NoPower => "Not enough power",
            Refused::CantNow => "You cannot do that now",
            Refused::Silenced => "You are silenced",
            Refused::Dead => "You are dead",
            Refused::UnknownAbility => "You do not know that",
            Refused::NotAFoe => "That is not a foe",
            Refused::NothingToLoot => "There is nothing to loot",
            Refused::NotYours => "That is not your loot",
            Refused::TooFar => "You are too far away",
            Refused::UnknownPlace => "There is no such place",
            Refused::NotAttuned => "You have not attuned that place",
            Refused::NodeBroken => "That node is broken; nothing answers",
            Refused::AlreadyThere => "You are already there",
            Refused::ChoosePlace => "Choose where the portal goes",
        }
    }

    fn from_fight(r: &solvane_rules::Refused) -> Self {
        use solvane_rules::Refused as R;
        match r {
            R::Dead => Refused::Dead,
            R::Unknown | R::Unsupported(_) => Refused::UnknownAbility,
            R::Busy => Refused::Casting,
            R::Cooldown => Refused::NotReady,
            R::Cost => Refused::NoPower,
            R::Range => Refused::OutOfRange,
            R::TooClose => Refused::TooClose,
            R::Sight => Refused::CantSee,
            R::Silenced => Refused::Silenced,
            R::NoPet => Refused::NoPet,
            R::NoTarget => Refused::NoTarget,
            R::Disabled | R::Moving | R::Requirement | R::Form => Refused::CantNow,
        }
    }
}

/// Something that happened, for animation, sound, the log and the HUD.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    /// Name at send time, even if the seat has since changed hands.
    PartyChat {
        who: PlayerId,
        name: String,
        text: String,
    },
    Joined {
        who: PlayerId,
        name: String,
    },
    EnteredRegion {
        who: PlayerId,
        region: String,
    },
    Arrived {
        who: PlayerId,
        site: String,
        kind: SiteKind,
    },
    Left {
        who: PlayerId,
        site: String,
    },
    /// Something large knocks from below: it is on its way up (host_great/meets.rs).
    GroundKnocks {
        at: [f32; 3],
    },
    Jumped {
        who: PlayerId,
    },
    Landed {
        who: PlayerId,
        fall_m: f32,
    },
    /// A climber lost their grip and let go of the wall (host_climb.rs).
    Slipped {
        who: PlayerId,
    },
    /// A player went into or out of deep water, under or up (host_swim.rs).
    Water {
        who: PlayerId,
        change: WaterChange,
    },
    Refused {
        who: PlayerId,
        why: Refused,
    },
    /// A mob stands in the world (first spawn or respawn).
    MobSpawned {
        unit: UnitId,
    },
    /// A corpse fades.
    MobGone {
        unit: UnitId,
    },
    /// What the two sides of a place think of `who` now (host_sides.rs).
    Sides {
        who: PlayerId,
        news: sides::SideNews,
    },
    /// News of a war front for `who` (host_front.rs).
    Front {
        who: PlayerId,
        front: usize,
        side: usize,
        news: front::FrontNews,
    },
    /// A mob gave up the chase of a player (or a player's pet) and walks home.
    MobLeashed {
        unit: UnitId,
    },
    /// Birds burst out of the trees or the grass, because of somebody at `threat` (host_birds.rs).
    BirdsRise {
        at: [f32; 3],
        threat: [f32; 3],
        bird: solvane_areas::life::SkyBird,
        count: u8,
    },
    /// Somebody's shout, whistle or noise told a den that it has visitors (host_alarm.rs).
    /// `by`: who made it, a mob of the den or the visitor.
    AlarmRaised {
        by: UnitId,
        at: [f32; 3],
    },
    /// `unit` fell into a pit of the open land, or hangs in a snare or a web there (host_traps.rs).
    TrapSprung {
        unit: UnitId,
        is: solvane_areas::dungeon::Hides,
        at: [f32; 3],
    },
    /// The crew of a den does something that whoever is near can tell (host_crew.rs).
    CrewSays {
        by: UnitId,
        word: crew::CrewWord,
    },
    /// A player changed target.
    Targeted {
        who: PlayerId,
        target: Option<UnitId>,
    },
    /// Something in the fight (hits, casts, deaths...).
    Fight(FightEvent),
    /// A kill left loot on its corpse for `who` (`best`: the rarest item, if any).
    LootReady {
        who: PlayerId,
        corpse: UnitId,
        best: Option<solvane_rules::data::Rarity>,
    },
    /// `who` took coin or things from a corpse.
    Looted {
        who: PlayerId,
        corpse: UnitId,
        coin: u64,
        things: Vec<String>,
    },
    SealEarned {
        who: PlayerId,
        name: String,
    },
    /// A successful transfer from a fixed chest or reliquary: what was
    /// taken, joined, from the fixture `fixture`.
    CacheLooted {
        who: PlayerId,
        name: String,
        #[serde(default)]
        fixture: String,
    },
    /// `who` has caught a bun from the palace's cupboard, and eaten it.
    WarmBun {
        who: PlayerId,
    },
    /// A player found a shared world-progress delve key (shown to the whole party).
    ProgressKeyFound {
        who: PlayerId,
        finder: String,
        fixture_id: String,
        key_name: String,
        /// A lever was pulled (the source is a wall lever, not a key).
        #[serde(default)]
        pulled: bool,
    },
    /// `who` tried a door of a dungeon that does not open for them: what it says to that.
    DoorShut {
        who: PlayerId,
        words: String,
    },
    /// `who` tried an ordinary thing with its foot at `at`: it gives a little.
    Tried {
        who: PlayerId,
        thing: solvane_areas::dungeon::Thing,
        at: [f32; 3],
    },
    /// `who` struck a door that takes more than one blow.
    DoorStruck {
        who: PlayerId,
        id: String,
        look: solvane_areas::dungeon::DoorLook,
    },
    /// The dungeon door `id` opened for good, or turned out to have teeth. `words` may be empty.
    DoorGave {
        /// Whoever opened it, if it did not open by itself.
        who: Option<PlayerId>,
        id: String,
        look: solvane_areas::dungeon::DoorLook,
        words: String,
        bites: bool,
    },
    /// A door that can be shut again moved, by the hand of the unit `by`. `barred`: with its bar.
    DoorSwung {
        by: Option<UnitId>,
        id: String,
        look: solvane_areas::dungeon::DoorLook,
        open: bool,
        barred: bool,
    },
    /// The light of the place `who` is in begins to turn (`dark`), or is as it was again.
    LightTurns {
        who: PlayerId,
        says: String,
        dark: bool,
    },
    /// The canals of the place `who` is in are about to rise (`rises`), or have fallen again.
    WaterTurns {
        who: PlayerId,
        says: String,
        rises: bool,
    },
    /// Clear warning telegraph emitted before a timed delve hazard flares active.
    HazardWarning {
        who: PlayerId,
        hazard_id: String,
        site: String,
    },
    /// A corpse has nothing left.
    LootEmpty {
        corpse: UnitId,
    },
    /// A deliberate, successful inventory action. Passive rewards and
    /// sheet rebuilds do not imply that the player used these controls.
    ItemHandled {
        who: PlayerId,
        action: ItemAction,
    },
    /// What `who` wears changed (their sheet and look are rebuilt).
    Equipped {
        who: PlayerId,
    },
    /// `who` began changing the augments on `ability`; done in `seconds`.
    AugmentStarted {
        who: PlayerId,
        ability: String,
        seconds: f32,
    },
    /// The augments on `ability` are changed (the sheet is rebuilt).
    AugmentsSet {
        who: PlayerId,
        ability: String,
    },
    /// Runes moved between `who`'s bags and abilities, by name: `set` went
    /// into an ability, `back` came out into the bags, `waiting` came out
    /// but wait for room in the bags.
    RunesMoved {
        who: PlayerId,
        set: Vec<String>,
        back: Vec<String>,
        waiting: Vec<String>,
    },
    /// `who`'s action bars were arranged anew (or a learned ability found
    /// no free slot: `homeless` names those).
    BarsSet {
        who: PlayerId,
        homeless: Vec<String>,
    },
    /// Arranging the bars was turned down, and why.
    BarsRefused {
        who: PlayerId,
        why: String,
    },
    /// The chosen path is already on the host's character sheet.
    MasteryChosen { who: PlayerId, path: String },
    MasteryRefused { who: PlayerId, why: String },
    /// An augment change was turned down or broken off, and why.
    AugmentRefused {
        who: PlayerId,
        why: String,
    },
    /// `who` bought, sold, bought back or had mended something at `vendor`
    /// (`what` names it; `coin`: copper paid out (-) or taken in (+)).
    Traded {
        who: PlayerId,
        vendor: String,
        what: String,
        coin: i64,
        /// A ware taken off the vendor's table: (day, its index, how many),
        /// so co-op guests' tables lose it too.
        #[serde(default)]
        sold: Option<(u64, u32, u32)>,
    },
    /// `from` asks `to` to trade (host_exchange.rs).
    ExchangeAsked { from: PlayerId, to: PlayerId },
    /// The one asked said yes: the table is open.
    ExchangeOpened { players: [PlayerId; 2] },
    /// Both accepted and everything changed hands; `gave` is what each side
    /// gave, in words.
    Exchanged {
        players: [PlayerId; 2],
        gave: [String; 2],
    },
    /// The exchange ended without a swap.
    ExchangeEnded {
        players: [PlayerId; 2],
        why: ExchangeEnd,
    },
    /// A town service was given (`morning`: the inn's room moved the
    /// clock to the morning, which only a player alone does).
    Served {
        who: PlayerId,
        person: String,
        offer: solvane_rules::services::Offer,
        paid: u64,
        /// Copper it was given on credit for.
        #[serde(default)]
        owed: u64,
        morning: bool,
    },
    /// A town service was turned down; a line for the player says why.
    ServiceRefused {
        who: PlayerId,
        why: String,
    },
    /// A trade was turned down; a line for the player says why.
    TradeRefused {
        who: PlayerId,
        why: String,
    },
    /// An item op was turned down.
    ItemRefused {
        who: PlayerId,
        why: ItemRefusal,
    },
    /// `who` earned XP (`paid`: the part that paid off debt instead).
    Xp {
        who: PlayerId,
        earned: f32,
        paid: f32,
        from: XpFrom,
    },
    /// `who` reached `level` and learned these abilities (ids); `to_train`
    /// came within reach and wait at their hall master.
    LevelUp {
        who: PlayerId,
        level: u32,
        learned: Vec<String>,
        to_train: Vec<String>,
        /// The actual maximum-health change from this XP award, once on its last level.
        #[serde(default)]
        hp_gain: f32,
    },
    /// `who` learned `ability` from a hall master for `paid` copper.
    Trained {
        who: PlayerId,
        ability: String,
        paid: u64,
    },
    /// `who` bought the scroll of `ability` ahead of its level.
    ScrollBought {
        who: PlayerId,
        ability: String,
        paid: u64,
    },
    /// `who` scribed the scroll of `ability` from the bags: learned.
    Scribed {
        who: PlayerId,
        ability: String,
    },
    /// `who` died and owes this much more Ashen XP Debt.
    /// A named person answered `who` (hailed or asked about a keyword).
    Said {
        who: PlayerId,
        reply: solvane_rules::quests::Reply,
    },
    /// Something happened to one of `who`'s quests (rewards are paid with Completed).
    Quest {
        who: PlayerId,
        news: solvane_rules::quests::News,
    },
    /// A quest could not be taken.
    QuestRefused {
        who: PlayerId,
        quest: String,
        why: solvane_rules::quests::QuestRefusal,
    },
    Debt {
        who: PlayerId,
        added: f32,
    },
    /// A faction's mob warned `who` off (it attacks if they stay close).
    Warned {
        unit: UnitId,
        who: PlayerId,
    },
    /// `who`'s standing with `faction` moved by `by` after clamping a kill or quest reward.
    Standing {
        who: PlayerId,
        faction: String,
        by: f32,
    },
    /// `who` touched a travel node: portals can go there now.
    Attuned {
        who: PlayerId,
        node: String,
    },
    /// `who` began casting a portal to `to`: load the far end now.
    PortalChannel {
        who: PlayerId,
        to: String,
        far: DoorEnd,
    },
    /// A doorway opened (a portal spell's, or one placed in the world).
    DoorOpened(Doorway),
    /// A portal cast ended without a doorway.
    PortalFizzled {
        who: PlayerId,
    },
    /// A doorway closed.
    DoorClosed {
        id: u32,
    },
    /// A cheat (the cheat menu) was carried out for `who`; `said` is the
    /// line for them.
    Cheated {
        who: PlayerId,
        said: String,
    },
    /// `who` fell: a gravestone stands at `at` with `coin` copper from the
    /// purse (and an older stone's coin when `merged`).
    Fell {
        who: PlayerId,
        at: [f32; 3],
        coin: u64,
        merged: bool,
    },
    /// `who` released: they got up at their bind point.
    Released {
        who: PlayerId,
    },
    /// `who` was stuck and is put down where journeys begin (host_stuck.rs).
    Unstuck {
        who: PlayerId,
    },
    /// `who` was raised where they lay (by `by`, a resurrection).
    Raised {
        who: PlayerId,
        by: PlayerId,
    },
    /// `who`'s gravestone is recovered: the coin came back, the echo
    /// penalty is gone, `debt_off` of the debt with it.
    Recovered {
        who: PlayerId,
        how: solvane_rules::death::Recover,
        coin: u64,
        debt_off: f32,
    },
    /// `who` is put at `to` at once (they got up at home after dying).
    PutAt {
        who: PlayerId,
        to: [f32; 3],
    },
    /// `who` left the world (a co-op guest went home).
    PlayerLeft {
        who: PlayerId,
        name: String,
    },
    /// `who` was called to `by`'s side (Call of the Hero).
    Called {
        who: PlayerId,
        by: PlayerId,
    },
    /// `who`'s gravestone was brought to `at`, at `by`'s feet (Summon Remains).
    RemainsSummoned {
        who: PlayerId,
        by: PlayerId,
        at: [f32; 3],
    },
    /// `who` picked a lock (Pick Locks).
    LockPicked {
        who: PlayerId,
    },
    /// `who` looks like people `people` now, or like themselves again (`None`).
    Illusion {
        who: PlayerId,
        people: Option<String>,
    },
    /// `by` conjured `item` into `who`'s bags (Conjure Armaments).
    Conjured {
        who: PlayerId,
        by: PlayerId,
        item: String,
    },
    /// `who` was sent home to their bind point by `by` (Gate, Translocate).
    SentHome {
        who: PlayerId,
        by: PlayerId,
    },
    /// A character made before the home stone got one as it joined.
    HomeStoneGiven {
        who: PlayerId,
    },
    /// The home stone opened no doorway; a line for the player says why.
    HomeStoneRefused {
        who: PlayerId,
        why: String,
    },
    /// A quest left its hero something to keep for good.
    KeepsakeGiven {
        who: PlayerId,
        keepsake: solvane_rules::quests::Keepsake,
    },
    /// A picture let nobody in, and why.
    PictureRefused {
        who: PlayerId,
        why: String,
    },
}

impl Event {
    /// Whether this turns down something `who` asked for.
    pub fn refuses(&self, who: PlayerId) -> bool {
        match self {
            Event::Refused { who: w, .. }
            | Event::DoorShut { who: w, .. }
            | Event::BarsRefused { who: w, .. }
            | Event::MasteryRefused { who: w, .. }
            | Event::AugmentRefused { who: w, .. }
            | Event::ServiceRefused { who: w, .. }
            | Event::TradeRefused { who: w, .. }
            | Event::ItemRefused { who: w, .. }
            | Event::QuestRefused { who: w, .. }
            | Event::HomeStoneRefused { who: w, .. }
            | Event::PictureRefused { who: w, .. } => *w == who,
            _ => false,
        }
    }
}

/// An event with the rules tick it happened on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stamped {
    pub tick: u64,
    pub event: Event,
}

/// One player as the host knows them. Mutate progress only via Avatar::set_progress.
#[derive(Clone, Debug, PartialEq)]
pub struct Avatar {
    pub name: String,
    pub kit: Kit,
    /// The player's unit in the fight.
    pub unit: UnitId,
    pub yaw_deg: f32,
    /// The held move, -1..1 forward and right of the facing.
    pub forward: f32,
    pub right: f32,
    pub ride: riding::Ride,
    pub sheltered: bool,
    pub walk: bool,
    /// Their lantern burns when it is dark (host_perception.rs).
    pub lantern: bool,
    pub auto_run: bool,
    jump: jump::JumpState,
    /// Where Engine last reported the feet, whether they stand on
    /// something, and how fast they really move (m/s, over the ground).
    pub feet: [f32; 3],
    pub grounded: bool,
    pub speed_mps: f32,
    /// The named place they are at, if any.
    pub site: Option<String>,
    /// The region of the continent's map they stand in (the host's region
    /// when it has no map).
    pub region: String,
    /// Where `region` last changed: walking a border to and fro shows no
    /// banner after banner (`REGION_HOLD_M`).
    region_from: [f32; 2],
    /// What they wear and carry.
    pub inventory: Inventory,
    /// Where they get up after dying.
    pub home: [f32; 3],
    pub dead_since: Option<f32>,
    /// A forced move the fight made (charge, knockback): Engine goes there.
    forced: Option<[f32; 3]>,
    /// Put them here at once (revived at home).
    teleport: Option<[f32; 3]>,
    /// Where the portal they are casting goes.
    portal: Option<portal::PortalAim>,
    /// The highest point since leaving the ground (for falls).
    peak_y: f32,
    /// Afloat, under, breath (host_swim.rs).
    pub swim: Swimming,
    /// Seconds until lava burns them again (`host_lava.rs`).
    lava_s: f32,
    /// On a wall, pulling up onto a ledge (host_climb.rs).
    pub climb: Climbing,
    /// Their grip on the wall: slip rolls, a slip under way (host_climb.rs).
    pub grip: climb::Grip,
    /// How they look (a made character's people and look; `None` for the
    /// default demo character).
    pub look: Option<PlayerLook>,
    /// Augments being changed on one ability (host_augments.rs).
    pub respec: Option<host_augments::Respec>,
    /// What they sold lately, newest first: to be bought back (host_trade.rs).
    pub buyback: Vec<trade::Sold>,
    /// A trade with another player, open or asked (host_exchange.rs).
    pub exchange: Option<exchange::Exchange>,
    /// Who they are raising with the resurrection being cast (host_death.rs).
    pub raising: Option<(String, PlayerId)>,
}

impl Avatar {
    /// The sheet reads the inventory owner's level, the spellbook reads the kit.
    pub(crate) fn set_progress(&mut self, p: solvane_rules::Progress) {
        self.kit.level = p.level;
        self.inventory.owner.level = p.level;
        self.kit.xp = p.xp;
        self.kit.debt = p.debt;
    }

    /// One source for travel orders and their contact effects. A dismount
    /// restores the bonuses on the next step without rebuilding the sheet.
    pub fn footwear_motion(&self, rules: &Rules) -> solvane_rules::gear::GearMotion {
        if self.dead_since.is_some()
            || self.ride.in_saddle()
            || self.swim.swimming
            || self.climb.holding()
            || self.grip.slipping
        {
            return Default::default();
        }
        let mut motion = rules.gear_motion(&self.inventory);
        if self.walk {
            motion.run_multiplier = 1.;
        }
        if !self.grounded {
            motion.jump_multiplier = 1.;
        }
        motion.fire_steps &= self.grounded && !self.walk && self.speed_mps > 0.;
        motion
    }
}

/// A made character's looks, for drawing them on other players' screens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerLook {
    pub people: String,
    pub look: solvane_rules::save::Look,
}

/// One mob as the host knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Mob {
    pub creature: String,
    /// What others come out of (host_nests.rs): a thing one can destroy.
    pub source: bool,
    pub name: String,
    pub level: u32,
    pub rank: Rank,
    /// A named boss (bestiary `bosses`): its own respawn time.
    pub boss: bool,
    /// A bottom dweller waits on the seabed and comes up only for whoever it fights.
    pub seabed: bool,
    /// In a dungeon (a camp with a floor height): dungeon respawn times.
    pub underground: bool,
    /// Its home is up on a rock (`CampMob::perch_y`), not on the ground there.
    pub perched: bool,
    /// It has a lantern at its belt at night: one of each pair on the roads (`crate::lantern`).
    pub lantern: bool,
    /// It waits under the roof over its home, or as a statue (`CampMob::hangs` and `statue`, host_hangs.rs).
    pub hangs: Option<hangs::Hangs>,
    pub unit: UnitId,
    /// Index into the host's camps.
    pub camp: usize,
    /// Which of the creature's models it wears.
    pub variant: usize,
    pub home: [f32; 3],
    pub home_yaw: f32,
    /// Where Engine last reported it, and which way it faces.
    pub feet: [f32; 3],
    pub yaw_deg: f32,
    /// Walking home after giving up (immune, no aggro).
    pub returning: bool,
    pub dead_since: Option<f32>,
    /// The corpse has faded; it comes back at `respawn_at`.
    gone: mobs::Gone,
    pub respawn_at: f32,
    /// When combat began or it last took damage (for the leash).
    pub hurt_at: f32,
    /// Where it stood when its fight began, for how far it runs after somebody.
    pub fight_from: [f32; 3],
    /// How fast its last order moved it (m/s), for other players' screens.
    pub speed_mps: f32,
    /// A wild animal (game/src/wildlife.rs moves it), and how it meets people.
    pub wild: Option<WildWay>,
    /// What it is doing in its camp (host_life.rs); `Idle` in a fight,
    /// walking home, dead, or with no camp life.
    pub act: LifeAct,
    /// Its life in a camp that is a place (the host's own; guests see `act`).
    pub life: Option<Life>,
    /// The faction it fights for (bestiary `faction`): its team in the
    /// fight, and how it meets players by standing (host_factions.rs).
    pub faction: Option<String>,
    /// A veteran (host_veterans.rs): the seed of its name and sheet.
    pub veteran: Option<u64>,
    /// One that may carry a weapon (host_arms.rs): the seed of what it is.
    pub arms: Option<u64>,
    /// On the wing to another place (host_flight.rs).
    pub aloft: bool,
    /// High over the land on its way across it (host_overflight.rs).
    pub wing: Option<overflight::Wing>,
    /// Whether it swims, once somebody looked (host_depth.rs).
    pub(super) water: Option<bool>,
    /// A charge, a knockback or a pull moved it and its body is on the way there.
    pub(super) flung: bool,
    /// How far its body reaches from its middle (m), as whoever draws it
    /// measured the model (host_room.rs); a person's until then.
    pub girth_m: f32,
    /// How far beside the fight's place it stands, for the bodies there.
    pub(super) aside: host_room::Aside,
    /// Whether it gets on, and how it frees itself when it is stuck.
    pub(super) snag: snag::Snag,
}

/// How a wild animal meets people (`data/wildlife.json` behaviour).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WildWay {
    /// Never fights back: the game runs it away; the fight never moves it.
    Flee,
    /// Stands its ground: once attacked it is a mob like any other until
    /// it wins, dies or gives up.
    Defend,
}

/// What Engine must do with a player this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveOrder {
    pub ride: Option<crate::transit::Ride>,
    /// Wanted velocity over the ground, m/s (y is 0, except afloat: rise or dive, by look or key).
    pub velocity: [f32; 3],
    pub yaw_deg: f32,
    /// Take off with this upward speed (once).
    pub jump: Option<Jump>,
    /// Put the player here at once (once).
    pub teleport: Option<[f32; 3]>,
    /// Let go of the wall at once: a slip (host_climb.rs).
    pub let_go: bool,
}

/// What Engine reports back after moving a player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    pub feet: [f32; 3],
    pub grounded: bool,
    /// Motion relative to the supporting floor. Feet stay in world space.
    pub velocity: [f32; 3],
    /// Afloat in deep water, and the head under (Engine's swimming).
    pub swimming: bool,
    pub under: bool,
    /// On a wall or pulling up onto a ledge (Engine's climbing).
    pub climb: Climbing,
}

impl Motion {
    /// The gait and cast checks must agree, even on a moving floor.
    pub fn horizontal_speed(&self) -> f32 {
        (self.velocity[0] * self.velocity[0] + self.velocity[2] * self.velocity[2]).sqrt()
    }
}

/// What Engine must do with a mob this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MobOrder {
    pub velocity: [f32; 3],
    pub yaw_deg: f32,
    /// Put it here at once (a respawn).
    pub teleport: Option<[f32; 3]>,
    /// What it is doing in its camp, for its animation.
    pub act: LifeAct,
    /// It was stuck: it slips through what is solid as far as here (`land::slip_body`).
    pub slip: Option<[f32; 3]>,
}

pub struct Host {
    hunt: apprentice::Hunt,
    flights: flight::Flights,
    overs: overflight::Overs,
    covered: std::collections::BTreeSet<PlayerId>,
    drops: hangs::Drops,
    dark_told: dark_hour::Told,
    water_told: high_water::Told,
    /// Mutate only in host_events.rs.
    events: solvane_rules::happenings::EventsState,
    rooms: std::sync::Arc<population::rooms::Rooms>,
    dungeons: comeback::Dungeons,
    crews: crew::Crews,
    prey: prey::Prey,
    traps: traps::Traps,
    birds: birds::Birds,
    nests: nests::Nests,
    /// Prisoners on the run, by camp (host_captives.rs).
    freed: std::collections::BTreeSet<usize>,
    pub(crate) landings: std::collections::BTreeMap<PlayerId, [f32; 3]>,
    pub(crate) hoists: Vec<(engine::prelude::Vec3, crate::dungeon::hoist::Drive)>,
    pub(crate) hoist_runs: Vec<crate::dungeon::hoist::clock::Run>,
    rules: &'static Rules,
    speeds: Speeds,
    region: String,
    continent: Option<String>,
    sites: Vec<Site>,
    /// The continent's map: which region a player stands in.
    world_map: Option<std::sync::Arc<solvane_areas::world::WorldMap>>,
    players: BTreeMap<PlayerId, Avatar>,
    // Local recruits only. Human guests always keep normal death and training rules.
    companions: std::collections::BTreeSet<PlayerId>,
    fallen_companions: Vec<(PlayerId, String)>,
    /// Whose world this is (gravestones remember it: host_death.rs).
    world: String,
    fight: Fight<'static>,
    /// The mobs and which of them are awake (host_mobs.rs).
    mobs: mobs::Mobs,
    camps: Vec<Camp>,
    /// The spots of each camp that is a place (by camp index), and the
    /// hour of the day its people live by (host_life.rs).
    camp_spots: Vec<Vec<Spot>>,
    hour: f32,
    /// The world clock, seconds of world time (host_trade.rs `set_clock`).
    clock_s: f64,
    /// The camps that walk a route, by camp index (host_patrol.rs).
    patrols: BTreeMap<usize, PatrolWalk>,
    /// The camps whose alarm is up, and until when (host_alarm.rs).
    alarms: BTreeMap<usize, f32>,
    /// Mutate only via Routes::steer and Routes::clear.
    routes: crate::nav::Routes,
    pet_tries: pet_way::Tries,
    // Mutate only via Host::interact, restore and host replication.
    mechanisms: mechanisms::Mechanisms,
    /// Mobs that respawned and must be put back by Engine.
    respawned: Vec<UnitId>,
    /// One personal pile per eligible player. Mutate only via the host's loot handlers.
    corpses: BTreeMap<UnitId, Vec<Corpse>>,
    tick: u64,
    journal: journal::Journal,
    /// At most one message per seat per tick. Mutate only via Host::apply_intent.
    last_chat: BTreeMap<PlayerId, u64>,
    /// Every intent since [`Host::keep_log`], for a replay. A whole session's
    /// would fill the memory, so nothing is kept unless it is asked for.
    log: Option<Vec<Logged>>,
    /// How many intents were taken so far.
    intents: u64,
    seed: u64,
    /// What loot rolls start from (the game seed unless a demo sets it).
    loot_seed: u64,
    /// How often each slot's mob has fallen (host_arms.rs).
    fallen: BTreeMap<u64, u64>,
    /// Multiplies every XP gain (`XpRate`, set on the title; guests get it with the world).
    xp_rate: f32,
    /// Mutate only via the host_portal registration, expiry and replication handlers.
    portals: portal::Registry,
    /// A co-op guest's copy of the host's world: it never ticks and takes
    /// every unit's state from the host (`host_net.rs`).
    mirror: bool,
    /// Players who left; their units stay in the fight (ids never move).
    departed: BTreeMap<UnitId, AvatarNet>,
    /// The quests of the world, the named people standing in it and the
    /// places quests send players to (host_quests.rs).
    quest_book: Option<std::sync::Arc<solvane_rules::quests::QuestBook>>,
    // Mutate only via Host::set_quest_person.
    quest_people: quests::Posts,
    /// The people each player chose for a Racial Illusion being cast.
    illusion_aims: BTreeMap<PlayerId, String>,
    quest_places: Vec<quests::QuestPlace>,
    quest_homes: Vec<quests::QuestHome>,
    /// Where a stuck player is put down: feet and facing (host_stuck.rs).
    haven: Option<([f32; 3], f32)>,
    /// Vendors' tables, the towns' markets and buy-back lists (host_trade.rs).
    trading: trade::Trading,
    /// Camps that sleep while no player is near, and whether they sleep
    /// now (host_sleep.rs); the mobs put away with them.
    sleepy: BTreeMap<usize, bool>,
    /// The world's weather, and who waits for it (host_weather.rs).
    skies: weather::Skies,
    /// Sleepy camps currently awake. Mutate only via Host::set_camp_asleep / keep_awake.
    awake_camps: std::collections::BTreeSet<usize>,
    /// Grounded lazy camp recipes (`Camp::sleeps == true`). Mutate only via host_spawner.rs.
    camp_specs: BTreeMap<usize, spawner::CampSpec>,
    /// Live camp id -> index in `camps`. Mutate only via host_spawner.rs and spawn_camps.
    camp_ids: BTreeMap<String, usize>,
    // Mutated by host_population.rs. Save keys only. Unvisited encounters have no slot, unit or simulation.
    cold_ids: BTreeSet<String>,
    /// The trails of the open land (host_trails.rs).
    trails: std::sync::Arc<trails::TrailBook>,
    /// What is buried again and again at their ends (host_trails.rs).
    stores: trails::Stores,
    /// Generation per slot in `camps`, bumped on eviction/reuse so FarLife drops stale slots.
    /// Mutate only via host_spawner.rs and spawn_camps.
    camp_gens: Vec<u64>,
    /// Recycled camp indices freed by `Host::evict_sleepy_camp`. Mutate only via host_spawner.rs.
    free_camps: Vec<usize>,
    /// Camp indices currently evicted/empty in `self.camps`. Mutate only via host_spawner.rs.
    evicted_camps: std::collections::BTreeSet<usize>,
    /// 128 m spatial index of sleepy camps. Mutate only via host_spawner.rs.
    camp_cells: BTreeMap<(i32, i32), Vec<usize>>,
    /// Materialized mobs per camp index for O(camp_size) camp queries.
    camp_mobs: BTreeMap<usize, Vec<UnitId>>,
    /// The bodies a fighting mob keeps clear of (host_room.rs).
    stands: Vec<host_room::Stand>,
    /// Recycled parked `Fight` unit slots ready for lazy camp materialization.
    /// Mutate only via host_spawner.rs.
    free_units: Vec<UnitId>,
    /// Unit slots currently parked in `fight.units()` (host free pool or mirrored).
    /// Keep just the last name and level for events waiting to be displayed.
    /// A guest joining after the unit left has no name for that slot.
    parked_slots: BTreeMap<UnitId, (String, u32)>,
    /// Tombstone respawn timestamps `(camp_id, slot) -> host time` preserved
    /// while a resident camp is dematerialized or loaded from a world save.
    /// Mutate only via host_spawner.rs and host_save.rs.
    dead_timers: BTreeMap<(String, usize), f32>,
    // Absolute deadlines for evicted encounters. Never visited by the tick.
    cold_dead: BTreeMap<(String, usize), f32>,
    cold_named: BTreeMap<String, Vec<spawner::LazyNamedPair>>,
    dozing: std::collections::BTreeSet<UnitId>,
    /// Named rares and the placeholder each stands in for (host_named.rs),
    /// and whichever of a pair is not up now.
    // Mutate only via pair_named.
    named: BTreeMap<UnitId, UnitId>,
    held: std::collections::BTreeSet<UnitId>,
    /// Veterans on their rounds (host_veterans.rs), and each camp mob's
    /// walk for when it roams.
    roams: BTreeMap<UnitId, veterans::Roam>,
    walk_paces: BTreeMap<UnitId, f32>,
    /// Each faction's team in the fight (host_factions.rs).
    teams: BTreeMap<String, u16>,
    /// The team of each faction's town watch (host_factions.rs).
    watch_teams: BTreeMap<String, u16>,
    /// The places with two sides. Mutate only via host_sides.rs.
    quarrels: Vec<sides::Quarrel>,
    /// The places that change hands. Mutate only via host_holders.rs.
    held_places: holders::Held,
    /// The war fronts and how each stands. Mutate only via host_front.rs.
    fronts: std::sync::Arc<Vec<solvane_areas::fronts::Front>>,
    front_states: Vec<front::State>,
    /// Mobs that warned a player off (mob unit, player unit) and when.
    warned: BTreeMap<(UnitId, UnitId), f32>,
}

/// A new region counts once the player is this far from where the last
/// one began (no banner after banner along a border).
const REGION_HOLD_M: f32 = 40.0;

/// A move this long between two motion reports is a jump in place, not a walk.
const TELEPORT_M: f32 = 30.0;

impl Host {
    /// A host for `region`, fighting in `space` (the game's world space;
    /// tests use a flat one). `rules` live as long as the game.
    pub fn new(
        rules: &'static Rules,
        space: impl Space + 'static,
        region: impl Into<String>,
        sites: Vec<Site>,
    ) -> Self {
        let mut fight = Fight::new(rules, 0x0501_7A4E, rules.combat.tick);
        let mechanisms = mechanisms::Mechanisms::new(space);
        fight.set_space(mechanisms.space());
        fight.enable_events();
        let teams = factions::teams(rules, &mut fight);
        Host {
            rules,
            hunt: Default::default(),
            flights: Default::default(),
            overs: Default::default(),
            covered: Default::default(),
            drops: Default::default(),
            dark_told: Default::default(),
            water_told: Default::default(),
            events: Default::default(),
            speeds: Speeds::from_rules(rules),
            region: region.into(),
            continent: None,
            sites,
            world_map: None,
            rooms: Default::default(),
            dungeons: Default::default(),
            crews: Default::default(),
            prey: Default::default(),
            traps: Default::default(),
            birds: Default::default(),
            nests: Default::default(),
            freed: Default::default(),
            landings: Default::default(),
            hoists: vec![],
            hoist_runs: vec![],
            players: BTreeMap::new(),
            companions: Default::default(),
            fallen_companions: Vec::new(),
            world: String::new(),
            fight,
            mobs: Default::default(),
            camps: vec![],
            camp_spots: vec![],
            patrols: BTreeMap::new(),
            alarms: BTreeMap::new(),
            hour: 12.0,
            clock_s: 0.0,
            routes: Default::default(),
            pet_tries: Default::default(),
            mechanisms,
            respawned: vec![],
            corpses: BTreeMap::new(),
            tick: 0,
            journal: Default::default(),
            last_chat: BTreeMap::new(),
            log: None,
            intents: 0,
            seed: 0x0501_7A4E,
            loot_seed: 0x0501_7A4E,
            fallen: BTreeMap::new(),
            xp_rate: 1.0,
            portals: portal::Registry::default(),
            mirror: false,
            departed: BTreeMap::new(),
            quest_book: None,
            quest_people: quests::Posts::default(),
            illusion_aims: BTreeMap::new(),
            trading: trade::Trading::default(),
            quest_places: vec![],
            quest_homes: vec![],
            haven: None,
            sleepy: BTreeMap::new(),
            skies: weather::Skies::default(),
            awake_camps: Default::default(),
            camp_specs: BTreeMap::new(),
            camp_ids: BTreeMap::new(),
            cold_ids: BTreeSet::new(),
            trails: Default::default(),
            stores: Default::default(),
            camp_gens: Vec::new(),
            free_camps: Vec::new(),
            evicted_camps: Default::default(),
            camp_cells: BTreeMap::new(),
            camp_mobs: BTreeMap::new(),
            stands: Vec::new(),
            free_units: Vec::new(),
            parked_slots: Default::default(),
            dead_timers: BTreeMap::new(),
            cold_dead: BTreeMap::new(),
            cold_named: BTreeMap::new(),
            dozing: Default::default(),
            named: BTreeMap::new(),
            held: Default::default(),
            roams: BTreeMap::new(),
            walk_paces: BTreeMap::new(),
            teams,
            watch_teams: BTreeMap::new(),
            fronts: Default::default(),
            front_states: vec![],
            quarrels: vec![],
            held_places: Default::default(),
            warned: BTreeMap::new(),
        }
    }

    /// Read the same prepared storey and gate state as route finding.
    pub(crate) fn interior_map(
        &self,
        feet: [f32; 3],
        carved: bool,
    ) -> Option<std::sync::Arc<crate::nav::WalkMap>> {
        self.routes.interior(feet, carved).cloned()
    }

    /// The field map and, as they become ready, the towns' own walk maps.
    pub fn set_walk_map(
        &mut self,
        map: std::sync::Arc<crate::nav::WalkMap>,
        towns: Option<std::sync::Arc<crate::towns::MapTowns>>,
    ) {
        self.routes = std::mem::take(&mut self.routes).above(map, towns);
        self.refresh_mechanisms();
    }

    pub fn rules(&self) -> &'static Rules {
        self.rules
    }

    pub fn speeds(&self) -> Speeds {
        self.speeds
    }

    /// The region the host was made for (where players start without a map).
    pub fn region(&self) -> &str {
        &self.region
    }

    /// The region `who` stands in now (the map's, when the host has one).
    pub fn region_of(&self, who: PlayerId) -> &str {
        self.players
            .get(&who)
            .map_or(self.region.as_str(), |p| p.region.as_str())
    }

    /// Players learn the region they stand in from `map` (the banner on
    /// entering one), and its settlements become places one arrives at.
    pub fn with_world_map(mut self, map: std::sync::Arc<solvane_areas::world::WorldMap>) -> Self {
        self.sites.extend(map.town_sites());
        self.world_map = Some(map);
        self
    }

    /// The region at (x, z): the map's, or the host's own without one.
    fn region_at(&self, x: f32, z: f32) -> String {
        match &self.world_map {
            Some(m) => m.region_at([x, z]).name.clone(),
            None => self.region.clone(),
        }
    }

    /// The continent the region lies on, if the map says.
    pub fn with_continent(mut self, continent: Option<String>) -> Self {
        self.continent = continent;
        self
    }

    pub fn continent(&self) -> Option<&str> {
        self.continent.as_deref()
    }

    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    /// The fight every player and mob is in (read only: change it through intents).
    pub fn fight(&self) -> &Fight<'static> {
        &self.fight
    }

    pub fn mobs(&self) -> impl Iterator<Item = &Mob> {
        self.mobs.values()
    }

    /// Mobs currently present in the world (`!m.gone`: living or lying as a
    /// corpse). Dozing, faded, held and parked mobs are absent.
    pub fn awake_mobs(&self) -> &std::collections::BTreeSet<UnitId> {
        self.mobs.awake()
    }

    pub fn mob(&self, unit: UnitId) -> Option<&Mob> {
        self.mobs.get(&unit)
    }

    pub fn camps(&self) -> &[Camp] {
        &self.camps
    }

    /// Number of currently live (non-evicted) camps registered on the host.
    pub fn camps_active_count(&self) -> usize {
        self.camps.len().saturating_sub(self.evicted_camps.len())
    }

    /// Whether camp slot `c` currently holds a live (non-evicted) camp.
    pub fn camp_live(&self, c: usize) -> bool {
        c < self.camps.len() && !self.evicted_camps.contains(&c)
    }

    /// Generation counter for camp slot `c` (bumped on eviction and reuse).
    pub fn camp_gen(&self, c: usize) -> u64 {
        self.camp_gens.get(c).copied().unwrap_or(0)
    }

    /// The rules tick (20 per second).
    pub fn tick_count(&self) -> u64 {
        self.tick
    }

    #[cfg(test)]
    pub(crate) fn fight_mut_for_test(&mut self) -> &mut Fight<'static> {
        &mut self.fight
    }

    #[cfg(test)]
    pub(crate) fn player_mut_for_test(&mut self, who: PlayerId) -> &mut Avatar {
        self.players.get_mut(&who).unwrap()
    }

    /// Seconds of game time.
    pub fn time_s(&self) -> f32 {
        self.tick as f32 / TICK_HZ
    }

    /// A new player at `feet`, facing `yaw_deg`, with the default kit.
    pub fn join(&mut self, name: impl Into<String>, feet: [f32; 3], yaw_deg: f32) -> PlayerId {
        self.join_as(name, Kit::default(), feet, yaw_deg)
            .expect("the default kit is in the rules")
    }

    /// The lowest number no player has.
    fn free_id(&self) -> PlayerId {
        let taken = |i: &u8| self.players.contains_key(&PlayerId(*i));
        PlayerId((0..=u8::MAX).find(|i| !taken(i)).unwrap_or(u8::MAX))
    }

    /// A new player of `kit` at `feet`, facing `yaw_deg`.
    pub fn join_as(
        &mut self,
        name: impl Into<String>,
        kit: Kit,
        feet: [f32; 3],
        yaw_deg: f32,
    ) -> Result<PlayerId, String> {
        let who = self.free_id();
        let inventory = starting_inventory(
            self.rules,
            &kit.class,
            kit.level,
            who,
            self.seed ^ who.0 as u64,
        )?;
        self.join_with(who, name, kit, inventory, feet, yaw_deg)
    }

    /// A player with their own things (a saved character), as `who`.
    pub(crate) fn join_with(
        &mut self,
        who: PlayerId,
        name: impl Into<String>,
        kit: Kit,
        inventory: Inventory,
        feet: [f32; 3],
        yaw_deg: f32,
    ) -> Result<PlayerId, String> {
        let name = name.into();
        let mut kit = kit;
        let mut inventory = inventory;
        inventory.refresh_requirements(self.rules);
        Self::fill_standing(self.rules, &mut kit)?;
        self.restore_field_lessons(&mut kit);
        // An illusion is a status, and statuses do not outlast the session.
        kit.illusion = None;
        kit.ground = Default::default();
        let sheet = sheet_for(self.rules, &inventory, &kit, &name, false)?;
        let unit = self.fight.add_unit_at(sheet, Side::Players, feet);
        self.fight.set_controlled(unit, true);
        self.players.insert(
            who,
            Avatar {
                name: name.clone(),
                kit,
                unit,
                yaw_deg,
                forward: 0.0,
                right: 0.0,
                ride: Default::default(),
                sheltered: false,
                walk: false,
                lantern: true,
                auto_run: false,
                jump: Default::default(),
                feet,
                grounded: true,
                speed_mps: 0.0,
                site: None,
                region: self.region_at(feet[0], feet[2]),
                region_from: [feet[0], feet[2]],
                inventory,
                home: feet,
                dead_since: None,
                forced: None,
                teleport: None,
                portal: None,
                peak_y: feet[1],
                swim: Swimming::default(),
                lava_s: 0.0,
                climb: Climbing::default(),
                grip: climb::Grip::default(),
                look: None,
                respec: None,
                buyback: vec![],
                exchange: None,
                raising: None,
            },
        );
        self.settle_bars(who);
        self.emit(Event::Joined { who, name });
        self.give_home_stone(who);
        let region = self.region_of(who).to_string();
        self.emit(Event::EnteredRegion { who, region });
        self.update_site(who);
        Ok(who)
    }

    /// Puts every camp's mobs in the world. `floor(x, z, y)` is the
    /// height a mob stands at: the ground, or for a camp under the ground
    /// (`Camp::y`) the floor found under `y` (an error if there is none).
    pub fn spawn_camps(
        &mut self,
        camps: Vec<Camp>,
        floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
    ) -> Result<(), String> {
        for camp in camps {
            let c = self.camps.len();
            for (i, m) in camp.mobs.iter().enumerate() {
                let ([x, z], near) = camp.home(i);
                let y = match m.perch_y {
                    Some(py) => py,
                    None => floor(x, z, near).map_err(|e| camp.floor_error(i, e))?,
                };
                let unit = self.spawn_mob(&m.creature, m.level, [x, y, z], m.yaw_deg, c, i)?;
                let faction = self.mobs[&unit].faction.clone();
                if camp.is_watch() && faction.is_none() {
                    return Err(format!("camp {}: the watch's {} has no faction", camp.id, m.creature));
                }
                let side = self.side_at(camp.side.as_ref());
                let team = self.team_for(faction.as_deref(), camp.is_watch(), side);
                self.fight.set_team(unit, team);
                let mob = self.mobs.get_mut(&unit).expect("just spawned");
                mob.underground = camp.y.is_some();
                mob.perched = m.perch_y.is_some();
                mob.lantern = camp.lights_the_way(i);
                mob.hangs = hangs::Hangs::of(m);
            }
            let pairs = camp.named.clone();
            let mut camp = camp;
            Self::ground_roam(self.rules, &mut camp, &floor);
            self.camp_ids.insert(camp.id.clone(), c);
            self.camp_gens.push(0);
            self.camps.push(camp);
            for [n, p] in pairs {
                self.pair_named(c, n, p)?;
            }
        }
        Ok(())
    }

    /// Builds a mob's combat sheet, display name, rank, faction and boss flag.
    pub(super) fn build_mob_sheet(
        &self,
        creature: &str,
        level: u32,
    ) -> Result<(solvane_rules::Sheet, String, Rank, Option<String>, bool, bool), String> {
        if let Some(source) = self.rules.mobs.sources.kinds.get(creature) {
            let sheet = self.rules.source_sheet(source, level, self.fight.difficulty().key()).map_err(|e| e.to_string())?;
            return Ok((sheet, source.name.clone(), Rank::Standard, None, false, false));
        }
        if creature == solvane_rules::sheet::TRAINING_DUMMY {
            let sheet = self.rules.training_dummy_sheet(level);
            let name = sheet.name.clone();
            return Ok((sheet, name, Rank::Standard, None, false, false));
        }
        let (mut sheet, name, rank, faction, boss, seabed) = if let Ok(b) = self.rules.boss(creature) {
            let sheet = self
                .rules
                .boss_sheet(creature, self.fight.difficulty().key())
                .map_err(|e| e.to_string())?;
            (sheet, b.name.clone(), b.rank, b.faction.clone(), true, b.seabed)
        } else {
            let def = self.rules.creature(creature).map_err(|e| e.to_string())?;
            let sheet = self
                .rules
                .creature_sheet(def, def.rank, level, self.fight.difficulty().key())
                .map_err(|e| e.to_string())?;
            (
                sheet,
                def.name.clone(),
                def.rank,
                def.faction.clone(),
                false,
                def.seabed,
            )
        };
        if let Some(f) = &faction {
            sheet.tags.push(format!("faction_{f}"));
        }
        Ok((sheet, name, rank, faction, boss, seabed))
    }

    /// One mob of bestiary `creature` at `level`, standing at `home`.
    pub fn spawn_mob(
        &mut self,
        creature: &str,
        level: u32,
        home: [f32; 3],
        yaw_deg: f32,
        camp: usize,
        variant: usize,
    ) -> Result<UnitId, String> {
        let (sheet, name, rank, faction, boss, seabed) = self.build_mob_sheet(creature, level)?;
        let level = sheet.level;
        let team = self.team_of(faction.as_deref());
        let unit = self.fight.add_unit_at(sheet, Side::Mobs, home);
        self.fight.set_team(unit, team);
        self.mobs.insert(Mob {
            source: self.rules.mobs.sources.kinds.contains_key(creature),
            creature: creature.into(),
            name,
            level,
            rank,
            boss,
            seabed,
            underground: false,
            perched: false,
            lantern: false,
            hangs: None,
            unit,
            camp,
            variant,
            home,
            home_yaw: yaw_deg,
            feet: home,
            yaw_deg,
            returning: false,
            dead_since: None,
            gone: mobs::Gone::from_the_start(false),
            respawn_at: 0.0,
            hurt_at: -1e9,
            fight_from: home,
            speed_mps: 0.0,
            wild: None,
            act: LifeAct::Idle,
            life: None,
            faction,
            veteran: None,
            arms: None,
            aloft: false,
            wing: None,
            water: None,
            flung: false,
            girth_m: host_room::PERSON_M,
            aside: Default::default(),
            snag: Default::default(),
        });
        if camp != usize::MAX {
            self.camp_mobs.entry(camp).or_default().push(unit);
        }
        self.bind_fixture_actor(creature, unit);
        self.take_up_arms(unit);
        self.emit(Event::MobSpawned { unit });
        Ok(unit)
    }

    /// A wild animal of bestiary `creature` where the game's herd has it.
    /// It never notices anyone by itself, never respawns (the game deals
    /// new herds), and while `Flee` (or `Defend` and not yet attacked) the
    /// game moves it and tells the host with [`Self::report_wild`]. A
    /// parked wild unit of an earlier herd is used again when there is one.
    pub fn spawn_wild(
        &mut self,
        creature: &str,
        level: u32,
        at: [f32; 3],
        yaw_deg: f32,
        way: WildWay,
    ) -> Result<UnitId, String> {
        let parked = self
            .mobs
            .values()
            .find(|m| m.wild.is_some() && m.gone() && m.respawn_at.is_infinite())
            .map(|m| m.unit);
        self.wild_unit(parked, creature, level, at, yaw_deg, way)
    }

    /// A wild animal as unit `reuse` (a parked one, made over) or as a new
    /// unit. A guest's copy says which, as the host did it.
    pub(crate) fn wild_unit(
        &mut self,
        reuse: Option<UnitId>,
        creature: &str,
        level: u32,
        at: [f32; 3],
        yaw_deg: f32,
        way: WildWay,
    ) -> Result<UnitId, String> {
        let def = self.rules.creature(creature).map_err(|e| e.to_string())?;
        let sheet = self
            .rules
            .creature_sheet(def, def.rank, level, self.fight.difficulty().key())
            .map_err(|e| e.to_string())?;
        let unit = match reuse {
            Some(u) => {
                self.fight.set_sheet(u, sheet);
                self.fight.revive(u, 1.0);
                self.fight.set_pos(u, at);
                u
            }
            None => self.fight.add_unit_at(sheet, Side::Mobs, at),
        };
        // The fight never walks or swings for one that runs.
        self.fight.set_controlled(unit, way == WildWay::Flee);
        self.fight.set_auto_attack(unit, false);
        self.mobs.insert(Mob {
            source: self.rules.mobs.sources.kinds.contains_key(creature),
            creature: creature.into(),
            name: def.name.clone(),
            level,
            rank: def.rank,
            boss: false,
            seabed: def.seabed,
            underground: false,
            perched: false,
            lantern: false,
            hangs: None,
            unit,
            camp: usize::MAX,
            variant: 0,
            home: at,
            home_yaw: yaw_deg,
            feet: at,
            yaw_deg,
            returning: false,
            dead_since: None,
            gone: mobs::Gone::from_the_start(false),
            respawn_at: 0.0,
            hurt_at: -1e9,
            fight_from: at,
            speed_mps: 0.0,
            wild: Some(way),
            act: LifeAct::Idle,
            life: None,
            faction: None,
            veteran: None,
            arms: None,
            aloft: false,
            wing: None,
            water: None,
            flung: false,
            girth_m: host_room::PERSON_M,
            aside: Default::default(),
            snag: Default::default(),
        });
        self.emit(Event::MobSpawned { unit });
        Ok(unit)
    }

    /// Where the game's herd has a wild animal now (it moves the animal
    /// while it is not a mob in a fight): its fight place, and its home
    /// (where it goes back to when it gives up a fight).
    pub fn report_wild(&mut self, unit: UnitId, feet: [f32; 3], yaw_deg: f32) {
        let Some(m) = self.mobs.get_mut(&unit) else {
            return;
        };
        if m.wild.is_none() || m.gone() {
            return;
        }
        m.feet = feet;
        m.yaw_deg = yaw_deg;
        if m.wild == Some(WildWay::Flee) {
            // One that ran off and got away just carries on (no walk home).
            m.returning = false;
        }
        if !self.fight.unit(unit).engaged() && !m.returning {
            m.home = feet;
            m.home_yaw = yaw_deg;
        }
        self.fight.set_pos(unit, feet);
    }

    /// The game let a wild animal go (its herd went out of reach, or its
    /// corpse is gone): nobody sees it, and its unit waits to be used again.
    pub fn park_wild(&mut self, unit: UnitId) {
        let Some(m) = self.mobs.get_mut(&unit) else {
            return;
        };
        if m.wild.is_none() || (m.gone() && m.respawn_at.is_infinite()) {
            return;
        }
        m.dead_since.get_or_insert(0.0);
        m.respawn_at = f32::INFINITY;
        m.returning = false;
        self.corpses.remove(&unit);
        self.fight.lay_dead(unit);
        self.mobs.set_gone(unit, true);
        self.emit(Event::MobGone { unit });
    }

    /// Mob `unit` stands at its home again as it did at first (its fight unit
    /// is alive: revive it before), and Engine puts its body there.
    fn stand_at_home(&mut self, unit: UnitId) {
        let Some(m) = self.mobs.get_mut(&unit) else {
            return;
        };
        m.dead_since = None;
        m.returning = false;
        m.snag = Default::default();
        m.respawn_at = 0.0;
        m.feet = m.home;
        m.yaw_deg = m.home_yaw;
        self.fight.set_pos(unit, m.home);
        self.mobs.set_gone(unit, false);
        self.respawned.push(unit);
    }

    /// Takes mob `unit` out of the world until something brings it back: it
    /// lies dead in the fight, leaves no corpse and has no time to return.
    fn put_away(&mut self, unit: UnitId, now: f32) {
        let Some(m) = self.mobs.get_mut(&unit) else {
            return;
        };
        m.dead_since = Some(now);
        m.respawn_at = f32::INFINITY;
        m.returning = false;
        self.mobs.set_gone(unit, true);
        self.routes.clear(unit);
        self.corpses.remove(&unit);
        self.fight.lay_dead(unit);
    }

    pub(crate) fn has_loot(&self, unit: UnitId) -> bool {
        self.corpses.contains_key(&unit)
    }

    pub fn mark_companion(&mut self, who: PlayerId) {
        if who != PlayerId(0) && self.players.contains_key(&who) {
            self.companions.insert(who);
        }
    }

    /// A local companion (recruited in town), not a friend.
    pub fn is_companion(&self, who: PlayerId) -> bool {
        self.companions.contains(&who)
    }

    pub fn take_fallen_companions(&mut self) -> Vec<(PlayerId, String)> {
        std::mem::take(&mut self.fallen_companions)
    }

    pub fn player(&self, who: PlayerId) -> Option<&Avatar> {
        self.players.get(&who)
    }

    pub fn players(&self) -> impl Iterator<Item = (PlayerId, &Avatar)> {
        self.players.iter().map(|(k, v)| (*k, v))
    }

    /// One co-op session forms a single party as soon as a second player joins.
    pub fn in_party(&self) -> bool {
        self.players.len() > 1
    }

    /// The player whose unit this is.
    pub fn player_of(&self, unit: UnitId) -> Option<PlayerId> {
        self.players
            .iter()
            .find(|(_, p)| p.unit == unit)
            .map(|(k, _)| *k)
    }

    /// The last living player can fall and put a whole camp to sleep
    /// before the log reads the blow. Drop the combat sheet as usual but
    /// preserve its attribution until this slot gets a new occupant.
    fn park_unit(&mut self, unit: UnitId) {
        let sheet = self.fight.unit(unit).sheet();
        self.parked_slots.insert(unit, (sheet.name.clone(), sheet.level));
        if self.mirror {
            self.fight.park_out_of_sight(unit);
        } else {
            self.fight.park_unit(unit);
        }
    }

    pub(crate) fn unit_identity(&self, unit: UnitId) -> Option<(&str, u32)> {
        let sheet = self.fight.units().get(unit)?.sheet();
        let (name, level) = if sheet.name.is_empty() {
            let (name, level) = self.parked_slots.get(&unit)?;
            (name.as_str(), *level)
        } else {
            (sheet.name.as_str(), sheet.level)
        };
        (!name.trim().is_empty()).then_some((name, level))
    }

    /// The combat log can also receive events from beyond a guest's view.
    pub fn unit_name(&self, unit: UnitId) -> &str {
        self.unit_identity(unit).map_or("Someone", |(name, _)| name)
    }

    fn accept_intent(&mut self, who: PlayerId, intent: &Intent) -> bool {
        // Conversation belongs to the live party, outside the replay log.
        if matches!(intent, Intent::PartyChat(_)) {
            if self.mirror || !self.in_party() || self.last_chat.get(&who) == Some(&self.tick) {
                return false;
            }
        } else {
            self.intents += 1;
            if let Some(log) = &mut self.log {
                log.push(Logged {
                    tick: self.tick,
                    who,
                    intent: intent.clone(),
                });
            }
        }
        true
    }

    /// Apply one intent. Every player action goes through here.
    pub fn apply_intent(&mut self, who: PlayerId, intent: Intent) {
        if !self.accept_intent(who, &intent) {
            return;
        }
        let Some(p) = self.players.get_mut(&who) else {
            self.emit(Event::Refused { who, why: Refused::UnknownPlayer });
            return;
        };
        let unit = p.unit;
        // An interaction that is carried out shows a hidden player.
        let watch = (!self.mirror && spells::interacts(&intent)).then_some(self.journal.fresh().len());
        match intent {
            Intent::Interact(id) => self.interact(who, &id),
            Intent::Try { thing, at } => self.try_thing(who, thing, at),
            Intent::LootCache { id, index } => self.loot_cache(who, &id, index.map(|i| i as usize)),
            Intent::OpenDoor(at) => self.open_door(who, at),
            Intent::Ride => self.toggle_ride(who),
            Intent::PortalArrived => self.end_journey(who),
            Intent::Shelter(inside) => {
                p.sheltered = inside;
                if inside && !self.rules.world.mounts.indoors {
                    p.ride.interrupt();
                }
            }
            Intent::Meditate => self.meditate(who),
            Intent::Pet(command) => {
                if let Err(why) = self.order_pet(who, command) {
                    self.emit(Event::Refused { who, why });
                }
            }
            Intent::PartyChat(text) => {
                if let Some(text) = crate::party_chat::message(&text) {
                    let name = p.name.clone();
                    self.last_chat.insert(who, self.tick);
                    self.emit(Event::PartyChat { who, name, text });
                }
            }
            Intent::Move { forward, right } => {
                p.forward = clean(forward);
                p.right = clean(right);
                if p.forward != 0.0 {
                    p.auto_run = false;
                }
            }
            Intent::Face { yaw_deg } => {
                if yaw_deg.is_finite() {
                    p.yaw_deg = yaw_deg.rem_euclid(360.0);
                }
            }
            Intent::Moved {
                feet,
                velocity,
                grounded,
                yaw_deg,
                swimming,
                under,
                climb,
            } => {
                if feet.iter().chain(velocity.iter()).all(|v| v.is_finite()) {
                    if yaw_deg.is_finite() {
                        p.yaw_deg = yaw_deg.rem_euclid(360.0);
                    }
                    self.report_motion(
                        who,
                        Motion {
                            feet,
                            grounded,
                            velocity,
                            swimming,
                            under,
                            climb,
                        },
                    );
                }
            }
            Intent::Rise(up) => p.swim.up = clean(up),
            Intent::SwimAim(deg) => p.swim.aim_deg = within(deg, AIM_MOST_DEG),
            Intent::Walk(on) => p.walk = on,
            Intent::Lantern(lit) => p.lantern = lit,
            Intent::AutoRun(on) => p.auto_run = on,
            Intent::Jump => {
                if let Err(why) = p.request_jump(&self.fight) {
                    self.emit(Event::Refused { who, why });
                }
            }
            Intent::Target(t) => {
                let t = t
                    .map(|t| t as UnitId)
                    .filter(|t| *t < self.fight.units().len());
                match t {
                    Some(t) => self.fight.set_target(unit, t),
                    None => self.fight.clear_target(unit),
                }
                self.emit(Event::Targeted { who, target: t });
            }
            Intent::TabTarget => self.tab_target(who, unit),
            Intent::UseAbility(id) => self.use_player_ability(who, id, abilities::Aim::default()),
            Intent::Portal { ability, to } => {
                self.use_player_ability(who, ability, abilities::Aim { node: Some(to), ..Default::default() })
            }
            Intent::Illusion { ability, people } => {
                self.use_player_ability(who, ability, abilities::Aim { people: Some(people), ..Default::default() })
            }
            Intent::AutoAttack(on) => self.auto_attack(who, unit, on),
            Intent::Augment { ability, picks } => self.start_augment(who, ability, picks),
            Intent::Mastery(path) => self.choose_mastery(who, &path),
            Intent::Scribe { from } => self.scribe(who, from),
            Intent::SetBars(bars) => self.set_bars(who, *bars),
            Intent::Gm(on) => {
                if let Some(p) = self.players.get_mut(&who) {
                    if p.kit.gm != on {
                        p.kit.gm = on;
                        // The GM's powers come onto the bar, or leave it.
                        self.refit(who);
                    }
                }
            }
            Intent::Cheat(c) => self.cheat(who, c),
            Intent::StopCast => {
                self.fight.stop_cast(unit);
                self.drain_fight();
            }
            Intent::CancelBuff(status) => {
                if self.fight.cancel_buff(unit, &status) {
                    self.drain_fight();
                }
            }
            Intent::Release => self.release(who),
            Intent::Unstick => self.unstick(who),
            Intent::Loot { corpse, index } => self.loot(who, corpse as UnitId, index.map(|i| i as usize)),
            Intent::Converse { person, keyword, choices } => self.talk(who, &person, keyword.as_deref(), Some(&choices)),
            Intent::Hail { person } => self.talk(who, &person, None, None),
            Intent::Ask { person, keyword } => self.talk(who, &person, Some(&keyword), None),
            Intent::AcceptQuest(quest) => self.accept_quest(who, &quest),
            Intent::AbandonQuest(quest) => self.abandon_quest(who, &quest),
            Intent::DismissLead(quest) => self.dismiss_lead(who, &quest),
            Intent::Trade(op) => self.trade(who, op),
            Intent::Service(op) => self.serve(who, op),
            Intent::HomeStone | Intent::StepIntoPicture(_) => self.use_kept(who, &intent),
            Intent::Exchange(op) => self.exchange_op(who, op),
            Intent::DropItem { from, id, count } => self.drop_item(who, from, id, count),
            Intent::PickUp { id } => self.pick_up(who, id),
            Intent::Item(op) if items::player_may(&op) => self.item_op(who, op),
            Intent::Item(_) => self.emit(Event::Refused { who, why: Refused::CantNow }),
        }
        if let Some(seen) = watch {
            self.shown_by_interaction(who, unit, seen);
        }
    }

    /// The next foe in front as target.
    fn tab_target(&mut self, who: PlayerId, unit: UnitId) {
        let Some(t) = self.next_tab_target(who) else {
            return self.emit(Event::Refused { who, why: Refused::NoTarget });
        };
        self.fight.set_target(unit, t);
        self.emit(Event::Targeted { who, target: Some(t) });
    }

    /// Auto-attack on or off; on needs a foe as target.
    fn auto_attack(&mut self, who: PlayerId, unit: UnitId, on: bool) {
        if on && self.fight.unit(unit).target().is_none() {
            self.emit(Event::Refused {
                who,
                why: Refused::NoTarget,
            });
            return;
        }
        if on {
            if let Some(t) = self.fight.unit(unit).target() {
                if self.fight.unit(t).side() == Side::Players {
                    self.emit(Event::Refused {
                        who,
                        why: Refused::NotAFoe,
                    });
                    return;
                }
            }
        }
        if on {
            if let Some(p) = self.players.get_mut(&who) {
                p.ride.interrupt();
            }
        }
        self.fight.set_auto_attack(unit, on);
        // Swinging at a wild animal starts the fight with it (a camp
        // mob has noticed the player long before it is in reach).
        if on {
            if let Some(t) = self.fight.unit(unit).target() {
                let wild = self.mobs.get(&t).is_some_and(|m| m.wild.is_some());
                if wild && !self.fight.unit(t).engaged() && self.fight.unit(t).alive() {
                    self.fight.aggro(t, unit);
                }
            }
        }
    }

    fn meditate(&mut self, who: PlayerId) {
        let p = self.players.get_mut(&who).unwrap();
        let was = self.fight.unit(p.unit).meditating();
        if self.fight.toggle_meditation(p.unit) {
            p.ride.interrupt();
        } else if !was {
            self.emit(Event::Refused { who, why: Refused::Meditation });
        }
    }

    /// Living foes in reach and sight, nearest in front first: the tab order.
    pub fn tab_order(&self, who: PlayerId) -> Vec<UnitId> {
        let Some(p) = self.players.get(&who) else {
            return vec![];
        };
        // Foes first (in front, then nearest), then wild animals not in a
        // fight: Tab looks for trouble before it looks for game.
        let mut v: Vec<(UnitId, bool, bool, f32)> = self
            .mobs
            .values()
            .filter(|m| self.fight.unit(m.unit).alive() && !m.returning)
            .filter_map(|m| {
                let d = self.fight.distance(p.unit, m.unit);
                (d <= TAB_RANGE_M && self.fight.sees(p.unit, m.unit) && !self.waits_unnoticed(who, m)).then(|| {
                    let rel = crate::bot::angle_diff(flat::yaw_to(p.feet, m.feet), p.yaw_deg).abs();
                    let foe = m.wild.is_none() || self.fight.unit(m.unit).engaged();
                    (m.unit, foe, rel <= 75.0, d)
                })
            })
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(a.3.total_cmp(&b.3)));
        v.into_iter().map(|x| x.0).collect()
    }

    /// A mob (or wild animal) left far behind drops out of the player's
    /// target. Allies stay selected at any distance (party frames pick them).
    fn forget_far_targets(&mut self) {
        let far: Vec<(PlayerId, UnitId)> = self
            .players
            .iter()
            .filter_map(|(who, p)| {
                let t = self.fight.unit(p.unit).target()?;
                let foe = self.fight.unit(t).side() != Side::Players;
                (foe && self.fight.distance(p.unit, t) > TARGET_DROP_M).then_some((*who, p.unit))
            })
            .collect();
        for (who, unit) in far {
            self.fight.clear_target(unit);
            self.emit(Event::Targeted { who, target: None });
        }
    }

    fn next_tab_target(&self, who: PlayerId) -> Option<UnitId> {
        let order = self.tab_order(who);
        let cur = self
            .players
            .get(&who)
            .and_then(|p| self.fight.unit(p.unit).target());
        match cur.and_then(|c| order.iter().position(|u| *u == c)) {
            Some(i) => order.get((i + 1) % order.len()).copied(),
            None => order.first().copied(),
        }
    }

    /// The panel and the authority ask exactly the same question. A guest
    /// sends only the order. The host resolves both owner and target.
    pub fn pet_attack_check(&self, who: PlayerId) -> Result<(), Refused> {
        let p = self.player(who).ok_or(Refused::UnknownPlayer)?;
        if p.dead_since.is_some() {
            return Err(Refused::Dead);
        }
        self.fight.pet_of(p.unit).ok_or(Refused::NoPet)?;
        let target = self.fight.unit(p.unit).target().ok_or(Refused::NoTarget)?;
        if !self.fight.pet_can_attack(p.unit) {
            return Err(Refused::NotAFoe);
        }
        if self.fight.distance(p.unit, target) > TAB_RANGE_M
            || self.fight.major_pets(p.unit).any(|pet| self.fight.distance(p.unit, pet) > TAB_RANGE_M)
        {
            return Err(Refused::OutOfRange);
        }
        if !self.fight.sees(p.unit, target) {
            return Err(Refused::CantSee);
        }
        Ok(())
    }

    fn order_pet(&mut self, who: PlayerId, command: solvane_rules::fight::PetCommand) -> Result<(), Refused> {
        if command == solvane_rules::fight::PetCommand::Attack {
            self.pet_attack_check(who)?;
        }
        let p = self.player(who).ok_or(Refused::UnknownPlayer)?;
        if p.dead_since.is_some() {
            return Err(Refused::Dead);
        }
        let owner = p.unit;
        if self.fight.pets_of(owner).next().is_none() {
            return Err(Refused::NoPet);
        }
        self.fight.command_pet(owner, command).then_some(()).ok_or(Refused::CantNow)
    }

    /// Puts `who` at `feet`, facing `yaw_deg`, at once (demos and shots).
    pub fn put_player(&mut self, who: PlayerId, feet: [f32; 3], yaw_deg: f32) {
        if let Some(p) = self.players.get_mut(&who) {
            self.fight.set_journey(p.unit, None);
            p.feet = feet;
            p.peak_y = feet[1];
            p.yaw_deg = yaw_deg;
            p.teleport = Some(feet);
            p.jump = Default::default();
            p.forced = None;
            self.fight.set_pos(p.unit, feet);
        }
    }

    pub(crate) fn update_deck_protection(&mut self) {
        let tick = self.tick_count();
        self.fight
            .moving_decks(self.hoist_runs.iter().flat_map(|run| run.bounds(tick)));
    }

    pub(crate) fn clear_threshold(&mut self, who: PlayerId, to: [f32; 3]) {
        if let Some(p) = self.player(who) {
            self.put_player(who, to, p.yaw_deg);
            self.emit(Event::PutAt { who, to });
        }
    }

    fn end_journey(&mut self, who: PlayerId) {
        if let Some(p) = self.players.get(&who) {
            self.fight.set_journey(p.unit, None);
        }
        if who == PlayerId(0) {
            for id in &self.companions {
                if let Some(p) = self.players.get(id) {
                    self.fight.set_journey(p.unit, None);
                }
            }
        }
    }

    /// The move Engine should carry out for `who` now. Takes a pending jump.
    pub fn move_order(&mut self, who: PlayerId) -> Option<MoveOrder> {
        let now = self.time_s();
        let speeds = self.speeds;
        let current = self.coast_current(who);
        let wind = self.wind_on(who);
        // A slip lets go of the wall (and keeps letting go should a hold
        // outlast the order).
        let let_go = self.grip_slips(who)
            || (self.players.get(&who)).is_some_and(|p| p.grip.slipping && p.climb.climbing);
        let p = self.players.get_mut(&who)?;
        if let Some(to) = p.teleport.take() {
            p.jump = Default::default();
            return Some(MoveOrder {
                velocity: [0.0; 3],
                yaw_deg: p.yaw_deg,
                jump: None,
                ride: None,
                teleport: Some(to),
                let_go,
            });
        }
        if p.dead_since.is_some()
            || p.ride.changing()
            || self.fight.status_remaining(p.unit, "thrown").is_some()
        {
            p.jump = Default::default();
            return Some(MoveOrder {
                velocity: [0.0; 3],
                yaw_deg: p.yaw_deg,
                jump: None,
                ride: None,
                teleport: None,
                let_go,
            });
        }
        if let Some(velocity) = self.fight.fear_velocity(p.unit) {
            p.jump = Default::default();
            p.forced = None;
            return Some(MoveOrder {
                velocity,
                yaw_deg: p.yaw_deg,
                jump: None,
                ride: None,
                teleport: None,
                let_go,
            });
        }
        if let Some(to) = p.forced {
            p.jump = Default::default();
            let d = flat::dist(p.feet, to);
            if d > FORCED_ARRIVAL_M {
                let v = [
                    (to[0] - p.feet[0]) / d * FORCED_MPS,
                    0.0,
                    (to[2] - p.feet[2]) / d * FORCED_MPS,
                ];
                return Some(MoveOrder {
                    velocity: v,
                    yaw_deg: p.yaw_deg,
                    jump: None,
                    ride: None,
                    teleport: None,
                    let_go,
                });
            }
            p.forced = None;
        }
        let forward = if p.auto_run && p.forward == 0.0 {
            1.0
        } else {
            p.forward
        };
        let (fx, fz) = (p.yaw_deg.to_radians().sin(), p.yaw_deg.to_radians().cos());
        // Right of the facing, as Engine's follow camera sees it (facing +Z,
        // right is -X: Y up, right-handed).
        let (rx, rz) = (-fz, fx);
        let swimming = p.swim.swimming;
        let [ahead, right, aimed] = if swimming { p.swim.way(forward, p.right) } else { [forward, p.right, 0.0] };
        let mut v = [fx * ahead + rx * right, 0.0, fz * ahead + rz * right];
        let len = (v[0] * v[0] + v[2] * v[2]).sqrt();
        if len > 1.0 {
            v = [v[0] / len, 0.0, v[2] / len];
        }
        // Backing up is slower than running forward; slows and haste count.
        let boots = p.footwear_motion(self.rules);
        let run = speeds.run_mps * riding::multiplier(self.rules, &self.fight, p) * boots.run_multiplier;
        let run = if swimming {
            run * swim::swim_share(self.rules, &p.kit.race)
        } else {
            run
        };
        let climbing = p.climb.climbing;
        let run = if climbing {
            run * self.rules.world.movement.climb_mult
        } else {
            run
        };
        let pace = if p.climb.mantling {
            0.0
        } else if climbing {
            run
        } else if p.walk && !swimming {
            speeds.walk_mps
        } else if p.walk {
            run * 0.5
        } else if forward < 0.0 {
            run * 0.6
        } else {
            run
        };
        // Afloat: the way they look and swim, and rise or dive as held, a
        // little slower than swimming on.
        let up = if swimming {
            let moving = forward != 0.0 || p.right != 0.0;
            let up = p.swim.climb_mps(aimed * pace, p.swim.up * run * 0.8, run, moving);
            p.kit.quests.swim_vertical(up, p.sheltered)
        } else {
            0.0
        };
        let jump = p.take_jump(&self.fight, speeds.jump_mps, boots.jump_multiplier);
        // Slipped: no moving until down, so the hands find no new hold.
        let pace = if p.grip.slipping { 0.0 } else { pace };
        let order = MoveOrder {
            velocity: [v[0] * pace + current + wind[0], up, v[2] * pace + wind[1]],
            yaw_deg: p.yaw_deg,
            jump: None,
            ride: None,
            teleport: None,
            let_go,
        };
        if let Some(ceiling) = self.fight.passages().ceiling(p.feet) {
            let open = self.fight.passages().can_rise(p.feet, now);
            let ride = crate::transit::Ride {
                ceiling,
                pulse: open && jump.is_some(),
                held: open && p.swim.up > 0.,
            };
            return Some(MoveOrder {
                ride: Some(ride),
                let_go: p.climb.climbing,
                ..order
            });
        }
        if jump.is_some() {
            self.emit(Event::Jumped { who });
        }
        Some(MoveOrder { jump, ..order })
    }

    /// Engine's report of where a player went. Landings, falls and arrivals
    /// at named places come out of here.
    pub fn report_motion(&mut self, who: PlayerId, m: Motion) {
        if !self.hoist_runs.is_empty() && !self.is_mirror() {
            if let Some(p) = self.player(who) {
                if let Some(to) = crate::dungeon::hoist::clock::rejected(self, p.feet, m.feet) {
                    self.clear_threshold(who, to);
                    return;
                }
            }
        }
        if !self.is_mirror() && self.embassy_step(who, &m) {
            return;
        }
        if let Some(p) = self.player(who) {
            let unit = p.unit;
            let from = p.feet;
            if let Some(at) = self.fight.journey_landing(unit) {
                // Older clients may never acknowledge the reveal. A series
                // of short steps must still leave the protected landing.
                if flat::dist(at, m.feet) > 0.75 {
                    self.end_journey(who);
                }
            } else if !self.is_mirror()
                && flat::dist(from, m.feet) > 2.
                && self
                    .doorways()
                    .iter()
                    .any(|d| d.spell_step(from, m.feet).is_some())
            {
                self.fight.set_journey(unit, Some(m.feet));
            }
        }
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if m.swimming || m.climb.holding() {
            p.ride.interrupt();
        }
        let was_grounded = p.grounded;
        p.jump.report(p.feet, was_grounded, &m);
        let (swimming, under) = (m.swimming, m.under);
        self.water_report(who, swimming, under);
        self.grip_report(who, &m);
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        // On a wall: facing it, and no fall counted for the height climbed.
        p.climb = m.climb;
        if m.climb.holding() {
            p.yaw_deg = m.climb.wall_yaw_deg;
            p.peak_y = m.feet[1];
        }
        // Afloat: the water broke the fall, and a swim is no fall. On walls
        // that pull everybody to themselves nobody falls far.
        if m.swimming || self.fight.foot_of_the_walls(m.feet).is_some() {
            p.peak_y = m.feet[1];
        }
        // A charge can cross its destination between reports. Checking only
        // the new feet makes the next order reverse and cross it again.
        // This last step still belongs to the charge for cast interruption.
        let forced = p.forced.is_some();
        if let Some(to) = p.forced {
            let xz = |[x, _, z]: [f32; 3]| [x, z];
            if flat::to_line(xz(to), xz(p.feet), xz(m.feet)).0 <= FORCED_ARRIVAL_M {
                p.forced = None;
            }
        }
        if self.mirror {
            // A guest moves its own character; the host decides what that
            // means (casts broken, places reached).
            p.feet = m.feet;
            p.grounded = m.grounded;
            p.speed_mps = m.horizontal_speed();
            if !m.grounded {
                p.peak_y = if was_grounded {
                    m.feet[1]
                } else {
                    p.peak_y.max(m.feet[1])
                };
            }
            let (unit, peak) = (p.unit, p.peak_y);
            self.fight.set_pos(unit, m.feet);
            if m.grounded && !was_grounded {
                let fall_m = (peak - m.feet[1]).max(0.0);
                self.emit(Event::Landed { who, fall_m });
            }
            return;
        }
        // A jump in place (through a portal, a revive): no fall from the old height.
        if flat::dist(p.feet, m.feet) > TELEPORT_M || self.fight.passages().covers(m.feet) {
            p.peak_y = m.feet[1];
        }
        p.feet = m.feet;
        p.grounded = m.grounded;
        p.speed_mps = m.horizontal_speed();
        if !m.grounded {
            p.peak_y = if was_grounded {
                m.feet[1]
            } else {
                p.peak_y.max(m.feet[1])
            };
        }
        let unit = p.unit;
        let moving_on_purpose = !forced && p.speed_mps > 0.8;
        self.fight.set_pos(unit, m.feet);
        if m.grounded && !was_grounded {
            let fall_m = (self.players[&who].peak_y - m.feet[1]).max(0.0);
            self.emit(Event::Landed { who, fall_m });
            self.fall_hurts(who, fall_m);
        }
        // Moving breaks a cast that needs standing still.
        let breaks = self
            .fight
            .unit(unit)
            .cast_bar(self.fight.time())
            .is_some_and(|(ab, ..)| !ab.cast_while_moving);
        if moving_on_purpose && breaks {
            self.fight.moved_during_cast(unit);
            self.drain_fight();
        }
        self.update_site(who);
    }

    /// Engine's report of where a mob is. `held`: something solid in its
    /// way (a trunk, a rock, a fence) kept its body from the step it was told.
    pub fn report_mob(&mut self, unit: UnitId, feet: [f32; 3], held: bool) {
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.feet = feet;
            m.snag.felt(held);
            // The body follows the fight's place; it only leads where it
            // walks round a wall the fight would go through. Writing the
            // body's x and z back every frame wiped the fight's step at each
            // tick, so a chasing mob ran one frame in three (Arnd, 0.077).
            if !m.gone() && m.dead_since.is_none() {
                let u = self.fight.unit(unit);
                let p = u.pos();
                // Out of combat the body leads a patrol, camp life, a march
                // to the front and the walk home. Otherwise, when the leash
                // releases, an idle guard walks back to its last fight position.
                let own_way = m.returning
                    || m.wing.is_some()
                    || (!u.engaged()
                        && !u.charmed()
                        && (m.life.is_some()
                            || self.camps.get(m.camp).is_some_and(|c| c.front.is_some())
                            || self.patrols.contains_key(&m.camp)
                            || self.roaming(unit)
                            || self.at_a_meal(unit)));
                // Held back until the fight's place is well ahead (the far
                // side of a fence): the body leads, so nothing fights
                // through what it cannot walk through.
                let behind = held && flat::dist(p, feet) > HELD_LEAD_M;
                if !self.routes.active(unit) && !own_way && !behind {
                    // Keep the fight's lead, on the ground the body stands on.
                    self.fight.set_pos(unit, [p[0], feet[1], p[2]]);
                } else {
                    self.fight.set_pos(unit, feet);
                }
            }
        }
    }

    /// After [`Self::report_mob`] said `held`: does the host want a map of
    /// the land's solids round that mob ([`crate::nav::WalkMap::land`]), so
    /// it routes round the hedgerow, wall or rocks it bumped into instead of
    /// pressing against them? Out on the land only, and once per stretch.
    pub fn wants_land_map(&self, unit: UnitId, feet: [f32; 3]) -> bool {
        self.mobs.get(&unit).is_some_and(|m| !m.underground) && self.wants_land_map_at(feet)
    }

    /// [`Self::wants_land_map`] for any walker held at `feet` out on the land
    /// (a companion's own copy of the world asks this for its body).
    pub fn wants_land_map_at(&self, feet: [f32; 3]) -> bool {
        self.routes.needs_land(feet, self.time_s())
    }

    /// A map of the land's solids for mobs to route on (see [`Self::wants_land_map`]).
    pub fn add_land_map(&mut self, map: std::sync::Arc<crate::nav::WalkMap>) {
        self.routes.add_land(map, self.time_s());
    }

    /// What Engine should do with a mob now (`dt`: this frame's seconds).
    pub fn mob_order(&mut self, unit: UnitId, dt: f32) -> Option<MobOrder> {
        let order = self.free_order(unit, dt)?;
        Some(self.stopped_by_gate(unit, order, dt))
    }

    /// [`Self::mob_order`] as if every door stood open.
    fn free_order(&mut self, unit: UnitId, dt: f32) -> Option<MobOrder> {
        let respawned = if let Some(i) = self.respawned.iter().position(|u| *u == unit) {
            self.respawned.swap_remove(i);
            true
        } else {
            false
        };
        if respawned {
            let m = self.mobs.get(&unit)?;
            self.routes.clear(unit);
            return Some(MobOrder {
                velocity: [0.0; 3],
                yaw_deg: m.home_yaw,
                teleport: Some(m.home),
                act: LifeAct::Idle,
                slip: None,
            });
        }
        if self.hunt.lane.is_some() {
            if let Some(order) = self.rush_order(unit, dt) {
                return Some(order);
            }
        }
        if let Some(order) = self.overflight_order(unit, dt).or_else(|| self.flight_order(unit, dt)) {
            return Some(order);
        }
        if let Some(order) = self.hang_order(unit).or_else(|| self.pit_order(unit)) {
            return Some(order);
        }
        let m = self.mobs.get(&unit)?;
        let u = self.fight.unit(unit);
        // The game moves wild animals, except one that stood its ground
        // and is in a fight (or walking back from one).
        match m.wild {
            Some(WildWay::Flee) => return None,
            Some(WildWay::Defend) if !u.engaged() && !m.returning => return None,
            _ => {}
        }
        let u = self.fight.unit(unit);
        if !u.alive() {
            return Some(MobOrder {
                velocity: [0.0; 3],
                yaw_deg: m.yaw_deg,
                teleport: None,
                act: LifeAct::Idle,
                slip: None,
            });
        }
        let speed = self.fight.speed(unit).max(0.5);
        // A charmed mob goes where the fight puts it (beside its charmer).
        let stroll = if u.engaged() || u.charmed() {
            None
        } else {
            (self.meal_walk(m))
                .or_else(|| self.clash_walk(m))
                .or_else(|| self.life_walk(m))
                .or_else(|| self.patrol_walk(m, speed))
                .or_else(|| self.roam_walk(m))
                .or_else(|| self.front_walk(m))
        };
        let (want, pace) = if m.returning {
            (m.home, speed)
        } else if let Some(to) = stroll {
            // Camp life: on its way to another spot, at its walk; a
            // patrol: at its place in the file.
            to
        } else {
            let p = u.pos();
            let behind = flat::dist(p, m.feet);
            let pace = if (m.flung || behind > LOST_M) && behind > speed * 0.25 + 0.5 {
                FORCED_MPS
            } else if behind > speed * 0.25 + 0.5 {
                speed * CATCH_UP
            } else {
                speed
            };
            (p, pace)
        };
        // Bodies don't overlap: it stops short of whoever it fights, and
        // steps aside for the bodies beside it.
        let (want, place) = self.elbow_room(m, want);
        let aside = m.aside.toward(place, want, dt);
        let want = aside.from(want);
        // Around walls: when the straight way is blocked, follow a path to
        // where it is going (the target when chasing).
        let running = self.crews.runs_home(unit);
        let goal = match u.target() {
            _ if running => want,
            Some(t) if u.engaged() && !m.returning && self.fight.can_follow(unit) => {
                self.fight.unit(t).pos()
            }
            _ if u.charmed() => self.charmer_side(unit).unwrap_or(want),
            _ => want,
        };
        let (want, slip) = self.way(unit, want, goal);
        let (m, u) = (self.mobs.get(&unit)?, self.fight.unit(unit));
        let want = self.round_pits(m, want);
        let d = flat::dist(m.feet, want);
        let face = |m: &Mob| match u.target() {
            _ if (running || self.routes.active(unit)) && d > 0.1 => flat::yaw_to(m.feet, want),
            Some(t) if u.engaged() => flat::yaw_to(m.feet, self.fight.unit(t).pos()),
            _ if d > 0.2 => flat::yaw_to(m.feet, want),
            _ if !u.engaged() && !m.returning && !u.charmed() => self.meal_yaw(m).or_else(|| self.clash_yaw(m)).or_else(|| self.bird_yaw(m)).unwrap_or(m.home_yaw),
            _ => m.yaw_deg,
        };
        let yaw = face(m);
        let v = if d > THERE_M {
            // A body gathers speed over a few frames, unless it is thrown.
            let gathers = if m.flung { pace } else { m.speed_mps + SETS_OFF_MPS2 * dt };
            // The fight steps at its ticks: a body that is there before the next one
            // would stop for a frame, so it takes a whole tick over what is left.
            let left_s = if m.flung { dt.max(1e-3) } else { dt.max(1.0 / TICK_HZ) };
            let s = pace.min((d - THERE_M) / left_s).min(gathers);
            [
                (want[0] - m.feet[0]) / d * s,
                0.0,
                (want[2] - m.feet[2]) / d * s,
            ]
        } else {
            [0.0; 3]
        };
        if let Some(m) = self.mobs.get_mut(&unit) {
            let turn = crate::bot::angle_diff(yaw, m.yaw_deg);
            m.yaw_deg += turn.clamp(-540.0 * dt, 540.0 * dt);
            m.speed_mps = v[0].hypot(v[2]);
            m.aside = aside;
            m.flung &= d > speed * 0.25 + 0.5;
            return Some(MobOrder {
                velocity: v,
                yaw_deg: m.yaw_deg,
                teleport: None,
                act: m.act,
                slip,
            });
        }
        None
    }

    /// One rules step: who notices whom, the fight, who gives up, deaths
    /// and respawns.
    pub fn tick(&mut self) {
        if self.mirror {
            return;
        }
        self.tick += 1;
        crate::dungeon::hoist::clock::update(self);
        self.sync_doors(&[]);
        let now = self.time_s();
        self.holders_tick();
        self.beat_tick();
        self.sleep_tick();
        self.front_tick(now);
        self.side_tick(now);
        self.notice();
        self.feud_notice();
        self.watch_notice();
        self.forget_warnings();
        self.hunt_tick();
        self.flight_tick();
        self.overflight_tick();
        self.hang_tick(now);
        self.dark_hour_tick(now);
        self.high_water_tick(now);
        let pets = self.pet_feet();
        self.look_ways();
        self.fight.step();
        self.keep_behind_gates();
        self.door_users_tick();
        self.secrets_tick();
        self.traps_tick(now);
        self.room_tick();
        self.pets_chase(pets);
        self.riding_tick();
        self.follow_pets(None);
        self.breath_tick(1.0 / TICK_HZ);
        self.lava_tick(1.0 / TICK_HZ);
        self.hazard_tick(now, 1.0 / TICK_HZ);
        self.sluice_tick();
        self.cupboard_tick();
        // A newly freed pet may be far from home. Count its engagement
        // (and this tick's hits) before deciding who has been idle too long.
        self.drain_fight();
        self.leash(now);
        self.fight.calm();
        self.drain_fight();
        self.put_off_returns(now);
        self.corpses_and_respawns(now);
        self.expire_drops(now);
        self.life_tick(now);
        self.patrol_tick(now);
        self.captive_tick();
        self.alarm_tick(now);
        self.crew_tick(now);
        self.nest_tick(now);
        self.censer_tick(now);
        self.roam_tick(now);
        self.prey_tick(now);
        self.bird_tick(now);
        self.portal_tick(now);
        self.augment_tick(now);
        self.hiding_tick();
        self.illusion_tick();
        self.exchange_watch();
        self.quest_places_reached();
        self.forget_far_targets();
    }

    /// Mobs notice players within their aggro radius (ai.json), and pull
    /// their camp and kin along.
    fn notice(&mut self) {
        let players: Vec<(PlayerId, UnitId, perception::Quarry)> = self
            .players
            .iter()
            .filter(|(_, p)| p.dead_since.is_none())
            // A player with Aggro Off (GM) walks past unnoticed, and so
            // does a hidden one, below (Hide, Invisibility: host_spells.rs).
            .filter(|(_, p)| !self.fight.unnoticed(p.unit))
            .filter_map(|(w, p)| Some((*w, p.unit, self.quarry(*w)?)))
            .collect();
        let mut pulls = vec![];
        // Who might notice whom, then the faction's word on it (which may
        // warn, and so needs the host).
        let mut sighted = vec![];
        // On a shore the sea has left, its bottom dwellers see whoever walks there.
        let ebb = self.ebb();
        for &unit in self.mobs.awake() {
            let m = &self.mobs[&unit];
            let u = self.fight.unit(m.unit);
            if !u.alive()
                || u.engaged()
                || m.returning
                || m.gone()
                || m.wild.is_some()
                || m.wing.is_some()
                || u.charmed()
                || m.lifeless()
            {
                continue;
            }
            for (who, pu, quarry) in &players {
                let hidden_by_water = m.seabed && !self.players[who].swim.under && ebb.by([m.home[0], m.home[2]]) < 1.0;
                if hidden_by_water || self.hidden_from(*pu, m.unit) {
                    continue;
                }
                let r = self.notice_radius(m, quarry);
                if r > 0.0
                    && self.fight.distance(m.unit, *pu) <= r
                    && self.fight.sees(m.unit, *pu)
                    && !self.gate_between(m.feet, self.players[who].feet)
                {
                    sighted.push((m.unit, m.faction.clone(), *who, *pu, r));
                }
            }
        }
        let mut turned = std::collections::BTreeSet::new();
        for (mob, faction, who, pu, r) in sighted {
            if self.leaves_to_others(&self.mobs[&mob], pu, turned.len()) {
                continue;
            }
            // Its faction decides by the player's standing.
            if !turned.contains(&mob) && self.turns_on(mob, faction.as_deref(), who, pu, r) {
                turned.insert(mob);
                pulls.push((mob, pu));
            }
        }
        self.pull_along(pulls);
    }

    /// Mobs far from home that took no damage for a while give up (ai.json leash).
    fn leash(&mut self, now: f32) {
        let l = &self.rules.ai.leash;
        let (mut give_up, mut lost) = (vec![], vec![]);
        let shut_off = self.shut_off(now);
        self.mobs.each_awake(|m| {
            let u = self.fight.unit(m.unit);
            if m.returning && u.alive() {
                let arrived = if self.camps.get(m.camp).is_some_and(|c| c.watch.is_some()) {
                    factions::WATCH_AT_POST_M
                } else {
                    1.0
                };
                let off = if m.over_home() { flat::dist(m.feet, m.home) } else { interaction_distance(m.feet, m.home) };
                if off < arrived {
                    m.returning = false;
                } else if m.snag.lost(now) {
                    lost.push(m.unit);
                }
            }
            // A training dummy stays in the encounter until practice ends.
            if !u.alive() || !u.engaged() || m.returning || u.charmed() || m.lifeless() || self.crews.runs_home(m.unit) || self.prey.hunts(m.unit) {
                return;
            }
            let distance = flat::dist(m.feet, m.home);
            let calm = now - m.hurt_at > l.no_damage_for;
            let too_far = if m.seabed { distance > l.seabed } else { l.lets_go(u.sheet().pace.as_ref(), m.chase(now)) };
            // (A guard done with a rat chased nobody the players know.)
            let chased = u.target().is_some_and(|t| self.fight.unit(t).side() == Side::Players);
            let trapped = shut_off.contains(&m.unit) || u.target().is_some_and(|t| {
                self.routes.stranded(m.unit, self.fight.unit(t).pos())
                    && !self.fight.sees(m.unit, t)
            });
            if trapped && self.fight.lose_unreachable_target(m.unit, calm) {
                self.routes.clear(m.unit);
            }
            let room = self.fight.passages();
            let left_room = room.separates(m.home, m.feet)
                || self.fight.unit(m.unit).target().is_some_and(|t| room.separates(m.home, self.fight.unit(t).pos()));
            if apprentice::past_cellar(m) || left_room || too_far || !self.fight.has_opponent(m.unit) {
                give_up.push((m.unit, chased));
            }
        });
        for unit in lost {
            self.stand_at_home(unit);
        }
        for (unit, chased) in give_up {
            self.routes.clear(unit);
            self.fight.reset(unit);
            if let Some(m) = self.mobs.get_mut(&unit) {
                m.returning = true;
            }
            if chased {
                self.emit(Event::MobLeashed { unit });
            }
        }
    }

    fn corpses_and_respawns(&mut self, now: f32) {
        let r = &self.rules.ai.respawn;
        let mut back = vec![];
        let mut faded = vec![];
        let mut lazy_faded = vec![];
        let mut gone_now = vec![];
        let mut pocketed = vec![];
        let bitten = self.slain_mimics();
        let mut unfound = self.unfound_bodies(now);
        unfound.extend(self.carcasses());
        unfound.extend(self.road_bodies());
        for m in self.mobs.values_mut() {
            // A fallen training dummy lies until the bench sets it up again.
            if m.training() {
                continue;
            }
            if let Some(t) = m.dead_since {
                let fade = self.corpses.get(&m.unit).map_or(CORPSE_S, |piles| items::lies_s(piles));
                let fades = !m.gone() && now - t >= fade && !unfound.contains(&m.unit);
                if fades {
                    pocketed.extend(self.corpses.remove(&m.unit).and_then(|piles| items::key_on(&piles)));
                    gone_now.push(m.unit);
                    let base = m.respawn_wait(r, self.camps.get(m.camp));
                    // Wild animals never come back where they fell: the
                    // game deals new herds, and this unit waits to be reused.
                    m.respawn_at = if m.wild.is_some() {
                        f32::INFINITY
                    } else {
                        (self.camps.get(m.camp).and_then(|c| c.front.as_ref()))
                            .and_then(|p| front::wave(&self.fronts, &self.front_states, p, m.variant, now))
                            .unwrap_or(t + base)
                    };
                    if self.named.contains_key(&m.unit) {
                        faded.push((m.unit, t));
                    } else if self.camp_specs.contains_key(&m.camp) {
                        lazy_faded.push((m.unit, t));
                    }
                }
                let post = self.camps.get(m.camp).and_then(|c| c.front.as_ref());
                let held = bitten.contains(&m.camp) || post.is_some_and(|p| front::held_back(&self.front_states, p, m.variant, now));
                if (fades || m.gone()) && now >= m.respawn_at && !held {
                    back.push(m.unit);
                }
            }
        }
        for (who, key) in pocketed {
            self.key_taken(who, key);
        }
        for unit in gone_now {
            // The guests hear of a unit that is gone once more, not again.
            self.fight.clear_target(unit);
            self.fight.bury(unit);
            self.mobs.set_gone(unit, true);
            self.emit(Event::MobGone { unit });
        }
        for (unit, died) in faded {
            self.named_gone(unit, died);
        }
        for (unit, died) in lazy_faded {
            if !self.lazy_named_faded(unit, died) {
                let camp = self.mobs[&unit].camp;
                if self.camp_asleep(camp) {
                    self.dematerialize_unit(camp, unit, true);
                }
            }
        }
        back.retain(|u| self.mobs.contains_key(u));
        let back: Vec<UnitId> = back.into_iter().map(|u| self.named_turn(u)).collect();
        for unit in back {
            if self.lazy_placeholder_turn(unit) {
                continue;
            }
            // Whatever it was, it may come back as a veteran (or not).
            self.veteran_turn(unit);
            self.take_up_arms(unit);
            let camp = self.mobs[&unit].camp;
            // One whose camp sleeps comes back when the camp wakes.
            if self.camp_asleep(camp) {
                if self.is_lazy_camp(camp) {
                    self.dematerialize_unit(camp, unit, false);
                } else {
                    self.doze(unit, now);
                }
                continue;
            }
            self.fight.revive(unit, 1.0);
            self.stand_at_home(unit);
            self.emit(Event::MobSpawned { unit });
        }
        self.tick_dead_timers(now);
        if !self.mirror {
            self.death_tick(now);
        }
    }

    /// The fight's events into the host's stream, and what they change here.
    fn drain_fight(&mut self) {
        let now = self.time_s();
        let (mut died, mut fell, mut broken) = (vec![], vec![], vec![]);
        for e in self.fight.take_events() {
            self.riding_event(&e);
            match &e {
                FightEvent::Engaged { unit: target } | FightEvent::Hit { target, .. } => {
                    if let Some(m) = self.mobs.get_mut(target) {
                        m.hurt_at = now;
                        if matches!(e, FightEvent::Engaged { .. }) {
                            m.fight_from = m.feet;
                        }
                    }
                    if let FightEvent::Hit { user, .. } = e {
                        self.front_blow(user, *target);
                    }
                }
                FightEvent::Died { unit, killer } => {
                    if let Some(m) = self.mobs.get_mut(unit) {
                        m.dead_since = Some(now);
                        // A training dummy's fall pays nothing, nor does a nest's.
                        if !m.lifeless() {
                            died.push((*unit, *killer));
                        } else if m.source {
                            broken.push((*unit, *killer));
                        }
                    }
                    if let Some((who, p)) = self.players.iter_mut().find(|(_, p)| p.unit == *unit) {
                        p.ride.interrupt();
                        p.dead_since = Some(now);
                        p.forced = None;
                        fell.push(*who);
                    }
                    // Whoever had it targeted stops swinging at a corpse.
                    for p in self.players.values() {
                        if self.fight.unit(p.unit).target() == Some(*unit) {
                            self.fight.set_auto_attack(p.unit, false);
                        }
                    }
                }
                FightEvent::Moved { unit, .. } => {
                    let to = self.fight.unit(*unit).pos();
                    if let Some(p) = self.players.values_mut().find(|p| p.unit == *unit) {
                        p.forced = Some(to);
                    } else if let Some(m) = self.mobs.get_mut(unit) {
                        m.flung = true;
                    }
                }
                _ => {}
            }
            self.trade_event(&e);
            self.break_hiding(&e);
            self.emit(Event::Fight(e.clone()));
            self.portal_fight_event(&e);
            self.raise_fight_event(&e);
            self.world_spell_event(&e);
        }
        for (unit, killer) in died {
            self.reward_kill(unit, killer);
            self.blood_spilt(unit, killer);
        }
        for (unit, killer) in broken {
            self.censer_falls(unit, killer);
            self.rite_spilt(unit, killer);
        }
        for who in fell {
            // Remove them before death_tick can release an entire wiped party.
            if self.companions.contains(&who) {
                self.fallen_companions
                    .push((who, self.players[&who].name.clone()));
                self.leave(who);
                continue;
            }
            self.death_wear(who);
            self.death_debt(who);
            self.bury(who);
        }
    }

    fn update_site(&mut self, who: PlayerId) {
        let Some(p) = self.players.get(&who) else {
            return;
        };
        let (x, z) = (p.feet[0], p.feet[2]);
        // A new region of the map: its banner (a guest takes the host's word).
        let region = self.region_at(x, z);
        let moved_m = flat::dist([x, z], p.region_from);
        if !self.mirror && region != p.region && moved_m > REGION_HOLD_M {
            if let Some(p) = self.players.get_mut(&who) {
                p.region = region.clone();
                p.region_from = [x, z];
            }
            self.emit(Event::EnteredRegion { who, region });
        }
        let Some(p) = self.players.get(&who) else {
            return;
        };
        let here = if let Some(town) = self.routes.raised_town(p.feet) {
            Some((town.to_owned(), SiteKind::Town))
        } else {
            // The nearest site the player stands in, by share of its radius.
            self.sites.iter()
                .map(|s| (s, s.distance(x, z) / s.radius_m.max(1.0)))
                .filter(|(_, r)| *r <= 1.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(s, _)| (s.name.clone(), s.kind))
        };
        let before = p.site.clone();
        if before.as_deref() == here.as_ref().map(|h| h.0.as_str()) {
            return;
        }
        if let Some(site) = before {
            self.emit(Event::Left { who, site });
        }
        if let Some((site, kind)) = here.clone() {
            self.emit(Event::Arrived {
                who,
                site: site.clone(),
                kind,
            });
            self.discover(who, &site, kind);
        }
        if let Some(p) = self.players.get_mut(&who) {
            p.site = here.map(|h| h.0);
        }
    }

    fn emit(&mut self, event: Event) {
        let s = Stamped {
            tick: self.tick,
            event,
        };
        self.journal.push(s);
    }

    /// Events since the last call: the one stream that drives animation,
    /// sound, the log and the HUD.
    pub fn take_events(&mut self) -> Vec<Stamped> {
        self.journal.take()
    }

    /// Keep every event for co-op guests too (a hosting host), until
    /// [`Host::take_net_events`].
    pub fn enable_net_events(&mut self) {
        self.journal.keep_for_guests(true);
    }

    /// Once the last local relay closes, release queued guest events.
    pub fn stop_publishing(&mut self) {
        self.journal.keep_for_guests(false);
    }

    /// The events since the last call, for the guests' next tick.
    pub fn take_net_events(&mut self) -> Vec<Stamped> {
        self.journal.take_for_guests()
    }

    /// The last events (kept after `take_events`), newest last.
    pub fn recent_events(&self) -> &[Stamped] {
        self.journal.recent()
    }

    /// A vanished summon and a dead one both lose their roster entry. Only
    /// the host's death event warrants a death clip, also on a guest.
    pub(crate) fn recent_deaths(&self) -> impl Iterator<Item = (u64, UnitId)> + '_ {
        self.recent_events().iter().rev().filter_map(|s| match &s.event {
            Event::Fight(FightEvent::Died { unit, .. }) => Some((s.tick, *unit)),
            _ => None,
        })
    }

    /// Keep every intent from now on, for a replay. It grows with every step
    /// of every player: for tests and short runs only.
    pub fn keep_log(&mut self) {
        self.log.get_or_insert_default();
    }

    /// Every intent since [`Host::keep_log`]; `None` when it was never called.
    pub fn log(&self) -> Option<&[Logged]> {
        self.log.as_deref()
    }

    /// How many intents were taken so far.
    pub fn intents_taken(&self) -> u64 {
        self.intents
    }

    /// The seed the fight rolls with.
    pub fn seed(&self) -> u64 {
        self.seed
    }
}

fn clean(v: f32) -> f32 {
    within(v, 1.0)
}

/// A number from a player: within `most` either way, 0 if it is none.
fn within(v: f32, most: f32) -> f32 {
    if v.is_finite() {
        v.clamp(-most, most)
    } else {
        0.0
    }
}

/// Flat ground for tests: 3D distance, everyone sees everyone.
#[derive(Clone, Copy, Debug, Default)]
pub struct OpenGround;

impl Space for OpenGround {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }
}


impl Mob {
    /// The same clock applies before and after the corpse fades and across saves.
    /// For a named pair, ask the placeholder, the one whose turn comes next.
    fn respawn_wait(&self, r: &solvane_rules::world_rules::Respawn, camp: Option<&Camp>) -> f32 {
        if let Some(p) = camp.and_then(|c| c.front.as_ref()).filter(|p| self.variant < p.lanes.len()) {
            CORPSE_S + p.wave_s
        } else if camp.is_some_and(|c| c.crosses) {
            great::DEAD_S
        } else if self.boss {
            r.boss
        } else if self.underground {
            r.dungeon.get(&self.rank).copied().unwrap_or(1080.0)
        } else if camp.is_some_and(|c| c.starter) {
            r.starter
        } else {
            r.outdoor.get(&self.rank).copied().unwrap_or(360.0)
        }
    }
}

#[cfg(test)]
#[path = "host_motion_tests.rs"]
mod motion_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Cheat;
    
    

    use solvane_rules::test_rules as rules;

    // These movement tests start with a successful charm. Keep the actual
    // cast, immunity and release path, but remove the initial resist roll.
    pub(super) fn charm_host() -> Host {
        static FIXTURE: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
        let rules = FIXTURE.get_or_init(|| {
            let mut r = rules().clone();
            r.combat.land_min = 1.;
            r.combat.land_max = 1.;
            r
        });
        Host::new(rules, OpenGround, "Downs", vec![])
    }

    fn host() -> Host {
        let sites = vec![Site {
            name: "Barrow".into(),
            kind: SiteKind::Poi,
            at: [10.0, 0.0],
            radius_m: 5.0,
            points: vec![[10.0, 0.0]],
        }];
        Host::new(rules(), OpenGround, "Downs", sites)
    }

    #[test]
    fn a_kick_ends_when_one_motion_step_crosses_its_destination() {
        let mut h = host();
        let who = h.join("Rill", [0.; 3], 0.);
        // At 20 Hz the last 1.2 m step skips the whole 0.3 m landing radius.
        h.players.get_mut(&who).unwrap().forced = Some([10., 0., 0.]);
        for _ in 0..9 {
            let start = h.player(who).unwrap().feet;
            let order = h.move_order(who).unwrap();
            assert!(order.velocity[0] > 0.);
            let feet = [start[0] + order.velocity[0] / TICK_HZ, 0., 0.];
            h.report_motion(who, Motion {
                feet, velocity: order.velocity, grounded: true, ..Default::default()
            });
        }
        assert_eq!(h.move_order(who).unwrap().velocity, [0.; 3]);
    }

    #[test]
    fn meditation_toggles_only_the_senders_unit_and_reports_a_refusal() {
        let mut h = host();
        let other = h.join("Observer", [0.; 3], 0.);
        let who = h
            .join_as("Ava", Kit::new("wizard", "human", 2), [2., 0., 0.], 0.)
            .unwrap();
        let bytes = serde_json::to_vec(&Intent::Meditate).unwrap();
        h.apply_intent(who, serde_json::from_slice(&bytes).unwrap());
        assert_eq!(crate::view::combat(&h, who).unwrap().meditation, Some(true));
        assert_eq!(crate::view::combat(&h, other).unwrap().meditation, Some(false));
        h.take_events();
        h.apply_intent(other, Intent::Meditate);
        assert_eq!(crate::view::combat(&h, other).unwrap().meditation, Some(true));
        h.apply_intent(who, Intent::Meditate);
        assert_eq!(
            crate::view::combat(&h, who).unwrap().meditation,
            Some(false)
        );
        assert!(h.take_events().is_empty());
        h.fight.engage();
        h.apply_intent(other, Intent::Meditate);
        assert!(h.take_events().iter().any(|e| matches!(
            e.event, Event::Refused { who: id, why: Refused::Meditation } if id == other
        )));
    }

    #[test]
    fn a_friends_spell_and_song_reach_a_companion_whose_own_copy_runs_faster() {
        let mut h = host();
        let me = h.join_as("Ava", Kit::new("druid", "elf", 20), [0.; 3], 0.).unwrap();
        let bard = h.join_as("Cael", Kit::new("bard", "human", 20), [-4., 0., 0.], 0.).unwrap();
        let mate = h.join_as("Bram", Kit::new("warrior", "human", 20), [6., 0., 0.], 0.).unwrap();
        h.mark_companion(mate);
        let unit = h.players[&mate].unit;
        let speed = |h: &Host| riding::multiplier(h.rules, &h.fight, &h.players[&mate]);
        let walk = speed(&h);
        h.apply_intent(me, Intent::Target(Some(unit as u32)));
        h.apply_intent(me, Intent::UseAbility("spirit_of_the_wolf".into()));
        for _ in 0..(2.5 * TICK_HZ) as usize {
            h.tick();
        }
        assert!(h.fight.status_remaining(unit, "spirit_of_the_wolf").is_some());
        assert!(speed(&h) > walk * 1.4, "the companion runs faster");
        // The companion steers itself by its own copy of the world.
        let snap = Publisher::new().snapshot(&h, 0.);
        let copy = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, mate).unwrap();
        assert!(riding::multiplier(copy.rules, &copy.fight, &copy.players[&mate]) > walk * 1.4);

        // A song's gift reaches the companion on the next beat.
        h.apply_intent(bard, Intent::UseAbility("anthem_of_alacrity".into()));
        for _ in 0..(3.5 * TICK_HZ) as usize {
            h.tick();
        }
        assert!(h.fight.status_remaining(unit, "anthem_of_alacrity_song").is_some());
    }

    #[test]
    fn a_mob_left_far_behind_drops_out_of_the_target_but_an_ally_stays() {
        let mut h = host();
        let who = h.join("Ava", [0.; 3], 0.);
        let friend = h.join("Bram", [0.; 3], 0.);
        let unit = h.players[&who].unit;
        let foe = h.spawn_mob("redjaw_scout", 1, [TARGET_DROP_M - 10., 0., 0.], 0., 0, 0).unwrap();
        h.apply_intent(who, Intent::Target(Some(foe as u32)));
        h.tick();
        assert_eq!(h.fight.unit(unit).target(), Some(foe), "still in reach");
        h.put_player(who, [-20., 0., 0.], 0.);
        let _ = h.take_events();
        h.tick();
        assert_eq!(h.fight.unit(unit).target(), None, "dropped past {TARGET_DROP_M} m");
        assert!(h.take_events().iter().any(|e| matches!(e.event, Event::Targeted { who: w, target: None } if w == who)));
        h.apply_intent(who, Intent::Target(Some(h.players[&friend].unit as u32)));
        h.put_player(who, [-500., 0., 0.], 0.);
        h.tick();
        assert_eq!(h.fight.unit(unit).target(), Some(h.players[&friend].unit));
    }

    #[test]
    fn pet_orders_are_owned_and_checked_before_the_guest_sees_them() {
        use solvane_rules::fight::{PetCommand, PetStance};
        let mut h = host();
        let other = h.join("Observer", [0.; 3], 0.);
        let who = h.join_as("Ava", Kit::new("magician", "elf", 1), [0.; 3], 0.).unwrap();
        let owner = h.players[&who].unit;
        assert_eq!(h.pet_attack_check(who), Err(Refused::NoPet));
        let pet = h.fight.restore_pet(owner, "earth_elemental").unwrap();
        let sibling = h.fight.restore_pet(owner, "air_elemental").unwrap();
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mut guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, who).unwrap();

        // An observer cannot move Ava's elemental.
        h.apply_intent(other, Intent::Pet(PetCommand::Stay));
        assert!(!h.fight.pet_staying(owner));
        assert_eq!(h.pet_attack_check(who), Err(Refused::NoTarget));
        h.apply_intent(who, Intent::Target(Some(h.players[&other].unit as u32)));
        assert_eq!(h.pet_attack_check(who), Err(Refused::NotAFoe));
        let foe = h.spawn_mob("redjaw_scout", 1, [TAB_RANGE_M + 1., 0., 0.], 0., 0, 0).unwrap();
        h.apply_intent(who, Intent::Target(Some(foe as u32)));
        h.apply_intent(who, Intent::Pet(PetCommand::Attack));
        assert_eq!(h.pet_attack_check(who), Err(Refused::OutOfRange));
        assert_eq!(h.fight.unit(pet).target(), None);

        for order in [PetCommand::Stance(PetStance::Passive), PetCommand::Stay] {
            let bytes = serde_json::to_vec(&Intent::Pet(order)).unwrap();
            let intent = serde_json::from_slice(&bytes).unwrap();
            assert!(!crate::coop::steers(&intent));
            h.apply_intent(who, intent);
        }
        let held = h.fight.unit(pet).pos();
        h.put_player(who, [5., 0., 0.], 0.);
        h.tick();
        assert_eq!(h.fight.unit(pet).pos(), held);
        let wire = serde_json::to_vec(&publisher.tick(&h, &[], 0.)).unwrap();
        guest.apply_tick(&serde_json::from_slice(&wire).unwrap(), who).unwrap();
        assert!(guest.fight.pet_staying(owner));
        assert_eq!(guest.fight.pet_stance(owner), PetStance::Passive);

        // An older pet beyond command range prevents a partial order.
        h.fight.set_pos(pet, [-TAB_RANGE_M, 0., 0.]);
        assert_eq!(h.pet_attack_check(who), Err(Refused::OutOfRange));
        h.apply_intent(who, Intent::Pet(PetCommand::Attack));
        assert_eq!(h.fight.unit(sibling).target(), None);
        h.fight.set_pos(pet, held);
        h.apply_intent(who, Intent::Pet(PetCommand::Attack));
        h.tick();
        assert_eq!(h.fight.unit(pet).target(), Some(foe));
        assert_eq!(h.fight.unit(sibling).target(), Some(foe));
        assert!(!h.fight.pet_staying(owner));
        h.apply_intent(who, Intent::Pet(PetCommand::Follow));
        h.tick();
        assert!(h.fight.unit(pet).target().is_none());
        assert_eq!(h.fight.pet_stance(owner), PetStance::Passive);
        h.apply_intent(who, Intent::Pet(PetCommand::Stay));
        h.put_player(who, [180., 0., 0.], 0.);
        h.tick();
        assert!(!h.fight.pet_staying(owner));
        assert!(h.fight.distance(owner, pet) < 2.);
    }

    #[test]
    fn a_pet_levels_with_its_caster_and_dismissal_reaches_the_guest() {
        use solvane_rules::fight::PetCommand;
        let mut h = host();
        let who = h.join_as("Ava", Kit::new("magician", "elf", 5), [0.; 3], 0.).unwrap();
        let owner = h.players[&who].unit;
        let pet = h.fight.restore_pet(owner, "earth_elemental").unwrap();
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mut guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, who).unwrap();
        let hp = h.fight.max_hp(pet);
        assert_eq!(h.fight.unit(pet).sheet().level, 5);
        let need = rules().xp_to_next(5) * 1.01;
        h.grant_xp(who, need, XpFrom::Quest { id: "test".into() });
        assert_eq!(h.players[&who].kit.level, 6);
        assert_eq!(h.fight.pet_of(owner), Some(pet));
        assert_eq!(h.fight.unit(pet).sheet().level, 6);
        assert!(h.fight.max_hp(pet) > hp);
        let wire = serde_json::to_vec(&publisher.tick(&h, &[], 0.)).unwrap();
        guest.apply_tick(&serde_json::from_slice(&wire).unwrap(), who).unwrap();
        let mirrored = guest.fight.pet_of(owner).expect("the guest still sees the pet");
        assert_eq!(guest.fight.unit(mirrored).sheet().level, 6);

        h.apply_intent(who, Intent::Pet(PetCommand::Dismiss));
        assert_eq!(h.fight.pet_of(owner), None);
        let wire = serde_json::to_vec(&publisher.tick(&h, &[], 0.)).unwrap();
        guest.apply_tick(&serde_json::from_slice(&wire).unwrap(), who).unwrap();
        assert_eq!(guest.fight.pet_of(owner), None);
    }

    #[test]
    fn a_fight_elsewhere_in_the_world_leaves_the_party_calm() {
        let mut h = host();
        let who = h.join_as("Ava", Kit::new("magician", "elf", 5), [0.; 3], 0.).unwrap();
        let owner = h.players[&who].unit;
        let pet = h.fight.restore_pet(owner, "earth_elemental").unwrap();
        assert!(h.calm() && h.party_calm());
        let a = h.spawn_mob("redjaw_scout", 5, [300., 0., 0.], 0., 0, 0).unwrap();
        // A mob still in combat after the party left the fight (on its way
        // home, or fighting someone else far away).
        h.fight.aggro(a, owner);
        h.fight.disengage(owner);
        h.fight.disengage(pet);
        assert!(h.fight.unit(a).engaged() && !h.fight.unit(owner).engaged());
        assert!(!h.calm(), "a fight far away still blocks world saves");
        assert!(h.party_calm());
        let c = h.spawn_mob("redjaw_scout", 5, [4., 0., 0.], 0., 0, 0).unwrap();
        h.fight.aggro(c, pet);
        assert!(!h.party_calm(), "a pet in a fight is the party in a fight");
        h.fight.lay_dead(c);
        h.fight.aggro(a, owner);
        assert!(!h.party_calm());
    }

    #[test]
    fn a_sealed_exit_releases_the_bell_only_after_the_grace_period() {
        use engine::settlement::solids::SolidBox;
        let mut h = host();
        let home = [0., 0., 0.];
        let outside = [0., 0., 10.];
        let wall = |x, z, w, d| SolidBox {
            center: [x, 1.5, z],
            half: [w, 1.5, d],
            yaw_deg: 0.,
            pitch_deg: 0.,
        };
        h.install_built_cover(BuiltCover::new(
            vec![
                wall(0., -5., 5., 0.3),
                wall(0., 5., 5., 0.3),
                wall(-5., 0., 0.3, 5.),
                wall(5., 0., 0.3, 5.),
            ],
            0.,
        ));
        let p = h.join("Ash", outside, 0.);
        let boss = h.spawn_mob("lady_isolde", 23, home, 0., usize::MAX, 0).unwrap();
        h.fight.aggro(boss, h.players[&p].unit);
        h.drain_fight();
        for _ in 0..32 {
            h.route_steer(boss, home, outside);
        }
        let wait = h.rules.ai.leash.no_damage_for;
        h.leash(wait - 0.1);
        assert!(h.fight.unit(boss).engaged());
        h.leash(wait + 0.1);
        assert!(h.mobs[&boss].returning && !h.fight.unit(boss).engaged());
        assert!(!h.routes.active(boss));

        // Repeat with a second opponent still in the room.
        h.leash(wait + 0.2);
        let other = h.join("Rowan", [2., 0., 0.], 0.);
        let inside = h.players[&other].unit;
        h.fight.aggro(boss, h.players[&p].unit);
        h.fight.aggro(boss, inside);
        for _ in 0..32 {
            h.route_steer(boss, home, outside);
        }
        h.leash(wait + 0.3);
        assert_eq!(h.fight.unit(boss).target(), Some(inside));
        assert!(h.fight.unit(boss).engaged() && !h.mobs[&boss].returning);
    }

    #[test]
    fn a_retreating_mob_mends_at_rest_rate_and_keeps_its_wounds_at_home() {
        use solvane_rules::fight::Cause;
        let mut h = host();
        let home = [0.; 3];
        let away = [h.rules.ai.leash.outdoor + 5., 0., 0.];
        let player = h.join("Ash", [away[0] + 30., 0., 0.], 0.);
        let me = h.players[&player].unit;
        let mob = h.spawn_mob("redjaw_scout", 9, home, 0., 0, 0).unwrap();
        h.fight.aggro(mob, me);
        h.report_mob(mob, away, true);
        let max = h.fight.max_hp(mob);
        h.fight.harm(mob, max * 0.6, Cause::Swing);
        let hurt = h.fight.unit(mob).hp();
        h.drain_fight();
        h.leash(h.rules.ai.leash.no_damage_for + 0.1);
        assert!(h.mobs[&mob].returning && !h.fight.unit(mob).engaged());
        assert_eq!(h.fight.unit(mob).hp(), hurt);

        for _ in 0..TICK_HZ as usize {
            h.tick();
            carry_out(&mut h, 1. / TICK_HZ);
        }
        let walking = h.fight.unit(mob).hp();
        assert!(h.mobs[&mob].returning && h.mobs[&mob].feet[0] < away[0]);
        assert!(walking > hurt && walking < max);
        assert!(((walking - hurt) / max - h.rules.combat.hp_regen_rest_pct).abs() < 0.00001);

        h.report_mob(mob, home, false);
        h.tick();
        let home_hp = h.fight.unit(mob).hp();
        assert!(!h.mobs[&mob].returning && home_hp > walking && home_hp < max);
        h.fight.aggro(mob, me);
        h.tick();
        assert!(h.fight.unit(mob).engaged());
        assert_eq!(h.fight.unit(mob).hp(), home_hp, "a new pull stops resting");
    }

    #[test]
    fn a_wipe_releases_the_bell_even_before_respawn() {
        let mut h = host();
        let home = [0., 4.54, 60.];
        let first = h.join("Ash", [1., 4.54, 60.], 0.);
        let last = h.join("Rowan", [2., 4.54, 60.], 0.);
        let boss = h.spawn_mob("lady_isolde", 23, home, 0., usize::MAX, 0).unwrap();
        for p in [first, last] {
            h.fight.aggro(boss, h.players[&p].unit);
        }
        for p in [first, last] {
            let unit = h.players[&p].unit;
            h.fight.harm(unit, f32::MAX, solvane_rules::fight::Cause::Swing);
            assert!(h.fight.unit(boss).threat_on(unit) > 0.);
            h.leash(0.);
            assert_eq!(h.mobs[&boss].returning, p == last);
        }
        h.report_mob(boss, [0., 0.04, 60.], false);
        h.leash(0.);
        assert!(h.mobs[&boss].returning);
        h.report_mob(boss, home, false);
        h.leash(0.);
        assert!(!h.mobs[&boss].returning);
    }

    #[test]
    fn bell_flight_uses_one_body_on_host_and_guest_then_releases_control() {
        let mut h = host();
        h.join("Rowan", [-4., 9., 0.], 0.);
        let feet = [4., 9., 0.];
        let me = h.join("Ash", feet, 0.);
        let unit = h.players[&me].unit;
        let boss = h.spawn_mob("lady_isolde", 23, [0., 9., 0.], 0., usize::MAX, 0).unwrap();
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        // Consume any spawn teleport before movement is handed to combat.
        h.move_order(me);
        guest.move_order(me);
        h.fight.aggro(boss, unit);
        h.fight.step();
        let (ab, _, _, duration) = h.fight.unit(boss).cast_bar(h.fight.time()).unwrap();
        assert_eq!(ab.id, "tolling_bell");
        h.fight.set_controlled(boss, true);
        h.fight.set_time(h.fight.time() + duration);
        h.fight.step();
        guest.apply_tick(&publisher.tick(&h, &[], 0.), me).unwrap();
        for world in [&mut h, &mut guest] {
            assert_eq!(world.fight.unit(unit).pos(), feet);
            let order = world.move_order(me).unwrap();
            assert!(order.velocity[0] > 0. && order.jump.is_none());
        }
        h.fight.set_time(h.fight.time() + 4.1);
        h.fight.step();
        guest.apply_tick(&publisher.tick(&h, &[], 0.), me).unwrap();
        for world in [&mut h, &mut guest] {
            assert_eq!(world.move_order(me).unwrap().velocity, [0.; 3]);
            assert!(world.fight.fear_velocity(unit).is_none());
        }
    }

    #[test]
    fn pet_summons_reach_guests_and_leave_with_their_owners() {
        let mut h = host();
        let me = h.join("Observer", [0.0; 3], 0.0);
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.0);
        let mut guest =
            Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        for (class, race, level, spell, kind) in [
            ("magician", "elf", 1, "summon_elemental", "earth_elemental"),
            (
                "magician",
                "elf",
                1,
                "summon_air_elemental",
                "air_elemental",
            ),
            (
                "magician",
                "elf",
                1,
                "summon_fire_elemental",
                "fire_elemental",
            ),
            (
                "magician",
                "elf",
                1,
                "summon_water_elemental",
                "water_elemental",
            ),
            (
                "enchanter",
                "elf",
                5,
                "summon_mirror_thrall",
                "mirror_thrall",
            ),
            (
                "necromancer",
                "human",
                3,
                "animate_bone_servant",
                "bone_servant",
            ),
            ("shaman", "orc", 16, "call_spirit_wolf", "spirit_wolf"),
            (
                "shadowknight",
                "orc",
                16,
                "raise_bone_vanguard",
                "bone_vanguard",
            ),
        ] {
            let who = h
                .join_as(class, Kit::new(class, race, level), [0.0; 3], 0.0)
                .unwrap();
            let owner = h.players[&who].unit;
            h.apply_intent(who, Intent::UseAbility(spell.into()));
            // Advance past the cast without simulating several seconds.
            h.fight.set_time(h.fight.time() + 4.0);
            h.tick();
            let pet = h.fight.pet_of(owner).unwrap_or_else(|| panic!("{spell}"));
            let tick = publisher.tick(&h, h.journal.fresh(), 0.0);
            let bytes = serde_json::to_vec(&tick).unwrap();
            guest
                .apply_tick(&serde_json::from_slice(&bytes).unwrap(), me)
                .unwrap();
            h.take_events();
            assert_eq!(guest.fight.pet_of(owner), Some(pet));
            assert_eq!(guest.fight.unit(pet).owner(), Some(owner));
            assert_eq!(guest.fight.unit(pet).pet_kind(), Some(kind));
            assert_eq!(guest.fight.pet_of(h.players[&me].unit), None);
            // Even a position-only change must reach the guest on this
            // tick. Summons have no separate body in the seen stream.
            h.tick();
            guest.apply_tick(&publisher.tick(&h, &[], 0.0), me).unwrap();
            assert_eq!(guest.fight.unit(pet).pos(), h.fight.mirror(pet).pos);
            assert!(h.leave(who));
            guest.apply_tick(&publisher.tick(&h, &[], 0.0), me).unwrap();
            assert!(!guest.fight.unit(pet).alive());
            assert!(guest.fight.pet_of(owner).is_none());
            assert!(guest.player(who).is_none());
        }
    }

    #[test]
    fn pet_returns_after_combat_and_travel_and_dies_with_owner() {
        struct Hill;
        impl Space for Hill {
            fn distance(&self, a: Pos, b: Pos) -> f32 {
                OpenGround.distance(a, b)
            }
            fn ground_y(&self, [x, _, _]: Pos) -> f32 {
                x * 0.5
            }
        }
        let mut h = Host::new(rules(), Hill, "Downs", vec![]);
        let who = h
            .join_as("Ava", Kit::new("magician", "elf", 1), [0.0; 3], 0.0)
            .unwrap();
        let owner = h.players[&who].unit;
        let pet = h.fight.restore_pet(owner, "earth_elemental").unwrap();
        let foe = h
            .spawn_mob("redjaw_scout", 1, [9.0, 4.5, 0.0], 0.0, 0, 0)
            .unwrap();
        h.apply_intent(who, Intent::Target(Some(foe as u32)));
        h.fight.aggro(foe, owner);
        let before = h.fight.distance(pet, foe);
        h.tick();
        assert!(h.fight.distance(pet, foe) < before);
        // Only a pet takes the floor from the fight. Regular bodies keep
        // Engine's reported height. A pet left at the old Y cannot swing.
        assert!(h.fight.unit(pet).pos()[1] > 0.0);
        assert_eq!(h.fight.unit(foe).pos()[1], 4.5);
        h.fight.set_pos(pet, [8.0, 0.0, 0.0]);
        h.tick();
        assert!(h.take_events().iter().any(|e| matches!(e.event,
            Event::Fight(FightEvent::Swing { unit, target }) if unit == pet && target == foe)));
        h.apply_intent(who, Intent::Cheat(Cheat::KillTarget));
        h.tick();
        assert!(h.fight.distance(owner, pet) < 8.0);
        assert_eq!(h.fight.pet_of(owner), Some(pet));
        let next = h
            .spawn_mob("redjaw_scout", 1, [7.0, 0.0, 0.0], 0.0, 1, 0)
            .unwrap();
        h.apply_intent(who, Intent::Target(Some(next as u32)));
        h.fight.aggro(next, owner);
        h.put_player(who, [150.0, 2.0, 0.0], 180.0);
        h.tick();
        assert!(h.fight.distance(owner, pet) < 2.0);
        assert_eq!(h.fight.unit(pet).target(), None);
        h.apply_intent(who, Intent::Cheat(Cheat::Die));
        assert_eq!(h.fight.pet_of(owner), None);
        assert!(!h.fight.unit(pet).alive());
    }

    #[test]
    fn footwear_changes_only_the_wearers_run_and_ground_jump() {
        use solvane_rules::inventory::{paperdoll_index, ItemOp, Loc, Thing};
        use solvane_rules::items::Slot;
        use solvane_rules::loot::ItemSpec;

        let mut h = host();
        let me = h.join("Ava", [0.; 3], 0.);
        let other = h.join("Bram", [5., 0., 0.], 0.);
        let equip = |h: &mut Host, id: &str| {
            let spec = ItemSpec {
                base: "plate_feet".into(),
                craft: None,
                rarity: solvane_rules::data::Rarity::Uncommon,
                ilvl: 5,
                region: None,
                lineage: None,
                quality: None,
                crafted: false,
                class: None,
            };
            let mut item = rules().loot(&solvane_rules::LootSource::Exact(&spec), 921).and_then(|d| d.one()).unwrap();
            item.aspect = Some(id.into());
            let inv = &mut h.player_mut_for_test(me).inventory;
            inv.apply(
                rules(),
                ItemOp::Take {
                    thing: Thing::Gear(Box::new(item)),
                    count: 1,
                },
            )
            .unwrap();
            let from = inv
                .cells()
                .into_iter()
                .find(|(_, stack)| {
                    stack
                        .and_then(|s| s.thing.gear())
                        .and_then(|i| i.aspect.as_deref())
                        == Some(id)
                })
                .unwrap()
                .0;
            h.apply_intent(me, Intent::Item(ItemOp::Equip { from }));
        };

        let speeds = h.speeds();
        for who in [me, other] {
            h.apply_intent(who, Intent::AutoRun(true));
        }
        equip(&mut h, "emberstride");
        let run = h.move_order(me).unwrap().velocity[2];
        assert!(run > speeds.run_mps);
        assert_eq!(h.move_order(other).unwrap().velocity[2], speeds.run_mps);
        h.player_mut_for_test(me).speed_mps = run;
        assert!(h.player(me).unwrap().footwear_motion(rules()).fire_steps);
        h.apply_intent(me, Intent::Walk(true));
        assert_eq!(h.move_order(me).unwrap().velocity[2], speeds.walk_mps);
        assert!(!h.player(me).unwrap().footwear_motion(rules()).fire_steps);
        h.apply_intent(me, Intent::Walk(false));
        let p = h.player_mut_for_test(me);
        p.swim.swimming = true;
        assert_eq!(p.footwear_motion(rules()), Default::default());
        p.swim.swimming = false;
        p.ride.mounted = true;
        assert_eq!(p.footwear_motion(rules()), Default::default());
        p.ride.mounted = false;
        p.speed_mps = 0.;

        equip(&mut h, "springheel");
        h.apply_intent(me, Intent::Jump);
        let order = h.move_order(me).unwrap();
        assert_eq!(order.velocity[2], speeds.run_mps);
        assert!(matches!(order.jump, Some(Jump::Takeoff(up)) if up > speeds.jump_mps));
        assert_eq!(h.move_order(me).unwrap().jump, None);
        h.player_mut_for_test(me).grounded = false;
        h.apply_intent(me, Intent::Jump);
        assert_eq!(h.move_order(me).unwrap().jump, None);
        let p = h.player_mut_for_test(me);
        p.climb.climbing = true;
        assert_eq!(p.footwear_motion(rules()), Default::default());
        p.climb.climbing = false;
        p.grounded = true;
        p.inventory
            .set_durability(Loc::Worn(paperdoll_index(Slot::Feet)), 0.);
        h.apply_intent(me, Intent::Jump);
        assert_eq!(h.move_order(me).unwrap().jump, Some(Jump::Takeoff(speeds.jump_mps)));
    }

    #[test]
    fn riding_keeps_full_speed_on_long_trips() {
        let mut h = host();
        let who = h.join("Ava", [0.; 3], 0.);
        h.apply_intent(who, Intent::Ride);
        assert!(!h.player(who).unwrap().ride.mounted);
        h.apply_intent(who, Intent::Gm(true));
        h.apply_intent(who, Intent::Ride);
        h.apply_intent(
            who,
            Intent::Move {
                forward: 1.,
                right: 0.,
            },
        );
        assert_eq!(h.move_order(who).unwrap().velocity, [0.; 3]);
        for _ in 0..riding::MOUNT_TICKS {
            h.riding_tick();
        }
        let m = &rules().world.mounts;
        let horse = m.list.iter().find(|h| h.id == riding::COB).unwrap();
        let run = h.speeds().run_mps;
        assert!((h.move_order(who).unwrap().velocity[2] - run * (1. + horse.speed)).abs() < 0.001);
        h.player_mut_for_test(who).speed_mps = run;
        h.riding_tick();
        // A long gallop stays at the listed speed without rest stops.
        for _ in 0..(TICK_HZ * 300.) as usize {
            h.riding_tick();
        }
        let gallop = 2. * run;
        assert!((h.move_order(who).unwrap().velocity[2] - gallop).abs() < 0.001);
        h.apply_intent(who, Intent::Ride);
        assert_eq!(h.move_order(who).unwrap().velocity, [0.; 3]);
        h.apply_intent(who, Intent::Ride);
        assert!(!h.player(who).unwrap().ride.mounted);
        for _ in 0..riding::DISMOUNT_TICKS {
            h.riding_tick();
        }
        assert!(!h.player(who).unwrap().ride.in_saddle());
        h.apply_intent(who, Intent::Ride);
        for _ in 0..riding::MOUNT_TICKS {
            h.riding_tick();
        }
        h.apply_intent(who, Intent::Walk(true));
        assert_eq!(h.move_order(who).unwrap().velocity[2], h.speeds().walk_mps);
        h.apply_intent(who, Intent::Walk(false));
        assert!((h.move_order(who).unwrap().velocity[2] - gallop).abs() < 0.001);
        h.apply_intent(who, Intent::Gm(false));
        h.riding_tick();
        assert!(!h.player(who).unwrap().ride.mounted);
        assert!(h.player(who).unwrap().kit.mount.is_none());
    }

    #[test]
    fn riding_hits_can_throw_and_temporarily_daze_the_rider() {
        let mut h = host();
        let who = h.join("Ava", [0.; 3], 0.);
        h.apply_intent(who, Intent::Gm(true));
        h.apply_intent(who, Intent::Ride);
        let unit = h.player(who).unwrap().unit;
        assert!(h.player(who).unwrap().ride.mounted);
        for _ in 0..50 {
            h.fight.harm(unit, 0.01, solvane_rules::fight::Cause::Swing);
            h.drain_fight();
            if !h.player(who).unwrap().ride.mounted {
                break;
            }
        }
        assert!(!h.player(who).unwrap().ride.mounted);
        let duration = rules().world.mounts.dismount.daze_s;
        assert_eq!(h.fight.status_remaining(unit, "thrown"), Some(duration));
        h.apply_intent(
            who,
            Intent::Move {
                forward: 1.,
                right: 0.,
            },
        );
        assert_eq!(h.move_order(who).unwrap().velocity, [0.; 3]);
        h.apply_intent(who, Intent::Ride);
        assert!(!h.player(who).unwrap().ride.mounted);
        for _ in 0..(duration * TICK_HZ).ceil() as usize + 1 {
            h.tick();
        }
        assert!(h.move_order(who).unwrap().velocity[2] > 0.);
    }

    #[test]
    fn riding_stops_in_rooms_water_and_combat() {
        let mut h = host();
        let who = h.join("Ava", [0.; 3], 0.);
        h.apply_intent(who, Intent::Gm(true));
        h.apply_intent(who, Intent::Ride);
        h.apply_intent(who, Intent::Shelter(true));
        assert!(!h.player(who).unwrap().ride.in_saddle());
        h.apply_intent(who, Intent::Ride);
        assert!(!h.player(who).unwrap().ride.mounted);
        h.apply_intent(who, Intent::Shelter(false));
        h.apply_intent(who, Intent::Ride);
        assert!(h.player(who).unwrap().ride.mounted);
        let mut motion = Motion {
            feet: [0.; 3],
            grounded: true,
            velocity: [0.; 3],
            swimming: true,
            under: false,
            climb: Default::default(),
        };
        h.report_motion(who, motion);
        assert!(!h.player(who).unwrap().ride.mounted);
        motion.swimming = false;
        h.report_motion(who, motion);
        h.apply_intent(who, Intent::Ride);
        assert!(h.player(who).unwrap().ride.mounted);
        h.apply_intent(who, Intent::AutoAttack(true));
        assert!(
            h.player(who).unwrap().ride.mounted,
            "a refused attack keeps the horse"
        );
        let foe = h
            .spawn_mob("redjaw_scout", 20, [0., 0., 5.], 0., 0, 0)
            .unwrap();
        h.apply_intent(who, Intent::Target(Some(foe as u32)));
        h.apply_intent(who, Intent::AutoAttack(true));
        assert!(!h.player(who).unwrap().ride.mounted);
    }

    #[test]
    fn running_forward_goes_where_the_player_faces() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 90.0);
        let run = h.speeds().run_mps;
        h.apply_intent(
            me,
            Intent::Move {
                forward: 1.0,
                right: 0.0,
            },
        );
        let o = h.move_order(me).unwrap();
        assert!(
            (o.velocity[0] - run).abs() < 1e-3 && o.velocity[2].abs() < 1e-4,
            "{o:?}"
        );
        h.apply_intent(me, Intent::Walk(true));
        let o = h.move_order(me).unwrap();
        assert!((o.velocity[0] - h.speeds().walk_mps).abs() < 1e-4, "{o:?}");
    }

    #[test]
    fn a_level_60_character_fills_both_bars_and_arranges_them_out_of_a_fight() {
        use solvane_rules::bars::SLOTS;
        let mut h = host();
        let me = h
            .join_as(
                "Ava",
                Kit::new("paladin", "human", 60),
                [0.0, 0.0, 0.0],
                0.0,
            )
            .unwrap();
        let unit = h.player(me).unwrap().unit;
        let have: Vec<String> = (h.fight().unit(unit).sheet().abilities.iter())
            .map(|a| a.id.clone())
            .collect();
        assert!(have.len() > SLOTS, "a level 60 paladin has more than one bar");
        let bars = h.player(me).unwrap().kit.bars.clone();
        // Learning order: the first ten on bar I, the next on bar II.
        assert_eq!(bars.get(0, 0), Some(have[0].as_str()));
        assert_eq!(bars.get(1, 0), Some(have[SLOTS].as_str()));
        let placed = (0..2)
            .flat_map(|b| (0..SLOTS).map(move |s| (b, s)))
            .filter(|&(b, s)| bars.get(b, s).is_some())
            .count();
        assert_eq!(placed, have.len().min(2 * SLOTS));

        // Arranging: the last ability onto bar I's first slot (a swap).
        let mut want = bars.clone();
        want.place(have.last().unwrap(), 0, 0);
        h.take_events();
        h.apply_intent(me, Intent::SetBars(Box::new(want.clone())));
        assert_eq!(h.player(me).unwrap().kit.bars.slots, want.slots);
        // An ability the character does not have is refused.
        let mut bad = want.clone();
        bad.place("no_such_ability", 1, 7);
        h.apply_intent(me, Intent::SetBars(Box::new(bad)));
        assert!(h
            .take_events()
            .iter()
            .any(|e| matches!(&e.event, Event::BarsRefused { who, .. } if *who == me)));
        assert_eq!(h.player(me).unwrap().kit.bars.slots, want.slots);
    }

    /// The picks were checked against the old level: finished at a lower one they made a sheet
    /// that no guest could build, and the guest's game ended.
    #[test]
    fn setting_the_level_breaks_off_a_change_of_augments() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.apply_intent(me, Intent::Cheat(Cheat::Rune("searing".into())));
        let rune = rules().graded_rune("searing", 10, solvane_rules::data::Rarity::Uncommon).unwrap();
        let (ability, picks) = ("sun_lance_smite".to_string(), vec![rune.id]);
        h.apply_intent(me, Intent::Augment { ability, picks });
        assert!(h.player(me).unwrap().respec.is_some());
        h.apply_intent(me, Intent::Cheat(Cheat::SetLevel(1)));
        for _ in 0..((rules().augments.respec.apply_s + 0.2) * TICK_HZ) as usize {
            h.tick();
        }
        let p = h.player(me).unwrap();
        assert!(p.kit.augments.is_empty());
        assert!(sheet_for(rules(), &p.inventory, &p.kit, &p.name, false).is_ok());
    }

    #[test]
    fn augments_change_after_their_time_out_of_a_fight_and_a_fight_breaks_it_off() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let unit = h.player(me).unwrap().unit;
        let pick = |h: &mut Host, picks: &[&str]| {
            h.apply_intent(
                me,
                Intent::Augment {
                    ability: "sun_lance_smite".into(),
                    picks: picks.iter().map(|s| s.to_string()).collect(),
                },
            )
        };
        let effects = |h: &Host| {
            h.fight()
                .unit(unit)
                .sheet()
                .augments
                .get("sun_lance_smite")
                .map_or(0, |v| v.len())
        };
        h.take_events();
        // Not in the class's pool: refused at once, nothing changes.
        pick(&mut h, &["no_such_augment"]);
        assert!(h
            .take_events()
            .iter()
            .any(|e| matches!(&e.event, Event::AugmentRefused { who, .. } if *who == me)));
        assert!(h.player(me).unwrap().respec.is_none());

        // A priced augment named plainly, not as a rune: refused.
        pick(&mut h, &["searing"]);
        assert!(h.take_events().iter().any(|e| matches!(&e.event,
            Event::AugmentRefused { who, why } if *who == me && why.contains("rune"))));
        assert!(h.player(me).unwrap().respec.is_none());
        // A rune not in the bags: refused.
        // (The cheat makes its rune at the character's level, 10.)
        let rune = rules().graded_rune("searing", 10, solvane_rules::data::Rarity::Uncommon).unwrap();
        pick(&mut h, &[&rune.id]);
        assert!(h.take_events().iter().any(|e| matches!(&e.event,
            Event::AugmentRefused { who, why } if *who == me && why.contains("not in your bags"))));
        let runes = |h: &Host| {
            (h.inventory(me).unwrap().cells().into_iter())
                .filter_map(|(_, s)| match s.map(|s| &s.thing) {
                    Some(solvane_rules::inventory::Thing::Goods(g)) if g.id == rune.id => {
                        Some(s.unwrap().count)
                    }
                    _ => None,
                })
                .sum::<u32>()
        };
        h.apply_intent(me, Intent::Cheat(Cheat::Rune("searing".into())));
        assert_eq!(runes(&h), 1);

        // Setting it in takes apply_s (nothing to refund), then refits the
        // sheet; the rune leaves the bags only then.
        pick(&mut h, &[&rune.id]);
        let apply_s = rules().augments.respec.apply_s;
        assert!(h.take_events().iter().any(|e| matches!(&e.event,
            Event::AugmentStarted { who, seconds, .. } if *who == me && (*seconds - apply_s).abs() < 1e-4)));
        assert_eq!(effects(&h), 0, "nothing changes before the time is up");
        assert_eq!(runes(&h), 1);
        for _ in 0..((apply_s + 0.2) * TICK_HZ) as usize {
            h.tick();
        }
        let ev = h.take_events();
        assert!(ev
            .iter()
            .any(|e| matches!(&e.event, Event::AugmentsSet { who, .. } if *who == me)));
        assert!(ev.iter().any(|e| matches!(&e.event,
            Event::RunesMoved { who, set, back, .. } if *who == me && set.len() == 1 && back.is_empty())));
        assert_eq!(
            h.player(me).unwrap().kit.augments["sun_lance_smite"],
            vec![rune.id.clone()]
        );
        assert_eq!(runes(&h), 0, "a set rune is no longer in the bags");
        assert!(effects(&h) > 0, "the sheet carries the augment");
        // The same rune cannot go on a second ability: it is used here.
        h.apply_intent(
            me,
            Intent::Augment {
                ability: "flash_of_dawn".into(),
                picks: vec![rune.id.clone()],
            },
        );
        assert!(h.take_events().iter().any(|e| matches!(&e.event,
            Event::AugmentRefused { who, why } if *who == me && why.contains("not in your bags"))));

        // A change under way is broken off when a fight starts.
        pick(&mut h, &[]);
        assert!(h.player(me).unwrap().respec.is_some());
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 1.5], 180.0, 0, 0)
            .unwrap();
        h.apply_intent(me, Intent::Target(Some(gnoll as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        for _ in 0..(2.0 * TICK_HZ) as usize {
            h.tick();
        }
        assert!(h.player(me).unwrap().respec.is_none());
        assert!(h.take_events().iter().any(|e| matches!(&e.event,
            Event::AugmentRefused { who, .. } if *who == me)));
        assert_eq!(
            h.player(me).unwrap().kit.augments["sun_lance_smite"].len(),
            1
        );
        assert_eq!(runes(&h), 0, "broken off: the rune stays set");
        // And none starts while fighting.
        pick(&mut h, &[]);
        assert!(h.player(me).unwrap().respec.is_none());
    }

    /// Taking a rune out gives the very same rune back to the bags, ready to
    /// go on another ability; with the bags full it waits for room.
    #[test]
    fn a_rune_taken_out_comes_back_and_can_go_elsewhere() {
        use solvane_rules::inventory::{ItemOp, Thing};
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let rune = rules().graded_rune("warding", 1, solvane_rules::data::Rarity::Rare).unwrap();
        let other = (rules().class("paladin").unwrap().abilities.iter())
            .filter(|a| a.level <= 10 && a.id != "sun_lance_smite")
            .find(|a| rules().augment_fits("paladin", a, "warding").is_ok())
            .expect("a second ability takes Warding")
            .id
            .clone();
        let set = |h: &mut Host, ability: &str, picks: Vec<String>| {
            h.apply_intent(me, Intent::Augment { ability: ability.into(), picks });
            let done = h.player(me).unwrap().respec.as_ref().map(|r| r.done_at);
            h.augment_tick(done.expect("the change started"));
        };
        let count = |h: &Host| {
            (h.inventory(me).unwrap().cells().into_iter())
                .filter(|(_, s)| s.is_some_and(|s| matches!(&s.thing, Thing::Goods(g) if *g == rune)))
                .count()
        };
        let give = ItemOp::Take { thing: Thing::Goods(rune.clone()), count: 1 };
        h.players.get_mut(&me).unwrap().inventory.apply(rules(), give).unwrap();
        set(&mut h, "sun_lance_smite", vec![rune.id.clone()]);
        assert_eq!(count(&h), 0);
        // Out again: back in the bags, whole.
        set(&mut h, "sun_lance_smite", vec![]);
        assert_eq!(count(&h), 1);
        assert!(!h.player(me).unwrap().kit.augments.contains_key("sun_lance_smite"));
        // And onto another ability.
        set(&mut h, &other, vec![rune.id.clone()]);
        assert_eq!(count(&h), 0);
        // Bags full when it comes out: it waits, then comes when there is room.
        h.apply_intent(
            me,
            Intent::Augment { ability: other.clone(), picks: vec![] },
        );
        let done = h.player(me).unwrap().respec.as_ref().unwrap().done_at;
        let p = h.players.get_mut(&me).unwrap();
        let mut filler = 0;
        while p
            .inventory
            .apply(
                rules(),
                ItemOp::Take { thing: Thing::Goods(rules().trophy("gnoll", 1 + filler)), count: 1 },
            )
            .is_ok()
        {
            filler += 1;
        }
        h.augment_tick(done);
        assert!(h.take_events().iter().any(|e| matches!(&e.event,
            Event::RunesMoved { who, waiting, .. } if *who == me && waiting.len() == 1)));
        assert_eq!(h.player(me).unwrap().kit.owed_runes, vec![rune.clone()]);
        let p = h.players.get_mut(&me).unwrap();
        let (at, _) = (p.inventory.cells().into_iter()).find(|(_, s)| s.is_some()).unwrap();
        p.inventory.apply(rules(), ItemOp::Destroy { from: at }).unwrap();
        h.augment_tick(done + 1.0);
        assert_eq!(count(&h), 1);
        assert!(h.player(me).unwrap().kit.owed_runes.is_empty());
    }

    #[test]
    fn protected_transit_is_two_way_and_stops_a_delayed_hit() {
        use solvane_rules::{
            fight::Cause,
            passage::{Bounds, Passages},
        };
        struct Crossing;
        impl Space for Crossing {
            fn distance(&self, a: Pos, b: Pos) -> f32 {
                OpenGround.distance(a, b)
            }
            fn passages(&self) -> Passages {
                let mut net = Passages::default();
                net.lift(Bounds {
                    low: [-1., -1., -1.],
                    high: [1., 50., 1.],
                });
                net
            }
        }
        let mut h = Host::new(rules(), Crossing, "Downs", vec![]);
        let me = h.join("Ada", [-2., 0., 0.], 0.);
        let hero = h.player(me).unwrap().unit;
        let guard = h
            .spawn_mob("redjaw_scout", 9, [2., 0., 0.], 180., 0, 0)
            .unwrap();
        let hp = h.fight.unit(hero).hp();
        let ghp = h.fight.unit(guard).hp();
        assert!(!h.fight.sees(hero, guard));
        h.fight.harm_from(Some(guard), hero, 10., Cause::Swing);
        h.fight.harm_from(Some(hero), guard, 10., Cause::Swing);
        assert_eq!(h.fight.unit(guard).hp(), ghp);
        assert_eq!(h.fight.unit(hero).hp(), hp);
        h.report_motion(
            me,
            Motion {
                feet: [0., 20., 0.],
                ..Default::default()
            },
        );
        h.apply_intent(me, Intent::Jump);
        assert!(h.move_order(me).unwrap().ride.unwrap().pulse);
        assert!(!h.move_order(me).unwrap().ride.unwrap().pulse);
        h.apply_intent(me, Intent::Rise(1.));
        assert!(h.move_order(me).unwrap().ride.unwrap().held);
        assert!(h.fight.unnoticed(hero));
        h.fight.harm(hero, 10., Cause::Swing);
        h.fight.harm_from(Some(guard), hero, 10., Cause::Swing);
        assert_eq!(h.fight.unit(hero).hp(), hp);
        h.report_motion(
            me,
            Motion {
                feet: [0., 0., 0.],
                grounded: true,
                ..Default::default()
            },
        );
        assert_eq!(h.fight.unit(hero).hp(), hp);
        h.report_motion(
            me,
            Motion {
                feet: [1.5, 0., 0.],
                grounded: true,
                ..Default::default()
            },
        );
        assert!(!h.fight.unnoticed(hero));
        h.fight.harm_from(Some(guard), hero, 10., Cause::Swing);
        assert!(h.fight.unit(hero).hp() < hp);
    }

    #[test]
    fn a_jump_is_taken_once_and_refused_in_the_air() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.apply_intent(me, Intent::Jump);
        assert!(h.move_order(me).unwrap().jump.is_some());
        assert!(h.move_order(me).unwrap().jump.is_none());
        h.report_motion(
            me,
            Motion {
                feet: [0.0, 1.0, 0.0],
                grounded: false,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
        h.apply_intent(me, Intent::Jump);
        let refused = h.take_events().iter().any(|e| {
            e.event
                == Event::Refused {
                    who: me,
                    why: Refused::InTheAir,
                }
        });
        assert!(refused);
    }

    #[test]
    fn walking_into_a_site_arrives_and_out_leaves() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        h.take_events();
        h.report_motion(
            me,
            Motion {
                feet: [9.0, 0.0, 1.0],
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
        h.report_motion(
            me,
            Motion {
                feet: [30.0, 0.0, 1.0],
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
        let ev: Vec<_> = h
            .take_events()
            .into_iter()
            .map(|e| e.event)
            .filter(|e| !matches!(e, Event::Xp { .. }))
            .collect();
        assert!(
            matches!(&ev[0], Event::Arrived { site, .. } if site == "Barrow"),
            "{ev:?}"
        );
        assert!(
            matches!(&ev[1], Event::Left { site, .. } if site == "Barrow"),
            "{ev:?}"
        );
    }

    fn stand(h: &mut Host, who: PlayerId, x: f32, z: f32) {
        h.report_motion(
            who,
            Motion {
                feet: [x, 0.0, z],
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
    }

    #[test]
    fn the_region_and_town_follow_the_player_across_the_map() {
        let data = solvane_base::repo::data();
        let map = solvane_areas::world::WorldMap::load(&data, "veridia").unwrap();
        let gv = map.places.iter().find(|p| p.id == "grom_vash").unwrap().at;
        let mut h = Host::new(rules(), OpenGround, "Suncoast Downs", vec![])
            .with_world_map(std::sync::Arc::new(map));
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        assert_eq!(h.region_of(me), "Suncoast Downs");
        h.take_events();
        // Through the Gate to Grom-Vash's market: a new region, and the town.
        stand(&mut h, me, gv[0], gv[1]);
        let ev: Vec<_> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(
            ev.iter().any(|e| matches!(e, Event::EnteredRegion { region, .. } if region == "Grom-Vash & The Red Crags")),
            "{ev:?}"
        );
        assert!(
            ev.iter().any(|e| matches!(e, Event::Arrived { site, kind: SiteKind::Town, .. } if site == "Grom-Vash")),
            "{ev:?}"
        );
        assert_eq!(h.region_of(me), "Grom-Vash & The Red Crags");
        let hud = crate::view::hud(&h, me).unwrap();
        assert_eq!(hud.region, "Grom-Vash & The Red Crags");
        assert_eq!(hud.site.as_deref(), Some("Grom-Vash"));
        assert_eq!(hud.banner.unwrap().title, "Grom-Vash");
    }

    #[test]
    fn a_border_walked_to_and_fro_gives_one_banner() {
        let data = solvane_base::repo::data();
        let map = solvane_areas::world::WorldMap::load(&data, "veridia").unwrap();
        // Walk east from the patch until the region changes: that is a border.
        let start = map.region_at([0.0, 0.0]).name.clone();
        let border = (0..4000)
            .map(|i| i as f32 * 5.0)
            .find(|x| map.region_at([*x, 0.0]).name != start)
            .expect("a border east of the patch");
        let mut h = Host::new(rules(), OpenGround, start.clone(), vec![])
            .with_world_map(std::sync::Arc::new(map));
        let me = h.join("Ava", [border - 100.0, 0.0, 0.0], 0.0);
        h.take_events();
        let mut x = border - 100.0;
        while x < border + 10.0 {
            x += 4.0;
            stand(&mut h, me, x, 0.0);
        }
        for i in 0..20 {
            stand(
                &mut h,
                me,
                border + if i % 2 == 0 { -6.0 } else { 6.0 },
                0.0,
            );
        }
        let entered = h
            .take_events()
            .into_iter()
            .filter(|e| matches!(e.event, Event::EnteredRegion { .. }))
            .count();
        assert_eq!(entered, 1);
    }

    #[test]
    fn replaying_the_log_gives_the_same_orders() {
        let mut a = host();
        a.keep_log();
        let me = a.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let intents = [
            Intent::Move {
                forward: 1.0,
                right: 0.0,
            },
            Intent::Face { yaw_deg: 45.0 },
            Intent::AutoRun(true),
            Intent::Move {
                forward: 0.0,
                right: -1.0,
            },
        ];
        let mut orders_a = vec![];
        for i in intents {
            a.apply_intent(me, i);
            a.tick();
            orders_a.push(a.move_order(me));
        }
        let mut b = host();
        b.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let mut orders_b = vec![];
        for l in a.log().unwrap().to_vec() {
            while b.tick_count() < l.tick {
                b.tick();
            }
            b.apply_intent(l.who, l.intent);
            b.tick();
            orders_b.push(b.move_order(me));
        }
        assert_eq!(orders_a, orders_b);
    }

    #[test]
    fn a_host_keeps_no_intent_unless_asked_to() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        for i in 0..100 {
            h.apply_intent(me, Intent::Face { yaw_deg: i as f32 });
        }
        assert!(h.log().is_none());
        assert_eq!(h.intents_taken(), 100);
        h.keep_log();
        h.apply_intent(me, Intent::AutoRun(true));
        assert_eq!(h.log().map(<[_]>::len), Some(1));
    }

    /// Engine stand-in: mobs go where their orders say.
    fn carry_out(h: &mut Host, dt: f32) {
        let units: Vec<UnitId> = h.mobs().map(|m| m.unit).collect();
        for u in units {
            if let Some(o) = h.mob_order(u, dt) {
                let m = h.mob(u).unwrap();
                let mut f = o.teleport.unwrap_or(m.feet);
                f[0] += o.velocity[0] * dt;
                f[2] += o.velocity[2] * dt;
                h.report_mob(u, f, false);
            }
        }
    }

    #[test]
    fn a_charmed_scout_follows_its_charmer_and_leaves_its_camp_calm() {
        let mut h = charm_host();
        let me = h
            .join_as("Ava", Kit::new("enchanter", "human", 30), [0., 0., 0.], 0.)
            .unwrap();
        let unit = h.player(me).unwrap().unit;
        let scout = h.spawn_mob("redjaw_scout", 20, [0., 0., 22.], 180., 0, 0).unwrap();
        let mate = h.spawn_mob("redjaw_scout", 20, [3., 0., 23.], 180., 0, 0).unwrap();
        let dt = 1.0 / TICK_HZ;
        h.apply_intent(me, Intent::Target(Some(scout as u32)));
        h.apply_intent(me, Intent::UseAbility("dire_charm".into()));
        for _ in 0..60 {
            h.tick();
            carry_out(&mut h, dt);
        }
        let ev: Vec<_> = h.take_events().into_iter().map(|e| format!("{:?}", e.event)).collect();
        assert!(h.fight().unit(scout).charmed(), "the charm takes hold: {ev:?}");
        assert_eq!(h.fight().pet_of(unit), Some(scout));
        assert!(!h.fight().unit(mate).engaged(), "a charm that lands pulls nobody: {ev:?}");
        // It walks to its charmer's side, and no leash takes it home.
        for _ in 0..(8.0 * TICK_HZ) as usize {
            h.tick();
            carry_out(&mut h, dt);
        }
        let d = flat::dist(h.mob(scout).unwrap().feet, [0., 0., 0.]);
        assert!(d < 4.0, "beside its charmer: {d} m");
        assert!(!h.mob(scout).unwrap().returning);

        // A release far from camp still starts a fresh fight. The victim
        // has never seen the player attack, only the order to the scout.
        use solvane_rules::fight::PetCommand;
        h.put_player(me, [180., 0., 0.], 0.);
        h.tick();
        h.report_mob(scout, h.fight.unit(scout).pos(), false);
        let foe = h.spawn_mob("redjaw_scout", 20, [180., 0., 24.], 180., 1, 0).unwrap();
        h.apply_intent(me, Intent::Target(Some(foe as u32)));
        h.apply_intent(me, Intent::Pet(PetCommand::Attack));
        assert_eq!(h.fight.unit(foe).target(), Some(scout));
        h.apply_intent(me, Intent::Pet(PetCommand::Dismiss));
        h.tick();
        assert_eq!(h.fight.pet_of(unit), None);
        for id in [scout, foe] {
            assert_eq!(h.fight.unit(id).target(), Some(unit));
            assert!(!h.mob(id).unwrap().returning);
        }
    }

    #[test]
    fn a_hollow_pack_cannot_pull_its_kin_through_the_roof_or_rock() {
        struct Rock;
        impl Space for Rock {
            fn distance(&self, a: Pos, b: Pos) -> f32 {
                OpenGround.distance(a, b)
            }
            fn sees(&self, a: Pos, b: Pos) -> bool {
                (a[0] < 0.) == (b[0] < 0.)
            }
        }
        let mut h = Host::new(rules(), Rock, "Hollow", vec![]);
        // The player is beyond notice range. Only the social link can pull.
        let who = h.join("Ava", [60., 0., 0.], 0.);
        let pull = h.player(who).unwrap().unit;
        for (camp, at) in [
            [1., -12., 0.],  // caller
            [1., 0., 0.],    // directly overhead
            [-1., -12., 0.], // behind stone
            [3., -12., 0.],  // beside the caller
        ]
        .into_iter()
        .enumerate()
        {
            let unit = h.spawn_mob("grey_timber_wolf", 6, at, 0., camp, 0).unwrap();
            h.mobs.get_mut(&unit).unwrap().underground = at[1] < 0.;
            if camp == 0 {
                h.fight.aggro(unit, pull);
            }
        }
        // The same constraint holds inside a single mixed camp. A
        // sealed door, or distance alone, keeps the baron out of a pull.
        for at in [[-2., -12., 0.], [19., -12., 0.], [4., -12., 0.]] {
            let unit = h.spawn_mob("baron_aldric_vane", 26, at, 0., 0, 0).unwrap();
            h.mobs.get_mut(&unit).unwrap().underground = true;
        }
        h.notice();
        for m in h.mobs() {
            let linked = (1.0..=4.0).contains(&m.feet[0]) && m.underground;
            assert_eq!(h.fight.unit(m.unit).engaged(), linked, "{:?}", m.feet);
        }
    }

    #[test]
    fn seabed_hunters_leave_the_surface_and_the_return_lane_clear() {
        let mut h = host();
        let swimmer = h.join_as("Ava", Kit::new("wizard", "human", 3), [0., -1., 0.], 0.).unwrap();
        let crab = h.spawn_mob("reef_crab", 3, [5., -2., 0.], 0., 0, 0).unwrap();
        let rare = h.spawn_mob("mister_exact", 7, [75., -5., 0.], 0., 1, 0).unwrap();
        let dry = h.spawn_mob("shore_crab", 1, [80., 1., 0.], 0., 2, 0).unwrap();
        h.water_report(swimmer, true, false);
        h.notice();
        assert!(!h.fight.unit(crab).engaged());
        let snap = Publisher::new().snapshot(&h, 0.);
        let guest = Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, swimmer).unwrap();
        for unit in [crab, rare, dry] {
            assert_eq!(h.mobs[&unit].seabed, unit != dry);
            assert_eq!(guest.mobs[&unit].seabed, unit != dry);
        }
        h.water_report(swimmer, true, true);
        h.notice();
        assert!(h.fight.unit(crab).engaged());
        h.mobs.get_mut(&crab).unwrap().hurt_at = 0.;
        h.report_mob(crab, [5. - rules().ai.leash.seabed - 0.5, -2., 0.], false);
        h.leash(0.);
        assert!(h.mobs[&crab].returning && !h.fight.unit(crab).engaged());
    }

    // Over budget: the whole chain of a pull (notice, chase, fight, death), the heart of the game.
    #[test]
    fn a_gnoll_notices_the_player_chases_and_dies_to_auto_attack() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let far = h
            .spawn_mob("redjaw_scout", 9, [60.0, 0.0, 60.0], 0.0, 1, 0)
            .unwrap();
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 30.0], 180.0, 0, 0)
            .unwrap();
        let dt = 1.0 / TICK_HZ;
        for _ in 0..40 {
            h.tick();
            carry_out(&mut h, dt);
        }
        assert!(
            !h.fight().unit(gnoll).engaged(),
            "30 m is outside a Standard's aggro radius"
        );
        // Walk up to it: noticed at about 12 m (Lv 9 vs Lv 10).
        h.report_motion(
            me,
            Motion {
                feet: [0.0, 0.0, 19.0],
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
        h.tick();
        assert!(h.fight().unit(gnoll).engaged(), "noticed at 11 m");
        assert!(
            !h.fight().unit(far).engaged(),
            "a mob of another camp far away stays"
        );
        for _ in 0..60 {
            h.tick();
            carry_out(&mut h, dt);
        }
        let d = h.fight().distance(h.player(me).unwrap().unit, gnoll);
        assert!(
            d < 3.5,
            "it came to fight: {d} m, mob {:?} feet {:?} engaged {}",
            h.fight().unit(gnoll).pos(),
            h.mob(gnoll).unwrap().feet,
            h.fight().unit(gnoll).engaged()
        );
        h.apply_intent(me, Intent::TabTarget);
        assert_eq!(
            h.fight().unit(h.player(me).unwrap().unit).target(),
            Some(gnoll),
            "tab picks the nearest foe"
        );
        // Step in to the player's own reach.
        let at = h.mob(gnoll).unwrap().feet;
        h.report_motion(
            me,
            Motion {
                feet: [at[0], 0.0, at[2] - 1.6],
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
        h.apply_intent(me, Intent::AutoAttack(true));
        let mut t = 0;
        while h.fight().unit(gnoll).alive() && t < 3000 {
            h.tick();
            carry_out(&mut h, dt);
            t += 1;
        }
        assert!(
            !h.fight().unit(gnoll).alive(),
            "a Lv 10 paladin beats a Lv 9 scout"
        );
        h.tick();
        assert!(
            !h.fight().unit(h.player(me).unwrap().unit).engaged(),
            "the fight is over"
        );
        let ev: Vec<_> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(ev
            .iter()
            .any(|e| matches!(e, Event::Fight(FightEvent::Died { unit, .. }) if *unit == gnoll)));
    }

    #[test]
    fn kills_and_first_visits_give_xp_and_levels_rebuild_the_sheet() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let prey = h.spawn_test_prey(me, "redjaw_scout", 1.5).unwrap();
        h.apply_intent(me, Intent::Target(Some(prey as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        let mut t = 0;
        while h.fight().unit(prey).alive() && t < 400 {
            h.tick();
            t += 1;
        }
        let ev: Vec<_> = h.take_events().into_iter().map(|e| e.event).collect();
        let want = rules().kill_xp(9, Rank::Standard, 10);
        assert!(
            ev.iter().any(
                |e| matches!(e, Event::Xp { who, earned, from: XpFrom::Kill { unit }, .. }
                if *who == me && *unit == prey && (earned - want).abs() < 0.01)
            ),
            "the kill paid {want} XP: {ev:?}"
        );
        assert!((h.player(me).unwrap().kit.xp - want).abs() < 0.01);

        // Enough XP for two levels: the sheet grows and Lv 12 brings abilities.
        let unit = h.player(me).unwrap().unit;
        let (hp_before, n_before) = (
            h.fight().max_hp(unit),
            h.fight().unit(unit).sheet().abilities.len(),
        );
        let need = rules().xp_to_next(10) + rules().xp_to_next(11);
        h.grant_xp(me, need, XpFrom::Quest { id: "test".into() });
        let p = h.player(me).unwrap();
        assert_eq!((p.kit.level, p.inventory.owner.level), (12, 12));
        let sheet = h.fight().unit(unit).sheet();
        assert_eq!(sheet.level, 12);
        assert!(
            h.fight().max_hp(unit) > hp_before,
            "health grows with the level"
        );
        assert_eq!(
            sheet.abilities.len(),
            n_before,
            "Lv 12 abilities wait at the hall master"
        );
        let waiting: Vec<String> = h.player(me).unwrap().kit.untrained.iter().cloned().collect();
        assert!(!waiting.is_empty(), "and are known to be waiting");
        assert_eq!(
            h.fight().unit(unit).hp(),
            h.fight().max_hp(unit),
            "a level-up refills"
        );
        let ups: Vec<_> = h
            .take_events()
            .into_iter()
            .filter_map(|e| match e.event {
                Event::LevelUp { level, to_train, hp_gain, .. } => Some((level, to_train, hp_gain)),
                _ => None,
            })
            .collect();
        assert_eq!(ups.len(), 2);
        assert_eq!(ups[0].2, 0.);
        assert_eq!(
            ups[1],
            (12, rules().unlocked_at("paladin", 12), h.fight().max_hp(unit) - hp_before)
        );

        // A death adds debt; the first visit to a place pays once.
        h.death_debt(me);
        assert!(h.player(me).unwrap().kit.debt > 0.0);
        for _ in 0..2 {
            for x in [10.0, 0.0] {
                h.report_motion(
                    me,
                    Motion {
                        feet: [x, 0.0, 0.0],
                        grounded: true,
                        velocity: [0.0; 3],
                        ..Default::default()
                    },
                );
            }
        }
        let found = h
            .take_events()
            .iter()
            .filter(|e| matches!(&e.event, Event::Xp { from: XpFrom::Discovery { site }, .. } if site == "Barrow"))
            .count();
        assert_eq!(found, 1, "the Barrow pays once");
        assert!(h.player(me).unwrap().kit.discovered.contains("Barrow"));
    }

    #[test]
    fn abilities_go_through_intents_and_refusals_say_why() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 40.0], 180.0, 0, 0)
            .unwrap();
        let unit = h.player(me).unwrap().unit;
        let melee = h
            .fight()
            .unit(unit)
            .sheet()
            .abilities
            .iter()
            .find(|a| a.target == TargetKind::Enemy && a.range == 0.0 && a.effects.damage.is_some())
            .map(|a| a.id.clone())
            .expect("a melee ability");
        assert!(!h.fight().unit(unit).ability(&melee).unwrap().spell);
        // Special choices are inputs, never a way around normal skill validation.
        for intent in [
            Intent::Portal { ability: melee.clone(), to: "far".into() },
            Intent::Illusion { ability: melee.clone(), people: "orc".into() },
        ] {
            h.apply_intent(me, intent);
            assert!(h.take_events().iter().any(|e| matches!(e.event,
                Event::Refused { why: Refused::UnknownAbility, .. })));
        }
        h.apply_intent(me, Intent::UseAbility(melee.clone()));
        h.apply_intent(me, Intent::Target(Some(gnoll as u32)));
        h.apply_intent(me, Intent::UseAbility(melee.clone()));
        let why: Vec<_> = h
            .take_events()
            .into_iter()
            .filter_map(|e| match e.event {
                Event::Refused { why, .. } => Some(why),
                _ => None,
            })
            .collect();
        assert_eq!(why, vec![Refused::NoTarget, Refused::OutOfRange]);
        // In reach: it lands and the gnoll fights back.
        h.report_motion(
            me,
            Motion {
                feet: [0.0, 0.0, 38.5],
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
        h.apply_intent(me, Intent::UseAbility(melee.clone()));
        assert!(h.fight().unit(gnoll).engaged());
        let ev: Vec<_> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(
            ev.iter().any(
                |e| matches!(e, Event::Fight(FightEvent::Used { ability, .. }) if *ability == melee)
            ),
            "{ev:?}"
        );
    }

    #[test]
    fn a_wizard_attunes_a_spire_and_opens_a_doorway_to_it_that_closes_again() {
        let mut h = host();
        let spire = TravelNode {
            id: "west_way_spire".into(),
            name: "West Way-Spire".into(),
            network: solvane_rules::data::TravelNetwork::WaySpires,
            at: [1000.0, 0.0],
            door: [1000.0, 2.0, 18.0],
            door_yaw: 180.0,
            broken: false,
        };
        h.set_travel_nodes(vec![spire]).unwrap();
        let me = h
            .join_as(
                "Ava",
                Kit::new("wizard", "human", 40),
                [0.0, 0.0, 0.0],
                90.0,
            )
            .unwrap();
        let portal = |h: &mut Host| {
            h.apply_intent(
                me,
                Intent::Portal {
                    ability: "way_spire_portal".into(),
                    to: "west_way_spire".into(),
                },
            )
        };
        let walk_to = |h: &mut Host, x: f32| {
            h.report_motion(
                me,
                Motion {
                    feet: [x, 0.0, 0.0],
                    grounded: true,
                    velocity: [0.0; 3],
                    ..Default::default()
                },
            )
        };
        let events = |h: &mut Host| {
            h.take_events()
                .into_iter()
                .map(|e| e.event)
                .collect::<Vec<_>>()
        };
        events(&mut h);
        // Not attuned yet: refused, and no cast.
        portal(&mut h);
        let ev = events(&mut h);
        assert!(
            ev.contains(&Event::Refused {
                who: me,
                why: Refused::NotAttuned
            }),
            "{ev:?}"
        );
        assert!(h.portal_choices(me, "way_spire_portal").is_empty());
        // Touching the spire attunes it; standing there, there is nowhere to go.
        walk_to(&mut h, 996.0);
        h.tick();
        let ev = events(&mut h);
        assert!(
            ev.contains(&Event::Attuned {
                who: me,
                node: "west_way_spire".into()
            }),
            "{ev:?}"
        );
        portal(&mut h);
        assert!(events(&mut h).contains(&Event::Refused {
            who: me,
            why: Refused::AlreadyThere
        }));
        // Far away: the cast starts (load the far end), lands, a doorway opens
        // in front of the wizard facing her, the far end at the spire's door.
        walk_to(&mut h, 0.0);
        assert_eq!(h.portal_choices(me, "way_spire_portal").len(), 1);
        portal(&mut h);
        let ev = events(&mut h);
        assert!(
            ev.iter()
                .any(|e| matches!(e, Event::PortalChannel { to, .. } if to == "west_way_spire")),
            "{ev:?}"
        );
        let mut opened = None;
        for _ in 0..(5.0 * TICK_HZ) as usize {
            h.tick();
            for e in events(&mut h) {
                if let Event::DoorOpened(d) = e {
                    opened = Some(d);
                }
            }
        }
        let door = opened.expect("the doorway opened when the cast landed");
        assert!((door.near.at[0] - DOOR_AHEAD_M).abs() < 0.01, "{door:?}");
        assert!(
            (door.near.yaw_deg - 270.0).abs() < 0.01,
            "faces the wizard: {door:?}"
        );
        assert_eq!(door.far.at, [1000.0, 2.0, 18.0]);
        assert_eq!(door.look, DoorLook::Ley);
        assert_eq!(h.doorways().len(), 1);
        // After open_s it closes.
        let mut closed = false;
        for _ in 0..(31.0 * TICK_HZ) as usize {
            h.tick();
            closed |= events(&mut h).contains(&Event::DoorClosed { id: door.id });
        }
        assert!(closed && h.doorways().is_empty());
        // The attunement is part of the kit (saved with the character).
        assert!(h.player(me).unwrap().kit.attuned.contains("west_way_spire"));
    }

    #[test]
    fn the_gm_switch_puts_the_gate_on_any_bar_and_it_opens_a_doorway_to_a_destination() {
        let mut h = host();
        let market = TravelNode {
            id: gate_node_id("oakhaven"),
            name: "Oakhaven, market".into(),
            network: solvane_rules::data::TravelNetwork::Destinations,
            at: [-150.0, -2350.0],
            door: [-150.0, 176.0, -2350.0],
            door_yaw: 40.0,
            broken: false,
        };
        let inn = TravelNode {
            id: gate_node_id("oakhaven_inn"),
            name: "Oakhaven, the inn".into(),
            at: [-120.0, -2330.0],
            door: [-120.0, 176.0, -2330.0],
            ..market.clone()
        };
        h.add_travel_node(market.clone());
        h.add_travel_node(inn);
        // The same destination again replaces the first.
        h.add_travel_node(market);
        assert_eq!(h.travel_nodes().len(), 2);
        // A warrior of the first level: no portal of their own.
        let me = h
            .join_as("Ava", Kit::new("warrior", "human", 1), [0.0; 3], 90.0)
            .unwrap();
        let unit = h.player(me).unwrap().unit;
        let bar = |h: &Host| -> Vec<String> {
            (h.fight().unit(unit).sheet().abilities.iter())
                .map(|a| a.id.clone())
                .collect()
        };
        let events = |h: &mut Host| {
            h.take_events()
                .into_iter()
                .map(|e| e.event)
                .collect::<Vec<_>>()
        };
        let own = bar(&h);
        assert!(!own.iter().any(|a| a == "gm_gate"));
        assert!(h.portal_choices(me, "gm_gate").is_empty());
        let gate = |h: &mut Host, to: &str| {
            h.apply_intent(
                me,
                Intent::Portal {
                    ability: "gm_gate".into(),
                    to: gate_node_id(to),
                },
            )
        };
        gate(&mut h, "oakhaven");
        assert!(events(&mut h).contains(&Event::Refused {
            who: me,
            why: Refused::UnknownAbility
        }));
        // The switch: the class's abilities stay first, the GM's come after.
        h.apply_intent(me, Intent::Gm(true));
        let with = bar(&h);
        assert_eq!(&with[..own.len()], &own[..]);
        assert!(with.iter().any(|a| a == "gm_gate"), "{with:?}");
        assert!(h.player(me).unwrap().kit.gm);
        // Nothing to attune: every destination can be reached at once.
        assert_eq!(h.portal_choices(me, "gm_gate").len(), 2);
        // Used like a plain ability it asks for a place.
        h.apply_intent(me, Intent::UseAbility("gm_gate".into()));
        assert!(events(&mut h).contains(&Event::Refused {
            who: me,
            why: Refused::ChoosePlace
        }));
        gate(&mut h, "oakhaven");
        let ev = events(&mut h);
        assert!(
            ev.iter()
                .any(|e| matches!(e, Event::PortalChannel { far, .. } if far.yaw_deg == 40.0)),
            "{ev:?}"
        );
        let mut opened = None;
        for _ in 0..(3.0 * TICK_HZ) as usize {
            h.tick();
            for e in events(&mut h) {
                if let Event::DoorOpened(d) = e {
                    opened = Some(d);
                }
            }
        }
        let door = opened.expect("the gate opened a doorway when the cast landed");
        assert_eq!(door.far.at, [-150.0, 176.0, -2350.0]);
        assert_eq!(door.to.as_deref(), Some("gate:oakhaven"));
        // Standing at a destination: that one is "here", its neighbour is not.
        h.report_motion(
            me,
            Motion {
                feet: [-150.0, 176.0, -2352.0],
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
        let near: Vec<String> = (h.portal_choices(me, "gm_gate").iter())
            .map(|n| n.id.clone())
            .collect();
        assert_eq!(near, vec![gate_node_id("oakhaven_inn")]);
        // No destination is attuned by standing on it.
        h.tick();
        assert!(h.player(me).unwrap().kit.attuned.is_empty());
        // Off again: the bar is the class's own.
        h.apply_intent(me, Intent::Gm(false));
        assert_eq!(bar(&h), own);
    }

    /// Aggro Off (the cheat menu's switch): on, a gnoll lets the player
    /// walk up to it; off again, the gnoll notices.
    #[test]
    fn aggro_off_lets_the_player_walk_up_to_a_gnoll_unnoticed() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let unit = h.player(me).unwrap().unit;
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 30.0], 180.0, 0, 0)
            .unwrap();
        let unnoticed = |h: &Host| h.fight().unnoticed(unit);
        let walk = |h: &mut Host, z: f32| {
            h.report_motion(
                me,
                Motion {
                    feet: [0.0, 0.0, z],
                    grounded: true,
                    velocity: [0.0; 3],
                    ..Motion::default()
                },
            );
            h.tick();
        };
        h.apply_intent(me, Intent::Cheat(Cheat::AggroOff(true)));
        h.tick();
        assert!(unnoticed(&h), "switched on");
        // 11 m and then 3 m away: it notices the player at neither.
        walk(&mut h, 19.0);
        walk(&mut h, 27.0);
        assert!(
            !h.fight().unit(gnoll).engaged(),
            "Aggro Off: not noticed at 3 m"
        );
        h.apply_intent(me, Intent::Cheat(Cheat::AggroOff(false)));
        h.tick();
        assert!(!unnoticed(&h), "switched off");
        walk(&mut h, 27.0);
        assert!(h.fight().unit(gnoll).engaged(), "noticed once it is off");
    }

    /// Aggro Off (cheat) holds while the player attacks (Arnd 2026-12-10: "for
    /// testing attacks"): the gnoll takes the blows and dies, but never enters
    /// the fight, turns, chases or strikes back, and its camp stays put.
    #[test]
    #[ignore = "slow: 100 to 180 ms on a cloud container (2026-12-20)"]
    fn aggro_off_holds_while_the_gm_attacks() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let my = h.player(me).unwrap().unit;
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 1.8], 180.0, 0, 0)
            .unwrap();
        let mate = h
            .spawn_mob("redjaw_scout", 9, [4.0, 0.0, 6.0], 180.0, 0, 0)
            .unwrap();
        h.apply_intent(me, Intent::Cheat(Cheat::AggroOff(true)));
        h.tick();
        assert!(h.fight().unnoticed(my));
        h.apply_intent(me, Intent::Target(Some(gnoll as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        h.apply_intent(me, Intent::UseAbility("flash_of_dawn".into()));
        let full = h.fight().unit(my).hp();
        let mut ev = vec![];
        // An unnoticed mob keeps its out-of-fight regeneration, and mobs have
        // more health since the harder difficulty ladder (issue #463): the
        // GM's auto-attack needs about 150 s.
        for _ in 0..(300.0 * TICK_HZ) as usize {
            ev.extend(fight_on(&mut h, me, 1, |_| false));
            assert!(!h.fight().unit(gnoll).engaged(), "the gnoll never fights");
            assert!(!h.fight().unit(mate).engaged(), "nor does its camp");
            if !h.fight().unit(gnoll).alive() {
                break;
            }
        }
        let hits = ev
            .iter()
            .filter(
                |e| matches!(e, Event::Fight(FightEvent::Hit { target, .. }) if *target == gnoll),
            )
            .count();
        assert!(hits > 0, "the GM's blows land");
        assert!(!h.fight().unit(gnoll).alive(), "and kill it");
        assert!(
            !ev.iter().any(|e| matches!(
                e,
                Event::Fight(FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. })
                    if *unit == gnoll || *unit == mate
            )),
            "nobody strikes back"
        );
        assert_eq!(h.fight().unit(my).hp(), full, "the GM is never hurt");
    }

    /// The cheat menu's deeds: level set, god mode, kill target.
    #[test]
    fn cheats_set_the_level_keep_the_player_whole_and_kill_the_target() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let my = h.player(me).unwrap().unit;
        let hp1 = h.fight().max_hp(my);
        h.apply_intent(me, Intent::Cheat(Cheat::SetLevel(20)));
        assert_eq!(h.player(me).unwrap().kit.level, 20);
        assert!(h.fight().max_hp(my) > hp1, "the sheet grew with the level");
        assert_eq!(h.fight().unit(my).hp(), h.fight().max_hp(my), "and is full");
        h.apply_intent(me, Intent::Cheat(Cheat::SetLevel(9999)));
        assert_eq!(
            h.player(me).unwrap().kit.level,
            h.rules.progression.level_cap,
            "never past the cap"
        );
        h.apply_intent(me, Intent::Cheat(Cheat::SetLevel(3)));
        assert_eq!(h.player(me).unwrap().kit.level, 3, "down as well");
        // God mode: a gnoll that hits the player does no harm.
        h.apply_intent(me, Intent::Cheat(Cheat::God(true)));
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 1.8], 180.0, 0, 0)
            .unwrap();
        h.apply_intent(me, Intent::Target(Some(gnoll as u32)));
        let full = h.fight().unit(my).hp();
        for _ in 0..(20.0 * TICK_HZ) as usize {
            h.tick();
        }
        assert!(h.fight().unit(gnoll).engaged(), "the gnoll fights");
        assert_eq!(h.fight().unit(my).hp(), full, "and never hurts the player");
        h.apply_intent(me, Intent::Cheat(Cheat::KillTarget));
        assert!(!h.fight().unit(gnoll).alive(), "killed by the cheat");
        let said = h.take_events().into_iter().any(
            |e| matches!(e.event, Event::Cheated { who, ref said } if who == me && said == "Target killed"),
        );
        assert!(said);
    }

    #[test]
    #[ignore = "slow: full approach and combat simulation measured 172-174 ms in fast CI"]
    fn the_fight_bot_pulls_and_kills_a_scout_through_intents() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 50.0], 180.0, 0, 0)
            .unwrap();
        let mut bot = crate::bot::FightBot::new(vec![[0.0, 30.0]], [0.0, 50.0]);
        bot.opener = Some("flash_of_dawn".into());
        bot.strike = Some("sun_lance_smite".into());
        bot.heals = vec!["hearth_light_mend_zeal".into(), "hearth_light_mend".into()];
        let dt = 1.0 / TICK_HZ;
        let mut ticks = 0;
        while bot.phase() != crate::bot::FightPhase::Done && ticks < 2400 {
            h.tick();
            let p = h.player(me).unwrap().clone();
            let v = crate::view::combat(&h, me).unwrap();
            let at = v
                .target
                .as_ref()
                .and_then(|t| h.mob(t.unit))
                .map(|m| m.feet);
            for i in bot.step(h.time_s(), dt, &p, &v, at) {
                h.apply_intent(me, i);
            }
            // Engine stand-in for the player: go where the order says.
            let o = h.move_order(me).unwrap();
            let mut f = o.teleport.unwrap_or(p.feet);
            f[0] += o.velocity[0] * dt;
            f[2] += o.velocity[2] * dt;
            h.report_motion(
                me,
                Motion {
                    feet: f,
                    grounded: true,
                    velocity: o.velocity,
                    ..Default::default()
                },
            );
            carry_out(&mut h, dt);
            ticks += 1;
        }
        crate::glog!(
            "bot: {} s, used {:?}, hp {:.2}",
            ticks as f32 * dt,
            bot.used,
            crate::view::combat(&h, me).unwrap().health
        );
        assert!(
            !h.fight().unit(gnoll).alive(),
            "the bot killed it in {} s; used {:?}",
            ticks as f32 * dt,
            bot.used
        );
        assert!(
            bot.used.iter().any(|u| u == "flash_of_dawn"),
            "pulled with the opener: {:?}",
            bot.used
        );
        assert!(
            bot.used.iter().any(|u| u == "sun_lance_smite"),
            "struck: {:?}",
            bot.used
        );
        assert!(h.fight().unit(h.player(me).unwrap().unit).alive());
    }

    #[test]
    fn a_chasing_gnoll_goes_around_a_wall() {
        let mut h = host();
        let mut map = crate::nav::WalkMap::open([-40.0, -40.0, 40.0, 40.0]);
        map.block_box([0.0, 6.0], [8.0, 0.4], 0.0);
        let map = std::sync::Arc::new(map);
        h.set_walk_map(map.clone(), None);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 12.0], 180.0, 0, 0)
            .unwrap();
        h.apply_intent(me, Intent::Target(Some(gnoll as u32)));
        h.fight.aggro(gnoll, h.player(me).unwrap().unit);
        let dt = 1.0 / TICK_HZ;
        for _ in 0..200 {
            h.tick();
            carry_out(&mut h, dt);
            let f = h.mob(gnoll).unwrap().feet;
            assert!(!map.blocked(f[0], f[2]), "never inside the wall: {f:?}");
        }
        let d = h.fight().distance(h.player(me).unwrap().unit, gnoll);
        assert!(d < 3.5, "it got round to the player: {d} m");
    }

    #[test]
    fn a_chasing_gnoll_runs_smoothly_at_frame_rate() {
        // Frames at 60 Hz, fight ticks at 20 Hz: the body must keep the
        // fight's pace every frame, not catch up in one and stand for two.
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 30.0], 180.0, 0, 0)
            .unwrap();
        h.fight.aggro(gnoll, h.player(me).unwrap().unit);
        let frame = 1.0 / 60.0;
        let per_tick = (60.0 / TICK_HZ).round() as usize;
        let start = h.mob(gnoll).unwrap().feet;
        let mut stalls = 0;
        for f in 0..60 {
            if f % per_tick == 0 {
                h.tick();
            }
            let before = h.mob(gnoll).unwrap().feet;
            carry_out(&mut h, frame);
            let after = h.mob(gnoll).unwrap().feet;
            if f >= per_tick && (after[2] - before[2]).abs() < 1e-4 {
                stalls += 1;
            }
        }
        let end = h.mob(gnoll).unwrap().feet;
        let speed = h.fight().speed(gnoll);
        let ran = (start[2] - end[2]).abs();
        assert!(ran > speed * 0.8, "ran {ran} m in 1 s at {speed} m/s");
        assert_eq!(stalls, 0, "frames standing still mid-chase");
    }

    fn stand_still(h: &mut Host, who: PlayerId) {
        h.report_motion(
            who,
            Motion {
                feet: [0.0; 3],
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
    }

    /// Ticks with the player standing at the origin swinging, until `done`.
    fn fight_on(
        h: &mut Host,
        who: PlayerId,
        ticks: usize,
        done: impl Fn(&Host) -> bool,
    ) -> Vec<Event> {
        let mut seen = vec![];
        for _ in 0..ticks {
            h.tick();
            stand_still(h, who);
            seen.extend(h.take_events().into_iter().map(|s| s.event));
            if done(h) {
                break;
            }
        }
        seen
    }

    #[test]
    fn wild_game_never_notices_anyone_and_runs_instead_of_fighting() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let my = h.player(me).unwrap().unit;
        let deer = h
            .spawn_wild("red_deer_hind", 5, [0.0, 0.0, 1.8], 180.0, WildWay::Flee)
            .unwrap();
        fight_on(&mut h, me, 20, |_| false);
        assert!(
            !h.fight().unit(deer).engaged(),
            "a deer close by never pulls"
        );
        assert_eq!(h.mob_order(deer, 0.05), None, "the game moves it");
        // Shot at: it is in the fight, but the fight never moves it or
        // swings for it, and it does no harm.
        h.apply_intent(me, Intent::Target(Some(deer as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        let hp = h.fight().unit(my).hp();
        let mut hit = false;
        for _ in 0..(4.0 * TICK_HZ) as usize {
            let ev = fight_on(&mut h, me, 1, |_| false);
            hit |= ev.iter().any(
                |e| matches!(e, Event::Fight(FightEvent::Hit { target, .. }) if *target == deer),
            );
            assert_eq!(h.mob_order(deer, 1.0 / TICK_HZ), None);
        }
        assert!(hit, "the player hit the deer");
        assert_eq!(h.fight().unit(my).hp(), hp, "a deer never hurts anyone");
    }

    #[test]
    fn tab_finds_foes_before_game_and_small_game_dies_to_one_blow() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let rabbit = h
            .spawn_wild("wild_rabbit", 3, [0.0, 0.0, 1.8], 0.0, WildWay::Flee)
            .unwrap();
        let gnoll = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 25.0], 180.0, 0, 0)
            .unwrap();
        assert_eq!(h.tab_order(me), vec![gnoll, rabbit], "the foe first");
        h.apply_intent(me, Intent::Target(Some(rabbit as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        let ev = fight_on(&mut h, me, 400, |h| !h.fight().unit(rabbit).alive());
        let blows = ev
            .iter()
            .filter(
                |e| matches!(e, Event::Fight(FightEvent::Hit { target, .. }) if *target == rabbit),
            )
            .count();
        assert!(!h.fight().unit(rabbit).alive(), "the rabbit died");
        assert_eq!(blows, 1, "to one blow");
    }

    #[test]
    fn a_boar_charges_once_attacked_and_a_parked_unit_is_used_again() {
        let mut h = host();
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let boar = h
            .spawn_wild("razorback_boar", 5, [0.0, 0.0, 1.8], 180.0, WildWay::Defend)
            .unwrap();
        fight_on(&mut h, me, 10, |_| false);
        assert!(
            !h.fight().unit(boar).engaged(),
            "it watches, it does not start it"
        );
        assert_eq!(h.mob_order(boar, 0.05), None);
        h.apply_intent(me, Intent::Target(Some(boar as u32)));
        h.apply_intent(me, Intent::AutoAttack(true));
        let ev = fight_on(&mut h, me, 400, |h| h.fight().unit(boar).engaged());
        assert!(h.fight().unit(boar).engaged(), "{ev:?}");
        assert!(
            h.mob_order(boar, 0.05).is_some(),
            "in a fight the host moves it"
        );
        let ev = fight_on(&mut h, me, (6.0 * TICK_HZ) as usize, |_| false);
        let swung = ev.iter().any(|e| {
            matches!(e, Event::Fight(FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. }) if *unit == boar)
        });
        assert!(swung, "the boar fought back: {ev:?}");
        // Its herd went out of reach: parked, and the next wild animal
        // takes its unit (the fight's unit list does not grow).
        h.apply_intent(me, Intent::AutoAttack(false));
        h.park_wild(boar);
        assert!(!h.fight().unit(boar).alive());
        let n = h.fight().units().len();
        let fox = h
            .spawn_wild("red_fox", 4, [30.0, 0.0, 30.0], 0.0, WildWay::Flee)
            .unwrap();
        assert_eq!(fox, boar);
        assert_eq!(h.fight().units().len(), n);
        assert_eq!(h.mob(fox).unwrap().name, "Red fox");
        assert!(h.fight().unit(fox).alive());
    }
}

impl Host {
    fn try_home_stone(&mut self, who: PlayerId) {
        if let Err(why) = self.use_home_stone(who) {
            self.emit(Event::HomeStoneRefused { who, why });
        }
    }
}
