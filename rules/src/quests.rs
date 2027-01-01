//! Quests and the people who give them: who stands where, what they say when
//! hailed, the keywords that lead on, the quests they offer, each quest's
//! steps (kill, collect, explore, discover, talk) and its rewards.
//!
//! Collecting is real: what a collect step asks for lies in the bags. A quest
//! thing ("Bone Fetish") drops onto the bodies of the step's targets while a
//! character is on the step ([`QuestBook::drops`]); ordinary loot a step takes
//! (a family's trophies, "Gnoll Fang") drops as it always does and counts once
//! the quest is taken. The count is what the bags hold ([`QuestBook::on_items`],
//! after every change to them); handing the quest in takes the things
//! ([`QuestBook::takes`]). Loot a quest takes is marked for the player
//! ([`QuestBook::wanted`]) before they sell it.
//!
//! The job list uses topics for offers and conversation steps. Lore links
//! still open individual topics. The journal keeps written directions and
//! [`QuestBook::quest_mark`] identifies the people who can help right now.
//! What a finished quest leads to stays in the journal ([`QuestBook::leads`]).
//!
//! The content is data per continent (`data/world/<continent>/quests.json`):
//! people and quests, checked when loaded (every keyword a text shows is a
//! topic, every quest is offered by its giver, targets are bestiary
//! creatures, factions and sizes exist). A character's progress is a
//! [`QuestLog`] (saved with the character). Everything that moves a quest
//! goes through [`QuestBook`]: [`QuestBook::hail`], [`QuestBook::say`],
//! [`QuestBook::accept`], [`QuestBook::on_kill`], [`QuestBook::on_reach`],
//! [`QuestBook::on_discovery`].
//! Rewards (XP, coin, standing) come from `quests.json` → `rewards` through
//! [`Rules::quest_xp`], [`Rules::wage`] and [`Rules::standing_changes`].
//! Engine-free: the game, saves, co-op and tests share it.

use crate::inventory::{Goods, Thing};
use crate::load::{LoadError, Rules};
use crate::society::FactionEvent;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Where a named person stands in their town. The game resolves it in the
/// town's plan: a building of that kind (they stand at its door), a fixture
/// of that kind, the market, a gate in the town wall or the harbour ramp.
pub const POSTS: &[&str] = &[
    "inn", "hall", "temple", "smithy", "bakery", "workshop", "stable", "mill", "house", "well",
    "stall", "market", "gate", "harbour", "pineward", "archive",
];

/// A post's kind and which of them (1: the one nearest the town's middle):
/// `stall` is (stall, 1), `stall:2` the next stall out. `None`: not a post.
pub fn post_kind(post: &str) -> Option<(&str, usize)> {
    let (kind, n) = match post.split_once(':') {
        Some((k, n)) => (k, n.parse::<usize>().ok().filter(|n| *n >= 1)?),
        None => (post, 1),
    };
    POSTS.contains(&kind).then_some((kind, n))
}

/// A public keeper's doorway.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GatePost {
    /// Direction from the keeper to the clear patch reserved for it.
    pub yaw_deg: f32,
    /// The node of the one free way this keeper opens for everyone, if any: only where no
    /// other public way leads. A physical node of the loaded map, never a GM destination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

impl GatePost {
    fn valid(&self, station: &str) -> bool {
        self.yaw_deg.is_finite()
            && self.to.as_deref().is_none_or(|to| !to.trim().is_empty() && !to.starts_with("gate:") && to != station)
    }
}

/// A named person: a quest giver, a trainer, someone with something to say.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Person {
    pub id: String,
    pub name: String,
    /// What the town calls them ("Sergeant of the Yeomanry").
    #[serde(default)]
    pub title: String,
    /// Their people (`races.json` id) and body ("f" or "m").
    pub people: String,
    pub body: String,
    /// The town they live in (a place id of the continent's map).
    pub town: String,
    /// One of [`POSTS`], `venue:<id>`, `camp:<spot>` at an outpost,
    /// `event:<kind>` for who comes with a world event (their town too), or
    /// `station:<travel node>` for a public keeper, or `dungeon:<id>` for who
    /// has a post in that dungeon (their town too).
    pub post: String,
    /// The faction they belong to (`factions.json`), if any. A vendor's
    /// prices follow the player's standing with it.
    #[serde(default)]
    pub faction: Option<String>,
    /// What they sell, if they trade (`economy.json` → `trades`): talking
    /// to them opens their wares.
    #[serde(default)]
    pub trade: Option<String>,
    /// The town service they give, if any (`services.json` kinds:
    /// innkeeper, grave_keeper, banker, trainer).
    #[serde(default)]
    pub serves: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<GatePost>,
    /// For a guild master: the hall they keep (`services.json` halls).
    #[serde(default)]
    pub hall: Option<String>,
    /// What they say when hailed; `[keywords]` lead on.
    pub hail: String,
    /// The first matching greeting precedes the common hail.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub greetings: Vec<Greeting>,
    /// What they say to each keyword (lower case).
    #[serde(default)]
    pub topics: BTreeMap<String, Topic>,
}

impl Person {
    /// Public keepers work at one named physical node outside the market.
    pub fn station(&self) -> Option<&str> {
        self.named_post("station:")
    }

    pub fn venue(&self) -> Option<&str> {
        self.named_post("venue:")
    }

    pub fn underways(&self) -> Option<&str> {
        self.named_post("underways:")
    }

    /// A spot of a permanent camp (`map.json` `outpost`), which has no streets.
    pub fn camp(&self) -> Option<&str> {
        self.named_post("camp:")
    }

    /// Who comes and goes with a world event (`events.json`), at home nowhere.
    pub fn event(&self) -> Option<&str> {
        self.named_post("event:")
    }

    /// Who holds the door of a realm beyond the Veil, inside it.
    pub fn realm(&self) -> Option<&str> {
        self.named_post("realm:")
    }

    /// Who has a post in a dungeon, whose file says where (`people`).
    pub fn dungeon(&self) -> Option<&str> {
        self.named_post("dungeon:")
    }

    fn named_post(&self, prefix: &str) -> Option<&str> {
        self.post.strip_prefix(prefix).filter(|id| {
            !id.is_empty() && id.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        })
    }

    fn check_post(&self, rules: &Rules) -> Result<(), LoadError> {
        let keeper = self.serves.as_deref().map(|s| rules.service(s)).transpose()
            .map_err(|e| LoadError(format!("person `{}`: {}", self.id, e.0)))?
            .is_some_and(|s| s.gate.is_some());
        if keeper {
            let station = self.station().ok_or_else(|| {
                LoadError(format!("person `{}`: a public keeper needs station:<node>", self.id))
            })?;
            if self.trade.is_some() || self.faction.is_some() {
                return Err(LoadError(format!("person `{}`: a public keeper must be independent and do nothing but open gates", self.id)));
            }
            if self.gate.as_ref().is_some_and(|gate| gate.valid(station)) {
                return Ok(());
            }
        } else if self.gate.is_none() {
            if self.town == "cinderwick" && self.post == "diving_society" && self.id=="tilda_tin" { return Ok(()); }
            if let Some(id) = self.underways() {
                if self.town == "cinderwick" && self.id == id {
                    return Ok(());
                }
                return Err(LoadError(format!("{}: invalid Underways post", self.id)));
            }
            if self.event().is_some_and(|e| e == self.town && rules.events.ship.captain == self.id) {
                return Ok(());
            }
            if self.realm().or(self.dungeon()).is_some_and(|r| r == self.town) {
                return Ok(());
            }
            if self.venue().is_some() || self.camp().is_some() || post_kind(&self.post).is_some() {
                return Ok(());
            }
            return Err(LoadError(format!(
                "person `{}`: post `{}` is not one of {POSTS:?} or one of them with :N or venue:<id>",
                self.id, self.post
            )));
        }
        Err(LoadError(format!("person `{}`: invalid or misplaced gate", self.id)))
    }

    /// An independent stall has no standing check. Both maps and refusals point there.
    pub fn independent_merchant(&self) -> bool {
        self.trade.is_some() && self.faction.is_none()
    }
}

