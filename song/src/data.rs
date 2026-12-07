//! `data/music.json`, read and checked once: THE place the music's tables come from.
//! A wrong value is an error that names it; nothing is guessed or replaced.

use crate::mixer::ChannelSettings;
use crate::patch::{Patch, RawPatch};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Arc;

pub const BEATS_PER_BAR: f32 = 4.0;
/// Sixteenths in a bar.
pub const STEPS: usize = 16;

pub const LANES: usize = 10;

/// A mixer channel: one instrument's place in the weave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lane {
    Dum,
    Tek,
    Jingles,
    Stab,
    Drone,
    Horns,
    Choir,
    Harp,
    Whistle,
    /// The bard's own instrument.
    Held,
}

impl Lane {
    pub const ALL: [Lane; LANES] = [
        Lane::Dum,
        Lane::Tek,
        Lane::Jingles,
        Lane::Stab,
        Lane::Drone,
        Lane::Horns,
        Lane::Choir,
        Lane::Harp,
        Lane::Whistle,
        Lane::Held,
    ];

    /// The style whose song this lane belongs to (none for the held instrument and the stab).
    pub fn style(self) -> Option<Style> {
        match self {
            Lane::Dum | Lane::Tek | Lane::Jingles | Lane::Drone => Some(Style::FireDance),
            Lane::Horns => Some(Style::Fanfare),
            Lane::Choir => Some(Style::Chorale),
            Lane::Harp => Some(Style::Canon),
            Lane::Whistle => Some(Style::Reel),
            Lane::Stab | Lane::Held => None,
        }
    }
}

pub const STYLES: usize = 5;

/// How a song improvises. Each style owns its lanes, so a style sounds once however many
/// songs ask for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    FireDance,
    Chorale,
    Reel,
    Fanfare,
    Canon,
}

impl Style {
    pub const ALL: [Style; STYLES] = [
        Style::FireDance,
        Style::Chorale,
        Style::Reel,
        Style::Fanfare,
        Style::Canon,
    ];

    /// Its name in the data file.
    pub fn key(self) -> &'static str {
        match self {
            Style::FireDance => "fire_dance",
            Style::Chorale => "chorale",
            Style::Reel => "reel",
            Style::Fanfare => "fanfare",
            Style::Canon => "canon",
        }
    }

    /// Can it carry the melody (take the spotlight)? The fire dance only accompanies.
    pub fn melodic(self) -> bool {
        self != Style::FireDance
    }

    pub fn lanes(self) -> &'static [Lane] {
        match self {
            Style::FireDance => &[Lane::Dum, Lane::Tek, Lane::Jingles, Lane::Drone],
            Style::Chorale => &[Lane::Choir],
            Style::Reel => &[Lane::Whistle],
            Style::Fanfare => &[Lane::Horns],
            Style::Canon => &[Lane::Harp],
        }
    }
}

/// A drum stroke on one sixteenth of the fire dance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Rest,
    Dum,
    SoftDum,
    Tek,
}

