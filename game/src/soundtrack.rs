//! The background music (systems/SOUNDTRACK.md): recorded pieces that play quietly
//! under the game, picked by where the player is, with silence between them.
//!
//! Two parts. The [`Director`] decides: which piece, when it begins, when a fight
//! or live music makes it step aside, when it goes on. It knows nothing of Engine
//! and is told the state of the game every frame ([`Now`]); like the bard's music
//! it follows that state and not a memory of events. The [`Soundtrack`] plays what
//! the director asks for: each piece is a file under `assets/music/`, read while
//! it plays (Engine's `SoundStream`), on the music bus.
//!
//! Every rule is data (`data/soundtrack.json`): the lists of pieces for each land,
//! hour, town and fight, the volumes, the fades, the silences.

use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::{canopy::Grove, holds::Hold, Continent};
use solvane_areas::world::WorldMap;
use solvane_base::flat;
use solvane_rules::world::WorldFile;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// The pieces, under `assets/`.
pub const MUSIC_DIR: &str = "music";

// ---------------------------------------------------------------------------
// The data
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PlayRules {
    pub volume: f32,
    pub fade_in_s: f32,
    pub fade_out_s: f32,
    pub first_after_s: f32,
    pub fresh_min: f32,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Gaps {
    pub wild: [f32; 2],
    pub town: [f32; 2],
    pub under: [f32; 2],
    pub menu: [f32; 2],
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub settle_s: f32,
    pub under_settle_s: f32,
    pub gap_s: f32,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Combat {
    pub volume: f32,
    pub after_s: f32,
    pub fade_in_s: f32,
    pub hold_s: f32,
    pub fade_out_s: f32,
    pub resume_within_s: f32,
    pub resume_fade_s: f32,
    pub rewind_s: f32,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Live {
    pub silent_at: f32,
    pub fade_s: f32,
    pub resume_within_s: f32,
    #[serde(rename = "note")]
    _note: String,
}

/// The song of the way in: it starts as the title room's camera turns into
/// the passage in its wall, plays while the world loads, and lingers a while
/// after the player arrives before the land's music takes over.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Travel {
    pub volume: f32,
    pub fade_in_s: f32,
    pub theme_fade_s: f32,
    pub linger_s: f32,
    pub fade_out_s: f32,
    #[serde(rename = "note")]
    _note: String,
}

/// The lists of pieces of one map region.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Land {
    pub dawn: Vec<String>,
    pub day: Vec<String>,
    pub dusk: Vec<String>,
    pub night: Vec<String>,
    pub under: Vec<String>,
    pub combat: Vec<String>,
    pub under_combat: Vec<String>,
}

impl Land {
    /// Every list it plays under the sky, at any hour.
    fn open_air(&self) -> Vec<&str> {
        [&self.dawn, &self.day, &self.dusk, &self.night]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect()
    }
}

/// The lists of pieces of a named settlement or a whole culture.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Town {
    pub day: Vec<String>,
    pub night: Vec<String>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Places {
    pub town_edge_m: f32,
    pub lands: BTreeMap<String, Land>,
    pub towns: BTreeMap<String, Town>,
    pub menu: Vec<String>,
    /// The way into the world (the loading tunnel).
    pub travel: Vec<String>,
    #[serde(rename = "note")]
    _note: String,
}

/// One recorded piece: `assets/music/<id>.ogg`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub list: String,
    pub seconds: f32,
    /// How it was made (tools/music/make.py); the game does not read these.
    #[serde(rename = "kind")]
    _kind: String,
    #[serde(rename = "prompt")]
    _prompt: String,
}

/// `data/soundtrack.json`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    #[serde(rename = "note")]
    _note: String,
    pub play: PlayRules,
    pub gap_s: Gaps,
    pub change: Change,
    pub combat: Combat,
    pub live: Live,
    pub travel: Travel,
    pub places: Places,
    /// How the pieces were made; for the tool, not the game.
    #[serde(rename = "made_with")]
    _made_with: serde_json::Value,
    pub tracks: Vec<Track>,
}

/// The four phases of the world's day the lists are written for.
pub const PHASES: [&str; 4] = ["dawn", "day", "dusk", "night"];

impl Rules {
    /// Reads `data/soundtrack.json` (`root` is the game crate's folder) and
    /// checks it against itself.
    pub fn load(root: &Path) -> Result<Rules, String> {
        let path = root.join("../data/soundtrack.json");
        let rules: Rules = solvane_base::files::read_json(&path)?;
        rules
            .check()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(rules)
    }

    /// Every list that is named has pieces, every piece is in a list that is
    /// named, the numbers make sense.
    pub fn check(&self) -> Result<(), String> {
        let mut ids = BTreeSet::new();
        for t in &self.tracks {
            if !ids.insert(&t.id) {
                return Err(format!("the piece {} is there twice", t.id));
            }
            if t.seconds.is_nan() || t.seconds < 30.0 {
                return Err(format!("the piece {} is {} s long", t.id, t.seconds));
            }
        }
        let have: BTreeSet<&str> = self.tracks.iter().map(|t| t.list.as_str()).collect();
        let mut named: BTreeSet<String> = BTreeSet::new();
        let mut name = |from: &str, lists: &[String]| -> Result<(), String> {
            if lists.is_empty() {
                return Err(format!("{from} names no list"));
            }
            for l in lists {
                if !have.contains(l.as_str()) {
                    return Err(format!("{from} names the list {l}, which has no piece"));
                }
                named.insert(l.clone());
            }
            Ok(())
        };
        for (id, l) in &self.places.lands {
            for (part, lists) in [
                ("dawn", &l.dawn),
                ("day", &l.day),
                ("dusk", &l.dusk),
                ("night", &l.night),
                ("under", &l.under),
                ("combat", &l.combat),
                ("under_combat", &l.under_combat),
            ] {
                name(&format!("lands.{id}.{part}"), lists)?;
            }
        }
        for (id, t) in &self.places.towns {
            name(&format!("towns.{id}.day"), &t.day)?;
            name(&format!("towns.{id}.night"), &t.night)?;
        }
        name("menu", &self.places.menu)?;
        name("travel", &self.places.travel)?;
        if let Some(t) = self.tracks.iter().find(|t| !named.contains(&t.list)) {
            return Err(format!(
                "the piece {} is in the list {}, which no place plays",
                t.id, t.list
            ));
        }
        let unit = |name: &str, v: f32| {
            if (0.0..=1.0).contains(&v) {
                Ok(())
            } else {
                Err(format!("{name} is {v}, not in 0..1"))
            }
        };
        unit("play.volume", self.play.volume)?;
        unit("combat.volume", self.combat.volume)?;
        unit("live.silent_at", self.live.silent_at)?;
        unit("travel.volume", self.travel.volume)?;
        let g = &self.gap_s;
        for (name, [a, b]) in [
            ("wild", g.wild),
            ("town", g.town),
            ("under", g.under),
            ("menu", g.menu),
        ] {
            if a.is_nan() || b.is_nan() || a < 0.0 || b < a {
                return Err(format!("gap_s.{name} is [{a}, {b}]"));
            }
        }
        let (p, c, k, l) = (&self.play, &self.combat, &self.change, &self.live);
        let times = [
            p.fade_in_s,
            p.fade_out_s,
            p.first_after_s,
            p.fresh_min,
            k.settle_s,
            k.under_settle_s,
            k.gap_s,
            c.after_s,
            c.fade_in_s,
            c.hold_s,
            c.fade_out_s,
            c.resume_within_s,
            c.resume_fade_s,
            c.rewind_s,
            l.fade_s,
            l.resume_within_s,
            self.travel.fade_in_s,
            self.travel.theme_fade_s,
            self.travel.linger_s,
            self.travel.fade_out_s,
            self.places.town_edge_m,
        ];
        if times.iter().any(|t| t.is_nan() || *t < 0.0) {
            return Err("a time or distance is below 0".into());
        }
        Ok(())
    }