/// A different lead once the listener has already done the suggested job.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AfterQuest {
    pub quest: String,
    pub say: String,
}

impl AfterQuest {
    fn line<'a>(log: &QuestLog, usual: &'a str, other: &'a Option<Self>) -> &'a str {
        other
            .as_ref()
            .filter(|line| log.done.contains(&line.quest))
            .map_or(usual, |line| line.say.as_str())
    }
}

/// An answer to a keyword.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Topic {
    pub say: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub say_after: Option<AfterQuest>,
    /// The quest this topic offers.
    #[serde(default)]
    pub offer: Option<String>,
    /// Said instead once that quest is done.
    #[serde(default)]
    pub after: Option<String>,
    /// The long history this answer links to (`histories.json`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<String>,
}

/// What a quest asks before it is offered.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Requires {
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub race: Option<String>,
    #[serde(default)]
    pub standing: Option<StandingGate>,
    /// Lowest character level.
    #[serde(default)]
    pub level: u32,
    /// Quests done first.
    #[serde(default)]
    pub done: Vec<String>,
    /// One active or completed quest per choice. Abandoning frees the choice.
    #[serde(default)]
    pub choice: Option<String>,
    /// Continue after completing any one quest in this choice.
    #[serde(default)]
    pub after_choice: Option<String>,
}

/// A class can settle a hunt by questioning a witness instead.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Witness {
    pub class: String,
    pub to: String,
    pub keyword: String,
    pub reply: String,
}

/// What one step asks.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    /// Kill `count` of the `targets`, with `place` only those of the war
    /// camp there (fronts.json).
    Kill,
    /// Bring `count` of `item`. It drops from slain `targets` while the step is
    /// open (each kill one with `chance`), or, with `trophy`, is ordinary loot.
    /// The count is what the bags hold; handing the quest in takes them.
    Collect,
    /// Find the place `place`.
    Explore,
    /// Study a discovered fixture within reach, even after the finder leaves.
    Discover,
    /// Talk to the person `to` (and say `keyword`, when given).
    Talk,
    /// Hold the piece of the Loom-Key `seal` (`endgame.json`). One earned
    /// before the quest was taken counts: such a step is never waited on.
    Seal,
}

/// One step of a quest.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub kind: StepKind,
    /// The journal's line: what to do and where, in names the player can see
    /// in the game (an arrow and a mark on the map lead there too).
    pub text: String,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default = "one")]
    pub count: u32,
    /// What a collect step takes, as the bags name it ("Bone Fetish").
    #[serde(default)]
    pub item: Option<String>,
    /// Chance a kill of a target leaves one `item` on its body.
    #[serde(default = "full")]
    pub chance: f32,
    /// A collect step that takes ordinary loot: the trophies of this mob family
    /// (`loot.json` → `mob_families`; "gnoll": Gnoll Fangs). They drop at their
    /// usual odds whether or not the quest is taken. Without it, `item` is a
    /// quest thing that exists only for this step.
    #[serde(default)]
    pub trophy: Option<String>,
    /// An explore step's place, or a hunt's war camp (a place id of the
    /// continent's map).
    #[serde(default)]
    pub place: Option<String>,
    /// The map place about which `text` sends the hunter, where the hunted
    /// live elsewhere too. It guides only: every kill counts wherever it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub near: Option<String>,
    /// Stable key-source identifier in the shared world.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixture: Option<String>,
    /// A seal step's piece of the Loom-Key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seal: Option<String>,
    /// A talk step's person.
    #[serde(default)]
    pub to: Option<String>,
    /// A talk step's keyword, if the person must hear it.
    #[serde(default)]
    pub keyword: Option<String>,
    /// What the person of a talk step says when the step is done.
    #[serde(default)]
    pub reply: Option<String>,
    #[serde(default)]
    pub witnesses: Vec<Witness>,
}

fn one() -> u32 {
    1
}

/// The goods kind of things that exist only for a quest (never sold).
const QUEST_KIND: &str = "quest";

impl Thing {
    /// Only goods made for a quest must stay in the bags. Ordinary loot
    /// requested by a collect step can still be traded, stored or dropped.
    pub fn quest_only(&self) -> bool {
        matches!(self, Thing::Goods(g) if g.kind == QUEST_KIND)
    }
}

impl Step {
    pub fn witness(&self, person: &str, class: &str) -> Option<&Witness> {
        self.witnesses.iter().find(|w| w.to == person && w.class == class)
    }

    /// The quest thing this step drops: a collect step without `trophy`.
    pub fn quest_thing(&self) -> Option<Goods> {
        let name = self.item.as_ref()?;
        if self.kind != StepKind::Collect || self.trophy.is_some() {
            return None;
        }
        let slug: String = (name.chars())
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        Some(Goods {
            id: format!("quest_{slug}"),
            name: name.clone(),
            kind: QUEST_KIND.into(),
            value: 0,
            weight: 0.1,
        })
    }

    /// Whether this step is a collect step that takes `g` from the bags.
    pub fn takes(&self, g: &Goods) -> bool {
        if self.kind != StepKind::Collect {
            return false;
        }
        match &self.trophy {
            Some(f) => g.trophy_family() == Some(f.as_str()),
            None => self.quest_thing().is_some_and(|t| t.id == g.id),
        }
    }
}

fn full() -> f32 {
    1.0
}

/// What a quest can leave its hero with that is no item of the bags: it is
/// never moved, sold or lost, like the home stone.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Keepsake {
    /// Tivik's: opens the way into the dungeon whose picture one stands
    /// before (`world.json` dungeonometer).
    Dungeonometer,
    /// Forged from the four pieces (`endgame.json` access). It opens the ring
    /// of ice in the dragons' gallery.
    LoomKey,
}

impl Keepsake {
    pub fn name(self) -> &'static str {
        match self {
            Keepsake::Dungeonometer => "Dungeonometer",
            Keepsake::LoomKey => "Loom-Key",
        }
    }
}

/// A quest.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QuestDef {
    #[serde(default)]
    pub daily: bool,
    #[serde(default)]
    pub objectives: BTreeMap<String, Objective>,
    pub id: String,
    pub title: String,
    /// The quest's level: its XP and coin are paid at this level.
    pub level: u32,
    /// A reward size of `quests.json` (small, normal, big).
    pub size: String,
    /// The host additionally offers a piece of equipment for this character.
    #[serde(default)]
    pub equipment: bool,
    /// Something the character keeps for good, in a slot of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keepsake: Option<Keepsake>,
    /// A calling's lesson earned by handing this quest in at its hall.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teaches: Option<String>,
    /// Who gives it.
    pub giver: String,
    /// Who takes it back (default: the giver).
    #[serde(default)]
    pub turn_in: Option<String>,
    /// Whose standing rises when it is done.
    #[serde(default)]
    pub faction: Option<String>,
    #[serde(default)]
    pub requires: Requires,
    /// One line for the journal's list.
    pub summary: String,
    /// The giver's words when offering it (kept in the journal).
    pub offer: String,
    /// What the player carries for it, if anything ("a sealed letter").
    #[serde(default)]
    pub carries: Option<String>,
    pub steps: Vec<Step>,
    /// The journal's line once every step is done.
    pub back: String,
    /// What the turn-in person says when it is handed in.
    pub done: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_after: Option<AfterQuest>,
    /// Quests its closing words send the player to, with somebody else, beyond those that
    /// require this one ([`QuestBook::leads`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leads: Vec<String>,
    /// The journal's little ink picture (`gnoll`, `wolf`, `letter`, `eye`, ...).
    #[serde(default)]
    pub emblem: String,
}

impl QuestDef {
    /// The first step from `step` on that still asks something of a character
    /// who holds `seals`.
    fn open_from(&self, step: usize, seals: &BTreeSet<String>) -> usize {
        let held = |s: &&Step| s.kind == StepKind::Seal && s.seal.as_ref().is_some_and(|id| seals.contains(id));
        step + self.steps.iter().skip(step).take_while(held).count()
    }

