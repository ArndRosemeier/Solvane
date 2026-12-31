//! How the doors of dungeons open. No two in a row should ask for the same thing:
//! one is worked by a lever, one is bolted from inside, one has to be broken down,
//! one lets go when its keeper falls, and now and then one bites. What each asks,
//! says and lets out is data (`data/dungeons/*.json`, a fitting of kind `door`).
use serde::{Deserialize, Serialize};

/// A side of a door: the one its yaw faces, or the one behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, serde::Serialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum DoorSide {
    Front,
    Behind,
}

impl DoorSide {
    /// Whether `side_m` (metres in front of the door, less than 0 behind it) is this side.
    pub fn holds(self, side_m: f32) -> bool {
        match self {
            Self::Front => side_m > 0.,
            Self::Behind => side_m < 0.,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum DoorOpens {
    /// Once the fixture `source` is found or pulled. A lever opens it by itself,
    /// a key still has to be turned.
    Key { source: String, name: String },
    /// By hand, from either side or from one. `blows` is how often it takes.
    Hand { from: Option<DoorSide>, blows: u8 },
    /// By itself, when the boss named in the fittings' drops falls.
    Boss,
    /// It is no door. Whoever tries it wakes the camp that `poses_as` it.
    Mimic { from: Option<DoorSide> },
}

/// What a door is made of, and so how it gives way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum DoorLook {
    /// Two leaves of riveted iron that swing.
    #[default]
    Iron,
    /// One arched leaf of old oak.
    Planks,
    /// Boards nailed across, each knocked off by a blow.
    Boards,
    /// Dressed blocks, each pushed back into the wall by a blow.
    Stone,
    /// Living roots that draw back into the ground.
    Roots,
    /// Spider silk that sags to the floor.
    Web,
    /// The same in the red silk of a fire spiders' queen.
    RedWeb,
    /// A rope net let down from above.
    Net,
    /// An iron gate that goes up.
    Portcullis,
    /// Withies tied across, each cut by a blow.
    Withies,
    /// A piece of the wall itself that turns on a pin. Only a secret has it.
    Wall,
}

impl DoorLook {
    pub const ALL: [Self; 11] = [
        Self::Iron,
        Self::Planks,
        Self::Boards,
        Self::Stone,
        Self::Roots,
        Self::Web,
        Self::RedWeb,
        Self::Net,
        Self::Portcullis,
        Self::Withies,
        Self::Wall,
    ];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct DoorSpec {
    pub opens: DoorOpens,
    /// The prompt for whoever can open it now.
    pub open: String,
    /// Its own words for whoever cannot. Empty: it names its key or lever.
    #[serde(default)]
    pub shut: String,
    /// What the party reads when it opens. May be empty.
    #[serde(default)]
    pub says: String,
    pub look: DoorLook,
    /// The camp that opening it lets loose on whoever did.
    pub rouses: Option<String>,
    /// The prompt for shutting it again. Empty: once open, it stays open.
    #[serde(default)]
    pub close: String,
    /// The bar that can lie across it. Only where it can be shut again.
    pub bar: Option<DoorBar>,
    /// The camps whose people go through it and shut it behind them. Only where it can be shut.
    #[serde(default)]
    pub used_by: Vec<String>,
    /// Who has its key on them, instead of a boss or a place where it lies.
    #[serde(default)]
    pub carried_by: Vec<KeyCarrier>,
    /// What it is worked by, where that is not the door itself.
    pub handle: Option<DoorHandle>,
}

/// One ordinary enemy with a key on the belt. It lies with the body, for each who had a hand in
/// the fight, until somebody takes it. Whoever leaves it lying until the body is gone, or closes the
/// game over it, has pocketed it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct KeyCarrier {
    pub camp: String,
    /// Its place in the camp's list of mobs, from 0.
    #[serde(default)]
    pub mob: usize,
}

/// A winch, lever or rope on a post right beside the gate it works.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct DoorHandle {
    /// On the floor. Whoever stands there reaches it, so its side of the gate is the one from
    /// which it opens.
    pub at: [f32; 3],
    /// The way it faces.
    pub yaw: f32,
    #[serde(default)]
    pub pull: super::Pull,
}

impl DoorHandle {
    /// Nobody builds it farther from its gate (m): from there one sees what it does.
    pub const NEAR_M: f32 = 5.;

    pub fn mount(&self) -> super::LeverMount {
        super::LeverMount { yaw_deg: self.yaw, gap_m: 0., stand: true, pull: self.pull }
    }
}

/// A bar across a door. It is lifted and laid from one side only. From the other the door has
/// to be broken in, which spoils the bar for good, so no bar ever shuts anybody out for ever.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct DoorBar {
    pub side: DoorSide,
    /// The prompt for whoever stands on the other side while it is barred: they can throw
    /// themselves against it.
    pub outside: String,
    /// The prompt for laying it across the door that is shut already: the first hand on that side
    /// lays it, the second lifts it and opens. Empty: the door is opened first, and barred as it
    /// falls shut.
    #[serde(default)]
    pub lay: String,
    /// Whether it lies across the door when the world begins.
    #[serde(default)]
    pub down: bool,
    /// How many blows it stands.
    #[serde(default = "DoorBar::stands")]
    pub blows: u8,
}

impl DoorBar {
    /// About ten seconds of noise.
    fn stands() -> u8 {
        8
    }
}

/// The words and the look of a delve's locked door (`data/world/<world>/delves.json`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoorWords {
    pub shut: String,
    pub says: String,
    pub look: DoorLook,
}

impl DoorSpec {
    /// The same door, in words of its own.
    pub fn worded(mut self, words: Option<&DoorWords>) -> Self {
        if let Some(w) = words {
            (self.shut, self.says, self.look) = (w.shut.clone(), w.says.clone(), w.look);
        }
        self
    }

    /// The locked door of a generated delve.
    pub fn keyed(source: String, name: String) -> Self {
        Self {
            opens: DoorOpens::Key { source, name },
            open: "Unlock door".into(),
            shut: String::new(),
            says: String::new(),
            look: DoorLook::Iron,
            rouses: None,
            close: String::new(),
            bar: None,
            used_by: vec![],
            carried_by: vec![],
            handle: None,
        }
    }

    /// Whether it can be shut again.
    pub fn shuts(&self) -> bool {
        !self.close.is_empty()
    }

    /// How many blows it takes, 1 for a door that just opens.
    pub fn blows(&self) -> u8 {
        match self.opens {
            DoorOpens::Hand { blows, .. } => blows,
            _ => 1,
        }
    }
}

/// The mark that blow `n` (from 1) leaves in the list of opened fixtures.
pub fn blow_mark(id: &str, n: u8) -> String {
    format!("{id}#{n}")
}

/// What the bar of the door `id` leaves in the list of opened fixtures: this mark once it is
/// broken, and its [`blow_mark`]s before that.
pub fn bar_mark(id: &str) -> String {
    format!("{id}#bar")
}

/// The mark that the key `id` lies on the body of whoever had it.
pub fn fallen_mark(id: &str) -> String {
    format!("{id}{FALLEN}")
}

const FALLEN: &str = "#fallen";

/// The key that such a mark is of.
pub fn fallen_key(mark: &str) -> Option<&str> {
    mark.strip_suffix(FALLEN)
}

/// The mark of a mimic that was killed: it never poses as that door again.
pub fn slain_mark(id: &str) -> String {
    format!("{id}#slain")
}
