//! Saves: one file per character (what its player owns, portable) and one per
//! world (the host's), as `data/session.json` says. Every file names its
//! `format`; an older file is migrated forward one step at a time, a newer
//! one refuses to load and says which versions are involved.
//!
//! Writing keeps `session.json` save.backups rotating copies (`<file>.1` is
//! the newest) and replaces the file in one rename, so a crash mid-write
//! never leaves a broken save.
//!
//! Character creation lives here too ([`Rules::new_character`]): the one
//! place the creation rules of `character.json` (which people may take which
//! class, deity, height) are checked.

use solvane_base::srgb::Srgb;
use crate::inventory::{Inventory, Owner};
use crate::load::{LoadError, Rules};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The format this game writes. Raise it with every change to a save type,
/// and add the step to [`migrate_character`] or [`migrate_world`] with a
/// fixture test.
pub const FORMAT: u32 = 12;

/// Woman or man: which of the people's bodies (Actors' `f` and `m`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Body {
    F,
    M,
}

impl Body {
    pub fn id(self) -> &'static str {
        match self {
            Body::F => "f",
            Body::M => "m",
        }
    }
}

/// Affects animation only. A preview pose never becomes a character trait.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    #[default]
    Balanced,
    Warm,
    Stoic,
    Stern,
    Mischievous,
    Melancholic,
    Fierce,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Persona {
    pub disposition: Disposition,
    /// Strength of spontaneous reactions, in percent.
    pub expressiveness: u8,
}

impl Default for Persona {
    fn default() -> Self {
        Self { disposition: Disposition::Balanced, expressiveness: 65 }
    }
}

/// How a character looks. Everything here is data the game mixes onto the
/// people's base body: nothing is locked by class (`character.json`
/// appearance).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub body: Body,
    /// Metres, inside the people's `height_m`.
    pub height_m: f32,
    /// The seed the face was rolled from (Random face), kept so a face can
    /// be rolled again the same way.
    pub face_seed: u64,
    #[serde(default)]
    pub persona: Persona,
    /// Face sliders on top of the base face, by name ("brow", "jaw", ...),
    /// in standard deviations of the people's faces (Actors' simple sliders).
    #[serde(default)]
    pub face: BTreeMap<String, f32>,
    /// Lighter (+) or darker (-) than the people's skin, -1..1.
    pub skin_tone: f32,
    /// Hair, beard and brows: groom ids of the base ("" = none, for brows the base's own).
    #[serde(default)]
    pub hair: String,
    #[serde(default)]
    pub beard: String,
    #[serde(default)]
    pub brows: String,
    /// The scanned skin the face wears (`data/looks/skins.json`; "" = the base's own).
    #[serde(default)]
    pub complexion: String,
    /// A colour of the body's own palettes (none: as the body comes).
    #[serde(with = "dye")]
    pub hair_colour: Option<Srgb>,
    #[serde(default, with = "dye")]
    pub skin_colour: Option<Srgb>,
    #[serde(with = "dye")]
    pub eye_colour: Option<Srgb>,
}

/// A colour that may be left to the body: "" in a save.
mod dye {
    use super::Srgb;
    use serde::{de::Error, Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(c: &Option<Srgb>, s: S) -> Result<S::Ok, S::Error> {
        match c {
            Some(c) => c.serialize(s),
            None => s.serialize_str(""),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Srgb>, D::Error> {
        let text = String::deserialize(d)?;
        (!text.is_empty())
            .then(|| text.parse().map_err(D::Error::custom))
            .transpose()
    }
}

/// Where a character stands.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Whereabouts {
    /// The world (a host's save) and the map in it.
    pub world: String,
    pub map: String,
    pub feet: [f32; 3],
    pub yaw_deg: f32,
}

/// Independent facts. Players can demonstrate an action before seeing a hint.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct LessonProgress {
    pub seen: bool,
    pub tried: bool,
    pub demonstrated: bool,
    pub dismissed: bool,
}

/// Stable lesson IDs. Older saves used "completed" for both actions and
/// dismissal, so that list can silence a card but cannot prove mastery.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct GuideProgress {
    #[serde(rename = "completed")]
    quiet: std::collections::BTreeSet<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    lessons: std::collections::BTreeMap<String, LessonProgress>,
    muted: bool,
}

impl GuideProgress {
    pub fn lesson(&self, id: &str) -> LessonProgress {
        self.lessons.get(id).copied().unwrap_or_default()
    }

    fn record(&mut self, id: &str) -> &mut LessonProgress {
        if !self.lessons.contains_key(id) {
            self.lessons.insert(id.to_owned(), LessonProgress::default());
        }
        self.lessons.get_mut(id).expect("recorded above")
    }