    /// Stable subject of a Continue row, also replayed when confirming a
    /// reward. Several errands at one speaker can share the same spoken word.
    pub fn step_subject(&self, step: usize) -> String {
        format!("quest/{}/{step}", self.id)
    }

    /// The hand-in and completed journal share the same current lead.
    pub fn completion<'a>(&'a self, log: &QuestLog) -> &'a str {
        AfterQuest::line(log, &self.done, &self.done_after)
    }
}

/// Lines every person may need.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lines {
    /// The quest needs a higher level ("{level}" is that level).
    pub too_low: String,
    /// The quest needs another done first.
    pub not_yet: String,
    /// The player is on it already.
    pub on_it: String,
    /// A keyword the person has nothing for.
    pub unknown: String,
}

/// `data/world/<continent>/quests.json`.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QuestFile {
    #[serde(default)]
    pub note: String,
    pub lines: Lines,
    pub people: Vec<Person>,
    pub quests: Vec<QuestDef>,
    /// The long histories topics link (`histories.json` beside the file, read by `QuestBook::load`).
    #[serde(skip)]
    pub histories: Histories,
}

/// A quest under way.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct Active {
    #[serde(default)]
    pub progress: BTreeMap<String, u32>,
    /// The step it is on (`steps.len()`: every step done, back to the turn-in person).
    pub step: usize,
    /// Kills or places counted on this step; on a collect step, how many of
    /// its things the bags held when last looked at.
    pub have: u32,
}

/// A character's quests: under way and done. Saved with the character.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct QuestLog {
    /// Follow-up reminders only. Mutate only via QuestBook::put_lead_away.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    dismissed_leads: BTreeSet<String>,
    /// Personal boss credit toward the Loom-Key, independent of active errands.
    #[serde(default)]
    pub seals: BTreeSet<String>,
    #[serde(default)]
    pub paid_day: BTreeMap<String, u64>,
    #[serde(default)]
    pub active: BTreeMap<String, Active>,
    #[serde(default)]
    pub done: BTreeSet<String>,
}

/// What a quest pays.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Reward {
    pub xp: f32,
    /// Copper.
    pub coin: u64,
    /// Standing changes (faction, amount): its own, allies and enemies.
    pub standing: Vec<(String, f32)>,
}

/// Something that happened to a quest; the game shows it and pays rewards.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum News {
    Accepted {
        quest: String,
    },
    /// The count of the current step changed (a collect step's can fall:
    /// things sold or destroyed).
    Progress {
        quest: String,
        step: usize,
        have: u32,
        need: u32,
    },
    /// A step is done; `step` is the next one (`steps.len()`: back to the turn-in person).
    Advanced {
        quest: String,
        step: usize,
    },
    Completed {
        quest: String,
        reward: Reward,
    },
    Abandoned {
        quest: String,
    },
    LeadDismissed {
        quest: String,
    },
}

/// A quest thing a kill may leave on the body ([`QuestBook::drops`]).
#[derive(Clone, Debug, PartialEq)]
pub struct QuestDrop {
    pub quest: String,
    pub thing: Goods,
    /// Chance in (0, 1].
    pub chance: f32,
}

/// Why loot matters to a quest ([`QuestBook::wanted`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// A quest the character is on takes it: its title, how many of them
    /// count for it so far and how many it asks.
    Now { title: String, have: u32, need: u32 },
    /// A quest the character has not taken yet takes it: someone wants these.
    Someone,
}

/// Who is talking to a person (filled into `{name}`, `{class}`, `{people}`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Speaker {
    pub name: String,
    pub class: String,
    pub people: String,
    pub level: u32,
}

/// A person's answer.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Reply {
    pub person: String,
    /// Their words, `[keywords]` kept in brackets.
    pub text: String,
    /// The keywords in the text, in order.
    pub keywords: Vec<String>,
    /// A quest they offer now (the screen shows a choice to take it).
    pub offer: Option<String>,
    /// What talking did to quests (a talk step done, a quest handed in).
    pub news: Vec<News>,
    /// Pending turn-ins are previews. No progress or payment until confirmed.
    #[serde(default)]
    pub review: Vec<String>,
    #[serde(default)]
    pub keyword: Option<String>,
    /// A long history the answer links to (`QuestBook::history`).
    #[serde(default)]
    pub history: Option<String>,
}

/// Why a quest could not be taken.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum QuestRefusal {
    Unknown,
    TooLow(u32),
    NotYet,
    OnIt,
    Done,
    Chosen(String),
}

impl QuestRefusal {
    pub fn message(&self) -> String {
        match self {
            QuestRefusal::Unknown => "There is no such quest".into(),
            QuestRefusal::TooLow(l) => format!("Needs level {l}"),
            QuestRefusal::NotYet => "Something must be done first".into(),
            QuestRefusal::OnIt => "You are on it already".into(),
            QuestRefusal::Done => "You have done it already".into(),
            QuestRefusal::Chosen(title) => format!("You already chose {title}."),
        }
    }
}

/// The `[keywords]` of a text, lower case, in order, each once.
pub fn keywords(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut rest = text;
    while let Some(a) = rest.find('[') {
        let Some(b) = rest[a..].find(']') else { break };
        let k = rest[a + 1..a + b].trim().to_lowercase();
        if !k.is_empty() && !out.contains(&k) {
            out.push(k);
        }
        rest = &rest[a + b + 1..];
    }
    out
}

/// `text` as said to `who`.
pub fn fill(text: &str, who: &Speaker) -> String {
    text.replace("{name}", &who.name)
        .replace("{class}", &who.class)
        .replace("{people}", &who.people)
}

/// How far a quest of `level` is from a character of level `own`, to sort by:
/// of two equally far, the higher one is nearer (it still teaches something).
pub fn off_level(level: u32, own: u32) -> (u32, bool) {
    (level.abs_diff(own), level < own)
}

/// One personal sign for a speaker, shared by both maps and the world.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuestMark {
    /// Work they have now. The level is that of the quest nearest to the
    /// character's own, and the sign wears the colour a creature of that level would.
    Offer(u32),
    Talk,
    Return,
    Locked,
}

/// A continent's people and quests, checked against the rules.
#[derive(Clone, Debug)]
pub struct QuestBook {
    thresholds: BTreeMap<String, f32>,
    pub file: QuestFile,
    people: BTreeMap<String, usize>,
    quests: BTreeMap<String, usize>,
    speakers: BTreeSet<String>,
    givers: BTreeSet<String>,
    /// What leads to each quest that something leads to.
    before: BTreeMap<String, Vec<String>>,
    /// Calling → ability → index in the catalogue. Mutate only via QuestBook::index_lessons.
    lessons: BTreeMap<String, BTreeMap<String, usize>>,
}

mod validate;
mod leads;
mod lessons;
pub use leads::Lead;
pub mod below_market;
mod greetings;
pub use greetings::Greeting;
#[cfg(test)]
mod underways;
mod histories;
pub use histories::{Histories, History};
mod objectives;
pub use objectives::{Prey, Access, Destination, Goal, Objective, StandingGate};

#[cfg(test)]
fn catalogue() -> (&'static Rules, &'static QuestBook) {
    use std::sync::OnceLock;
    static BOOK: OnceLock<QuestBook> = OnceLock::new();
    let r = crate::test_rules();
    let path = solvane_base::repo::data().join("world/veridia/quests.json");
    (r, BOOK.get_or_init(|| QuestBook::load(path, r).unwrap()))
}

/// Discoverable quest sites. The game places these same identifiers.
pub mod dives;