    /// Every region of the map has its music, and the world clock has no
    /// phase the lists do not know.
    pub fn check_world(&self, map: &WorldMap, world: &WorldFile) -> Result<(), String> {
        for r in &map.regions {
            if !self.places.lands.contains_key(&r.id) {
                return Err(format!(
                    "data/soundtrack.json has no music for the region {}",
                    r.id
                ));
            }
        }
        for p in &world.clock.phases {
            if !PHASES.contains(&p.id.as_str()) {
                return Err(format!(
                    "data/soundtrack.json knows no phase {} of the day",
                    p.id
                ));
            }
        }
        Ok(())
    }

    /// The pieces of a list, without `not`.
    fn in_list<'a>(
        &'a self,
        list: &'a str,
        not: Option<usize>,
    ) -> impl Iterator<Item = usize> + 'a {
        (self.tracks.iter().enumerate())
            .filter(move |(i, t)| t.list == list && Some(*i) != not)
            .map(|(i, _)| i)
    }

    /// The file of a piece, in the game crate's folder `root`.
    pub fn file(&self, root: &Path, track: usize) -> PathBuf {
        music_dir(root).join(format!("{}.ogg", self.tracks[track].id))
    }
}

fn music_dir(root: &Path) -> PathBuf {
    root.join("../assets").join(MUSIC_DIR)
}

/// The pieces of the data whose files are not there (the game does not start
/// without them: no stand-ins).
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    let Ok(rules) = Rules::load(root) else {
        return vec![root.join("../data/soundtrack.json")];
    };
    (0..rules.tracks.len())
        .map(|i| rules.file(root, i))
        .filter(|f| !f.is_file())
        .collect()
}

// ---------------------------------------------------------------------------
// What the game tells the music
// ---------------------------------------------------------------------------

/// Where the player is, as far as the music cares.
#[derive(Clone, Debug, PartialEq)]
pub enum Spot {
    /// The front end.
    Menu,
    /// Town music key (settlement id first, otherwise culture).
    Town { region: String, culture: String },
    /// Under a roof outside a town: a cave, a barrow, a dungeon.
    Under { region: String },
    /// Under the sky.
    Wild { region: String },
}

impl Spot {
    /// Follow the same city from the market to the far side of the district,
    /// even if the road changes biome or leads beneath a vault.
    pub fn at(rules: &Rules, land: &Continent, region: &str, feet: Vec3, roofed: bool) -> Spot {
        Self::in_map(
            rules,
            &land.map,
            &land.groves,
            &land.holds,
            region,
            feet,
            roofed,
        )
    }

    fn in_map(
        rules: &Rules,
        map: &WorldMap,
        groves: &[Grove],
        holds: &[Hold],
        region: &str,
        feet: Vec3,
        roofed: bool,
    ) -> Spot {
        let region = region.to_string();
        let edge = rules.places.town_edge_m;
        let district = groves
            .iter()
            .find(|g| g.contains(feet.x, feet.z) || g.path(feet.x, feet.z))
            .map(|g| g.town)
            .or_else(|| {
                holds
                    .iter()
                    .find(|h| h.contains(feet.x, feet.z))
                    .map(|h| h.town)
            });
        let town = map
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind == "settlement")
            .filter_map(|(i, p)| {
                let d = if district == Some(i) {
                    0.
                } else {
                    let d = flat::dist(p.at, feet);
                    if d >= p.footprint_m? + edge {
                        return None;
                    }
                    d
                };
                let (key, _) = rules
                    .places
                    .towns
                    .get_key_value(&p.id)
                    .or_else(|| rules.places.towns.get_key_value(p.culture.as_ref()?))?;
                Some((d, key))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match town {
            Some((_, culture)) => Spot::Town {
                region,
                culture: culture.clone(),
            },
            None if roofed => Spot::Under { region },
            None => Spot::Wild { region },
        }
    }
}

/// The state of the game the music follows, each frame.
#[derive(Clone, Debug)]
pub struct Now<'a> {
    pub spot: Spot,
    /// The world clock's phase: dawn, day, dusk or night.
    pub phase: &'a str,
    /// The player is in a fight.
    pub fight: bool,
    pub dead: bool,
    /// How much live music is heard at the player, 0..1: a bard's weave, a
    /// town band close by. The background music makes room for it.
    pub live_music: f32,
}

impl Now<'_> {
    /// The front end.
    pub fn menu() -> Now<'static> {
        Now {
            spot: Spot::Menu,
            phase: "day",
            fight: false,
            dead: false,
            live_music: 0.0,
        }
    }
}

/// The lists a spot plays.
struct Scene<'a> {
    /// At this phase of the day, in order of choice.
    calm: &'a [String],
    /// At any phase: a piece from one of these fits the place.
    fits: Vec<&'a str>,
    combat: &'a [String],
    gap: [f32; 2],
}