    pub fn quiet(&self, id: &str) -> bool {
        self.quiet.contains(id)
    }

    pub fn done(&self, id: &str) -> bool {
        self.lesson(id).demonstrated
    }

    pub fn see(&mut self, id: &str) {
        self.record(id).seen = true;
    }

    pub fn try_action(&mut self, id: &str) {
        self.record(id).tried = true;
    }

    pub fn retire(&mut self, id: &str, dismissed: bool) {
        if dismissed {
            self.record(id).dismissed = true;
        }
        if !self.quiet(id) {
            self.quiet.insert(id.to_owned());
        }
    }

    pub fn complete(&mut self, id: &str) {
        if !self.done(id) {
            let lesson = self.record(id);
            lesson.tried = true;
            lesson.demonstrated = true;
            self.retire(id, false);
        }
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// Start the guide again with hints enabled.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// One character: everything its player owns (`session.json`
/// ownership.character_keeps). It goes with the player into any host's world.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CharacterSave {
    pub format: u32,
    /// The game version that wrote it ("0.065").
    pub game: String,
    /// Seconds since 1970 when it was written.
    pub saved_at: u64,
    pub name: String,
    pub people: String,
    pub class: String,
    pub deity: Option<String>,
    pub level: u32,
    /// XP into the current level (`progress.rs`).
    pub xp: u64,
    /// Ashen XP Debt still owed (`death.json`).
    #[serde(default)]
    pub debt: f32,
    /// Named places already found (each pays discovery XP once).
    #[serde(default)]
    pub discovered: std::collections::BTreeSet<String>,
    /// Bosses whose guaranteed seeded reward this character has collected.
    /// Purchased riding animal. The rider always logs in on foot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mount: Option<String>,
    pub boss_rewards: std::collections::BTreeSet<String>,
    /// The land seen and the places found, for the world map (`chart.rs`).
    #[serde(default)]
    pub chart: crate::chart::Chart,
    /// Mutate only via GuideProgress.
    pub guide: GuideProgress,
    /// Quests under way and done (`quests.rs`).
    #[serde(default)]
    pub quests: crate::quests::QuestLog,
    pub look: Look,
    pub inventory: Inventory,
    /// Faction standing, by faction id.
    pub standing: BTreeMap<String, f32>,
    /// The world it was made in (`session.json` save.home_world).
    pub home_world: String,
    /// Where it was last; `None` for a new character (it starts at the map's start).
    pub place: Option<Whereabouts>,
    /// Where it gets up after dying.
    pub bind: Option<Whereabouts>,
    /// Latest living summon, also the only one in older saves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pet: Option<String>,
    /// Other living summons in cast order, oldest first. Charms and
    /// temporary processions end with the session.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_pets: Vec<String>,
    /// Stance belongs to the living summon. Never carry targets or stay
    /// coordinates into another world.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pet_stance: Option<crate::fight::PetStance>,
    /// Where it fell last and has not yet recovered (`death.json`): while
    /// it stands, the character is Tether-Fractured.
    #[serde(default)]
    pub gravestone: Option<crate::death::Gravestone>,
    /// Copper still owed for a gate to a gravestone, by the wizard who opened it on credit.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub gate_debts: std::collections::BTreeMap<String, u64>,
    /// Abilities within reach but not yet learned from a hall master.
    #[serde(default)]
    pub untrained: std::collections::BTreeSet<String>,
    /// Utilities are learned from hall masters too (0.413). A save from
    /// before has them for free: on load they go back to `untrained` once.
    #[serde(default)]
    pub utility_lessons: bool,
    /// The host's choice governs its party. Visiting another world never changes it.
    #[serde(default, skip_serializing_if = "crate::data::Challenge::is_normal")]
    pub difficulty: crate::data::Challenge,
    /// Local party members who were still with the hero at the last save.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub travelling: Vec<String>,
    /// Only used by recruit copies. Absolute seconds on the owning hero's play clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_at: Option<f64>,
    /// Seconds played.
    pub played_s: f64,
    /// The GM switch: the game master's powers (`gm.json`) are on its bar.
    #[serde(default)]
    pub gm: bool,
    /// Ability augments put on: ability id → augment ids (`augments.rs`).
    #[serde(default)]
    pub augments: crate::augments::Picks,
    /// Id of the selected class mastery. Old characters may still choose freely.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mastery: Option<String>,
    /// Saves from before runes were things (0.495): the best grade learned
    /// per priced augment. Joining turns it into runes and writes it empty.
    #[serde(default, skip_serializing_if = "crate::augments::RuneBook::is_empty")]
    pub learned_augments: crate::augments::RuneBook,
    /// Runes owed to the bags (taken out of an ability, or from an old
    /// learned book) that did not fit yet: given as soon as there is room.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owed_runes: Vec<crate::inventory::Goods>,
    /// The two action bars (`bars.rs`).
    #[serde(default)]
    pub bars: crate::bars::ActionBars,
    /// What it sold to vendors lately, newest first, to buy back (`trade.rs`).
    #[serde(default)]
    pub buyback: Vec<crate::trade::Sold>,
    /// Seconds the home stone still rested when this was written
    /// (`world.json` bind.home_stone: it rests on in real time while the
    /// character is away, counted from `saved_at`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub home_stone_rest_s: f32,
    /// Unix expiry seconds. Mutate only via Fight::saved_cooldowns.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cooldowns_until: BTreeMap<String, u64>,
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

/// A mob that is dead in a host's world, and how long until it is back.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DeadMob {
    /// Camp id (`encounters.json`) and the mob's place in the camp.
    pub camp: String,
    pub slot: usize,
    pub respawn_in_s: f32,
}

/// How a door that can be shut again stands.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DoorStand {
    Open,
    Shut,
    /// Shut, with the bar across it.
    Barred,
}