pub mod fixtures {
    pub const NICHE: &str = "saint_veyn/niche";
    pub const REGISTER: &str = "saint_veyn/register";
    pub const BOOK: &str = "saint_veyn/ledger";
    pub const SEAL: &str = "saint_veyn/dispensary";
    pub const WATERPROOF_BOOK: &str = "shallows/waterproof_book";
    pub const TIDE_DIAL: &str = "concord/tide_dial";
    pub const DARK_COMPASS: &str = "athenaeum/dark_compass";
    pub const WHEEL: &str = "underways/wheel";
    pub const BLOOM: &str = "underways/bloom";
    pub const FREIGHT: &str = "underways/freight";
    pub const FERRY: &str = "underways/ferry";
    pub const TOWER: &str = "underways/tower";
    pub const SHUTTER: &str = "underways/shutter";
    pub const SIGNAL: &str = "underways/signal";
    pub const HEART: &str = "underways/heart";
    /// The names scratched in a cell under Thornwall.
    pub const TALLY: &str = "thornwall/tally";
    pub const OLD_SLUICE: &str = "old_sluice";
    pub const MAGS_LEDGER: &str = "undercroft_ledger";
    pub const GRUULS_TALLY: &str = "quarry_tally";
    pub const HORSE_SLUICE: &str = "horse_sluice";
    pub const WELL_OATH: &str = "ash_well_oath";
    pub const MILL_TALLY: &str = "mill_tally";
    pub const FLOUR_HOIST: &str = "flour_hoist";
    pub const BARROW_ROBBER: &str = "barrow_robber";
    pub const CHIEFS_DOOR: &str = "chiefs_door";
    pub const GATHERERS_TALLY: &str = "gatherers_tally";
    pub const ROOST_CAPSTAN: &str = "roost_capstan";
    pub const SPLIT_TOOTH_SCOUT: &str = "split_tooth_scout";
    pub const SILK_LINE: &str = "silk_line";
    pub const NAMES_LOG: &str = "names_log";
    pub const SHELF_LINE: &str = "shelf_line";
    pub const FERRYMANS_RATES: &str = "ferrymans_rates";
    pub const BELL_ROPE: &str = "bell_rope";
    pub const ANGLER_TALLY: &str = "angler_tally";
    /// What water costs since the Blood-Fang sell it.
    pub const PRICE_BOARD: &str = "grotto_prices";
    pub const ROOT_WEDGE: &str = "root_wedge";
    pub const GIANTS_SONG: &str = "quarry_song";
    /// The books of Bel-Khaz: an order for twelve nursery lamps.
    pub const LAMP_DOCKET: &str = "khaz_docket";
    pub const VALVE_LEDGER: &str = "khaz_ledger";
    pub const LAMP_MOLD: &str = "khaz_pattern";
    /// What the exiles, the Conclave, the giants and the dragons wrote about the other pieces of the key.
    pub const EXILE_WRIT: &str = "fang_writ";
    pub const KEEPERS_WARNING: &str = "fang_rule";
    pub const INDEX_CARD: &str = "conclave_index_card";
    pub const CONCLAVE_MINUTES: &str = "conclave_minutes";
    pub const TWELFTH_CHAIR: &str = "conclave_chair";
    pub const PORTERS_TALLY: &str = "hall_toll";
    pub const GUEST_LAW: &str = "sky_guest_rule";
    /// The giants' orders to the sappers under the Sky-Roost.
    pub const SIEGE_ORDER: &str = "sky_siege_order";
    /// The wreckers' book by the cook fire of Saltwick Cut.
    pub const WRECK_BOOK: &str = "saltwick_wreck_book";
    /// The cradle and the roll of Vane's Crossing.
    pub const VANE_CRADLE: &str = "vane_cradle";
    pub const VANE_ROLL: &str = "vane_roll";
    /// The three verses of the singers' stair in the Root-Maw.
    pub const MAW_VERSE_KNOT: &str = "maw_verse_knot";
    pub const MAW_VERSE_BOUGH: &str = "maw_verse_bough";
    pub const MAW_VERSE_HALL: &str = "maw_verse_hall";
    /// How the Keepers of the Sheared Spire voted, and what they were asked for.
    pub const SPIRE_ROLL: &str = "spire_roll";
    pub const SPIRE_CHART: &str = "spire_chart";
    /// What the founders of the Weeping Censer ordered every year, and under whose seal.
    pub const CENSER_ORDER_BOOK: &str = "censer_order_book";
    /// The sill of the ring of ice, on the far side.
    pub const VEIL_SILL: &str = "veil_sill";
    /// What the pilot of the Silver Sovereign wrote down in the cabin he was locked into.
    pub const PILOTS_RECKONING: &str = "sovereign_pilots_reckoning";
    /// The Cinder-Masks' tally in the Pyre-Field Catacombs, and the last page of its register.
    pub const PYRE_TALLY: &str = "pyre_tally";
    pub const PYRE_REGISTER: &str = "pyre_register";
    /// The day book and the hidden letter of Mirelle's Flooded Dig.
    pub const DIG_DAY_BOOK: &str = "dig_day_book";
    pub const SAYLES_LETTER: &str = "dig_sayle_letter";
    pub(super) const ALL: &[&str] = &[
        "thirteenth_hour/bill", "thirteenth_hour/ledger", "thirteenth_hour/volume",
        "thirteenth_hour/bowl", "thirteenth_hour/notice", "thirteenth_hour/invitation",
        EXILE_WRIT, KEEPERS_WARNING, INDEX_CARD, CONCLAVE_MINUTES, TWELFTH_CHAIR, PORTERS_TALLY, GUEST_LAW, SIEGE_ORDER, VEIL_SILL,
        LAMP_DOCKET, VALVE_LEDGER, LAMP_MOLD,
        NICHE, REGISTER, BOOK, SEAL, TIDE_DIAL, DARK_COMPASS, WATERPROOF_BOOK, WHEEL, BLOOM, FREIGHT, FERRY, TOWER,
        SHUTTER, SIGNAL, HEART, TALLY, OLD_SLUICE, MAGS_LEDGER, GRUULS_TALLY, GIANTS_SONG,
        HORSE_SLUICE, WELL_OATH, MILL_TALLY, FLOUR_HOIST, BARROW_ROBBER, CHIEFS_DOOR, FERRYMANS_RATES, BELL_ROPE, ANGLER_TALLY, PRICE_BOARD, ROOT_WEDGE, WRECK_BOOK, GATHERERS_TALLY, ROOST_CAPSTAN, SPLIT_TOOTH_SCOUT, SILK_LINE, NAMES_LOG, SHELF_LINE, VANE_CRADLE, VANE_ROLL, CENSER_ORDER_BOOK, MAW_VERSE_KNOT, MAW_VERSE_BOUGH, MAW_VERSE_HALL,
        PYRE_TALLY, PYRE_REGISTER, PILOTS_RECKONING,
        SPIRE_ROLL, SPIRE_CHART,
        DIG_DAY_BOOK, SAYLES_LETTER,
    ];
}

impl QuestBook {
    /// Reads and checks `path` (a continent's `quests.json`).
    pub fn load(path: impl AsRef<Path>, rules: &Rules) -> Result<QuestBook, LoadError> {
        // Thin generic shell, so the parsing is compiled once (see Rules::load).
        Self::load_path(path.as_ref(), rules)
    }

    fn load_path(path: &Path, rules: &Rules) -> Result<QuestBook, LoadError> {
        let mut file: QuestFile = solvane_base::files::read_json(path).map_err(LoadError)?;
        file.histories = Histories::load(&path.with_file_name("histories.json"))?;
        (Self::new(file, rules).and_then(|book| book.check_story(rules).map(|()| book)))
            .map_err(|e| LoadError(format!("{}: {}", path.display(), e.0)))
    }