impl Rules {
    fn scene(&self, spot: &Spot, phase: &str) -> Scene<'_> {
        // `check_world` saw to it that every region and phase is known; a
        // spot from another map falls to the first land rather than a panic.
        let land = |region: &str| {
            (self.places.lands.get(region))
                .or_else(|| self.places.lands.values().next())
                .expect("checked: there is a land")
        };
        match spot {
            Spot::Menu => Scene {
                calm: &self.places.menu,
                fits: self.places.menu.iter().map(String::as_str).collect(),
                combat: &self.places.menu,
                gap: self.gap_s.menu,
            },
            Spot::Town { region, culture } => {
                let l = land(region);
                match self.places.towns.get(culture) {
                    Some(t) => Scene {
                        calm: if phase == "night" { &t.night } else { &t.day },
                        fits: t.day.iter().chain(&t.night).map(String::as_str).collect(),
                        combat: &l.combat,
                        gap: self.gap_s.town,
                    },
                    None => self.scene(
                        &Spot::Wild {
                            region: region.clone(),
                        },
                        phase,
                    ),
                }
            }
            Spot::Under { region } => {
                let l = land(region);
                Scene {
                    calm: &l.under,
                    fits: l.under.iter().map(String::as_str).collect(),
                    combat: &l.under_combat,
                    gap: self.gap_s.under,
                }
            }
            Spot::Wild { region } => {
                let l = land(region);
                Scene {
                    calm: match phase {
                        "dawn" => &l.dawn,
                        "dusk" => &l.dusk,
                        "night" => &l.night,
                        _ => &l.day,
                    },
                    fits: l.open_air(),
                    combat: &l.combat,
                    gap: self.gap_s.wild,
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The director
// ---------------------------------------------------------------------------

/// The two voices of the music: the piece of the place, and the battle piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Calm,
    Battle,
}

/// What plays the pieces (Engine in the game, a recorder in the tests).
pub trait Deck {
    /// Begin piece `track` of the rules at `from_s` seconds in, at `volume`,
    /// fading in over `fade_s`. The slot is silent or was stopped before.
    fn start(&mut self, slot: Slot, track: usize, from_s: f32, volume: f32, fade_s: f32);
    /// Fade the slot's piece out over `fade_s`; the slot is silent at once.
    fn stop(&mut self, slot: Slot, fade_s: f32);
    fn set_volume(&mut self, slot: Slot, volume: f32);
    /// Seconds into the slot's piece; `None` when it has ended or was stopped.
    fn at(&self, slot: Slot) -> Option<f32>;
}

/// A piece that stepped aside and may go on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    track: usize,
    at_s: f32,
    /// The director's clock when it stopped.
    since: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Calm {
    /// Silence for this many seconds more, then the next piece.
    Gap(f32),
    Playing(usize),
    Held(Held),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Battle {
    Off,
    Playing(usize),
    Held(Held),
}

/// A piece that has less than this left does not come back after a fight.
const WORTH_RESUMING_S: f32 = 20.0;

/// Decides what plays. Engine-free: it is told the game's state ([`Now`])
/// and tells a [`Deck`] what to do.
pub struct Director {
    rules: Arc<Rules>,
    /// Seconds it has run.
    clock: f64,
    rng: u64,
    /// When each piece last began, on `clock`.
    heard: Vec<Option<f64>>,
    /// The spot the music is in, and one the player has stood in for a while.
    spot: Option<Spot>,
    next_spot: Option<(Spot, f32)>,
    fight_s: f32,
    peace_s: f32,
    battle_on: bool,
    calm: Calm,
    battle: Battle,
    /// How much of its volume the live music leaves, eased.
    room: f32,
}

impl Director {
    pub fn new(rules: Arc<Rules>, seed: u64) -> Director {
        Director {
            calm: Calm::Gap(rules.play.first_after_s),
            heard: vec![None; rules.tracks.len()],
            rules,
            clock: 0.0,
            rng: seed | 1,
            spot: None,
            next_spot: None,
            fight_s: 0.0,
            peace_s: 0.0,
            battle_on: false,
            battle: Battle::Off,
            room: 1.0,
        }
    }

    fn chance(&mut self) -> f32 {
        engine::rng::unit_of_u64(crate::rng::xorshift64_star(&mut self.rng))
    }

    /// The next piece from `lists`: the first list with a piece not begun in
    /// the last `fresh_min` minutes gives one by chance; if all were heard
    /// that recently, the one heard longest ago. Never `not` (the piece that
    /// just played) while there is another.
    fn pick(&mut self, lists: &[String], not: Option<usize>) -> Option<usize> {
        let fresh_s = self.rules.play.fresh_min as f64 * 60.0;
        let rules = self.rules.clone();
        let of = |list: &String| rules.in_list(list, not).collect::<Vec<usize>>();
        for list in lists {
            let fresh: Vec<usize> = of(list)
                .into_iter()
                .filter(|i| self.heard[*i].is_none_or(|t| self.clock - t > fresh_s))
                .collect();
            if !fresh.is_empty() {
                let k = (self.chance() * fresh.len() as f32) as usize;
                return Some(fresh[k.min(fresh.len() - 1)]);
            }
        }
        (lists.iter().flat_map(of))
            .min_by(|a, b| self.heard[*a].partial_cmp(&self.heard[*b]).unwrap())
            .or(not)
    }

    fn begin(&mut self, deck: &mut impl Deck, slot: Slot, track: usize, from_s: f32, fade_s: f32) {
        let volume = self.volume(slot);
        deck.start(slot, track, from_s, volume, fade_s);
        if from_s == 0.0 {
            self.heard[track] = Some(self.clock);
        }
    }

    fn volume(&self, slot: Slot) -> f32 {
        self.room
            * match slot {
                Slot::Calm => self.rules.play.volume,
                Slot::Battle => self.rules.combat.volume,
            }
    }

    /// One frame: `dt` seconds on, with the game as it is `now`.
    pub fn step(&mut self, now: &Now, dt: f32, deck: &mut impl Deck) {
        let rules = self.rules.clone();
        let (play, combat, live) = (&rules.play, &rules.combat, &rules.live);
        self.clock += dt as f64;

        // Where the music is: the player's spot, once they have stayed.
        let changed = match &self.spot {
            None => {
                self.spot = Some(now.spot.clone());
                false
            }
            Some(s) if *s == now.spot => {
                self.next_spot = None;
                false
            }
            Some(old) => {
                let stood = match &mut self.next_spot {
                    Some((s, t)) if *s == now.spot => {
                        *t += dt;
                        *t
                    }
                    _ => {
                        self.next_spot = Some((now.spot.clone(), 0.0));
                        0.0
                    }
                };
                // A roof for a moment (an arch, a doorway) is not a cave.
                let under = |s: &Spot| matches!(s, Spot::Under { .. });
                let need = if under(&now.spot) || under(old) {
                    rules.change.under_settle_s
                } else {
                    rules.change.settle_s
                };
                let moved = stood >= need || *old == Spot::Menu;
                // Other ground with the same music (a border between two
                // lands that share their lists) is no change to the ear.
                let other_music = moved
                    && rules.scene(old, now.phase).fits != rules.scene(&now.spot, now.phase).fits;
                if moved {
                    self.spot = Some(now.spot.clone());
                    self.next_spot = None;
                }
                other_music
            }
        };
        let spot = self.spot.clone().expect("set above");
        let scene = rules.scene(&spot, now.phase);
        let fits = |track: usize| scene.fits.contains(&rules.tracks[track].list.as_str());

        // The fight, with soft edges: not for one blow, and not gone in the
        // breath between two pulls.
        if now.fight {
            self.fight_s += dt;
            self.peace_s = 0.0;
        } else {
            self.peace_s += dt;
            self.fight_s = 0.0;
        }
        if now.fight && self.fight_s >= combat.after_s {
            self.battle_on = true;
        }
        if (!now.fight && self.peace_s >= combat.hold_s) || now.dead || spot == Spot::Menu {
            self.battle_on = false;
        }

        // Live music comes first; the dead hear nothing.
        let heard_live = now.live_music.clamp(0.0, 1.0);
        let hushed = now.dead || heard_live >= live.silent_at;
        let room = if hushed { 0.0 } else { 1.0 - heard_live };
        let ease = 1.0 - (-dt * 3.0 / live.fade_s.max(0.1)).exp();
        self.room += (room - self.room) * ease;

        // The battle piece.
        let battle_open = self.battle_on && !hushed;
        match self.battle {
            Battle::Playing(track) if !battle_open => {
                self.battle = match deck.at(Slot::Battle) {
                    Some(at_s) => Battle::Held(Held {
                        track,
                        at_s,
                        since: self.clock,
                    }),
                    None => Battle::Off,
                };
                deck.stop(Slot::Battle, combat.fade_out_s);
            }
            Battle::Playing(track) => {
                if deck.at(Slot::Battle).is_none() {
                    // It ran out in a long fight: straight on with another.
                    if let Some(next) = self.pick(scene.combat, Some(track)) {
                        self.begin(deck, Slot::Battle, next, 0.0, 0.3);
                        self.battle = Battle::Playing(next);
                    }
                }
            }
            Battle::Off | Battle::Held(_) if battle_open => {
                // A fight soon after the last goes on with the same piece.
                let again = match self.battle {
                    Battle::Held(h)
                        if self.clock - h.since <= combat.resume_within_s as f64
                            && rules.tracks[h.track].seconds - h.at_s > WORTH_RESUMING_S =>
                    {
                        Some(h)
                    }
                    _ => None,
                };
                let not = match self.battle {
                    Battle::Held(h) => Some(h.track),
                    _ => None,
                };
                if let Some(h) = again {
                    self.begin(deck, Slot::Battle, h.track, h.at_s, combat.fade_in_s);
                    self.battle = Battle::Playing(h.track);
                } else if let Some(next) = self.pick(scene.combat, not) {
                    self.begin(deck, Slot::Battle, next, 0.0, combat.fade_in_s);
                    self.battle = Battle::Playing(next);
                }
            }
            _ => {}
        }

        // The piece of the place.
        let calm_open = !self.battle_on && !hushed;
        match self.calm {
            Calm::Playing(track) => match deck.at(Slot::Calm) {
                // It has ended: silence, then the next.
                None => {
                    let [a, b] = scene.gap;
                    self.calm = Calm::Gap(a + (b - a) * self.chance());
                }
                // A fight or live music: it steps aside and waits.
                Some(at_s) if !calm_open => {
                    let fade = if self.battle_on {
                        combat.fade_in_s
                    } else {
                        live.fade_s
                    };
                    deck.stop(Slot::Calm, fade);
                    self.calm = Calm::Held(Held {
                        track,
                        at_s,
                        since: self.clock,
                    });
                }
                // The player has gone where it does not belong.
                Some(_) if !fits(track) => {
                    deck.stop(Slot::Calm, play.fade_out_s);
                    self.calm = Calm::Gap(play.fade_out_s + rules.change.gap_s);
                }
                Some(_) => {}
            },
            Calm::Held(h) if calm_open => {
                let goes_on = fits(h.track)
                    && self.clock - h.since <= live.resume_within_s as f64
                    && rules.tracks[h.track].seconds - h.at_s > WORTH_RESUMING_S;
                if goes_on {
                    let from = (h.at_s - combat.rewind_s).max(0.01);
                    self.begin(deck, Slot::Calm, h.track, from, combat.resume_fade_s);
                    self.calm = Calm::Playing(h.track);
                } else {
                    self.calm = Calm::Gap(rules.change.gap_s);
                }
            }
            Calm::Gap(wait) if calm_open => {
                // New ground has its music soon, not after the old ground's silence.
                let wait = if changed {
                    wait.min(rules.change.gap_s)
                } else {
                    wait
                } - dt;
                self.calm = Calm::Gap(wait);
                if wait <= 0.0 {
                    let not = (self.heard.iter().enumerate())
                        .filter_map(|(i, t)| t.map(|t| (i, t)))
                        .max_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(i, _)| i);
                    if let Some(next) = self.pick(scene.calm, not) {
                        self.begin(deck, Slot::Calm, next, 0.0, play.fade_in_s);
                        self.calm = Calm::Playing(next);
                    }
                }
            }
            _ => {}
        }

        deck.set_volume(Slot::Calm, self.volume(Slot::Calm));
        deck.set_volume(Slot::Battle, self.volume(Slot::Battle));
    }

    /// The piece that sounds now.
    pub fn playing(&self) -> Option<&Track> {
        match (self.battle, self.calm) {
            (Battle::Playing(t), _) | (_, Calm::Playing(t)) => Some(&self.rules.tracks[t]),
            _ => None,
        }
    }

    /// Whether the battle piece is the one that sounds.
    pub fn in_battle(&self) -> bool {
        matches!(self.battle, Battle::Playing(_))
    }

    /// How many different pieces have begun.
    pub fn pieces_heard(&self) -> usize {
        self.heard.iter().flatten().count()
    }
}

// ---------------------------------------------------------------------------
// On Engine
// ---------------------------------------------------------------------------

/// A slot's piece on Engine: being opened, or sounding.
enum Voice {
    /// The file is opened on a thread of its own (the frame never waits for
    /// a disk), then it starts.
    Opening {
        stream: Receiver<EngineResult<SoundStream>>,
        from_s: f32,
        volume: f32,
        fade_s: f32,
    },
    Sounding {
        sound: SoundId,
        clock: StreamClock,
        /// The volume Engine plays it at (the director's times the player's level).
        volume: f32,
    },
}

/// The background music in the game: the [`Director`], and Engine playing
/// what it asks for.
pub struct Soundtrack {
    rules: Arc<Rules>,
    root: PathBuf,
    director: Director,
    voices: [Option<Voice>; 2],
    /// The player's music level as a gain (Settings, `options::Levels`).
    user: f32,
}

/// The director's deck for one frame: Engine's world and the voices.
struct OnEngine<'a> {
    world: &'a mut World,
    rules: &'a Rules,
    root: &'a Path,
    voices: &'a mut [Option<Voice>; 2],
    user: f32,
}

impl Deck for OnEngine<'_> {
    fn start(&mut self, slot: Slot, track: usize, from_s: f32, volume: f32, fade_s: f32) {
        self.stop(slot, 0.5);
        let path = self.rules.file(self.root, track);
        let (send, stream) = channel();
        engine::parallel::spawn_background("music stream", move || {
            send.send(SoundStream::open_at(&path, from_s)).ok();
        })
        .expect("start the music stream thread");
        self.voices[slot as usize] = Some(Voice::Opening {
            stream,
            from_s,
            volume,
            fade_s,
        });
    }

    fn stop(&mut self, slot: Slot, fade_s: f32) {
        // A piece still being opened is dropped unheard.
        if let Some(Voice::Sounding { sound, .. }) = self.voices[slot as usize].take() {
            self.world.stop_sound(sound, fade_s);
        }
    }

    fn set_volume(&mut self, slot: Slot, to: f32) {
        match &mut self.voices[slot as usize] {
            Some(Voice::Opening { volume, .. }) => *volume = to,
            Some(Voice::Sounding { sound, volume, .. })
                if (*volume - to * self.user).abs() > 1e-3 =>
            {
                *volume = to * self.user;
                self.world.audio_mut().set_volume(*sound, *volume);
            }
            _ => {}
        }
    }

    fn at(&self, slot: Slot) -> Option<f32> {
        match &self.voices[slot as usize] {
            Some(Voice::Opening { from_s, .. }) => Some(*from_s),
            Some(Voice::Sounding { sound, clock, .. }) => {
                (self.world.audio().is_playing(*sound)).then(|| clock.seconds())
            }
            None => None,
        }
    }
}

impl Soundtrack {
    /// `root` is the game crate's folder; `seed` makes each session's order its own.
    pub fn load(root: &Path, seed: u64) -> Result<Soundtrack, String> {
        let rules = Arc::new(Rules::load(root)?);
        Ok(Soundtrack {
            director: Director::new(rules.clone(), seed),
            rules,
            root: root.to_path_buf(),
            voices: [None, None],
            user: 1.0,
        })
    }

    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    /// The player's music level, 0..1 (Settings); heard from the next frame.
    pub fn set_level(&mut self, level: f32) {
        self.user = crate::options::Levels::gain(level);
    }