/// What came of the quarrel of a place's two sides on one visit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidesSave {
    /// Which of them the party killed somebody of.
    pub killed: [bool; 2],
    /// How many of each the other side killed.
    pub fallen: [u32; 2],
}

/// A host's world: what is alive, the clock (`session.json`
/// ownership.world_keeps).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorldSave {
    pub format: u32,
    pub game: String,
    pub saved_at: u64,
    pub name: String,
    /// World clock, seconds of play since the world was made.
    pub clock_s: f64,
    pub dead: Vec<DeadMob>,
    /// Boss ids killed for good.
    #[serde(default)]
    pub bosses_killed: Vec<String>,
    /// Permanently unlatched gates and claimed caches in this world.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opened_fixtures: Vec<String>,
    /// The doors that somebody shut again, or barred, or opened after that.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub doors: BTreeMap<String, DoorStand>,
    /// The places with two sides at war, and what came of it on the visit
    /// that goes on (`game/src/host_sides.rs`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sides: BTreeMap<String, SidesSave>,
    /// The Ossuary clock survives a visit. Water cells are disposable.
    #[serde(default)]
    pub sluice: crate::sluice::Cycle,
    /// Unspent host ticks per burning pyre. No clock runs while the world is closed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pyre_ticks: BTreeMap<String, u64>,
    /// The crews of dens that are uneasy, under alarm or know of a loss.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub crews: BTreeMap<String, crate::crew::SavedCrew>,
    /// What was taken off vendors' tables on the day it was saved (`trade.rs`).
    #[serde(default)]
    pub sold_off: Vec<crate::trade::SoldOff>,
    /// The world event under way and the craters of fallen stars.
    #[serde(default, skip_serializing_if = "crate::happenings::EventsState::is_empty")]
    pub events: crate::happenings::EventsState,
}

/// What a player picks on the creation screen.
#[derive(Clone, Debug, PartialEq)]
pub struct NewCharacter {
    pub name: String,
    pub people: String,
    pub class: String,
    pub deity: Option<String>,
    pub look: Look,
    pub world: String,
    /// Seeds the starting kit (same seed, same kit).
    pub seed: u64,
}

/// Why a save did not load or a character could not be made: one line for the player.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveError(pub String);

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SaveError {}

impl From<LoadError> for SaveError {
    fn from(e: LoadError) -> Self {
        SaveError(e.to_string())
    }
}

fn err(s: impl Into<String>) -> SaveError {
    SaveError(s.into())
}