    /// Checks a file's content (and the histories its topics link) against the rules.
    pub fn new(file: QuestFile, rules: &Rules) -> Result<QuestBook, LoadError> {
        let err = |m: String| Err(LoadError(m));
        let mut people = BTreeMap::new();
        for (i, p) in file.people.iter().enumerate() {
            if people.insert(p.id.clone(), i).is_some() {
                return err(format!("person `{}` twice", p.id));
            }
            if !rules.races.contains_key(&p.people) {
                return err(format!("person `{}`: unknown people `{}`", p.id, p.people));
            }
            if p.body != "f" && p.body != "m" {
                return err(format!("person `{}`: body must be \"f\" or \"m\"", p.id));
            }
            p.check_post(rules)?;
            if let Some(t) = &p.trade {
                rules
                    .trade(t)
                    .map_err(|e| LoadError(format!("person `{}`: {}", p.id, e.0)))?;
            }
            match (p.serves.as_deref(), &p.hall) {
                (Some("trainer"), Some(h)) if rules.services.halls.contains_key(h) => {}
                (Some("trainer"), _) => {
                    return err(format!(
                        "person `{}`: a trainer needs a `hall` of services.json",
                        p.id
                    ));
                }
                (_, Some(_)) => {
                    return err(format!("person `{}`: only a trainer keeps a hall", p.id))
                }
                _ => {}
            }
            if let Some(f) = &p.faction {
                rules
                    .faction(f)
                    .map_err(|e| LoadError(format!("person `{}`: {}", p.id, e.0)))?;
            }
            for (k, t) in &p.topics {
                if k.to_lowercase() != *k {
                    return err(format!("person `{}`: topic `{k}` must be lower case", p.id));
                }
                let _ = t;
            }
        }
        let mut quests = BTreeMap::new();
        for (i, q) in file.quests.iter().enumerate() {
            if quests.insert(q.id.clone(), i).is_some() {
                return err(format!("quest `{}` twice", q.id));
            }
        }
        // The host credits both ordinary creatures and named bosses by encounter id.
        let target = |id: &str| rules.creature(id).is_ok() || rules.boss(id).is_ok();
        for q in &file.quests {
            let at = |m: String| LoadError(format!("quest `{}`: {m}", q.id));
            if !people.contains_key(&q.giver) {
                return Err(at(format!("unknown giver `{}`", q.giver)));
            }
            if let Some(t) = &q.turn_in {
                if !people.contains_key(t) {
                    return Err(at(format!("unknown turn-in person `{t}`")));
                }
            }
            if !rules.quests.rewards.kill_equivalents.contains_key(&q.size) {
                return Err(at(format!("unknown reward size {}", q.size)));
            }
            if let Some(f) = &q.faction {
                rules.faction(f).map_err(|e| at(e.0))?;
            }
            if q.level == 0 || q.level > rules.progression.level_cap {
                return Err(at(format!("level {} out of range", q.level)));
            }
            for d in &q.requires.done {
                if !quests.contains_key(d) {
                    return Err(at(format!("requires unknown quest `{d}`")));
                }
            }
            for group in [&q.requires.choice, &q.requires.after_choice]
                .into_iter()
                .flatten()
            {
                if group.trim().is_empty()
                    || file
                        .quests
                        .iter()
                        .filter(|other| other.requires.choice.as_ref() == Some(group))
                        .count()
                        < 2
                    || q.requires.choice == q.requires.after_choice
                {
                    return Err(at(format!("invalid choice group `{group}`")));
                }
            }
            if q.steps.is_empty() {
                return Err(at("has no steps".into()));
            }
            for (n, s) in q.steps.iter().enumerate() {
                let at = |m: &str| LoadError(format!("quest `{}` step {n}: {m}", q.id));
                if s.count == 0 {
                    return Err(at("count 0"));
                }
                if s.fixture.is_some() && s.kind != StepKind::Discover {
                    return Err(at("only a discovery step takes a fixture"));
                }
                if s.trophy.is_some() && s.kind != StepKind::Collect {
                    return Err(at("only a collect step takes trophies"));
                }
                for w in &s.witnesses {
                    if s.kind != StepKind::Kill || !rules.classes.contains_key(&w.class) {
                        return Err(at("a witness needs a hunt and a known class"));
                    }
                    if !people
                        .get(&w.to)
                        .is_some_and(|&i| file.people[i].topics.contains_key(&w.keyword))
                    {
                        return Err(at("a witness needs a person and one of their keywords"));
                    }
                }
                match s.kind {
                    StepKind::Kill | StepKind::Collect => {
                        // Trophies drop from their whole family; targets are for the rest.
                        if s.targets.is_empty() && s.trophy.is_none() {
                            return Err(at("no targets"));
                        }
                        if let Some(t) = s.targets.iter().find(|t| !target(t)) {
                            return Err(at(&format!("`{t}` is not a bestiary creature")));
                        }
                        if s.kind == StepKind::Collect && s.item.is_none() {
                            return Err(at("a collect step needs an item"));
                        }
                        if !(s.chance > 0.0 && s.chance <= 1.0) {
                            return Err(at("chance must be in (0, 1]"));
                        }
                        if let Some(f) = &s.trophy {
                            // The journal and the bags name the same thing.
                            let name = rules.loot.mob_families.get(f).map(|x| x.trophy.as_str());
                            match name {
                                Some(n) if !n.is_empty() && Some(n) == s.item.as_deref() => {}
                                Some(n) if !n.is_empty() => {
                                    return Err(at(&format!(
                                        "family `{f}` drops `{n}`: the item must be named so"
                                    )))
                                }
                                _ => {
                                    return Err(at(&format!(
                                        "`{f}` is not a loot.json mob family with a trophy"
                                    )))
                                }
                            }
                        }
                    }
                    StepKind::Discover => {
                        if s.count != 1
                            || s.fixture.as_deref().is_none_or(|id| id.trim().is_empty())
                            || s.place.is_some()
                        {
                            return Err(at("a discovery needs one fixture and no map place"));
                        }
                    }
                    StepKind::Explore | StepKind::Seal => {
                        if s.place.is_none() {
                            return Err(at("an explore or seal step needs a place"));
                        }
                    }
                    StepKind::Talk => match &s.to {
                        Some(to) if people.contains_key(to) => {
                            if let Some(k) = &s.keyword {
                                let p = &file.people[people[to]];
                                if !p.topics.contains_key(k) {
                                    return Err(at(&format!("`{to}` has no topic `{k}`")));
                                }
                            }
                        }
                        Some(to) => return Err(at(&format!("unknown person `{to}`"))),
                        None => return Err(at("a talk step needs a person")),
                    },
                }
            }
            // Every quest can be found: its giver has a topic that offers it.
            let g = &file.people[people[&q.giver]];
            if !g
                .topics
                .values()
                .any(|t| t.offer.as_deref() == Some(q.id.as_str()))
            {
                return Err(at(format!(
                    "its giver `{}` has no topic that offers it",
                    q.giver
                )));
            }
        }
        Self::index(file, people, quests, rules)
    }

    fn index(
        file: QuestFile,
        people: BTreeMap<String, usize>,
        quests: BTreeMap<String, usize>,
        rules: &Rules,
    ) -> Result<Self, LoadError> {
        let mut book = QuestBook {
            file,
            people,
            quests,
            speakers: BTreeSet::new(),
            givers: BTreeSet::new(),
            thresholds: BTreeMap::new(),
            before: BTreeMap::new(),
            lessons: BTreeMap::new(),
        };
        book.check_histories()?;
        book.check_dialogue(rules)?;
        book.check_paths(rules)?;
        book.check_key(rules)?;
        book.check_objectives(rules)?;
        book.index_leads()?;
        book.index_lessons(rules)?;
        Ok(book)
    }