pub type Groove = [Stroke; STEPS];

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intensity {
    pub travel: f32,
    pub combat: f32,
    pub approach: f32,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Movements {
    pub bars_calm: Vec<u32>,
    pub bars_combat: Vec<u32>,
    pub home_keys: Vec<i32>,
    pub key_change: f32,
    pub key_moves: Vec<i32>,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spotlight {
    pub nobody_calm: f32,
    pub nobody_combat: f32,
    pub second_in_line: f32,
    pub thinning: f32,
    pub backing_floor: f32,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mix {
    pub volume_db: f32,
    pub space: f32,
    pub reverb_size: f32,
    pub reverb_damping: f32,
    pub echo_beats: f32,
    pub echo_feedback: f32,
    pub glue_threshold_db: f32,
    pub glue_ratio: f32,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleInfo {
    pub name: String,
    pub lane: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mode {
    pub name: String,
    /// The degree whose chord leads home at the end of a piece.
    pub cadence: i32,
    pub scale: Vec<i32>,
    /// How much it suits travel (1) or a fight (0).
    pub calm: f32,
    /// 8 bars of scale degrees, one chord a bar.
    pub progressions: Vec<Vec<i32>>,
}

/// An instrument the bard can hold.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    /// The item id (data/items.json).
    pub item: String,
    pub patch: Arc<Patch>,
    /// The notes a line is played in; none for a drum, which plays no line.
    pub range: Option<(i32, i32)>,
    /// A drum's second sound (the rim).
    pub rim: Option<Arc<Patch>>,
    /// How it accompanies in a town musicians' piece.
    pub backing: Backing,
    /// Only town musicians play it: not an item.
    pub prop: bool,
}

/// How an instrument accompanies a tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backing {
    /// Bass notes and strummed chords (a lute).
    Strum,
    /// Broken chords (a lyre).
    Arpeggio,
    /// A bowed fifth (a fiddle).
    Drone,
    /// Held notes (a flute, a horn).
    Long,
    /// A drum.
    Beat,
}

/// A part of a piece's form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    /// 2 bars that set the key and the pace.
    Intro,
    /// The 8-bar tune.
    A,
    /// The 8-bar second tune.
    B,
    /// 2 bars: the cadence and the last chord.
    End,
}

impl Section {
    pub fn bars(self) -> u32 {
        match self {
            Section::Intro | Section::End => 2,
            Section::A | Section::B => 8,
        }
    }
}

/// What kind of piece town musicians play.
#[derive(Clone, Debug, PartialEq)]
pub struct Mood {
    pub id: String,
    pub name: String,
    pub bpm: (f32, f32),
    /// Indices into `Music::modes`.
    pub modes: Vec<usize>,
    pub form: Vec<Section>,
    pub cells: Vec<([bool; 4], f32)>,
    /// The chance a beat only holds the note before it.
    pub hold: f32,
    /// 0..1: how busy the accompaniment and how firm the touch.
    pub energy: f32,
}

/// How town musicians are heard in the game: quietly, as part of a place.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PiecesInWorld {
    /// For each player's part, at the player.
    pub volume: f32,
    pub near_m: f32,
    pub range_m: f32,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pieces {
    pub reverb: f32,
    pub ring_out: f32,
    pub gain_db: f32,
    pub rim_gain_db: f32,
    pub world: PiecesInWorld,
    pub moods: Vec<Mood>,
}

/// What an ability sounds like in the weave when it is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gesture {
    /// A run on the held instrument.
    Run,
    /// A dissonant chord that resolves.
    Stab,
}

/// The weave in the game's world.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InWorld {
    /// Your own bard's music, straight to the speakers.
    pub volume: f32,
    /// Another player's bard, from where they stand.
    pub others_volume: f32,
    pub near_m: f32,
    pub range_m: f32,
    /// Seconds a weave goes on after its last song stopped.
    pub ring_out_s: f32,
    pub fade_s: f32,
    #[serde(rename = "note")]
    _note: String,
}

/// Everything in `data/music.json`, checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Music {
    pub bpm: f32,
    pub intensity: Intensity,
    pub movements: Movements,
    pub spotlight: Spotlight,
    /// Song (ability) id to its style.
    pub songs: BTreeMap<String, Style>,
    /// Ability id to what it sounds like when used.
    pub gestures: BTreeMap<String, Gesture>,
    pub world: InWorld,
    /// By `Style as usize`.
    pub styles: Vec<StyleInfo>,
    pub held: Vec<Held>,
    pub pieces: Pieces,
    pub mix: Mix,
    /// By `Lane as usize`.
    pub lanes: [ChannelSettings; LANES],
    pub lane_patches: Vec<Option<Arc<Patch>>>,
    pub modes: Vec<Mode>,
    pub grooves: Vec<(String, Groove)>,
    /// Indices into `grooves`.
    pub calm_grooves: Vec<usize>,
    pub resting: Groove,
    pub reel_cells: Vec<([bool; 4], f32)>,
    pub reel_cells_calm: Vec<([bool; 4], f32)>,
    pub fanfare_calls: Vec<Vec<f32>>,
    pub tunes: Vec<Vec<f32>>,
    pub cadence: Vec<f32>,
    pub figures: Vec<[usize; 8]>,
    pub veils: [i32; 4],
}