/// A name a player may give: 3 to 16 letters, starting with a capital, with
/// at most one apostrophe or hyphen inside ("Ysolde", "Kel'tha", "Ann-Mari").
pub fn check_name(name: &str) -> Result<(), SaveError> {
    let n = name.chars().count();
    if !(3..=16).contains(&n) {
        return Err(err("A name has 3 to 16 letters."));
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or(' ');
    if !first.is_alphabetic() || !first.is_uppercase() {
        return Err(err("A name starts with a capital letter."));
    }
    let marks = name.chars().filter(|c| *c == '\'' || *c == '-').count();
    if marks > 1 || name.ends_with(['\'', '-']) {
        return Err(err("A name has at most one ' or - inside it."));
    }
    if !name
        .chars()
        .all(|c| c.is_alphabetic() || c == '\'' || c == '-')
    {
        return Err(err("A name has letters only."));
    }
    Ok(())
}

impl Rules {
    /// Classes `people` may take, in `character.json` order.
    pub fn classes_of(&self, people: &str) -> Result<&[String], LoadError> {
        Ok(&self.creation(people)?.classes)
    }

    /// Deities `people` may follow as `class`: the people's own, in the
    /// class's triads. `None` first when the class may follow no one.
    pub fn deities_of(&self, people: &str, class: &str) -> Result<Vec<Option<String>>, LoadError> {
        let r = self.creation(people)?;
        let cd =
            self.character.class_deities.get(class).ok_or_else(|| {
                LoadError(format!("character.json: class_deities has no `{class}`"))
            })?;
        let mut out = vec![];
        if cd.agnostic {
            out.push(None);
        }
        for d in &r.deities {
            let def = self
                .character
                .deities
                .iter()
                .find(|x| &x.id == d)
                .ok_or_else(|| LoadError(format!("character.json: unknown deity `{d}`")))?;
            if cd.triads.contains(&def.triad) {
                out.push(Some(d.clone()));
            }
        }
        Ok(out)
    }

    pub fn creation(&self, people: &str) -> Result<&crate::society::RaceCreation, LoadError> {
        self.character
            .races
            .get(people)
            .ok_or_else(|| LoadError(format!("character.json: no people `{people}`")))
    }

    /// A new character from what the player picked, or why not. Its kit is
    /// rolled at `character.json` start.level; standing comes from people,
    /// class and deity ([`Rules::starting_standing`]).
    pub fn new_character(
        &self,
        n: &NewCharacter,
        game: &str,
        now: u64,
    ) -> Result<CharacterSave, SaveError> {
        check_name(&n.name)?;
        let r = self.creation(&n.people)?;
        if !r.classes.contains(&n.class) {
            return Err(err(format!("A {} cannot be a {}.", n.people, n.class)));
        }
        if !self.deities_of(&n.people, &n.class)?.contains(&n.deity) {
            return Err(err(match &n.deity {
                Some(d) => format!("A {} {} cannot follow {d}.", n.people, n.class),
                None => format!("A {} must follow a deity.", n.class),
            }));
        }
        let [lo, hi] = r.height_m;
        let h = n.look.height_m;
        if !(lo - 1e-4..=hi + 1e-4).contains(&h) {
            return Err(err(format!(
                "A {} stands {lo:.2} to {hi:.2} m tall.",
                n.people
            )));
        }
        let level = self.character.start.level;
        let owner = Owner {
            class: n.class.clone(),
            level,
        };
        // Item ids start at 1 << 48; a host gives a joining guest its own range.
        // Only a plain weapon: armour comes from hunting (Arnd, 2026-12-12).
        let inventory = Inventory::new_character(self, owner, 1 << 48, n.seed)?;
        let mut standing = BTreeMap::new();
        for f in &self.factions.factions {
            let v = self.starting_standing(&n.people, &n.class, n.deity.as_deref(), &f.id)?;
            standing.insert(f.id.clone(), v);
        }
        Ok(CharacterSave {
            format: FORMAT,
            game: game.into(),
            saved_at: now,
            name: n.name.clone(),
            people: n.people.clone(),
            class: n.class.clone(),
            deity: n.deity.clone(),
            level,
            xp: 0,
            debt: 0.0,
            discovered: Default::default(),
            mount: None,
            boss_rewards: Default::default(),
            chart: Default::default(),
            guide: GuideProgress::default(),
            quests: Default::default(),
            look: n.look.clone(),
            inventory,
            standing,
            home_world: n.world.clone(),
            place: None,
            bind: None,
            pet: None,
            earlier_pets: vec![],
            pet_stance: None,
            gravestone: None,
            gate_debts: Default::default(),
            untrained: Default::default(),
            utility_lessons: true,
            difficulty: Default::default(),
            travelling: Vec::new(),
            return_at: None,
            played_s: 0.0,
            gm: false,
            augments: Default::default(),
            mastery: None,
            learned_augments: Default::default(),
            owed_runes: Default::default(),
            bars: Default::default(),
            buyback: vec![],
            home_stone_rest_s: 0.0,
            cooldowns_until: BTreeMap::new(),
        })
    }
}

// ---------------------------------------------------------------------------
// Formats and migrations
// ---------------------------------------------------------------------------

fn format_of(v: &serde_json::Value) -> Result<u32, SaveError> {
    v.get("format")
        .and_then(|f| f.as_u64())
        .map(|f| f as u32)
        .ok_or_else(|| err("This is not a Solvane save (it has no format number)."))
}

fn check_format(kind: &str, found: u32, game: &str) -> Result<(), SaveError> {
    if found > FORMAT {
        return Err(err(format!(
            "This {kind} was saved by a newer Solvane (save format {found}); this game ({game}) reads up to format {FORMAT}."
        )));
    }
    Ok(())
}

/// Brings a character file of any older format up to [`FORMAT`], one step
/// per format change.
pub fn migrate_character(
    mut v: serde_json::Value,
    game: &str,
) -> Result<serde_json::Value, SaveError> {
    let f = format_of(&v)?;
    check_format("character", f, game)?;
    if f < 2 {
        // Format 1 recorded no personal first kills. A traded sword or a
        // world kill by someone else is no evidence this character won.
        v["boss_rewards"] = serde_json::json!([]);
    }
    if f < 3 {
        // Earlier files knew which summons were on the bar, but never
        // recorded a living pet. Do not infer one from a learned spell.
        v["pet"] = serde_json::Value::Null;
    }
    if f < 5 {
        // Use the same legacy list reader as a guest's kit.
        if let Some(known) = v.get_mut("learned_augments") {
            let book: crate::augments::RuneBook = serde_json::from_value(known.take())
                .map_err(|e| err(format!("The saved runes are damaged: {e}")))?;
            *known = serde_json::json!(book);
        }
    }
    if f < 6 {
        // Earlier saves recorded no guide lessons or preference.
        v["guide"] = serde_json::json!(GuideProgress::default());
    }
    if f < 7 {
        v["difficulty"] = serde_json::json!(crate::data::Challenge::Normal);
        v["travelling"] = serde_json::json!([]);
        v["return_at"] = serde_json::Value::Null;
    }
    if f < 9 {
        if let Some(look) = v.get_mut("look").and_then(|l| l.as_object_mut()) {
            look.insert("persona".into(), serde_json::json!(Persona::default()));
        }
    }
    if f < 10 && v["people"] == "elf" {
        // Elves grow no beards any more, and the pieces are gone.
        if let Some(look) = v.get_mut("look").and_then(|l| l.as_object_mut()) {
            look.insert("beard".into(), "".into());
        }
    }
    if f < 11 {
        // Chests give no keepsakes any more, and the old ones had no use and no picture.
        let damaged = |e: serde_json::Error| err(format!("The saved things are damaged: {e}"));
        if let Some(things) = v.get_mut("inventory") {
            let mut inv: Inventory = serde_json::from_value(things.take()).map_err(damaged)?;
            inv.cash_keepsakes();
            *things = serde_json::json!(inv);
        }
        if let Some(list) = v.get_mut("buyback") {
            let mut sold: Vec<crate::trade::Sold> = serde_json::from_value(list.take()).map_err(damaged)?;
            sold.retain(|s| !s.thing.keepsake());
            *list = serde_json::json!(sold);
        }
    }
    if f < 12 {
        // A bar had eight slots: what is on it stays in place, the new ones are empty.
        let rows = v.pointer_mut("/bars/slots").and_then(|s| s.as_array_mut());
        for row in rows.into_iter().flatten().filter_map(|r| r.as_array_mut()) {
            row.resize(crate::bars::SLOTS, serde_json::Value::Null);
        }
    }
    v["format"] = FORMAT.into();
    Ok(v)
}

#[test]
fn format_eleven_bars_keep_their_places_and_gain_two_slots() {
    let mut prior = migrate_character(
        serde_json::from_str(include_str!("../tests/fixtures/character_format2.json")).unwrap(),
        "test",
    )
    .unwrap();
    prior["format"] = 11.into();
    prior["bars"] = serde_json::json!({
        "slots": [["a", null, "b", null, null, null, null, "c"], [null, null, null, null, null, null, null, "d"]],
        "known": ["a", "b", "c", "d", "taken_off"],
    });
    let mut save = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
    let places = ["a", "b", "c", "d", "taken_off"].map(|id| save.bars.find(id));
    assert_eq!(places, [Some((0, 0)), Some((0, 2)), Some((0, 7)), Some((1, 7)), None]);
    save.bars.place("e", 0, 9);
    save.bars.place("f", 1, 9);
    assert_eq!(CharacterSave::from_json(&save.to_json(), "test").unwrap(), save);
}

#[test]
fn format_ten_keepsakes_become_coin_and_nothing_else_moves() {
    let mut prior = migrate_character(
        serde_json::from_str(include_str!("../tests/fixtures/character_format2.json")).unwrap(),
        "test",
    )
    .unwrap();
    let before = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
    let goods = |id: &str, kind: &str| {
        serde_json::json!({ "id": 900, "thing": { "Goods": { "id": id, "name": id, "kind": kind, "value": 35, "weight": 0.35 } },
            "count": 2, "durability": 0.0 })
    };
    prior["format"] = 10.into();
    let free = prior["inventory"]["pack"].as_array().unwrap().iter().position(|c| c.is_null()).unwrap();
    prior["inventory"]["pack"][free] = goods("king_tin_relic", "relic");
    prior["inventory"]["pack"][free + 1] = goods("star_metal", "material");
    prior["inventory"]["vault"] = serde_json::json!([goods("king_hoard_relic", "relic"), null]);
    let sold = |kind: &str| serde_json::json!({ "thing": goods("a", kind)["thing"], "count": 1, "price": 8, "durability": 0.0 });
    prior["buyback"] = serde_json::json!([sold("relic"), sold("material")]);
    let hero = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
    assert_eq!(hero.inventory.coin(), before.inventory.coin() + 4 * 35);
    assert_eq!(hero.buyback.len(), 1);
    prior["inventory"]["pack"][free] = serde_json::Value::Null;
    prior["inventory"]["vault"] = serde_json::json!([null, null]);
    prior["inventory"]["coin"] = hero.inventory.coin().into();
    assert_eq!(hero.inventory, serde_json::from_value(prior["inventory"].take()).unwrap());
}

#[test]
fn format_nine_elves_lose_their_beards_and_nobody_else_does() {
    for (people, beard) in [("elf", ""), ("human", "Beard_Noble_VanDyke")] {
        let mut prior = migrate_character(
            serde_json::from_str(include_str!("../tests/fixtures/character_format2.json")).unwrap(),
            "test",
        )
        .unwrap();
        prior["format"] = 9.into();
        prior["people"] = people.into();
        prior["look"]["beard"] = "Beard_Noble_VanDyke".into();
        let hero = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
        assert_eq!(hero.look.beard, beard, "{people}");
    }
}

#[test]
fn format_eight_acquires_a_balanced_persona_and_saves_the_chosen_one() {
    let mut prior = migrate_character(
        serde_json::from_str(include_str!("../tests/fixtures/character_format2.json")).unwrap(),
        "test",
    ).unwrap();
    prior["format"] = 8.into();
    prior["look"].as_object_mut().unwrap().remove("persona");
    let mut hero = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
    assert_eq!(hero.look.persona, Persona::default());
    hero.look.persona = Persona { disposition: Disposition::Mischievous, expressiveness: 82 };
    assert_eq!(CharacterSave::from_json(&hero.to_json(), "test").unwrap(), hero);
}

#[test]
fn format_six_keeps_normal_difficulty_and_no_recruit_timer() {
    let mut prior = migrate_character(
        serde_json::from_str(include_str!("../tests/fixtures/character_format2.json")).unwrap(),
        "test",
    )
    .unwrap();
    prior["format"] = 6.into();
    prior.as_object_mut().unwrap().remove("difficulty");
    prior.as_object_mut().unwrap().remove("return_at");
    let mut hero = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
    assert_eq!(hero.difficulty, crate::data::Challenge::Normal);
    assert_eq!(hero.return_at, None);
    hero.difficulty = crate::data::Challenge::Legend;
    hero.return_at = Some(1234.);
    hero.travelling.push("recruit_bram".into());
    assert_eq!(
        CharacterSave::from_json(&hero.to_json(), "test").unwrap(),
        hero
    );
}

#[test]
fn format_four_learned_runes_keep_their_baseline_grade() {
    let mut prior: serde_json::Value =
        serde_json::from_str(include_str!("../tests/fixtures/character_format2.json")).unwrap();
    prior["format"] = 4.into();
    prior["learned_augments"] = serde_json::json!(["searing", "renewing"]);
    let save = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
    assert_eq!(save.format, FORMAT);
    assert_eq!(save.learned_augments.len(), 2);
    assert_eq!(
        save.learned_augments.grade("searing"),
        Some(crate::data::Rarity::Uncommon)
    );
    let current = serde_json::to_value(&save).unwrap();
    assert_eq!(current["learned_augments"]["searing"], "uncommon");
    assert_eq!(
        CharacterSave::from_json(&save.to_json(), "test").unwrap(),
        save
    );
}

/// Brings a world file of any older format up to [`FORMAT`].
pub fn migrate_world(mut v: serde_json::Value, game: &str) -> Result<serde_json::Value, SaveError> {
    let f = format_of(&v)?;
    check_format("world", f, game)?;
    if f < 4 {
        // Earlier worlds never operated the Ossuary lever.
        v["sluice"] = serde_json::json!(crate::sluice::Cycle::default());
    }
    if f < 8 {
        v["pyre_ticks"] = serde_json::json!({});
    }
    v["format"] = FORMAT.into();
    Ok(v)
}

#[test]
fn format_seven_world_starts_cold_and_keeps_open_gates() {
    let old = r#"{"format":7,"game":"test","saved_at":0,"name":"Abbey","clock_s":1.0,
        "dead":[],"opened_fixtures":["garden"]}"#;
    let world = WorldSave::from_json(old, "test").unwrap();
    assert_eq!(world.format, FORMAT);
    assert!(world.pyre_ticks.is_empty());
    assert_eq!(world.opened_fixtures, ["garden"]);
}

