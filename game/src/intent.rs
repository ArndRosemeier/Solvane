//! Everything a player does, as one value.
//!
//! Keys and clicks, the demo bot and (from M6) co-op guests all turn what
//! they want into an [`Intent`]. The host applies every intent in one place
//! ([`crate::host::Host::apply_intent`]), so solo play is a host with no
//! guests, and a recorded list of intents replays a game.
//!
//! Engine-free: intents are plain data that serialise for logs and the wire.

use serde::{Deserialize, Serialize};

/// A player at the table (0 is the host's own player).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub u8);

/// What a player wants, sent when it changes (not every frame).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Intent {
    /// One group message. Only the host can supply the sender.
    PartyChat(String),
    /// Hold a move: `forward` and `right` from -1 to 1, relative to the
    /// player's facing. Zero stops. Cancels auto-run when `forward` is not 0.
    Move { forward: f32, right: f32 },
    /// Face this way: degrees, 0 faces +Z, 90 faces +X (Engine's yaw; turning
    /// right lowers it).
    Face { yaw_deg: f32 },
    /// A co-op guest moved its own character (guests move themselves and
    /// say where they went, `session.json` net): the host takes it as
    /// Engine's motion report for that player. Never sent in solo play.
    Moved {
        feet: [f32; 3],
        velocity: [f32; 3],
        grounded: bool,
        yaw_deg: f32,
        /// Afloat, and the head under (Engine's swimming).
        #[serde(default)]
        swimming: bool,
        #[serde(default)]
        under: bool,
        /// On a wall or pulling up onto a ledge (Engine's climbing).
        #[serde(default)]
        climb: crate::host::Climbing,
    },
    /// In deep water: hold rise (+1, Space) or dive (-1, C); 0 floats.
    Rise(f32),
    /// Where a swimmer looks, up or down in degrees (negative is down, 0
    /// level): swimming on goes that way, so looking down dives.
    SwimAim(f32),
    /// Walk instead of run while on.
    Walk(bool),
    /// The belt lantern burns, or was put out by hand in the dark: enemies
    /// notice who carries a light from farther off (host_perception.rs).
    Lantern(bool),
    /// Keep running forward without holding a key, until a forward move
    /// or `AutoRun(false)`.
    AutoRun(bool),
    /// Jump once (refused in the air).
    Jump,
    /// Target this unit (the fight's unit id), or clear the target.
    Target(Option<u32>),
    /// Target the next foe: the nearest in front first, then on round.
    TabTarget,
    /// Use an ability of the player's kit (by id) on the current target.
    UseAbility(String),
    /// Swing at the target whenever it is in reach, or stop.
    AutoAttack(bool),
    /// Cast a portal spell (an ability with a `portal` effect) to a travel
    /// node the player has attuned (its map place id).
    Portal { ability: String, to: String },
    /// Cast an illusion spell (an ability with an `illusion` effect) to look
    /// like `people` (a `races.json` id).
    Illusion { ability: String, people: String },
    /// The GM switch: with it on the player has the game master's powers
    /// (`data/gm.json`: the Gate to every place ready to test) on the bar,
    /// whatever their class and level. For testing.
    Gm(bool),
    /// A cheat from the cheat menu (Ctrl+Shift+F12), for testing.
    Cheat(Cheat),
    /// Stop the cast in progress.
    StopCast,
    /// End one of one's own buffs (a click on its icon): a status id. A
    /// foe's debuff stays.
    CancelBuff(String),
    /// Fallen: stop waiting at the body and get up at the bind point.
    Release,
    /// Stuck (the Esc menu): be put down in the market of Cinderwick
    /// (`host_stuck.rs`).
    Unstick,
    /// Take loot from a corpse (the mob's unit id): one thing, or all of it.
    Loot { corpse: u32, index: Option<u32> },
    /// Speak to a named person (a quests.json id) standing near.
    Hail { person: String },
    /// Ask a person about a keyword of what they said.
    Ask { person: String, keyword: String },
    /// Take the quest a person offers.
    AcceptQuest(String),
    /// Give up a quest (it can be taken again).
    AbandonQuest(String),
    /// Hide an optional follow-up without taking or abandoning a quest.
    DismissLead(String),
    /// Set the augments on one ability (neutral augment ids from
    /// `augments.json`, and the ids of runes in the bags to set into it; a
    /// repeat being a higher rank; empty takes them all off). Runes it had
    /// and no longer has go back to the bags. Out of a fight only; it takes
    /// `augments.json` respec time and breaks off if a fight starts.
    Augment { ability: String, picks: Vec<String> },
    /// Choose a calling's mastery path, or switch while meditating.
    Mastery(String),
    /// Scribe the ability scroll in the bags at `from` (it is used up): its
    /// ability is learned once the level is reached (services.json `scrolls`).
    Scribe { from: solvane_rules::inventory::Loc },
    /// Arrange the action bars (`solvane_rules::bars`). Out of a fight only.
    SetBars(Box<solvane_rules::bars::ActionBars>),
    /// Buy, sell, buy back or mend at a vendor standing near (the host sets
    /// every price).
    Trade(crate::host::TradeOp),
    /// Ask a town service person (innkeeper, grave-keeper) for a service.
    Service(crate::host::ServiceOp),
    /// Trade with another player: ask, answer, lay things and coin on the
    /// table, accept, cancel (`host_exchange.rs`).
    Exchange(crate::host::ExchangeOp),
    /// Move, split, equip, unequip or destroy one of the player's things.
    Item(solvane_rules::inventory::ItemOp),
    /// Only the sending player's summon. No caller-supplied pet or owner id.
    Pet(solvane_rules::fight::PetCommand),
    /// Whistle for the owned horse, or get down.
    Ride,
    /// The local physics scene crossed a room or dungeon boundary.
    Shelter(bool),
    /// Toggle meditation for the sending player.
    Meditate,
    /// A fixed dungeon fixture. Only the host knows its position, cost and contents.
    Interact(String),
    /// An ordinary thing with its foot at `at`: a lamp, a barrel. Whether it does anything, the host says.
    Try { thing: solvane_areas::dungeon::Thing, at: [f32; 3] },
    /// Take from an opened chest or reliquary (its fixture id): one thing,
    /// by its place in the cache, or everything that fits. `Interact` on a
    /// cache takes everything too; the game opens its loot window instead.
    LootCache { id: String, index: Option<u32> },
    /// Base centre of an ordinary swinging door. No lock or fixture authority.
    OpenDoor([f32; 3]),
    /// Use the home stone: a doorway to the player's bind point
    /// (`world.json` bind.home_stone). The host picks both ends.
    HomeStone,
    /// Go into the picture (its id) one has walked up to in the Grand
    /// Athenaeum. The host checks that one stands at it, and may.
    StepIntoPicture(String),
    /// Empty choices request a preview. The host reruns the same conversation
    /// on confirmation, validating both the quest ids and the item indices.
    Converse { person: String, keyword: Option<String>, choices: Vec<(String, u32)> },
    /// May only relinquish the host's protection, never request it.
    PortalArrived,
    /// The host checks both the cell and the stack the player saw.
    DropItem {
        from: solvane_rules::inventory::Loc,
        id: solvane_rules::inventory::ItemId,
        count: u32,
    },
    /// One personal drop by stable id, or everything nearby that fits.
    PickUp { id: Option<solvane_rules::inventory::ItemId> },
}