    /// Build the same dialogue index for service desks, shops and the map
    /// while checking the words a player can hear.
    fn check_dialogue(&mut self, rules: &Rules) -> Result<(), LoadError> {
        let err = |m: String| Err(LoadError(m));
        let (file, quests) = (&self.file, &self.quests);
        for q in &file.quests {
            self.givers.insert(q.giver.clone());
            self.givers.extend(q.turn_in.iter().cloned());
            self.speakers.extend(q.steps.iter().filter_map(|s| s.to.clone()));
        }
        // Every keyword a person says is one of their topics; offers name quests of theirs.
        for p in &file.people {
            let mut texts = vec![p.hail.as_str()];
            for greeting in &p.greetings {
                greeting.check(&p.id, rules, quests)?;
                texts.push(&greeting.say);
            }
            let mut alternate: Vec<_> = p.topics.values()
                .filter_map(|t| t.say_after.as_ref())
                .collect();
            texts.extend(p.topics.values().map(|t| t.say.as_str()));
            texts.extend(p.topics.values().filter_map(|t| t.after.as_deref()));
            for q in file.quests.iter() {
                for w in q
                    .steps
                    .iter()
                    .flat_map(|s| &s.witnesses)
                    .filter(|w| w.to == p.id)
                {
                    texts.push(&w.reply);
                }
                if q.turn_in.as_ref().unwrap_or(&q.giver) == &p.id {
                    texts.push(&q.done);
                    alternate.extend(&q.done_after);
                }
                for s in q
                    .steps
                    .iter()
                    .filter(|s| s.to.as_deref() == Some(p.id.as_str()))
                {
                    if let Some(r) = &s.reply {
                        texts.push(r);
                    }
                }
            }
            for line in alternate {
                if !quests.contains_key(&line.quest) || line.say.trim().is_empty() {
                    return err(format!("{}: invalid line after quest `{}`", p.id, line.quest));
                }
                texts.push(&line.say);
            }
            for t in texts {
                for k in keywords(t) {
                    if !p.topics.contains_key(&k) {
                        return err(format!(
                            "person `{}` says [{k}] but has no topic `{k}`",
                            p.id
                        ));
                    }
                }
            }
            for (k, t) in &p.topics {
                if let Some(o) = &t.offer {
                    match quests.get(o) {
                        Some(&i) if file.quests[i].giver == p.id => {}
                        Some(_) => {
                            return err(format!(
                                "person `{}` topic `{k}` offers `{o}`, which another gives",
                                p.id
                            ))
                        }
                        None => {
                            return err(format!(
                                "person `{}` topic `{k}` offers unknown quest `{o}`",
                                p.id
                            ))
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn person(&self, id: &str) -> Option<&Person> {
        self.people.get(id).map(|&i| &self.file.people[i])
    }

    /// Also include a witness who only speaks during another person's quest.
    pub fn has_talk(&self, id: &str) -> bool {
        self.person(id).is_some_and(|p| !p.topics.is_empty())
            || self.gives_quests(id)
            || self.speakers.contains(id)
    }

    /// The person gives a quest or takes one back.
    pub fn gives_quests(&self, id: &str) -> bool {
        self.givers.contains(id)
    }

    /// The person the player needs now, even when they have no jobs to offer.
    /// No marker for a later step or for an unfinished non-conversation goal.
    pub fn current_contact(&self, log: &QuestLog, id: &str) -> Option<&str> {
        let q = self.quest(id)?;
        let active = log.active.get(id)?;
        if active.ready(q) {
            Some(self.turn_in_of(q))
        } else {
            q.steps.get(active.step)?.to.as_deref()
        }
    }

    /// Current speakers and ready hand-ins take priority over service pins,
    /// even if the person has no new work to offer.
    pub fn quest_pin<'a>(&self, log: &QuestLog, level: impl Into<Access<'a>>, person: &str) -> bool {
        self.quest_mark(log, level.into(), person, false).is_some()
    }

    /// Hand-ins outrank conversations (including this calling's witnesses),
    /// then open offers, told by the one nearest to the character's level.
    /// The locked sign follows the locked rows in the speaker’s list.
    pub fn quest_mark(
        &self, log: &QuestLog, access: Access<'_>, person: &str, show_locked: bool,
    ) -> Option<QuestMark> {
        let mut talk = false;
        for (id, active) in &log.active {
            let Some(q) = self.quest(id) else { continue };
            if active.ready(q) {
                if self.turn_in_of(q) == person {
                    return Some(QuestMark::Return);
                }
            } else if let Some(step) = q.steps.get(active.step) {
                talk |= step.to.as_deref() == Some(person) || step.witness(person, access.class).is_some();
            }
        }
        if talk {
            return Some(QuestMark::Talk);
        }
        if !self.gives_quests(person) {
            return None;
        }
        let (mut offer, mut locked) = (None::<u32>, None);
        for id in self.person(person)?.topics.values().filter_map(|t| t.offer.as_deref()) {
            if self.quest(id).is_some_and(|q| !q.for_calling(access.class) || !self.unlocked(log, q)) {
                continue;
            }
            match self.can_take(log, id, access) {
                Ok(()) => {
                    let level = self.quest(id)?.level;
                    let far = |l: u32| off_level(l, access.level);
                    offer = Some(offer.map_or(level, |best| if far(level) < far(best) { level } else { best }));
                }
                Err(QuestRefusal::TooLow(_) | QuestRefusal::NotYet) if show_locked => {
                    locked = Some(QuestMark::Locked);
                }
                _ => {}
            }
        }
        offer.map(QuestMark::Offer).or(locked)
    }

    pub fn quest(&self, id: &str) -> Option<&QuestDef> {
        self.quests.get(id).map(|&i| &self.file.quests[i])
    }

    /// Every place an explore step names (the game checks them against its map).
    pub fn places(&self) -> BTreeSet<String> {
        (self.file.quests.iter())
            .flat_map(|q| q.steps.iter().flat_map(|s| [s.place.clone(), s.near.clone()]).flatten()
                .chain(q.objectives.values().filter_map(|o| match &o.goal {
                    Goal::Explore { place } => Some(place.clone()),
                    _ => None,
                })))
            .collect()
    }

    /// Every quest in the book.
    pub fn all_quests(&self) -> impl Iterator<Item = &QuestDef> {
        self.file.quests.iter()
    }

    /// Every named person.
    pub fn all_people(&self) -> impl Iterator<Item = &Person> {
        self.file.people.iter()
    }

    /// The people of a town.
    pub fn people_of<'a>(&'a self, town: &'a str) -> impl Iterator<Item = &'a Person> + 'a {
        self.file.people.iter().filter(move |p| p.town == town)
    }

    /// Who receives the finished quest, including deliveries to another person.
    pub fn turn_in_of<'a>(&self, q: &'a QuestDef) -> &'a str {
        q.turn_in.as_deref().unwrap_or(&q.giver)
    }

    fn reply(&self, person: &Person, text: &str, who: &Speaker) -> Reply {
        let text = fill(text, who);
        Reply {
            person: person.id.clone(),
            keywords: keywords(&text),
            text,
            offer: None,
            ..Reply::default()
        }
    }

    /// Whether `log` may take `quest` at `level`.
    pub fn can_take<'a>(&self, log: &QuestLog, quest: &str, level: impl Into<Access<'a>>) -> Result<(), QuestRefusal> {
        let q = self.quest(quest).ok_or(QuestRefusal::Unknown)?;
        self.eligible(log, q, level.into())?;
        if !self.unlocked(log, q) {
            return Err(QuestRefusal::NotYet);
        }
        // Derive the choice from the ordinary log, including old saves.
        // Both preview and acceptance go through this check.
        if let Some(group) = &q.requires.choice {
            if let Some(chosen) = log
                .active
                .keys()
                .chain(&log.done)
                .find(|id| self.in_choice(id, group))
            {
                return Err(QuestRefusal::Chosen(
                    self.quest(chosen).unwrap().title.clone(),
                ));
            }
        }
        Ok(())
    }

    fn in_choice(&self, id: &str, group: &str) -> bool {
        self.quest(id).is_some_and(|q| q.requires.choice.as_deref() == Some(group))
    }

    /// Whether every quest that leads up to `q` is done. Until then nobody
    /// speaks of it: no row in the giver's list, no grey sign.
    pub fn unlocked(&self, log: &QuestLog, q: &QuestDef) -> bool {
        q.requires.done.iter().all(|d| log.done.contains(d))
            && (q.requires.after_choice.as_ref()).is_none_or(|g| log.done.iter().any(|id| self.in_choice(id, g)))
    }

    /// Hailing `person`: a talk step for them is done, a quest handed in, or
    /// they greet. Rewards come with [`News::Completed`].
    pub fn hail(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        person: &str,
        who: &Speaker,
    ) -> Result<Reply, LoadError> {
        self.hail_for(rules, log, person, who, who.level.into())
    }

    pub fn hail_for(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        person: &str,
        who: &Speaker,
        access: Access<'_>,
    ) -> Result<Reply, LoadError> {
        let p = self
            .person(person)
            .ok_or_else(|| LoadError(format!("no person `{person}`")))?;
        // Resolve every ready hand-in in journal order, before ordinary dialogue.
        let ids: Vec<String> = log.active.keys().cloned().collect();
        let mut words = Vec::new();
        let day = access.day;
        let mut payments = Vec::new();
        for id in ids {
            if let Some((done, news)) = self.hand_in(rules, log, p, &id, day)? {
                words.push(done);
                payments.push(news);
            }
        }
        if !payments.is_empty() {
            let mut r = self.reply(p, &words.join("\n\n"), who);
            r.news = payments;
            return Ok(r);
        }
        if let Some(r) = self.talk_step(rules, log, p, None, who) {
            return self.then_hand_in(rules, log, p, r, who, access.day);
        }
        if let Some(line) = p.greeting(rules, self, log, who, access) {
            let words = if line.alone { line.say.clone() } else { format!("{} {}", line.say, p.hail) };
            return Ok(self.reply(p, &words, who));
        }
        Ok(self.reply(p, &p.hail, who))
    }

    /// Saying `keyword` to `person`.
    pub fn say(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        person: &str,
        keyword: &str,
        who: &Speaker,
    ) -> Result<Reply, LoadError> {
        self.say_for(rules, log, person, keyword, who, who.level.into())
    }

    pub fn say_for(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        person: &str,
        keyword: &str,
        who: &Speaker,
        access: Access<'_>,
    ) -> Result<Reply, LoadError> {
        let p = self
            .person(person)
            .ok_or_else(|| LoadError(format!("no person `{person}`")))?;
        let k = keyword.trim().to_lowercase();
        if let Some(r) = self.talk_step(rules, log, p, Some(&k), who) {
            return self.then_hand_in(rules, log, p, r, who, access.day);
        }
        let Some(t) = p.topics.get(&k) else {
            return Ok(self.reply(p, &self.file.lines.unknown, who));
        };
        let say = AfterQuest::line(log, &t.say, &t.say_after);
        let Some(offer) = &t.offer else {
            let mut r = self.reply(p, say, who);
            r.history = t.history.clone();
            return Ok(r);
        };
        match self.can_take(log, offer, access) {
            Ok(()) => {
                let mut r = self.reply(p, say, who);
                r.offer = Some(offer.clone());
                Ok(r)
            }
            Err(QuestRefusal::Done) => Ok(self.reply(p, t.after.as_deref().unwrap_or(say), who)),
            Err(QuestRefusal::OnIt) => Ok(self.reply(p, &self.file.lines.on_it, who)),
            Err(why @ QuestRefusal::Chosen(_)) => Ok(self.reply(p, &why.message(), who)),
            Err(QuestRefusal::TooLow(l)) => Ok(self.reply(
                p,
                &self.file.lines.too_low.replace("{level}", &l.to_string()),
                who,
            )),
            Err(_) => Ok(self.reply(p, &self.file.lines.not_yet, who)),
        }
    }

    /// The first active quest whose current step is talking to `p` (with
    /// `keyword`, when the step wants one) moves on.
    fn talk_step(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        p: &Person,
        keyword: Option<&str>,
        who: &Speaker,
    ) -> Option<Reply> {
        let hit = log.active.iter().find_map(|(id, a)| {
            let q = self.quest(id)?;
            let s = q.steps.get(a.step)?;
            // The named route is bound to this exact journal step. Validate
            // the recipient and the witness's class just as for spoken topics.
            let selected = keyword.is_some_and(|k| k.starts_with("quest/") && k == q.step_subject(a.step));
            let fits = s.kind == StepKind::Talk
                && s.to.as_deref() == Some(p.id.as_str())
                && (selected || s.keyword.as_deref() == keyword);
            if fits {
                return Some((id.clone(), s.reply.clone()));
            }
            // The host's Speaker carries the displayed class name. Resolve
            // the data id here and use the same advancement and hand-in.
            let w = s.witnesses.iter().find(|w| {
                w.to == p.id
                    && (selected || keyword == Some(w.keyword.as_str()))
                    && rules
                        .classes
                        .get(&w.class)
                        .is_some_and(|c| c.name == who.class)
            })?;
            Some((id.clone(), Some(w.reply.clone())))
        })?;
        let (id, reply) = hit;
        let news = self.advance(log, &id);
        let mut r = self.reply(p, reply.as_deref().unwrap_or(&p.hail), who);
        r.news = news;
        Some(r)
    }

    /// Hands `id` in to `p` when every step is done and `p` takes it back.
    fn hand_in(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        p: &Person,
        id: &str,
        day: u64,
    ) -> Result<Option<(String, News)>, LoadError> {
        let Some(q) = self.quest(id) else {
            return Ok(None);
        };
        let ready = log.active.get(id).is_some_and(|a| a.ready(q));
        if !ready || self.turn_in_of(q) != p.id {
            return Ok(None);
        }
        let reward = self.payout(rules, q, log.active.get(id))?;
        if q.daily {
            log.paid_day.insert(id.to_owned(), day);
        }
        log.active.remove(id);
        log.done.insert(id.to_string());
        Ok(Some((
            q.completion(log).to_owned(),
            News::Completed {
                quest: id.to_string(),
                reward,
            },
        )))
    }

    /// A talk step done with `p` may finish its quest at once (when `p` takes it back).
    fn then_hand_in(
        &self,
        rules: &Rules,
        log: &mut QuestLog,
        p: &Person,
        mut r: Reply,
        who: &Speaker,
        day: u64,
    ) -> Result<Reply, LoadError> {
        let ids: Vec<String> = (r.news.iter())
            .filter_map(|n| match n {
                News::Advanced { quest, .. } => Some(quest.clone()),
                _ => None,
            })
            .collect();
        for id in ids {
            if let Some((done, news)) = self.hand_in(rules, log, p, &id, day)? {
                r.text = format!("{} {}", r.text, fill(&done, who));
                r.keywords = keywords(&r.text);
                r.news.push(news);
            }
        }
        Ok(r)
    }

    fn advance(&self, log: &mut QuestLog, id: &str) -> Vec<News> {
        let q = self.quest(id).expect("advancing a known quest");
        let a = log.active.get_mut(id).expect("advancing an active quest");
        a.step = q.open_from(a.step + 1, &log.seals);
        a.have = 0;
        if a.step >= q.steps.len() && !a.ready(q) {
            return vec![News::Progress { quest: id.into(), step: a.step, have: 1, need: 1 }];
        }
        vec![News::Advanced {
            quest: id.to_string(),
            step: a.step,
        }]
    }

    /// Takes `quest`.
    pub fn accept<'a>(
        &self,
        log: &mut QuestLog,
        quest: &str,
        level: impl Into<Access<'a>>,
    ) -> Result<News, QuestRefusal> {
        self.can_take(log, quest, level)?;
        let q = self.quest(quest).expect("checked by can_take");
        let step = q.open_from(0, &log.seals);
        log.active.insert(quest.to_string(), Active { step, ..Active::default() });
        Ok(News::Accepted {
            quest: quest.to_string(),
        })
    }