impl CharacterSave {
    /// Seconds the home stone still rests at `now` (seconds since 1970).
    pub fn home_stone_rest_at(&self, now: u64) -> f32 {
        let away = now.saturating_sub(self.saved_at) as f32;
        (self.home_stone_rest_s - away).max(0.0)
    }

    pub fn from_json(text: &str, game: &str) -> Result<Self, SaveError> {
        let v: serde_json::Value =
            serde_json::from_str(text).map_err(|e| err(format!("The save is damaged: {e}")))?;
        serde_json::from_value(migrate_character(v, game)?)
            .map_err(|e| err(format!("The save is damaged: {e}")))
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a save always serialises")
    }

    /// The file name for this character (its name, lower case).
    pub fn file_stem(&self) -> String {
        slug(&self.name)
    }
}

impl WorldSave {
    pub fn new(name: &str, game: &str, now: u64) -> Self {
        WorldSave {
            format: FORMAT,
            game: game.into(),
            saved_at: now,
            name: name.into(),
            clock_s: 0.0,
            dead: vec![],
            bosses_killed: vec![],
            opened_fixtures: vec![],
            doors: BTreeMap::new(),
            sides: BTreeMap::new(),
            sluice: crate::sluice::Cycle::default(),
            pyre_ticks: BTreeMap::new(),
            crews: BTreeMap::new(),
            sold_off: vec![],
            events: Default::default(),
        }
    }