impl Intent {
    pub fn converse(person: &str, keyword: Option<String>) -> Self {
        Self::Converse { person: person.to_owned(), keyword, choices: vec![] }
    }
}

/// The cheat menu's switches and deeds (Ctrl+Shift+F12, `game/src/cheat_ui.rs`).
/// They go through the host like every intent, so a co-op guest's cheats
/// work too and a replay shows them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Cheat {
    /// Mobs and animals do not notice the player; a mob it attacks does not
    /// fight back (was the GM power Aggro Off).
    AggroOff(bool),
    /// The player takes no damage.
    God(bool),
    /// Sets the player's level (XP into it and debt go to 0): the sheet is
    /// rebuilt as at a level-up, health and pools are refilled.
    SetLevel(u32),
    /// Health and every pool full, cooldowns as they are.
    Heal,
    /// Health and the pools that refill by themselves to this share of
    /// full (0..1): to try recovery from low.
    Fill(f32),
    /// The player dies at once (to try death, release and the gravestone).
    Die,
    /// The current target dies at once (no XP: nobody killed it).
    KillTarget,
    /// The current target drops to half its health at once (to try what a
    /// boss does then).
    HalveTarget,
    /// The current target (an ordinary mob of a camp with a ring) becomes a
    /// veteran, out on its round (to try veterans without waiting for one).
    VeteranTarget,
    /// Puts the player at `feet`, facing `yaw_deg` (the game waits for the
    /// ground there to load).
    PutAt { feet: [f32; 3], yaw_deg: f32 },
    /// A mob of `creature` (a bestiary id) at `level`, a few metres ahead.
    Spawn { creature: String, level: u32 },
    /// The rune of augment `0` (an `augments.json` id) into the bags.
    Rune(String),
    /// A rune of every priced augment of the player's class pool into the bags.
    ClassRunes,
    /// A named item (a `loot.json` seeded item, by id or by name) into the
    /// bags, as it drops.
    Give(String),
    /// Every slain mob of the world's camps comes back now (to walk a
    /// cleared dungeon again).
    Respawn,
}

/// One applied intent with its rules tick, as the replay log keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Logged {
    pub tick: u64,
    pub who: PlayerId,
    pub intent: Intent,
}