    /// Gives `quest` up (it may be taken again).
    pub fn abandon(&self, log: &mut QuestLog, quest: &str) -> Option<News> {
        log.active.remove(quest)?;
        // Giving up a job should never replace it with a reminder to take it.
        self.put_lead_away(log, quest);
        Some(News::Abandoned { quest: quest.to_string() })
    }

    /// The character killed (or helped kill) a `creature`: kill steps count.
    /// (Collect steps count what the bags hold: [`QuestBook::on_items`].)
    pub fn on_kill(&self, log: &mut QuestLog, creature: &str) -> Vec<News> {
        self.on_kill_of(log, creature, None)
    }

    /// The same for one of the war camp `camp`.
    pub fn on_kill_of(&self, log: &mut QuestLog, creature: &str, camp: Option<&str>) -> Vec<News> {
        let ids: Vec<String> = log.active.keys().cloned().collect();
        let mut news = vec![];
        for id in ids {
            let Some(q) = self.quest(&id) else { continue };
            let a = &log.active[&id];
            let Some(s) = q.steps.get(a.step) else {
                continue;
            };
            let here = s.place.is_none() || s.place.as_deref() == camp;
            if s.kind == StepKind::Kill && here && s.targets.iter().any(|t| t == creature) {
                news.extend(self.count(log, &id, s));
            }
        }
        news.extend(self.credit_parallel(log, |g| matches!(g, Goal::Kill { target, .. } if target == creature)));
        news
    }