    pub fn from_json(text: &str, game: &str) -> Result<Self, SaveError> {
        let v: serde_json::Value = serde_json::from_str(text)
            .map_err(|e| err(format!("The world save is damaged: {e}")))?;
        serde_json::from_value(migrate_world(v, game)?)
            .map_err(|e| err(format!("The world save is damaged: {e}")))
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a save always serialises")
    }
}

/// A file name from a character or world name: lower case letters, `'` and
/// `-` become `_`.
pub fn slug(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_lowercase().next().unwrap_or(c)
            } else {
                '_'
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Files
// ---------------------------------------------------------------------------

/// Where saves live: `characters/` and `worlds/` under one folder.
#[derive(Clone, Debug)]
pub struct SaveDir {
    pub root: PathBuf,
    /// Rotating copies kept per file (`session.json` save.backups).
    pub backups: u32,
    local_starts: Vec<crate::society::LocalStart>,
}

/// The default save folder: `SOLVANE_SAVES` if set, else `%APPDATA%\Solvane`
/// on Windows, `~/Library/Application Support/Solvane` on macOS,
/// `$XDG_DATA_HOME/solvane` or `~/.local/share/solvane` elsewhere.
pub fn default_save_root() -> PathBuf {
    if let Some(p) = std::env::var_os("SOLVANE_SAVES").filter(|p| !p.is_empty()) {
        return PathBuf::from(p);
    }
    if let Some(p) = std::env::var_os("APPDATA").filter(|p| !p.is_empty()) {
        return PathBuf::from(p).join("Solvane");
    }
    if cfg!(target_os = "macos") {
        if let Some(home) = std::env::var_os("HOME").filter(|p| !p.is_empty()) {
            return PathBuf::from(home).join("Library/Application Support/Solvane");
        }
    }
    if let Some(p) = std::env::var_os("XDG_DATA_HOME").filter(|p| !p.is_empty()) {
        return PathBuf::from(p).join("solvane");
    }
    let home = std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
    home.join(".local/share/solvane")
}

/// One saved character as the menu lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub file: PathBuf,
    /// The character, or why it does not load (the menu still shows the file).
    pub save: Result<CharacterSave, SaveError>,
}