    /// One frame. A piece whose file cannot be played is an error: the game
    /// has no stand-in for its music.
    pub fn update(&mut self, world: &mut World, now: &Now, dt: f32) -> EngineResult<()> {
        // Pieces that were being opened begin.
        for voice in &mut self.voices {
            let Some(Voice::Opening {
                stream,
                volume,
                fade_s,
                ..
            }) = voice
            else {
                continue;
            };
            let stream = match stream.try_recv() {
                Ok(stream) => stream?,
                Err(TryRecvError::Empty) => continue,
                Err(TryRecvError::Disconnected) => {
                    return Err(EngineError::Audio(
                        "the thread opening a piece of music died".into(),
                    ))
                }
            };
            let clock = stream.clock();
            let play = PlaySound::ambient()
                .bus(Bus::Music)
                .reverb(0.0)
                .volume(*volume * self.user)
                .fade_in(*fade_s);
            *voice = Some(Voice::Sounding {
                sound: world.play_live(stream, play),
                clock,
                volume: *volume * self.user,
            });
        }
        let mut deck = OnEngine {
            world,
            rules: &self.rules,
            root: &self.root,
            voices: &mut self.voices,
            user: self.user,
        };
        self.director.step(now, dt, &mut deck);
        Ok(())
    }

    /// Fade everything out (leaving the front end for the world).
    pub fn stop(&mut self, world: &mut World, fade_s: f32) {
        for voice in &mut self.voices {
            if let Some(Voice::Sounding { sound, .. }) = voice.take() {
                world.stop_sound(sound, fade_s);
            }
        }
    }