    /// The quest things a slain `creature` may leave for a character with
    /// `log`: one for each collect step they are on that names it and still
    /// lacks things (`held`: how many of a step's things they have).
    pub fn drops(
        &self,
        log: &QuestLog,
        creature: &str,
        held: &dyn Fn(&Step) -> u32,
    ) -> Vec<QuestDrop> {
        let mut out = vec![];
        for (id, a) in &log.active {
            let Some(s) = self.quest(id).and_then(|q| q.steps.get(a.step)) else {
                continue;
            };
            let Some(thing) = s.quest_thing() else {
                continue;
            };
            if s.targets.iter().any(|t| t == creature) && held(s) < s.count {
                out.push(QuestDrop {
                    quest: id.clone(),
                    thing,
                    chance: s.chance,
                });
            }
        }
        out
    }

    /// The character's bags changed (or a quest was taken): collect steps
    /// count what the bags hold now (`held`: how many of a step's things).
    /// A step with enough is done; one whose things are gone again (sold,
    /// destroyed) is open again, even when the quest had moved on.
    pub fn on_items(&self, log: &mut QuestLog, held: &dyn Fn(&Step) -> u32) -> Vec<News> {
        let ids: Vec<String> = log.active.keys().cloned().collect();
        let mut news = vec![];
        for id in ids {
            let Some(q) = self.quest(&id) else { continue };
            loop {
                let a = log.active.get_mut(&id).expect("listed above");
                let lost = (q.steps.iter().take(a.step))
                    .position(|s| s.kind == StepKind::Collect && held(s) < s.count);
                if let Some(i) = lost {
                    (a.step, a.have) = (i, held(&q.steps[i]));
                    news.push(News::Progress {
                        quest: id.clone(),
                        step: i,
                        have: a.have,
                        need: q.steps[i].count,
                    });
                    break;
                }
                let Some(s) = q.steps.get(a.step) else { break };
                if s.kind != StepKind::Collect {
                    break;
                }
                let have = held(s).min(s.count);
                if have != a.have {
                    a.have = have;
                    news.push(News::Progress {
                        quest: id.clone(),
                        step: a.step,
                        have,
                        need: s.count,
                    });
                }
                if have < s.count {
                    break;
                }
                // Done; the next step may be one the bags already answer.
                news.extend(self.advance(log, &id));
            }
        }
        news
    }

    /// The collect steps of `quest`: what handing it in takes from the bags
    /// (`count` of what each [`Step::takes`]).
    pub fn takes(&self, quest: &str) -> Vec<&Step> {
        (self.quest(quest).into_iter())
            .flat_map(|q| q.steps.iter())
            .filter(|s| s.kind == StepKind::Collect)
            .collect()
    }

    /// Why `g` matters to a quest, for a character with `log`: a quest they
    /// are on takes it, or one they have not taken yet does (worth finding
    /// its giver before selling). `None` when no quest takes it any more.
    pub fn wanted(&self, log: &QuestLog, g: &Goods) -> Option<Wanted> {
        let mut someone = false;
        for q in &self.file.quests {
            let Some((i, s)) = q.steps.iter().enumerate().find(|(_, s)| s.takes(g)) else {
                continue;
            };
            if let Some(a) = log.active.get(&q.id) {
                let have = match a.step.cmp(&i) {
                    std::cmp::Ordering::Less => 0,
                    std::cmp::Ordering::Equal => a.have.min(s.count),
                    std::cmp::Ordering::Greater => s.count,
                };
                return Some(Wanted::Now {
                    title: q.title.clone(),
                    have,
                    need: s.count,
                });
            }
            someone |= !log.done.contains(&q.id);
        }
        someone.then_some(Wanted::Someone)
    }

    /// The character came to `place`. Reaching a town cannot prove a discovery.
    pub fn on_reach(&self, log: &mut QuestLog, place: &str) -> Vec<News> {
        let mut events = self.visit(log, |s| {
            s.kind == StepKind::Explore && s.place.as_deref() == Some(place)
        });
        events.extend(self.credit_parallel(log, |g| matches!(g, Goal::Explore { place: id } if id == place)));
        events
    }

    /// The character earned the piece of the Loom-Key `seal`.
    pub fn on_seal(&self, log: &mut QuestLog, seal: &str) -> Vec<News> {
        if !log.seals.insert(seal.to_owned()) {
            return vec![];
        }
        self.visit(log, |s| s.kind == StepKind::Seal && s.seal.as_deref() == Some(seal))
    }

    /// Whether `log` has taken `quest`, now or before.
    pub fn begun(&self, log: &QuestLog, quest: &str) -> bool {
        log.active.contains_key(quest) || log.done.contains(quest)
    }

    /// Only ask the host to check clues a character currently needs.
    pub fn clues<'a>(&'a self, log: &'a QuestLog) -> impl Iterator<Item = &'a str> {
        log.active.iter().flat_map(move |(id, active)| {
            self.quest(id).into_iter().flat_map(move |q| {
                q.steps.get(active.step).and_then(|s| s.fixture.as_deref()).into_iter()
                    .chain(q.objectives.iter().filter_map(move |(key, obj)| match &obj.goal {
                        Goal::Discover { fixture } if !active.met(key, obj) => Some(fixture.as_str()),
                        _ => None,
                    }))
            })
        })
    }

    /// The host has verified this character can study an open fixture.
    pub fn on_discovery(&self, log: &mut QuestLog, fixture: &str) -> Vec<News> {
        let mut events = self.visit(log, |s| {
            s.kind == StepKind::Discover && s.fixture.as_deref() == Some(fixture)
        });
        events.extend(self.credit_parallel(log, |g| matches!(g, Goal::Discover { fixture: id } if id == fixture)));
        events
    }

    fn visit(&self, log: &mut QuestLog, matches: impl Fn(&Step) -> bool) -> Vec<News> {
        // No allocation on a tick with nothing new to record.
        let hits: Vec<_> = log
            .active
            .iter()
            .filter_map(|(id, active)| {
                let step = self.quest(id)?.steps.get(active.step)?;
                matches(step).then(|| (id.clone(), step))
            })
            .collect();
        let mut news = vec![];
        for (id, step) in hits {
            news.extend(self.count(log, &id, step));
        }
        news
    }

    fn count(&self, log: &mut QuestLog, id: &str, s: &Step) -> Vec<News> {
        let a = log.active.get_mut(id).expect("counting an active quest");
        a.have += 1;
        let mut news = vec![News::Progress {
            quest: id.to_string(),
            step: a.step,
            have: a.have,
            need: s.count,
        }];
        if a.have >= s.count {
            news.extend(self.advance(log, id));
        }
        news
    }

    /// What `q` pays: XP and coin at its level, standing for its faction.
    pub fn reward(&self, rules: &Rules, q: &QuestDef) -> Result<Reward, LoadError> {
        let xp = rules.quest_xp(q.level, &q.size)?;
        let hours = rules.quests.rewards.coin_hours[&q.size] as f64;
        let coin = (rules.wage(q.level) * hours).round() as u64;
        let standing = match &q.faction {
            Some(f) => rules.standing_changes(f, FactionEvent::Quest(&q.size))?,
            None => vec![],
        };
        Ok(Reward { xp, coin, standing })
    }

    /// The journal line for where `log` stands on `quest`: the step's text
    /// with its count, or the way back.
    pub fn journal_line(&self, log: &QuestLog, quest: &str) -> Option<String> {
        let q = self.quest(quest)?;
        let a = log.active.get(quest)?;
        Some(match q.steps.get(a.step) {
            Some(s) if s.count > 1 => format!("{} ({}/{})", s.text, a.have, s.count),
            Some(s) => s.text.clone(),
            None if !a.ready(q) => q.objectives.iter()
                .find(|(key, o)| o.bonus_xp.is_none() && !a.met(key, o))
                .map_or_else(|| q.back.clone(), |(_, o)| o.text.clone()),
            None => q.back.clone(),
        })
    }
}

#[cfg(test)]
mod coast;