impl SaveDir {
    pub fn new(root: impl Into<PathBuf>, rules: &Rules) -> Self {
        SaveDir {
            root: root.into(),
            backups: rules.session.save.backups,
            local_starts: rules.factions.local_starts.clone(),
        }
    }

    pub fn character_path(&self, stem: &str) -> PathBuf {
        self.root.join("characters").join(format!("{stem}.json"))
    }

    pub fn world_path(&self, stem: &str) -> PathBuf {
        self.root.join("worlds").join(format!("{stem}.json"))
    }

    /// Every character file, newest save first.
    pub fn characters(&self, game: &str) -> Vec<Listed> {
        let mut out = vec![];
        let folder = self.root.join("characters");
        let files = std::fs::read_dir(&folder)
            .and_then(|dir| dir.map(|e| Ok(e?.path())).collect::<Result<Vec<_>, _>>());
        let files = match files {
            Ok(files) => files,
            // Nobody saved yet.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return out,
            Err(e) => {
                let save = Err(err(format!("Cannot list {}: {e}", folder.display())));
                return vec![Listed { file: folder, save }];
            }
        };
        for p in files {
            if p.extension().is_some_and(|x| x == "json") {
                let save = self.read_character(&p, game);
                out.push(Listed { file: p, save });
            }
        }
        out.sort_by_key(|l| std::cmp::Reverse(l.save.as_ref().map_or(0, |s| s.saved_at)));
        out
    }