// ------------------------------------------------------------------ the file's shape

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTempo {
    bpm: f32,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSong {
    style: Style,
}

#[derive(Deserialize)]
struct RawGestures {
    #[serde(rename = "note")]
    _note: String,
    #[serde(flatten)]
    by_ability: BTreeMap<String, Gesture>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStyles {
    fire_dance: StyleInfo,
    chorale: StyleInfo,
    reel: StyleInfo,
    fanfare: StyleInfo,
    canon: StyleInfo,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHeld {
    instrument: String,
    low: Option<i32>,
    high: Option<i32>,
    rim: Option<String>,
    backing: Backing,
    #[serde(default)]
    prop: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMood {
    name: String,
    bpm: (f32, f32),
    modes: Vec<String>,
    form: Vec<Section>,
    cells: BTreeMap<String, f32>,
    hold: f32,
    energy: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPieces {
    #[serde(rename = "note")]
    _note: String,
    reverb: f32,
    ring_out: f32,
    gain_db: f32,
    rim_gain_db: f32,
    world: PiecesInWorld,
    moods: BTreeMap<String, RawMood>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLane {
    instrument: Option<String>,
    gain_db: f32,
    pan: f32,
    reverb: f32,
    echo: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLanes {
    dum: RawLane,
    tek: RawLane,
    jingles: RawLane,
    stab: RawLane,
    drone: RawLane,
    horns: RawLane,
    choir: RawLane,
    harp: RawLane,
    whistle: RawLane,
    held: RawLane,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMode {
    name: String,
    cadence: i32,
    scale: Vec<i32>,
    calm: f32,
    progressions: Vec<Vec<i32>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFireDance {
    grooves: BTreeMap<String, String>,
    calm_grooves: Vec<String>,
    resting: String,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawReel {
    cells: BTreeMap<String, f32>,
    cells_calm: BTreeMap<String, f32>,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFanfare {
    calls: Vec<Vec<f32>>,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawChorale {
    tunes: Vec<Vec<f32>>,
    cadence: Vec<f32>,
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCanon {
    figures: Vec<[usize; 8]>,
    veils: [i32; 4],
    #[serde(rename = "note")]
    _note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMusic {
    #[serde(rename = "note")]
    _note: String,
    tempo: RawTempo,
    intensity: Intensity,
    movements: Movements,
    spotlight: Spotlight,
    songs: BTreeMap<String, RawSong>,
    gestures: RawGestures,
    world: InWorld,
    styles: RawStyles,
    #[serde(rename = "held_note")]
    _held_note: String,
    held: BTreeMap<String, RawHeld>,
    pieces: RawPieces,
    mix: Mix,
    #[serde(rename = "lanes_note")]
    _lanes_note: String,
    lanes: RawLanes,
    modes: Vec<RawMode>,
    #[serde(rename = "modes_note")]
    _modes_note: String,
    fire_dance: RawFireDance,
    reel: RawReel,
    fanfare: RawFanfare,
    chorale: RawChorale,
    canon: RawCanon,
    instruments: BTreeMap<String, RawPatch>,
}

// ------------------------------------------------------------------ checks

fn within(what: &str, v: f32, lo: f32, hi: f32) -> Result<(), String> {
    if v.is_finite() && v >= lo && v <= hi {
        Ok(())
    } else {
        Err(format!("{what} = {v} is not in [{lo}, {hi}]"))
    }
}

fn not_empty<T>(what: &str, list: &[T]) -> Result<(), String> {
    if list.is_empty() {
        Err(format!("{what} is empty"))
    } else {
        Ok(())
    }
}

fn groove(what: &str, text: &str) -> Result<Groove, String> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() != STEPS {
        return Err(format!(
            "{what} `{text}` has {} steps, a bar has {STEPS}",
            chars.len()
        ));
    }
    let mut out = [Stroke::Rest; STEPS];
    for (o, c) in out.iter_mut().zip(&chars) {
        *o = match c {
            '.' => Stroke::Rest,
            'D' => Stroke::Dum,
            'd' => Stroke::SoftDum,
            't' => Stroke::Tek,
            other => {
                return Err(format!(
                    "{what} `{text}` has `{other}`; strokes are D, d, t and ."
                ))
            }
        };
    }
    if out[0] != Stroke::Dum {
        return Err(format!(
            "{what} `{text}` must start with D: the downbeat is the song pulse"
        ));
    }
    Ok(out)
}

fn cells(what: &str, raw: &BTreeMap<String, f32>) -> Result<Vec<([bool; 4], f32)>, String> {
    if raw.is_empty() {
        return Err(format!("{what} is empty"));
    }
    raw.iter()
        .map(|(text, weight)| {
            let chars: Vec<char> = text.chars().collect();
            if chars.len() != 4 || chars.iter().any(|c| *c != 'x' && *c != '.') || chars[0] != 'x' {
                return Err(format!(
                    "{what} `{text}` must be 4 sixteenths of x and ., starting with x"
                ));
            }
            within(&format!("{what} `{text}` weight"), *weight, 0.01, 100.0)?;
            Ok((
                [
                    chars[0] == 'x',
                    chars[1] == 'x',
                    chars[2] == 'x',
                    chars[3] == 'x',
                ],
                *weight,
            ))
        })
        .collect()
}

fn rhythm(what: &str, lengths: &[f32]) -> Result<(), String> {
    if lengths.is_empty() || lengths.iter().any(|l| !l.is_finite() || *l < 0.125) {
        return Err(format!(
            "{what} {lengths:?} needs note lengths of at least an eighth of a beat"
        ));
    }
    let sum: f32 = lengths.iter().sum();
    if (sum - BEATS_PER_BAR).abs() > 0.001 {
        return Err(format!(
            "{what} {lengths:?} is {sum} beats long, a bar has {BEATS_PER_BAR}"
        ));
    }
    Ok(())
}

impl Music {
    /// Reads and checks the text of `data/music.json`.
    pub fn parse(json: &str) -> Result<Music, String> {
        let raw: RawMusic = serde_json::from_str(json).map_err(|e| format!("music data: {e}"))?;
        Self::build(raw).map_err(|e| format!("music data: {e}"))
    }

    /// Reads and checks a file.
    pub fn load(path: &std::path::Path) -> Result<Music, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn build(raw: RawMusic) -> Result<Music, String> {
        within("tempo bpm", raw.tempo.bpm, 30.0, 240.0)?;
        within("intensity travel", raw.intensity.travel, 0.0, 1.0)?;
        within("intensity combat", raw.intensity.combat, 0.0, 1.0)?;
        within("intensity approach", raw.intensity.approach, 0.01, 1.0)?;

        let mv = &raw.movements;
        not_empty("movements bars_calm", &mv.bars_calm)?;
        not_empty("movements bars_combat", &mv.bars_combat)?;
        not_empty("movements home_keys", &mv.home_keys)?;
        not_empty("movements key_moves", &mv.key_moves)?;
        if let Some(b) = mv
            .bars_calm
            .iter()
            .chain(&mv.bars_combat)
            .find(|b| **b < 8 || **b % 4 != 0 || **b > 64)
        {
            return Err(format!(
                "movements: {b} bars; a movement is 8..64 bars in 4-bar phrases"
            ));
        }
        if let Some(k) = mv.home_keys.iter().find(|k| !(0..12).contains(*k)) {
            return Err(format!(
                "movements home_keys: {k} is not a pitch class 0..11"
            ));
        }
        if let Some(k) = mv.key_moves.iter().find(|k| k.abs() > 11) {
            return Err(format!(
                "movements key_moves: {k} is more than 11 semitones"
            ));
        }
        within("movements key_change", mv.key_change, 0.0, 1.0)?;

        let sp = &raw.spotlight;
        within("spotlight nobody_calm", sp.nobody_calm, 0.0, 1.0)?;
        within("spotlight nobody_combat", sp.nobody_combat, 0.0, 1.0)?;
        within("spotlight second_in_line", sp.second_in_line, 0.0, 1.0)?;
        within("spotlight thinning", sp.thinning, 0.0, 4.0)?;
        within("spotlight backing_floor", sp.backing_floor, 0.0, 1.0)?;

        let mix = &raw.mix;
        within("mix volume_db", mix.volume_db, -60.0, 6.0)?;
        within("mix space", mix.space, 0.0, 1.0)?;
        within("mix reverb_size", mix.reverb_size, 0.0, 1.0)?;
        within("mix reverb_damping", mix.reverb_damping, 0.0, 1.0)?;
        within("mix echo_beats", mix.echo_beats, 0.05, 2.0)?;
        within("mix echo_feedback", mix.echo_feedback, 0.0, 0.9)?;
        within("mix glue_threshold_db", mix.glue_threshold_db, -60.0, 0.0)?;
        within("mix glue_ratio", mix.glue_ratio, 1.0, 20.0)?;

        let mut instruments: BTreeMap<String, (Arc<Patch>, bool)> = BTreeMap::new();
        for (id, p) in raw.instruments {
            let patch = p.build(&id)?;
            instruments.insert(id, (Arc::new(patch), false));
        }
        let mut take = |what: &str, id: &str| -> Result<Arc<Patch>, String> {
            let (patch, used) = instruments
                .get_mut(id)
                .ok_or(format!("{what}: no instrument `{id}`"))?;
            *used = true;
            Ok(patch.clone())
        };

        let l = raw.lanes;
        let mut lanes = [ChannelSettings {
            gain_db: 0.0,
            pan: 0.0,
            reverb: 0.0,
            echo: 0.0,
        }; LANES];
        let mut lane_patches = Vec::with_capacity(LANES);
        let named = [
            ("dum", l.dum),
            ("tek", l.tek),
            ("jingles", l.jingles),
            ("stab", l.stab),
            ("drone", l.drone),
            ("horns", l.horns),
            ("choir", l.choir),
            ("harp", l.harp),
            ("whistle", l.whistle),
            ("held", l.held),
        ];
        for (i, (name, lane)) in named.into_iter().enumerate() {
            let what = format!("lane `{name}`");
            within(&format!("{what} gain_db"), lane.gain_db, -60.0, 12.0)?;
            within(&format!("{what} pan"), lane.pan, -1.0, 1.0)?;
            within(&format!("{what} reverb"), lane.reverb, 0.0, 1.0)?;
            within(&format!("{what} echo"), lane.echo, 0.0, 1.0)?;
            lanes[i] = ChannelSettings {
                gain_db: lane.gain_db,
                pan: lane.pan,
                reverb: lane.reverb,
                echo: lane.echo,
            };
            let held = Lane::ALL[i] == Lane::Held;
            lane_patches.push(match (lane.instrument, held) {
                (Some(id), false) => Some(take(&what, &id)?),
                (None, true) => None,
                (Some(_), true) => {
                    return Err(format!(
                        "{what} plays what the bard holds and takes no instrument"
                    ))
                }
                (None, false) => return Err(format!("{what} needs an instrument")),
            });
        }

        not_empty("held", &raw.held.keys().collect::<Vec<_>>())?;
        let mut held = Vec::new();
        for (item, h) in raw.held {
            let what = format!("held `{item}`");
            let patch = take(&what, &h.instrument)?;
            let drum = patch.fixed_note.is_some();
            if drum != (h.backing == Backing::Beat) {
                return Err(format!("{what}: backing `beat` is for drums (instruments with a fixed note), and only for them"));
            }
            let rim = match (&h.rim, drum) {
                (Some(id), true) => Some(take(&what, id)?),
                (None, false) => None,
                (None, true) => return Err(format!("{what} is a drum and needs a `rim` sound")),
                (Some(_), false) => return Err(format!("{what} is not a drum and takes no `rim`")),
            };
            let range = match (h.low, h.high, patch.fixed_note) {
                (None, None, Some(_)) => None,
                (Some(low), Some(high), None) => {
                    if low < 24 || high > 108 || high - low < 12 {
                        return Err(format!(
                            "{what}: range {low}..{high} must span an octave inside 24..108"
                        ));
                    }
                    Some((low, high))
                }
                (_, _, Some(_)) => {
                    return Err(format!(
                        "{what}: `{}` is a drum (fixed note) and takes no low and high",
                        h.instrument
                    ))
                }
                (_, _, None) => return Err(format!("{what} needs low and high")),
            };
            held.push(Held {
                item,
                patch,
                range,
                rim,
                backing: h.backing,
                prop: h.prop,
            });
        }
        if let Some((id, _)) = instruments.iter().find(|(_, (_, used))| !used) {
            return Err(format!(
                "instrument `{id}` is not played by any lane or held item"
            ));
        }

        not_empty("modes", &raw.modes)?;
        let mut modes = Vec::new();
        for m in raw.modes {
            let what = format!("mode `{}`", m.name);
            let rising = m.scale.windows(2).all(|w| w[0] < w[1]);
            if m.scale.len() != 7 || m.scale[0] != 0 || !rising || m.scale[6] > 11 {
                return Err(format!(
                    "{what}: scale {:?} must be 7 rising semitone steps from 0, below 12",
                    m.scale
                ));
            }
            within(&format!("{what} calm"), m.calm, 0.0, 1.0)?;
            not_empty(&format!("{what} progressions"), &m.progressions)?;
            for p in &m.progressions {
                if p.len() != 8 || p.iter().any(|d| !(0..7).contains(d)) {
                    return Err(format!(
                        "{what}: progression {p:?} must be 8 scale degrees 0..6"
                    ));
                }
            }
            if !(0..7).contains(&m.cadence) {
                return Err(format!(
                    "{what}: cadence {} is not a scale degree 0..6",
                    m.cadence
                ));
            }
            modes.push(Mode {
                name: m.name,
                cadence: m.cadence,
                scale: m.scale,
                calm: m.calm,
                progressions: m.progressions,
            });
        }

        let rp = raw.pieces;
        within("pieces reverb", rp.reverb, 0.0, 1.0)?;
        within("pieces ring_out", rp.ring_out, 0.5, 10.0)?;
        within("pieces rim_gain_db", rp.rim_gain_db, -60.0, 12.0)?;
        within("pieces gain_db", rp.gain_db, -60.0, 12.0)?;
        within("pieces world volume", rp.world.volume, 0.0, 4.0)?;
        within("pieces world near_m", rp.world.near_m, 0.5, 100.0)?;
        within(
            "pieces world range_m",
            rp.world.range_m,
            rp.world.near_m + 1.0,
            2000.0,
        )?;
        not_empty("pieces moods", &rp.moods.keys().collect::<Vec<_>>())?;
        let mut moods = Vec::new();
        for (id, m) in rp.moods {
            let what = format!("mood `{id}`");
            within(&format!("{what} bpm"), m.bpm.0, 40.0, 200.0)?;
            within(&format!("{what} bpm"), m.bpm.1, m.bpm.0, 200.0)?;
            within(&format!("{what} hold"), m.hold, 0.0, 0.8)?;
            within(&format!("{what} energy"), m.energy, 0.0, 1.0)?;
            not_empty(&format!("{what} modes"), &m.modes)?;
            let mood_modes = m
                .modes
                .iter()
                .map(|name| {
                    modes
                        .iter()
                        .position(|x| &x.name == name)
                        .ok_or(format!("{what}: no mode `{name}`"))
                })
                .collect::<Result<Vec<_>, String>>()?;
            if m.form.last() != Some(&Section::End)
                || m.form.iter().filter(|s| **s == Section::End).count() != 1
            {
                return Err(format!(
                    "{what}: a form ends with `end`, once: a piece has a real ending"
                ));
            }
            if !m.form.contains(&Section::A) || m.form.iter().skip(1).any(|s| *s == Section::Intro)
            {
                return Err(format!(
                    "{what}: a form has the tune `a`, and `intro` only at the start"
                ));
            }
            if m.form.len() > 12 {
                return Err(format!("{what}: a form has at most 12 sections"));
            }
            moods.push(Mood {
                cells: cells(&format!("{what} cell"), &m.cells)?,
                id,
                name: m.name,
                bpm: m.bpm,
                modes: mood_modes,
                form: m.form,
                hold: m.hold,
                energy: m.energy,
            });
        }

        not_empty(
            "fire_dance grooves",
            &raw.fire_dance.grooves.keys().collect::<Vec<_>>(),
        )?;
        let grooves = raw
            .fire_dance
            .grooves
            .iter()
            .map(|(name, text)| Ok((name.clone(), groove(&format!("groove `{name}`"), text)?)))
            .collect::<Result<Vec<_>, String>>()?;
        not_empty("fire_dance calm_grooves", &raw.fire_dance.calm_grooves)?;
        let calm_grooves = raw
            .fire_dance
            .calm_grooves
            .iter()
            .map(|name| {
                grooves
                    .iter()
                    .position(|(n, _)| n == name)
                    .ok_or(format!("fire_dance calm_grooves: no groove `{name}`"))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let resting = groove("fire_dance resting", &raw.fire_dance.resting)?;

        not_empty("fanfare calls", &raw.fanfare.calls)?;
        for c in &raw.fanfare.calls {
            rhythm("fanfare call", c)?;
        }
        not_empty("chorale tunes", &raw.chorale.tunes)?;
        for t in &raw.chorale.tunes {
            rhythm("chorale tune", t)?;
        }
        rhythm("chorale cadence", &raw.chorale.cadence)?;
        if raw.chorale.cadence.len() < 2 {
            return Err(
                "chorale cadence needs a long note and a rest after it (two lengths)".into(),
            );
        }
        not_empty("canon figures", &raw.canon.figures)?;
        if let Some(f) = raw.canon.figures.iter().find(|f| f.iter().any(|k| *k > 4)) {
            return Err(format!("canon figure {f:?}: steps are 0..4"));
        }
        if let Some(v) = raw.canon.veils.iter().find(|v| !(36..=84).contains(*v)) {
            return Err(format!("canon veils: {v} is not a note in 36..84"));
        }

        not_empty("songs", &raw.songs.keys().collect::<Vec<_>>())?;
        let w = raw.world;
        within("world volume", w.volume, 0.0, 4.0)?;
        within("world others_volume", w.others_volume, 0.0, 4.0)?;
        within("world near_m", w.near_m, 0.5, 100.0)?;
        within("world range_m", w.range_m, w.near_m + 1.0, 2000.0)?;
        within("world ring_out_s", w.ring_out_s, 0.0, 60.0)?;
        within("world fade_s", w.fade_s, 0.0, 30.0)?;
        let s = raw.styles;
        Ok(Music {
            bpm: raw.tempo.bpm,
            intensity: raw.intensity,
            movements: raw.movements,
            spotlight: raw.spotlight,
            songs: raw
                .songs
                .into_iter()
                .map(|(id, song)| (id, song.style))
                .collect(),
            gestures: raw.gestures.by_ability,
            world: w,
            styles: vec![s.fire_dance, s.chorale, s.reel, s.fanfare, s.canon],
            held,
            pieces: Pieces {
                reverb: rp.reverb,
                ring_out: rp.ring_out,
                gain_db: rp.gain_db,
                rim_gain_db: rp.rim_gain_db,
                world: rp.world,
                moods,
            },
            mix: raw.mix,
            lanes,
            lane_patches,
            modes,
            grooves,
            calm_grooves,
            resting,
            reel_cells: cells("reel cell", &raw.reel.cells)?,
            reel_cells_calm: cells("reel calm cell", &raw.reel.cells_calm)?,
            fanfare_calls: raw.fanfare.calls,
            tunes: raw.chorale.tunes,
            cadence: raw.chorale.cadence,
            figures: raw.canon.figures,
            veils: raw.canon.veils,
        })
    }

    /// Seconds in a bar: the song pulse.
    pub fn bar_seconds(&self) -> f32 {
        BEATS_PER_BAR * 60.0 / self.bpm
    }

    /// The style of a song (ability id). A song without one is an error, never silence.
    pub fn style_of(&self, song: &str) -> Result<Style, String> {
        self.songs
            .get(song)
            .copied()
            .ok_or_else(|| format!("song `{song}` has no style in data/music.json (`songs`)"))
    }

    /// The index of a held instrument by item id.
    pub fn held_index(&self, item: &str) -> Result<usize, String> {
        self.held
            .iter()
            .position(|h| h.item == item)
            .ok_or_else(|| {
                format!("instrument item `{item}` has no entry in data/music.json (`held`)")
            })
    }

    /// The index of the instrument a bard holds, by the item's base id; `None` for anything
    /// that is not an instrument to play (a sword, the inn's props).
    pub fn held_of(&self, item: &str) -> Option<usize> {
        self.held.iter().position(|h| h.item == item && !h.prop)
    }

    /// A mood of town musicians' pieces by id.
    pub fn mood(&self, id: &str) -> Result<&Mood, String> {
        self.pieces
            .moods
            .iter()
            .find(|m| m.id == id)
            .ok_or_else(|| {
                let known: Vec<&str> = self.pieces.moods.iter().map(|m| m.id.as_str()).collect();
                format!(
                    "no mood `{id}` in data/music.json (`pieces.moods`: {})",
                    known.join(", ")
                )
            })
    }

    pub fn style_info(&self, style: Style) -> &StyleInfo {
        &self.styles[style as usize]
    }
}
