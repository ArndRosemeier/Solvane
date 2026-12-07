//! The song weaver: a bard's songs as parts of one improvised piece.
//!
//! One shared frame (tempo, key, mode, chord progression) so songs can never clash; each
//! song has a style with its own lane and improvises in it; a spotlight hands the melody
//! from song to song every phrase, on the bard's own instrument; a density budget makes
//! each song sparser as more play, so three songs sound richer, not louder. A bar is the
//! song pulse: the downbeat is when the songs' effects land.
//!
//! Headless and seeded: the same seed and the same calls at the same times give the same
//! sound.

use crate::data::{Groove, Lane, Music, Stroke, Style, BEATS_PER_BAR, LANES, STEPS, STYLES};
use crate::mixer::{Mixer, MAX_BLOCK};
use crate::rng::{hash32, Rng};
use crate::theory::{
    fold_into, nearest, pitch_class, voice_lead, Chord, ChordType, Scale, PITCH_NAMES,
};
use std::collections::VecDeque;
use std::sync::Arc;

const BAR: f64 = BEATS_PER_BAR as f64;
/// Above this intensity the weave plays as in a fight.
const FIERCE: f32 = 0.6;

/// One note of the weave, as composed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub lane: Lane,
    pub pitch: i32,
    pub vel: f32,
    /// Absolute beat.
    pub start: f64,
    /// Beats.
    pub dur: f32,
}

/// What the weave is doing, for a listener (a HUD, a visualiser, playing animations).
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A bar line: the song pulse.
    Bar {
        time: f64,
        bar: u32,
        chord: String,
        key: String,
        featured: Option<Style>,
        active: Vec<Style>,
        intensity: f32,
        movement: u32,
    },
    Beat {
        time: f64,
        bar: u32,
        beat: u32,
    },
    Note {
        time: f64,
        lane: Lane,
        pitch: i32,
        vel: f32,
    },
}

impl serde::Serialize for Lane {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.key())
    }
}

impl serde::Serialize for Style {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.key())
    }
}

impl Lane {
    /// Its name in the data file.
    pub fn key(self) -> &'static str {
        [
            "dum", "tek", "jingles", "stab", "drone", "horns", "choir", "harp", "whistle", "held",
        ][self as usize]
    }
}

#[derive(Clone, Debug)]
enum What {
    Off { lane: Lane, pitch: i32 },
    On { lane: Lane, pitch: i32, vel: f32 },
    Mark(Event),
}

#[derive(Clone, Debug)]
struct Item {
    beat: f64,
    what: What,
}

impl Item {
    /// At the same beat: offs, then ons, then markers.
    fn order(&self) -> u8 {
        match self.what {
            What::Off { .. } => 0,
            What::On { .. } => 1,
            What::Mark(_) => 2,
        }
    }
}

/// One key, mode, chord progression and set of motifs.
#[derive(Clone, Debug)]
struct Movement {
    index: u32,
    start_bar: u32,
    bars: u32,
    mode: usize,
    scale: Scale,
    chords: Vec<Chord>,
    groove: usize,
    /// Seeds the songs' motifs, fresh each movement.
    seed: u32,
}

impl Movement {
    fn chord(&self, in_move: u32) -> &Chord {
        &self.chords[in_move as usize % self.chords.len()]
    }
}

/// Everything a song needs to write one bar.
struct Bar {
    start: f64,
    in_move: u32,
    /// 0..3 within a four-bar phrase.
    phrase_bar: u32,
    chord: Chord,
    next: Chord,
    mv: Movement,
    intensity: f32,
    featured: Option<Style>,
    /// How much of itself a melodic song outside the spotlight plays.
    backing: f32,
    backing_floor: f32,
    rng: Rng,
    /// The held instrument's range when it can play a line.
    line: Option<(i32, i32)>,
    held_drum: bool,
    active: usize,
    entered: [bool; STYLES],
}

impl Bar {
    /// 0..1 (a little more for the dance alone): how much of its full self a song plays.
    fn density(&self, s: Style) -> f32 {
        if self.featured == Some(s) {
            1.0
        } else if s.melodic() {
            self.backing
        } else {
            (self.backing + 0.2).max(self.backing_floor)
        }
    }

    fn entering(&self, s: Style) -> bool {
        self.entered[s as usize]
    }