    /// Is a character of this name saved already?
    pub fn taken(&self, name: &str) -> bool {
        self.character_path(&slug(name)).exists()
    }

    pub fn save_character(&self, c: &CharacterSave) -> Result<PathBuf, SaveError> {
        let p = self.character_path(&c.file_stem());
        solvane_base::files::write_whole(&p, &c.to_json(), self.backups).map_err(err)?;
        Ok(p)
    }

    pub fn load_character(&self, stem: &str, game: &str) -> Result<CharacterSave, SaveError> {
        self.read_character(&self.character_path(stem), game)
    }

    fn read_character(&self, path: &Path, game: &str) -> Result<CharacterSave, SaveError> {
        let t = std::fs::read_to_string(path)
            .map_err(|e| err(format!("Cannot read {}: {e}", path.display())))?;
        self.decode_character(&t, game)
    }

    /// Decode character data for play. Menu, direct loads and companion
    /// copies apply the same corrections to exact old starting values.
    pub fn decode_character(&self, text: &str, game: &str) -> Result<CharacterSave, SaveError> {
        let mut c = CharacterSave::from_json(text, game)?;
        // Use the source release for every matching row, including when
        // one of the corrections below has already advanced c.game.
        if let Some(release) = c
            .game
            .strip_prefix("0.")
            .filter(|v| v.len() == 3)
            .and_then(|v| v.parse::<u16>().ok())
        {
            for start in &self.local_starts {
                if start.update_original(&mut c, release) {
                    // Retire this correction even for a direct resave outside the host.
                    c.game = game.to_owned();
                }
            }
        }
        Ok(c)
    }

    pub fn save_world(&self, w: &WorldSave) -> Result<PathBuf, SaveError> {
        let p = self.world_path(&slug(&w.name));
        solvane_base::files::write_whole(&p, &w.to_json(), self.backups).map_err(err)?;
        Ok(p)
    }

    /// The world of that name, or `None` if it was never saved.
    pub fn load_world(&self, name: &str, game: &str) -> Result<Option<WorldSave>, SaveError> {
        let p = self.world_path(&slug(name));
        if !p.exists() {
            return Ok(None);
        }
        let t = std::fs::read_to_string(&p)
            .map_err(|e| err(format!("Cannot read {}: {e}", p.display())))?;
        WorldSave::from_json(&t, game).map(Some)
    }

    /// The machine's Heirloom Chest (`economy.json` bank): shared by every
    /// character saved here, never part of a character's save.
    pub fn heirloom_path(&self) -> PathBuf {
        self.root.join("heirloom.json")
    }

    /// The Heirloom Chest's cells (empty if it was never saved).
    pub fn load_heirloom(&self) -> Result<Vec<Option<crate::inventory::Stack>>, SaveError> {
        let p = self.heirloom_path();
        if !p.exists() {
            return Ok(vec![]);
        }
        solvane_base::files::read_json(&p).map_err(err)
    }

    pub fn save_heirloom(
        &self,
        cells: &[Option<crate::inventory::Stack>],
    ) -> Result<PathBuf, SaveError> {
        let p = self.heirloom_path();
        let text = serde_json::to_string_pretty(cells).map_err(|e| err(e.to_string()))?;
        solvane_base::files::write_whole(&p, &text, self.backups).map_err(err)?;
        Ok(p)
    }

    /// Deletes a character: its file moves to `<name>.json.deleted` (the
    /// last one only), so a slip can still be undone by hand.
    pub fn delete_character(&self, stem: &str) -> Result<(), SaveError> {
        let p = self.character_path(stem);
        let to = p.with_extension("json.deleted");
        // seam-ok: puts a file aside, writes none.
        std::fs::rename(&p, &to).map_err(|e| err(format!("Cannot delete {}: {e}", p.display())))
    }
}

/// Seconds since 1970 (0 if the clock is before it).
pub fn now_s() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