    /// The piece that sounds now, for the verify report.
    pub fn playing(&self) -> Option<&Track> {
        self.director.playing()
    }

    pub fn in_battle(&self) -> bool {
        self.director.in_battle()
    }
}

// ---------------------------------------------------------------------------
// The song of the way in
// ---------------------------------------------------------------------------

/// What the travel song does in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TravelStep {
    Keep,
    /// The piece ran out while the world still loads: another one.
    Next,
    /// Its time is over (it lingered long enough, ran out, or a fight began).
    FadeOut,
}

/// When the travel song ends: engine-free, so the tests can run it.
#[derive(Clone, Debug, Default)]
pub struct TravelClock {
    /// Seconds in the world since the loading view went away.
    arrived_s: f32,
    over: bool,
}

impl TravelClock {
    /// One frame: `loading` while the loading view shows, `fight` when the
    /// player is in one, `ended` when the piece has run out.
    pub fn step(
        &mut self,
        rules: &Travel,
        loading: bool,
        fight: bool,
        ended: bool,
        dt: f32,
    ) -> TravelStep {
        if self.over {
            return TravelStep::Keep;
        }
        if !loading {
            self.arrived_s += dt;
        }
        if fight || (!loading && (ended || self.arrived_s >= rules.linger_s)) {
            self.over = true;
            return TravelStep::FadeOut;
        }
        if ended {
            return TravelStep::Next;
        }
        TravelStep::Keep
    }

    pub fn over(&self) -> bool {
        self.over
    }
}

/// The travel song on Engine (`places.travel`, `travel` in the data). Made by
/// the front end as the way in begins, handed to the world, which ends it.
pub struct TravelSong {
    rules: Arc<Rules>,
    root: PathBuf,
    rng: u64,
    last: Option<usize>,
    voice: Option<Voice>,
    /// The player's music level as a gain.
    user: f32,
    clock: TravelClock,
}

impl Soundtrack {
    /// Start opening travel music on a worker using the menu's loaded rules.
    pub fn travel_song(&self, seed: u64, level: f32) -> TravelSong {
        let mut song = TravelSong {
            rules: self.rules.clone(),
            root: self.root.clone(),
            rng: seed | 1,
            last: None,
            voice: None,
            user: crate::options::Levels::gain(level),
            clock: TravelClock::default(),
        };
        song.open_next();
        song
    }
}

impl TravelSong {
    /// How long the front end's theme takes to fade under it.
    pub fn theme_fade_s(&self) -> f32 {
        self.rules.travel.theme_fade_s
    }

    /// The player's music level, 0..1 (Settings).
    pub fn set_level(&mut self, level: f32) {
        self.user = crate::options::Levels::gain(level);
    }