    /// Where a song's melody sounds: the bard's own instrument when the song is in the
    /// spotlight, else its own lane.
    fn line_of(&self, s: Style, own: Lane, own_range: (i32, i32)) -> (Lane, i32, i32) {
        match self.line {
            Some((low, high)) if self.featured == Some(s) => (Lane::Held, low, high),
            _ => (own, own_range.0, own_range.1),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Gesture {
    Up,
    Down,
    Turn,
    Arp,
    Cut,
}

pub struct Weaver {
    music: Arc<Music>,
    sample_rate: f32,
    mixer: Mixer,
    seed: u32,
    queue: VecDeque<Item>,
    beat: f64,
    frames: u64,
    next_bar: u32,
    events: Option<Vec<Event>>,
    notes: Option<Vec<Note>>,

    // what the player controls
    wanted: [bool; STYLES],
    active: [bool; STYLES],
    entered: [bool; STYLES],
    combat: bool,
    held: Option<usize>,

    // musical state
    intensity: f32,
    mv: Option<Movement>,
    featured: Option<Style>,
    last_featured: [i64; STYLES],
    hymn_voices: Option<Vec<i32>>,
    drone_until: f64,
    melody: [Option<i32>; STYLES],
}

impl Weaver {
    pub fn new(music: Arc<Music>, sample_rate: f32, seed: u32) -> Self {
        let mut mixer = Mixer::new(sample_rate, &music.mix, music.bpm, &music.lanes);
        for (lane, patch) in Lane::ALL.iter().zip(&music.lane_patches) {
            if let Some(p) = patch {
                mixer.set_instrument(*lane, Some(p.clone()), hash32(&p.id, seed));
            }
        }
        Self {
            intensity: music.intensity.travel,
            music,
            sample_rate,
            mixer,
            seed,
            queue: VecDeque::new(),
            beat: 0.0,
            frames: 0,
            next_bar: 0,
            events: None,
            notes: None,
            wanted: [false; STYLES],
            active: [false; STYLES],
            entered: [false; STYLES],
            combat: false,
            held: None,
            mv: None,
            featured: None,
            last_featured: [-99; STYLES],
            hymn_voices: None,
            drone_until: 0.0,
            melody: [None; STYLES],
        }
    }

    pub fn music(&self) -> &Arc<Music> {
        &self.music
    }

    /// Seconds played.
    pub fn time(&self) -> f64 {
        self.frames as f64 / self.sample_rate as f64
    }

    /// Seconds until the next bar line (the next song pulse).
    pub fn seconds_to_pulse(&self) -> f64 {
        (BAR - self.beat.rem_euclid(BAR)) * 60.0 / self.music.bpm as f64
    }

    // ------------------------------------------------------------ controls

    /// Starts or stops a style's song. It enters or leaves at the next bar line (the next pulse).
    pub fn set_song(&mut self, style: Style, on: bool) {
        self.wanted[style as usize] = on;
    }

    /// Is this style's song asked for (it sounds from the next bar line)?
    pub fn song(&self, style: Style) -> bool {
        self.wanted[style as usize]
    }

    pub fn set_combat(&mut self, on: bool) {
        self.combat = on;
    }

    /// The instrument the bard holds: an index into `Music::held` (`Music::held_index`), or
    /// none. With none, the song in the spotlight plays its line on its own lane.
    pub fn set_held(&mut self, held: Option<usize>) {
        assert!(
            held.is_none_or(|h| h < self.music.held.len()),
            "Weaver::set_held: no held instrument {held:?}"
        );
        if held == self.held {
            return;
        }
        self.held = held;
        let patch = held.map(|h| self.music.held[h].patch.clone());
        let seed = hash32(
            patch.as_ref().map_or("", |p| &p.id),
            self.seed ^ 0x4845_4c44,
        );
        self.mixer.set_instrument(Lane::Held, patch, seed);
    }

    pub fn held(&self) -> Option<usize> {
        self.held
    }

    pub fn set_volume_db(&mut self, db: f32) {
        self.mixer.set_volume_db(db);
    }

    /// Collect events from now on (`take_events`). Off by default, so a weaver nobody
    /// listens to does not pile them up.
    pub fn listen(&mut self) {
        self.events.get_or_insert_with(Vec::new);
    }

    /// The events since the last call, oldest first.
    pub fn take_events(&mut self) -> Vec<Event> {
        self.events.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// For measurements: keep every note as it is composed (`take_notes`).
    pub fn record_notes(&mut self) {
        self.notes.get_or_insert_with(Vec::new);
    }

    pub fn take_notes(&mut self) -> Vec<Note> {
        self.notes.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// Each lane's smoothed level after its fader (by `Lane as usize`).
    pub fn lane_levels(&self) -> [f32; LANES] {
        self.mixer.levels()
    }

    pub fn active_voices(&self) -> usize {
        self.mixer.active_voices()
    }

    /// Resonant Thrust: a run on the bard's own instrument, landing on a chord tone. A
    /// bard with empty hands plays no run.
    pub fn thrust(&mut self) {
        let (Some(mv), Some(h)) = (self.mv.clone(), self.held) else {
            return;
        };
        let at = ((self.beat + 0.06) * 4.0).ceil() / 4.0; // the next sixteenth
        let Some((low, high)) = self.music.held[h].range else {
            // a drum: a roll into a deep stroke
            for i in 0..5 {
                self.push(Note {
                    lane: Lane::Held,
                    pitch: 36,
                    vel: 0.45 + i as f32 * 0.12,
                    start: at + i as f64 * 0.125,
                    dur: 0.12,
                });
            }
            self.push(Note {
                lane: Lane::Dum,
                pitch: 45,
                vel: 1.0,
                start: at + 0.625,
                dur: 0.5,
            });
            return;
        };
        let chord = self.chord_at(&mv, at);
        let mut rng = Rng::new(hash32("thrust", self.seed ^ self.frames as u32));
        let tones = chord.tones(low + 7, high - 2);
        let target = tones
            .get((tones.len() as f32 * rng.range(0.5, 0.9)) as usize)
            .copied()
            .unwrap_or(high - 5);
        let mut p = mv.scale.step(target, -5);
        for i in 0..5 {
            self.push(Note {
                lane: Lane::Held,
                pitch: p,
                vel: 0.55 + i as f32 * 0.07,
                start: at + i as f64 * 0.125,
                dur: 0.11,
            });
            p = mv.scale.step(p, 1);
        }
        self.push(Note {
            lane: Lane::Held,
            pitch: target,
            vel: 0.95,
            start: at + 0.625,
            dur: 0.9,
        });
    }

    /// Vexing Chord: a dissonant stab that resolves into the harmony a beat later.
    pub fn vex(&mut self) {
        let Some(mv) = self.mv.clone() else { return };
        let at = ((self.beat + 0.06) * 2.0).ceil() / 2.0; // the next eighth
        let chord = self.chord_at(&mv, at);
        let root = fold_into(chord.root + 12, 48, 59);
        for iv in [0, 1, 6] {
            self.push(Note {
                lane: Lane::Stab,
                pitch: root + iv,
                vel: 1.0,
                start: at,
                dur: 0.45,
            });
        }
        for p in voice_lead(&chord, None, 3, 55, 72) {
            self.push(Note {
                lane: Lane::Stab,
                pitch: p,
                vel: 0.6,
                start: at + 1.0,
                dur: 1.4,
            });
        }
    }

    // ------------------------------------------------------------ audio

    /// Renders the next stretch of the weave. Both buffers have the same length.
    pub fn process(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        assert_eq!(
            out_l.len(),
            out_r.len(),
            "Weaver::process: left and right differ in length"
        );
        for (l, r) in out_l.chunks_mut(MAX_BLOCK).zip(out_r.chunks_mut(MAX_BLOCK)) {
            self.block(l, r);
        }
    }

    fn block(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let frames = out_l.len();
        self.mixer.begin_block(frames);
        let beats_per_frame = self.music.bpm as f64 / 60.0 / self.sample_rate as f64;
        let mut pos = 0;
        while pos < frames {
            while self.next_bar as f64 * BAR <= self.beat + 0.5 {
                self.compose_bar(self.next_bar);
                self.next_bar += 1;
            }
            while self
                .queue
                .front()
                .is_some_and(|it| it.beat <= self.beat + 1e-9)
            {
                let it = self.queue.pop_front().expect("checked just above");
                self.dispatch(it);
            }
            let until = match self.queue.front() {
                Some(it) => frames.min(
                    pos + (((it.beat - self.beat) / beats_per_frame - 1e-9).ceil() as usize).max(1),
                ),
                None => frames,
            };
            self.mixer.render_voices(pos, until);
            self.beat += (until - pos) as f64 * beats_per_frame;
            self.frames += (until - pos) as u64;
            pos = until;
        }
        self.mixer.finish(out_l, out_r);
    }

    fn dispatch(&mut self, it: Item) {
        let time = self.time();
        match it.what {
            What::Off { lane, pitch } => self.mixer.note_off(lane, pitch),
            What::On { lane, pitch, vel } => {
                self.mixer.note_on(lane, pitch, vel);
                if let Some(events) = &mut self.events {
                    events.push(Event::Note {
                        time,
                        lane,
                        pitch,
                        vel,
                    });
                }
            }
            What::Mark(mut event) => {
                if let Some(events) = &mut self.events {
                    match &mut event {
                        Event::Bar { time: t, .. }
                        | Event::Beat { time: t, .. }
                        | Event::Note { time: t, .. } => *t = time,
                    }
                    events.push(event);
                }
            }
        }
    }

    fn push(&mut self, n: Note) {
        if let Some(notes) = &mut self.notes {
            notes.push(n);
        }
        let vel = n.vel.clamp(0.05, 1.0);
        self.insert(Item {
            beat: n.start,
            what: What::On {
                lane: n.lane,
                pitch: n.pitch,
                vel,
            },
        });
        self.insert(Item {
            beat: n.start + n.dur.max(0.03) as f64,
            what: What::Off {
                lane: n.lane,
                pitch: n.pitch,
            },
        });
    }

    /// Sorted insert: by beat, then offs before ons before markers; equal ones keep their order.
    fn insert(&mut self, it: Item) {
        let key = (it.beat, it.order());
        let at = self.queue.partition_point(|q| (q.beat, q.order()) <= key);
        self.queue.insert(at, it);
    }

    /// Drops a lane's notes that have not started by `from`, and releases at `from` the
    /// ones that have.
    fn silence(&mut self, lane: Lane, from: f64) {
        let mut i = 0;
        while i < self.queue.len() {
            let (beat, dropped) = match self.queue[i].what {
                What::On { lane: l, pitch, .. } if l == lane && self.queue[i].beat >= from => {
                    (self.queue[i].beat, Some(pitch))
                }
                _ => (0.0, None),
            };
            let Some(pitch) = dropped else {
                i += 1;
                continue;
            };
            self.queue.remove(i);
            // and the off that belongs to it: the first one for that pitch after it
            let off = (i..self.queue.len()).find(|j| matches!(self.queue[*j].what, What::Off { lane: l, pitch: p } if l == lane && p == pitch) && self.queue[*j].beat > beat);
            if let Some(j) = off {
                self.queue.remove(j);
            }
        }
        for it in &mut self.queue {
            if matches!(it.what, What::Off { lane: l, .. } if l == lane) && it.beat > from {
                it.beat = from + 0.02;
            }
        }
        self.queue
            .make_contiguous()
            .sort_by(|a, b| a.beat.total_cmp(&b.beat).then(a.order().cmp(&b.order())));
    }

    fn chord_at(&self, mv: &Movement, beat: f64) -> Chord {
        let bar = (beat / BAR).floor() as i64;
        mv.chord((bar - mv.start_bar as i64).max(0) as u32).clone()
    }

    // ------------------------------------------------------------ composing

    fn compose_bar(&mut self, bar: u32) {
        let music = self.music.clone();
        let start = bar as f64 * BAR;
        let mut rng = Rng::new(hash32(&format!("bar:{bar}"), self.seed));

        // the bard's choices land on the bar line
        for s in Style::ALL {
            let i = s as usize;
            self.entered[i] = self.wanted[i] && !self.active[i];
            if !self.wanted[i] && self.active[i] {
                self.stop_song(s, start);
            }
        }
        self.active = self.wanted;
        let target = if self.combat {
            music.intensity.combat
        } else {
            music.intensity.travel
        };
        self.intensity += (target - self.intensity) * music.intensity.approach;
        if (target - self.intensity).abs() < 0.02 {
            self.intensity = target;
        }

        if self.mv.as_ref().is_none_or(|m| bar >= m.start_bar + m.bars) {
            self.mv = Some(self.new_movement(bar, &mut rng.fork("mv")));
        }
        let mv = self.mv.clone().expect("set just above");
        let in_move = bar - mv.start_bar;
        let phrase_bar = in_move % 4;

        // the spotlight: a new phrase, or a song that just entered, takes it
        let melodic: Vec<Style> = Style::ALL
            .into_iter()
            .filter(|s| self.active[*s as usize] && s.melodic())
            .collect();
        if let Some(newcomer) = melodic.iter().find(|s| self.entered[**s as usize]) {
            self.featured = Some(*newcomer);
        } else if phrase_bar == 0 || self.featured.is_some_and(|f| !self.active[f as usize]) {
            self.featured = self.pick_featured(&melodic, &mut rng);
        }
        if let Some(f) = self.featured {
            self.last_featured[f as usize] = bar as i64;
        }

        let n = melodic.len();
        let held = self.held.map(|h| &music.held[h]);
        let ctx = Bar {
            start,
            in_move,
            phrase_bar,
            chord: mv.chord(in_move).clone(),
            next: mv.chord(in_move + 1).clone(),
            intensity: self.intensity,
            featured: self.featured,
            backing: if n <= 1 {
                1.0
            } else {
                1.0 / (1.0 + music.spotlight.thinning * (n - 1) as f32)
            },
            backing_floor: music.spotlight.backing_floor,
            rng: rng.clone(),
            line: held.and_then(|h| h.range),
            held_drum: held.is_some_and(|h| h.range.is_none()),
            active: self.active.iter().filter(|a| **a).count(),
            entered: self.entered,
            mv,
        };

        let mut notes: Vec<Note> = Vec::new();
        if self.active[Style::FireDance as usize] {
            self.fire_dance(&ctx, &mut notes);
        }
        if self.active[Style::Chorale as usize] {
            self.chorale(&ctx, &mut notes);
        }
        if self.active[Style::Reel as usize] {
            self.reel(&ctx, &mut notes);
        }
        if self.active[Style::Fanfare as usize] {
            self.fanfare(&ctx, &mut notes);
        }
        if self.active[Style::Canon as usize] {
            self.canon(&ctx, &mut notes);
        }

        for nt in &mut notes {
            // long notes never rub a semitone against the harmony (short passing notes may)
            let tuned = !matches!(
                nt.lane,
                Lane::Dum | Lane::Tek | Lane::Jingles | Lane::Drone | Lane::Choir
            );
            if tuned && nt.dur >= 0.7 {
                nt.pitch = self.chord_at(&ctx.mv, nt.start + 0.01).consonant(nt.pitch);
            }
            // humanize: a breath of timing and touch, never on the downbeat
            if nt.start - start > 0.01 {
                nt.start += rng.jitter(0.012) as f64;
            }
            nt.vel *= 1.0 + rng.jitter(0.07);
            self.push(*nt);
        }

        let event = Event::Bar {
            time: 0.0,
            bar,
            chord: ctx.chord.name(),
            key: format!(
                "{} {}",
                PITCH_NAMES[ctx.mv.scale.root as usize], music.modes[ctx.mv.mode].name
            ),
            featured: self.featured,
            active: Style::ALL
                .into_iter()
                .filter(|s| self.active[*s as usize])
                .collect(),
            intensity: self.intensity,
            movement: ctx.mv.index,
        };
        self.insert(Item {
            beat: start,
            what: What::Mark(event),
        });
        for b in 0..BEATS_PER_BAR as u32 {
            self.insert(Item {
                beat: start + b as f64,
                what: What::Mark(Event::Beat {
                    time: 0.0,
                    bar,
                    beat: b,
                }),
            });
        }
    }

    fn stop_song(&mut self, s: Style, at: f64) {
        for lane in s.lanes() {
            self.silence(*lane, at);
        }
        if self.featured == Some(s) {
            self.silence(Lane::Held, at);
        }
        match s {
            Style::Chorale => self.hymn_voices = None,
            Style::FireDance => self.drone_until = 0.0,
            _ => {}
        }
        self.melody[s as usize] = None;
    }

    fn pick_featured(&self, melodic: &[Style], rng: &mut Rng) -> Option<Style> {
        let sp = &self.music.spotlight;
        // now and then nobody leads: the whole weave breathes
        if melodic.is_empty()
            || (melodic.len() > 1
                && rng.chance(if self.intensity > FIERCE {
                    sp.nobody_combat
                } else {
                    sp.nobody_calm
                }))
        {
            return None;
        }
        let mut ranked = melodic.to_vec();
        ranked.sort_by_key(|s| self.last_featured[*s as usize]);
        // usually the song that waited longest, sometimes the second
        Some(if ranked.len() > 1 && rng.chance(sp.second_in_line) {
            ranked[1]
        } else {
            ranked[0]
        })
    }

    fn new_movement(&self, bar: u32, rng: &mut Rng) -> Movement {
        let music = &self.music;
        let prev = self.mv.as_ref();
        let calm = 1.0 - self.intensity;
        let weights: Vec<f32> = music
            .modes
            .iter()
            .enumerate()
            .map(|(i, m)| {
                0.15 + (1.0 - (m.calm - calm).abs() * 1.6).max(0.0)
                    - if prev.is_some_and(|p| p.mode == i) {
                        0.1
                    } else {
                        0.0
                    }
            })
            .collect();
        let mode = rng.weighted(&weights);
        let mut root = match prev {
            Some(p) => p.scale.root,
            None => *rng.pick(&music.movements.home_keys),
        };
        if prev.is_some() && rng.chance(music.movements.key_change) {
            root = pitch_class(root + *rng.pick(&music.movements.key_moves));
        }
        let scale = Scale::new(root, &music.modes[mode].scale);
        let degrees = rng.pick(&music.modes[mode].progressions).clone();
        let chords = degrees
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let kind = if i % 4 == 3 && rng.chance(0.25) {
                    ChordType::Sus4
                } else if *d == 0 && rng.chance(0.15) {
                    ChordType::Add9
                } else {
                    ChordType::Triad
                };
                Chord::build(&scale, *d, kind)
            })
            .collect();
        let fierce = self.intensity > FIERCE;
        Movement {
            index: prev.map_or(0, |p| p.index + 1),
            start_bar: bar,
            bars: *rng.pick(if fierce {
                &music.movements.bars_combat
            } else {
                &music.movements.bars_calm
            }),
            mode,
            scale,
            chords,
            groove: if fierce {
                rng.int(0, music.grooves.len() as i32 - 1) as usize
            } else {
                *rng.pick(&music.calm_grooves)
            },
            seed: hash32(&format!("mv:{bar}"), self.seed),
        }
    }

    // ------------------------------------------------------------ fire dance

    fn fire_dance(&mut self, ctx: &Bar, out: &mut Vec<Note>) {
        let music = self.music.clone();
        let d = ctx.density(Style::FireDance);
        let it = ctx.intensity;
        let mut rng = ctx.rng.fork("fire_dance");
        let fierce = it > FIERCE;
        let grid: &Groove = if fierce || d > 0.9 || it > 0.45 {
            &music.grooves[ctx.mv.groove].1
        } else {
            &music.resting
        };
        let fill_bar = ctx.phrase_bar == 3 && (ctx.in_move % 8 == 7 || rng.chance(0.3 * it));
        let extra = if ctx.held_drum { 0.15 } else { 0.0 };
        for (s, stroke) in grid.iter().enumerate().take(STEPS) {
            let b = ctx.start + s as f64 / 4.0;
            if s == 0 {
                // the pulse: always there, always the loudest
                out.push(Note {
                    lane: Lane::Dum,
                    pitch: 45,
                    vel: 0.95,
                    start: b,
                    dur: 0.9,
                });
                continue;
            }
            if fill_bar && s >= 12 {
                let k = (s - 12) as i32;
                out.push(Note {
                    lane: Lane::Tek,
                    pitch: 84 - k,
                    vel: 0.45 + k as f32 * 0.13,
                    start: b,
                    dur: 0.2,
                });
                if s == 14 && fierce {
                    out.push(Note {
                        lane: Lane::Dum,
                        pitch: 46,
                        vel: 0.7,
                        start: b,
                        dur: 0.3,
                    });
                }
                continue;
            }
            match stroke {
                Stroke::Dum => {
                    if rng.chance(0.9 * d.max(0.6)) {
                        out.push(Note {
                            lane: Lane::Dum,
                            pitch: 46,
                            vel: 0.62 + 0.2 * it,
                            start: b,
                            dur: 0.6,
                        });
                    }
                }
                Stroke::SoftDum => {
                    if rng.chance(0.8) {
                        out.push(Note {
                            lane: Lane::Dum,
                            pitch: 47,
                            vel: 0.35,
                            start: b,
                            dur: 0.6,
                        });
                    }
                }
                Stroke::Tek => {
                    if rng.chance(0.55 + 0.4 * d) {
                        let pitch = if rng.chance(0.3) { 86 } else { 81 };
                        out.push(Note {
                            lane: Lane::Tek,
                            pitch,
                            vel: 0.5 + 0.25 * it + if s % 4 == 0 { 0.1 } else { 0.0 },
                            start: b,
                            dur: 0.2,
                        });
                    }
                }
                Stroke::Rest => {
                    // a ghost stroke
                    if s % 2 == 1 && rng.chance((0.07 + extra) * it * (0.4 + d)) {
                        out.push(Note {
                            lane: Lane::Tek,
                            pitch: 88,
                            vel: 0.3,
                            start: b,
                            dur: 0.12,
                        });
                    }
                }
            }
        }
        if ctx.held_drum && (ctx.phrase_bar == 3 || rng.chance(0.25 * it)) {
            // the bard's own drum answers the dance at the end of a phrase
            for (step, v) in [(10.0, 0.6), (12.0, 0.8), (14.0, 0.95)] {
                out.push(Note {
                    lane: Lane::Held,
                    pitch: 36,
                    vel: v * (0.6 + 0.4 * it),
                    start: ctx.start + step / 4.0,
                    dur: 0.4,
                });
            }
        }
        if fierce && ctx.active <= 3 {
            for s in (2..STEPS).step_by(4) {
                out.push(Note {
                    lane: Lane::Jingles,
                    pitch: 42,
                    vel: 0.35 + rng.range(0.0, 0.15),
                    start: ctx.start + s as f64 / 4.0,
                    dur: 0.2,
                });
            }
        }
        // the drone: the key note and its fifth, held while the harmony allows it (it steps
        // aside for chords that rub a semitone against it, like a leading tone)
        let tonic = ctx.mv.scale.root;
        if !drone_fits(&ctx.chord, tonic) {
            self.drone_until = ctx.start;
        } else if self.drone_until <= ctx.start + 0.01 || ctx.entering(Style::FireDance) {
            let mut bars = 1;
            while ctx.in_move + bars < ctx.mv.bars
                && drone_fits(ctx.mv.chord(ctx.in_move + bars), tonic)
            {
                bars += 1;
            }
            let len = bars as f32 * BEATS_PER_BAR - 0.4;
            let root = fold_into(tonic + 36, 38, 49);
            out.push(Note {
                lane: Lane::Drone,
                pitch: root,
                vel: 0.5,
                start: ctx.start,
                dur: len,
            });
            out.push(Note {
                lane: Lane::Drone,
                pitch: root + 7,
                vel: 0.38,
                start: ctx.start + 0.02,
                dur: len,
            });
            self.drone_until = ctx.start + len as f64;
        }
    }

    // ------------------------------------------------------------ chorale

    fn chorale(&mut self, ctx: &Bar, out: &mut Vec<Note>) {
        let music = self.music.clone();
        let me = Style::Chorale;
        let d = ctx.density(me);
        let mut rng = ctx.rng.fork("chorale");
        let featured = ctx.featured == Some(me);
        let scale = &ctx.mv.scale;
        let same_as_last =
            ctx.in_move > 0 && ctx.mv.chord(ctx.in_move - 1).degree == ctx.chord.degree;
        // sparse: hold a repeated chord instead of striking it again
        let strike = self.hymn_voices.is_none()
            || !same_as_last
            || ctx.entering(me)
            || ctx.phrase_bar == 0
            || (d > 0.8 && rng.chance(0.5));
        let voices = voice_lead(
            &ctx.chord,
            self.hymn_voices.as_deref(),
            if d > 0.7 && ctx.intensity > FIERCE {
                4
            } else {
                3
            },
            52,
            76,
        );
        if voices.is_empty() {
            return;
        }
        let breath = !featured && ctx.phrase_bar == 3 && rng.chance(0.5);
        let len: f32 = if breath { 2.6 } else { 3.85 };
        let vel = 0.42 + 0.25 * ctx.intensity;
        if strike {
            let top = voices.len() - 1;
            for (i, p) in voices.iter().copied().enumerate() {
                // a suspension: the top voice leans on the note above, then sinks into the chord
                if i == top
                    && !featured
                    && ctx.chord.kind == ChordType::Triad
                    && rng.chance(0.3 * d)
                {
                    out.push(Note {
                        lane: Lane::Choir,
                        pitch: scale.step(p, 1),
                        vel: vel + 0.05,
                        start: ctx.start,
                        dur: 1.9,
                    });
                    out.push(Note {
                        lane: Lane::Choir,
                        pitch: p,
                        vel,
                        start: ctx.start + 2.0,
                        dur: len - 2.0,
                    });
                    continue;
                }
                // a passing note in an inner voice toward the next chord
                if i == 1 && rng.chance(0.25 * d) && len > 3.0 {
                    let goal = ctx
                        .next
                        .tones(p - 4, p + 4)
                        .into_iter()
                        .filter(|t| *t != p)
                        .min_by_key(|t| (t - p).abs());
                    if let Some(goal) = goal {
                        out.push(Note {
                            lane: Lane::Choir,
                            pitch: p,
                            vel,
                            start: ctx.start,
                            dur: 2.9,
                        });
                        out.push(Note {
                            lane: Lane::Choir,
                            pitch: scale.step(p, (goal - p).signum()),
                            vel: vel - 0.05,
                            start: ctx.start + 3.0,
                            dur: 0.85,
                        });
                        continue;
                    }
                }
                out.push(Note {
                    lane: Lane::Choir,
                    pitch: p,
                    vel,
                    start: ctx.start + i as f64 * 0.03,
                    dur: len,
                });
            }
        }
        self.hymn_voices = Some(voices);
        if featured {
            // the hymn tune: quarters and halves, stepwise, landing on chord tones
            let (lane, low, high) = ctx.line_of(me, Lane::Choir, (64, 81));
            let (lo, hi) = (low.max(60), high.min(81));
            let cadence = ctx.phrase_bar == 3;
            let rhythm = if cadence {
                &music.cadence
            } else {
                rng.pick(&music.tunes)
            };
            let mut p = self.melody[me as usize].unwrap_or((lo + hi) / 2);
            let tones = ctx.chord.tones(lo, hi);
            let mut t = 0.0f64;
            for (i, len) in rhythm.iter().enumerate() {
                if cadence && i > 0 {
                    break; // the cadence breathes
                }
                p = if i == 0 && !tones.is_empty() {
                    nearest(&tones, p)
                } else {
                    scale.step(
                        p,
                        rng.weighted_of(&[(-1, 3.0), (1, 3.0), (-2, 1.0), (2, 1.0), (0, 0.5)]),
                    )
                };
                p = fold_into(p, lo, hi);
                out.push(Note {
                    lane,
                    pitch: p,
                    vel: 0.6 + 0.15 * ctx.intensity,
                    start: ctx.start + t,
                    dur: len * 0.95,
                });
                t += *len as f64;
            }
            self.melody[me as usize] = Some(p);
        }
    }

    // ------------------------------------------------------------ reel

    fn reel(&mut self, ctx: &Bar, out: &mut Vec<Note>) {
        let music = self.music.clone();
        let me = Style::Reel;
        let d = ctx.density(me);
        let mut rng = ctx.rng.fork("reel");
        let featured = ctx.featured == Some(me);
        let scale = &ctx.mv.scale;
        let (lane, low, hi) = ctx.line_of(me, Lane::Whistle, (67, 91));
        let lo = low.max(62);
        let tones = ctx.chord.tones(lo, hi);
        let mut p = self.melody[me as usize].unwrap_or_else(|| nearest(&tones, (lo + hi) / 2));
        let vel = 0.55 + 0.25 * ctx.intensity;

        if !featured {
            // an answer: a short run on the last beat, ending on a tone of the next chord
            if (ctx.phrase_bar % 2 == 1 || ctx.entering(me)) && rng.chance(0.25 + 0.6 * d) {
                let end = nearest(&ctx.next.tones(lo, hi), p);
                let dir = if rng.chance(0.5) { 1 } else { -1 };
                let mut q = scale.step(end, -3 * dir);
                for i in 0..3 {
                    out.push(Note {
                        lane,
                        pitch: q,
                        vel: vel - 0.15 + i as f32 * 0.05,
                        start: ctx.start + 3.0 + i as f64 * 0.25,
                        dur: 0.22,
                    });
                    q = scale.step(q, dir);
                }
                out.push(Note {
                    lane,
                    pitch: end,
                    vel: vel - 0.05,
                    start: ctx.start + 3.75,
                    dur: if rng.chance(0.4 * d) { 1.2 } else { 0.4 },
                });
                self.melody[me as usize] = Some(end);
            }
            return;
        }

        // the reel: two motif bars, a varied repeat, a cadence (A B A' B')
        let cells = if ctx.intensity > FIERCE {
            &music.reel_cells
        } else {
            &music.reel_cells_calm
        };
        const GESTURES: [(Gesture, f32); 5] = [
            (Gesture::Up, 2.0),
            (Gesture::Down, 2.0),
            (Gesture::Turn, 2.0),
            (Gesture::Arp, 1.5),
            (Gesture::Cut, 0.8),
        ];
        let mut motif_rng = Rng::new(ctx.mv.seed).fork("reel-motif");
        let motif: Vec<([bool; 4], Gesture)> = (0..8)
            .map(|_| {
                (
                    motif_rng.weighted_of(cells),
                    motif_rng.weighted_of(&GESTURES),
                )
            })
            .collect();
        let half = (ctx.phrase_bar % 2) as usize;
        let vary = ctx.phrase_bar == 2;
        for beat in 0..4usize {
            if ctx.phrase_bar == 3 && beat >= 2 {
                if beat == 2 {
                    let end = nearest(&tones, p);
                    out.push(Note {
                        lane,
                        pitch: end,
                        vel: vel + 0.05,
                        start: ctx.start + 2.0,
                        dur: 1.7,
                    });
                    p = end;
                }
                continue;
            }
            let (mut cell, mut gesture) = motif[half * 4 + beat];
            if vary && rng.chance(0.4) {
                cell = rng.weighted_of(cells);
                gesture = *rng.pick(&[Gesture::Up, Gesture::Down, Gesture::Turn, Gesture::Arp]);
            }
            let onsets: Vec<usize> = (0..4).filter(|i| cell[*i]).collect();
            for (k, step) in onsets.iter().copied().enumerate() {
                if k == 0 && beat % 2 == 0 && !tones.is_empty() {
                    p = nearest(&tones, p);
                } else {
                    // a run that would leave the range turns round
                    p = match gesture {
                        Gesture::Up => scale.walk(p, 1, lo, hi),
                        Gesture::Down => scale.walk(p, -1, lo, hi),
                        Gesture::Turn => scale.walk(p, if k % 2 == 1 { 1 } else { -1 }, lo, hi),
                        Gesture::Arp => scale.walk(p, if k % 2 == 0 { 2 } else { -1 }, lo, hi),
                        Gesture::Cut => p,
                    };
                }
                p = fold_into(p, lo, hi);
                let at = ctx.start + beat as f64 + step as f64 / 4.0;
                let room = (onsets.get(k + 1).copied().unwrap_or(4) - step) as f32 / 4.0;
                if gesture == Gesture::Cut && k == 0 && ctx.intensity > 0.3 {
                    // a cut: a flick to the note above, right before the note
                    out.push(Note {
                        lane,
                        pitch: scale.step(p, 1),
                        vel: vel - 0.2,
                        start: at,
                        dur: 0.06,
                    });
                    out.push(Note {
                        lane,
                        pitch: p,
                        vel,
                        start: at + 0.07,
                        dur: room - 0.1,
                    });
                } else {
                    out.push(Note {
                        lane,
                        pitch: p,
                        vel: vel + if step == 0 { 0.08 } else { 0.0 },
                        start: at,
                        dur: room - 0.03,
                    });
                }
            }
        }
        self.melody[me as usize] = Some(p);
    }

    // ------------------------------------------------------------ fanfare

    fn fanfare(&mut self, ctx: &Bar, out: &mut Vec<Note>) {
        let music = self.music.clone();
        let me = Style::Fanfare;
        let d = ctx.density(me);
        let mut rng = ctx.rng.fork("fanfare");
        let featured = ctx.featured == Some(me);
        let scale = &ctx.mv.scale;
        // the calls sit low (46..67); an instrument that starts higher plays them in its
        // own lowest two octaves
        let (lane, low, high) = ctx.line_of(me, Lane::Horns, (46, 67));
        let lo = low.max(46);
        let mut hi = high.min(67);
        if hi - lo < 12 {
            hi = high.min(lo + 24);
        }
        let tones = ctx.chord.tones(lo, hi);
        if tones.is_empty() {
            return;
        }
        let vel = 0.55 + 0.3 * ctx.intensity;

        if !featured {
            // a long swelling note on the chord's root or fifth, every other bar
            if (ctx.in_move.is_multiple_of(2) || ctx.entering(me)) && rng.chance(0.3 + 0.6 * d) {
                let pcs = [ctx.chord.pitch_classes[0], ctx.chord.pitch_classes[2]];
                let low_ones: Vec<i32> = tones
                    .iter()
                    .copied()
                    .filter(|t| pcs.contains(&pitch_class(*t)) && *t <= 60)
                    .collect();
                let p = if low_ones.is_empty() {
                    tones[0]
                } else {
                    *rng.pick(&low_ones)
                };
                out.push(Note {
                    lane: Lane::Horns,
                    pitch: p,
                    vel: 0.35 + 0.2 * ctx.intensity,
                    start: ctx.start,
                    dur: if rng.chance(0.5) { 3.8 } else { 1.9 },
                });
            }
            return;
        }

        if ctx.phrase_bar.is_multiple_of(2) {
            // the call: climb through the chord tones, land high and hold
            let mut motif_rng = Rng::new(ctx.mv.seed).fork("fanfare-motif");
            let rhythm = if ctx.phrase_bar == 2 && rng.chance(0.5) {
                rng.pick(&music.fanfare_calls)
            } else {
                motif_rng.pick(&music.fanfare_calls)
            };
            let top = tones.len() as i32 - 1;
            let mut idx = ((tones.len() as f32 * rng.range(0.1, 0.4)) as i32).clamp(0, top);
            let mut t = 0.0f64;
            for (i, len) in rhythm.iter().copied().enumerate() {
                let last = i == rhythm.len() - 1;
                if i > 0 {
                    let step = if last {
                        *rng.pick(&[1, 2])
                    } else {
                        rng.weighted_of(&[(1, 3.0), (0, 1.0), (-1, 1.0), (2, 1.0)])
                    };
                    idx = (idx + step).clamp(0, top);
                }
                let p = tones[idx as usize];
                let short = len < 0.5;
                out.push(Note {
                    lane,
                    pitch: p,
                    vel: vel + if short { -0.08 } else { 0.05 },
                    start: ctx.start + t,
                    dur: len * if short { 0.85 } else { 0.95 },
                });
                // a second horn a third below on the long note, in a fight
                if last && ctx.intensity > FIERCE && lane == Lane::Horns {
                    out.push(Note {
                        lane: Lane::Horns,
                        pitch: scale.step(p, -2),
                        vel: vel - 0.15,
                        start: ctx.start + t + 0.02,
                        dur: len * 0.95,
                    });
                }
                t += len as f64;
            }
            self.melody[me as usize] = Some(tones[idx as usize]);
        } else {
            // the response, always from the horns: an echo of the call's end, lower and
            // softer, or a held note
            let last = self.melody[me as usize].unwrap_or(tones[tones.len() - 1]);
            if rng.chance(0.5) {
                let p = nearest(&tones, last - 5);
                out.push(Note {
                    lane: Lane::Horns,
                    pitch: p,
                    vel: vel - 0.2,
                    start: ctx.start,
                    dur: 1.4,
                });
                out.push(Note {
                    lane: Lane::Horns,
                    pitch: nearest(&tones, p - 3),
                    vel: vel - 0.25,
                    start: ctx.start + 1.5,
                    dur: 2.2,
                });
            } else {
                out.push(Note {
                    lane: Lane::Horns,
                    pitch: nearest(&tones, last - 3),
                    vel: vel - 0.15,
                    start: ctx.start,
                    dur: 3.6,
                });
            }
        }
    }

    // ------------------------------------------------------------ canon

    fn canon(&mut self, ctx: &Bar, out: &mut Vec<Note>) {
        let music = self.music.clone();
        let me = Style::Canon;
        let d = ctx.density(me);
        let mut rng = ctx.rng.fork("canon");
        let vel = 0.5 + 0.25 * ctx.intensity;

        if ctx.featured != Some(me) {
            // a rolled chord on the one, sometimes again on the three
            let v = voice_lead(&ctx.chord, None, if d > 0.6 { 4 } else { 3 }, 50, 74);
            for (i, p) in v.iter().enumerate() {
                out.push(Note {
                    lane: Lane::Harp,
                    pitch: *p,
                    vel: vel - 0.1,
                    start: ctx.start + i as f64 * 0.07,
                    dur: 1.8,
                });
            }
            if rng.chance(0.5 * d) {
                for (i, p) in v.iter().skip(v.len().saturating_sub(2)).enumerate() {
                    out.push(Note {
                        lane: Lane::Harp,
                        pitch: *p,
                        vel: vel - 0.2,
                        start: ctx.start + 2.0 + i as f64 * 0.09,
                        dur: 1.6,
                    });
                }
            }
            return;
        }

        // the figure: eight eighths through the chord tones, fresh each movement
        let figure = *Rng::new(ctx.mv.seed)
            .fork("canon-figure")
            .pick(&music.figures);
        let invert = ctx.phrase_bar == 2 && rng.chance(0.5);
        // the veils: voices enter one after another, two beats apart
        let voices = ((1.0 + (ctx.phrase_bar as f32 + ctx.intensity * 1.5).floor()) as usize)
            .min(music.veils.len());
        for (v, lo) in music.veils.iter().copied().enumerate().take(voices) {
            let tones = ctx.chord.tones(lo, lo + 16);
            if tones.is_empty() {
                continue;
            }
            for (i, step) in figure.iter().copied().enumerate() {
                let at = i as f64 * 0.5 + v as f64 * 2.0;
                if at >= BAR {
                    break;
                }
                if v > 0 && rng.chance(0.25) {
                    continue; // later veils are thinner
                }
                let k = if invert { 4 - step } else { step };
                let p = tones[k.min(tones.len() - 1)];
                // the first veil is the bard's own line
                let (lane, pitch) = match ctx.line {
                    Some((low, high)) if v == 0 => (Lane::Held, fold_into(p, low, high)),
                    _ => (Lane::Harp, p),
                };
                out.push(Note {
                    lane,
                    pitch,
                    vel: vel - v as f32 * 0.1 + if i % 4 == 0 { 0.06 } else { 0.0 },
                    start: ctx.start + at,
                    dur: 0.9,
                });
            }
        }
    }
}

/// Can a tonic and fifth drone sound under this chord without a semitone rub?
fn drone_fits(chord: &Chord, tonic: i32) -> bool {
    !chord.rubs(tonic) && !chord.rubs(tonic + 7)
}