    fn open_next(&mut self) {
        let pieces: Vec<usize> = (self.rules.places.travel.iter())
            .flat_map(|l| self.rules.in_list(l, None).collect::<Vec<_>>())
            .collect();
        let others: Vec<usize> = (pieces.iter().copied())
            .filter(|i| Some(*i) != self.last || pieces.len() == 1)
            .collect();
        let k = (crate::rng::xorshift64_star(&mut self.rng) >> 33) as usize % others.len();
        let track = others[k];
        self.last = Some(track);
        let path = self.rules.file(&self.root, track);
        let (send, stream) = channel();
        engine::parallel::spawn_background("music stream", move || {
            send.send(SoundStream::open(&path)).ok();
        })
        .expect("start the music stream thread");
        self.voice = Some(Voice::Opening {
            stream,
            from_s: 0.0,
            volume: self.rules.travel.volume,
            fade_s: self.rules.travel.fade_in_s,
        });
    }

    /// Frames continue through the passage and loading screen while the file opens.
    fn sound(&mut self, world: &mut World) -> EngineResult<()> {
        let Some(Voice::Opening {
            stream,
            volume,
            fade_s,
            ..
        }) = &self.voice
        else {
            return Ok(());
        };
        let stream = match stream.try_recv() {
            Ok(s) => s?,
            Err(TryRecvError::Empty) => return Ok(()),
            Err(TryRecvError::Disconnected) => {
                return Err(EngineError::Audio(
                    "the thread opening the travel song died".into(),
                ));
            }
        };
        let clock = stream.clock();
        let volume = *volume * self.user;
        let play = PlaySound::ambient()
            .bus(Bus::Music)
            .reverb(0.0)
            .volume(volume)
            .fade_in(*fade_s);
        self.voice = Some(Voice::Sounding {
            sound: world.play_live(stream, play),
            clock,
            volume,
        });
        Ok(())
    }

    /// One frame: `loading` while the loading view shows, `fight` when the
    /// player is in one. A file that cannot be played is an error.
    pub fn update(
        &mut self,
        world: &mut World,
        loading: bool,
        fight: bool,
        dt: f32,
    ) -> EngineResult<()> {
        if self.clock.over() {
            return Ok(());
        }
        self.sound(world)?;
        let ended = match &mut self.voice {
            Some(Voice::Sounding { sound, volume, .. }) => {
                let to = self.rules.travel.volume * self.user;
                if (*volume - to).abs() > 1e-3 {
                    *volume = to;
                    world.audio_mut().set_volume(*sound, to);
                }
                !world.audio().is_playing(*sound)
            }
            _ => false,
        };
        match self
            .clock
            .step(&self.rules.travel, loading, fight, ended, dt)
        {
            TravelStep::Keep => {}
            TravelStep::Next => self.open_next(),
            TravelStep::FadeOut => {
                if let Some(Voice::Sounding { sound, .. }) = self.voice.take() {
                    world.stop_sound(sound, self.rules.travel.fade_out_s);
                }
                self.voice = None;
            }
        }
        Ok(())
    }

    /// How much of the music it is, 0 or 1: the land's music waits for it.
    pub fn heard(&self) -> f32 {
        if self.clock.over() {
            0.0
        } else {
            1.0
        }
    }

    /// The piece, for the verify report.
    pub fn playing(&self) -> Option<&Track> {
        (!self.clock.over())
            .then_some(self.last)
            .flatten()
            .map(|i| &self.rules.tracks[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The way in: the song goes on while the world loads (another piece if
    /// one runs out), lingers after arrival, and gives way to a fight at once.
    #[test]
    fn the_travel_song_lingers_after_arrival_and_yields_to_a_fight() {
        let rules = Rules::load(solvane_base::repo::game()).unwrap();
        let t = &rules.travel;
        assert!(rules
            .places
            .travel
            .iter()
            .any(|l| rules.in_list(l, None).next().is_some()));
        let mut c = TravelClock::default();
        for _ in 0..600 {
            assert_eq!(c.step(t, true, false, false, 0.1), TravelStep::Keep);
        }
        assert_eq!(c.step(t, true, false, true, 0.1), TravelStep::Next);
        let mut s = 0.0;
        while c.step(t, false, false, false, 0.1) == TravelStep::Keep {
            s += 0.1;
            assert!(s < t.linger_s + 1.0, "it never ended");
        }
        assert!(c.over() && s >= t.linger_s - 0.2);
        let mut c = TravelClock::default();
        c.step(t, false, false, false, 0.1);
        assert_eq!(c.step(t, false, true, false, 0.1), TravelStep::FadeOut);
        let mut c = TravelClock::default();
        assert_eq!(c.step(t, false, false, true, 0.1), TravelStep::FadeOut);
    }

    /// A deck that plays in its head: pieces run by the clock and end.
    struct Fake {
        rules: Arc<Rules>,
        slots: [Option<(usize, f32, f32)>; 2],
        /// Seconds it has run, and every piece begun from its top with the time.
        clock: f32,
        log: Vec<(String, f32)>,
    }

    impl Fake {
        fn tick(&mut self, dt: f32) {
            self.clock += dt;
            for s in &mut self.slots {
                if let Some((track, at, _)) = s {
                    *at += dt;
                    if *at >= self.rules.tracks[*track].seconds {
                        *s = None;
                    }
                }
            }
        }
        fn id(&self, slot: Slot) -> Option<&str> {
            self.slots[slot as usize].map(|(t, ..)| self.rules.tracks[t].id.as_str())
        }
        fn list(&self, slot: Slot) -> Option<&str> {
            self.slots[slot as usize].map(|(t, ..)| self.rules.tracks[t].list.as_str())
        }
    }

    impl Deck for Fake {
        fn start(&mut self, slot: Slot, track: usize, from_s: f32, volume: f32, _fade_s: f32) {
            assert!(self.slots[slot as usize].is_none(), "started over a piece");
            self.slots[slot as usize] = Some((track, from_s, volume));
            if from_s == 0.0 {
                self.log
                    .push((self.rules.tracks[track].id.clone(), self.clock));
            }
        }
        fn stop(&mut self, slot: Slot, _fade_s: f32) {
            self.slots[slot as usize] = None;
        }
        fn set_volume(&mut self, slot: Slot, volume: f32) {
            if let Some(s) = &mut self.slots[slot as usize] {
                s.2 = volume;
            }
        }
        fn at(&self, slot: Slot) -> Option<f32> {
            self.slots[slot as usize].map(|s| s.1)
        }
    }

    struct Bench {
        director: Director,
        deck: Fake,
    }

    fn bench() -> Bench {
        let rules = Arc::new(Rules::load(solvane_base::repo::game()).unwrap());
        Bench {
            director: Director::new(rules.clone(), 7),
            deck: Fake {
                rules,
                slots: [None, None],
                clock: 0.0,
                log: vec![],
            },
        }
    }

    impl Bench {
        /// `seconds` of the game in the state `now`, at ten frames a second.
        fn run(&mut self, now: &Now, seconds: f32) {
            for _ in 0..(seconds * 10.0) as usize {
                self.deck.tick(0.1);
                self.director.step(now, 0.1, &mut self.deck);
            }
        }
    }

    fn wild(region: &str, phase: &'static str) -> Now<'static> {
        Now {
            spot: Spot::Wild {
                region: region.into(),
            },
            phase,
            fight: false,
            dead: false,
            live_music: 0.0,
        }
    }

    fn town(region: &str, culture: &str) -> Now<'static> {
        Now {
            spot: Spot::Town {
                region: region.into(),
                culture: culture.into(),
            },
            ..wild(region, "day")
        }
    }

    const DOWNS: &str = "suncoast_downs";

    #[test]
    fn the_data_fits_the_map_the_clock_and_the_files() {
        let rules = Rules::load(solvane_base::repo::game()).unwrap();
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let world = solvane_rules::Rules::load(solvane_base::repo::data())
            .unwrap()
            .world;
        rules.check_world(&map, &world).unwrap();
        assert_eq!(
            missing_files(solvane_base::repo::game()),
            Vec::<PathBuf>::new()
        );
        // Every culture a town of the map has is either given music or left
        // to the land on purpose.
        let quiet = ["camp", "ruin"];
        for p in map.places.iter().filter(|p| p.kind == "settlement") {
            let c = p.culture.as_deref().unwrap();
            assert!(
                rules.places.towns.contains_key(c) || quiet.contains(&c),
                "{}: no music for the culture {c}",
                p.id
            );
        }
    }

    #[test]
    fn a_piece_of_the_land_begins_and_silence_follows_it() {
        let mut b = bench();
        let now = wild(DOWNS, "day");
        b.run(&now, 1.0);
        assert_eq!(b.deck.id(Slot::Calm), None, "the first seconds are silent");
        b.run(&now, 4.0);
        assert_eq!(b.deck.list(Slot::Calm), Some("suncoast"));
        let volume = b.deck.slots[0].unwrap().2;
        assert!((volume - b.deck.rules.play.volume).abs() < 1e-3);
        // It plays out, then at least the shortest gap passes in silence.
        b.run(&now, 181.0);
        assert_eq!(b.deck.id(Slot::Calm), None);
        b.run(&now, b.deck.rules.gap_s.wild[0] - 8.0);
        assert_eq!(b.deck.id(Slot::Calm), None);
        b.run(&now, b.deck.rules.gap_s.wild[1]);
        assert!(b.deck.id(Slot::Calm).is_some());
    }

    #[test]
    #[ignore = "slow: 100 to 180 ms on a cloud container (2026-12-20)"]
    fn two_hours_on_the_downs_bring_no_piece_back_soon() {
        let mut b = bench();
        b.run(&wild(DOWNS, "day"), 7200.0);
        let log = &b.deck.log;
        assert!(log.len() >= 22, "only {} pieces in two hours", log.len());
        // The land's own pieces come first, its neighbours' after.
        assert!(log[..5].iter().all(|(id, _)| id.starts_with("suncoast_")));
        assert!(!log[5].0.starts_with("suncoast_"), "{log:?}");
        // No piece comes back before all the others have been heard.
        for run in log.windows(13) {
            let ids: BTreeSet<&String> = run.iter().map(|(id, _)| id).collect();
            assert_eq!(ids.len(), 13, "a piece came back early: {run:?}");
        }
        // Everything the downs and their two neighbours have is heard.
        let different: BTreeSet<&String> = log.iter().map(|(id, _)| id).collect();
        assert_eq!(different.len(), 13, "{different:?}");
    }

    #[test]
    fn a_fight_brings_battle_music_and_the_piece_goes_on_after() {
        let mut b = bench();
        let calm = wild(DOWNS, "day");
        let fight = Now {
            fight: true,
            ..calm.clone()
        };
        b.run(&calm, 60.0);
        let piece = b.deck.id(Slot::Calm).unwrap().to_string();
        // One blow is not a fight.
        b.run(&fight, 1.0);
        assert_eq!(b.deck.id(Slot::Battle), None);
        b.run(&fight, 20.0);
        assert_eq!(b.deck.list(Slot::Battle), Some("combat"));
        assert_eq!(b.deck.id(Slot::Calm), None, "the piece steps aside");
        assert!(b.director.in_battle());
        let battle = b.deck.id(Slot::Battle).unwrap().to_string();
        // The breath between two pulls keeps the battle piece.
        b.run(&calm, 3.0);
        assert!(b.deck.id(Slot::Battle).is_some());
        b.run(&calm, 10.0);
        assert_eq!(b.deck.id(Slot::Battle), None);
        assert_eq!(b.deck.id(Slot::Calm), Some(piece.as_str()));
        // It goes on near where it stopped (about 58 s in), not from the top.
        let at = b.deck.at(Slot::Calm).unwrap();
        assert!((55.0..75.0).contains(&at), "went on at {at}");
        // The next fight, soon after, goes on with the same battle piece.
        b.run(&fight, 10.0);
        assert_eq!(b.deck.id(Slot::Battle), Some(battle.as_str()));
        assert!(b.deck.at(Slot::Battle).unwrap() > 20.0);
        // A fight much later has a new one.
        b.run(&calm, 300.0);
        b.run(&fight, 10.0);
        assert_ne!(b.deck.id(Slot::Battle), Some(battle.as_str()));
    }

    #[test]
    fn a_town_has_its_music_after_a_while_and_a_short_visit_changes_nothing() {
        let mut b = bench();
        let downs = wild(DOWNS, "day");
        let village = town(DOWNS, "human");
        b.run(&downs, 30.0);
        let piece = b.deck.id(Slot::Calm).unwrap().to_string();
        b.run(&village, 5.0);
        b.run(&downs, 5.0);
        assert_eq!(b.deck.id(Slot::Calm), Some(piece.as_str()));
        b.run(&village, 12.0);
        assert_eq!(b.deck.id(Slot::Calm), None, "the land's piece fades");
        b.run(&village, 12.0);
        assert_eq!(b.deck.list(Slot::Calm), Some("town"));
        // Night falls: the piece plays on, the next is a night piece.
        let night = Now {
            phase: "night",
            ..village.clone()
        };
        b.run(&night, 20.0);
        assert_eq!(b.deck.list(Slot::Calm), Some("town"));
        b.run(&night, 300.0);
        assert_eq!(b.deck.list(Slot::Calm), Some("town_night"));
        // On the map: the village's ground is the town, a camp keeps the land's music.
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let at = |x: f32, z: f32, roofed| {
            Spot::in_map(
                &b.deck.rules,
                &map,
                &[],
                &[],
                DOWNS,
                Vec3::new(x, 0.0, z),
                roofed,
            )
        };
        assert_eq!(at(-1050.0, -230.0, true), village.spot);
        assert!(matches!(at(-1050.0, -100.0, false), Spot::Wild { .. }));
        assert!(matches!(at(-1050.0, -100.0, true), Spot::Under { .. }));
        assert!(matches!(at(2050.0, 750.0, false), Spot::Wild { .. }));
    }

    #[test]
    fn canopy_music_follows_the_walk_from_the_market() {
        let b = bench();
        let rules = &b.deck.rules;
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        for (town, p) in map
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.canopy.is_some())
        {
            let site = p.canopy.as_ref().unwrap();
            let entry = map
                .places
                .iter()
                .find(|q| q.id == site.approach)
                .unwrap()
                .at;
            let g = solvane_areas::continent::canopy::Grove {
                town,
                style: site.style,
                origin: site.origin(p.at, 0.),
                entry: [entry[0], 0., entry[1]],
            };
            let [x, y, z] = g.origin;
            for feet in [
                Vec3::new(p.at[0], 0., p.at[1]),
                Vec3::from_array(g.entry),
                Vec3::new(x, y + 50., z),
                Vec3::new(x + 120., y + 125., z + 380.),
            ] {
                let spot = Spot::in_map(rules, &map, &[g], &[], &p.region, feet, true);
                for phase in ["day", "night"] {
                    assert_eq!(
                        rules.scene(&spot, phase).calm[0],
                        format!("{}_{}", p.id, phase)
                    );
                }
            }
        }
    }

    #[test]
    fn music_follows_every_hold_street_and_leaves_the_wilderness_alone() {
        let b = bench();
        let rules = &b.deck.rules;
        let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        let mut count = 0;
        for (town, p) in map.places.iter().enumerate() {
            let Some(site) = &p.hold else { continue };
            count += 1;
            let h = site.place(town, p.at, 0.);
            let at = |feet| Spot::in_map(rules, &map, &[], &[h], &p.region, feet, true);
            let market = at(Vec3::new(p.at[0], 0., p.at[1]));
            for time in ["day", "night"] {
                assert_eq!(
                    rules.scene(&market, time).calm[0],
                    format!("{}_{}", p.id, time)
                );
            }
            for point in h.streets().into_iter().flatten() {
                assert_eq!(at(Vec3::from_array(point)), market);
            }
            let outside = Vec3::from_array(h.point(150., 176.));
            assert!(matches!(at(outside), Spot::Under { .. }));
        }
        assert!(count >= 3);
    }

    #[test]
    fn live_music_comes_first() {
        let mut b = bench();
        let downs = wild(DOWNS, "day");
        b.run(&downs, 30.0);
        let piece = b.deck.id(Slot::Calm).unwrap().to_string();
        // A band some way off: quieter.
        let band = Now {
            live_music: 0.4,
            ..downs.clone()
        };
        b.run(&band, 10.0);
        let volume = b.deck.slots[0].unwrap().2;
        assert!((volume - 0.6 * b.deck.rules.play.volume).abs() < 0.01);
        // The bard plays: silence, also in a fight; the piece goes on after.
        let bard = Now {
            live_music: 1.0,
            fight: true,
            ..downs.clone()
        };
        b.run(&bard, 30.0);
        assert_eq!(
            (b.deck.id(Slot::Calm), b.deck.id(Slot::Battle)),
            (None, None)
        );
        b.run(&downs, 15.0);
        assert_eq!(b.deck.id(Slot::Calm), Some(piece.as_str()));
        // The dead hear nothing.
        let dead = Now {
            dead: true,
            ..downs.clone()
        };
        b.run(&dead, 5.0);
        assert_eq!(b.deck.id(Slot::Calm), None);
    }

    /// The whole way on Engine without a sound card: the file is opened on
    /// its thread, streamed, and mixed at the low level the data asks for.
    #[test]
    #[ignore = "slow: 934 ms here, over the 100 ms fast-test limit"]
    fn a_piece_reaches_the_speakers_quietly() {
        let mut world = World::new();
        let mut music = Soundtrack::load(solvane_base::repo::game(), 3).unwrap();
        let now = wild(DOWNS, "day");
        // 20 s of the game, mixed as it goes (48 kHz without a device), in
        // blocks of one step (0.05 s, 2400 frames, stereo).
        let mut blocks: Vec<Vec<f32>> = vec![];
        for _ in 0..400 {
            music.update(&mut world, &now, 0.05).unwrap();
            world.tick_audio(0.05);
            blocks.push(world.audio_mut().render_offline(2400));
            // The mix runs far faster than a clock here: give the reader time.
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(music.playing().map(|t| t.list.as_str()), Some("suncoast"));
        let rms = |s: &[f32]| (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        // `first_after_s` (3 s) of silence before the first piece.
        let first = blocks[..40].concat();
        assert_eq!(rms(&first), 0.0, "the first seconds are silent");
        // A busy machine can let the reader fall behind the offline mix, and
        // a stream that has nothing read yet gives silence: judge the level
        // on the blocks that hold sound, not on the clock.
        let heard: Vec<f32> = (blocks[40..].iter())
            .filter(|b| b.iter().any(|v| *v != 0.0))
            .flatten()
            .copied()
            .collect();
        assert!(
            heard.len() >= 2 * 48_000 * 2,
            "only {:.1} s of sound came through",
            heard.len() as f32 / 96_000.0
        );
        // Levelled to -20 LUFS and played at 0.3: around -30 dB, never loud.
        let db = 20.0 * rms(&heard).log10();
        assert!(
            (-50.0..-24.0).contains(&db),
            "the piece plays at {db:.1} dB"
        );
        let out = blocks.concat();
        let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak < 0.35, "peak {peak}");
    }

    #[test]
    fn the_front_end_plays_the_theme_and_the_world_takes_over() {
        let mut b = bench();
        b.run(&Now::menu(), 10.0);
        assert_eq!(b.deck.id(Slot::Calm), Some("title_orrery"));
        // Arnd (2026-12-08): the orrery, a short pause, the overture, the orrery again.
        let mut order = vec!["title_orrery".to_string()];
        for _ in 0..(12 * 60 * 10) {
            b.run(&Now::menu(), 0.1);
            if let Some(id) = b.deck.id(Slot::Calm) {
                if order.last().map(String::as_str) != Some(id) {
                    order.push(id.to_string());
                }
            }
        }
        assert_eq!(
            order[..4],
            [
                "title_orrery",
                "title_heroic",
                "title_orrery",
                "title_heroic"
            ]
        );
        b.run(&wild(DOWNS, "day"), 0.2);
        assert_eq!(b.deck.id(Slot::Calm), None);
        b.run(&wild(DOWNS, "day"), 12.0);
        assert_eq!(b.deck.list(Slot::Calm), Some("suncoast"));
    }
}
