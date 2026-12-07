//! Town musicians' pieces: what a lutenist by the hearth or a fiddler and a drummer on the
//! market play. Unlike the bard's weave a piece is finished music: an intro, a tune (A), a
//! second tune (B), the tune again and a real ending, then the players rest. One to four
//! players, each on what they hold, one part each, composed from a seed and a mood.
//!
//! A part renders on its own (mono, to be played where its player stands); parts of one
//! piece started together are in time. The tempo is steady, so beat `n` is at
//! `n * beat_seconds()`; `Part::notes` has every stroke for playing animations.

use crate::data::{Backing, Groove, Held, Mood, Music, Section, Stroke, BEATS_PER_BAR};
use crate::dsp::{db_to_gain, pan_gains, Limiter, Reverb};
use crate::rng::{hash32, Rng};
use crate::theory::{
    fold_into, nearest, pitch_class, voice_lead, Chord, ChordType, Scale, PITCH_NAMES,
};
use crate::voice::Instrument;

pub const MAX_PLAYERS: usize = 4;

/// One stroke of a part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartNote {
    /// A drum's rim sound instead of its skin.
    pub rim: bool,
    pub pitch: i32,
    pub vel: f32,
    /// Beats from the start of the piece.
    pub start: f32,
    /// Beats.
    pub dur: f32,
}

/// What one player plays.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Index into `Music::held`: the instrument.
    pub held: usize,
    pub notes: Vec<PartNote>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// The mood's id.
    pub mood: String,
    /// "D dorian".
    pub key: String,
    pub bpm: f32,
    pub bars: u32,
    /// Seconds the last notes ring after the last bar.
    pub ring_out: f32,
    /// One per player, in the order asked.
    pub parts: Vec<Part>,
}

#[derive(Clone, Copy, Debug)]
struct TuneNote {
    /// Beats from the section start.
    at: f32,
    dur: f32,
    pitch: i32,
    accent: bool,
}

#[derive(Clone, Copy)]
enum Gesture {
    Up,
    Down,
    Turn,
    Arp,
}

const GESTURES: [(Gesture, f32); 4] = [
    (Gesture::Up, 2.0),
    (Gesture::Down, 2.0),
    (Gesture::Turn, 1.5),
    (Gesture::Arp, 1.5),
];

/// An 8-bar tune over `chords`, in [lo, hi]: a two-bar idea, answered, repeated, and closed
/// (bars 4 and 8 end on a long note; with `home`, the last one is the chord's root).
fn tune(
    chords: &[Chord],
    scale: &Scale,
    (lo, hi): (i32, i32),
    mood: &Mood,
    rng: &mut Rng,
    home: bool,
) -> Vec<TuneNote> {
    // per beat of the two-bar idea: its rhythm cell (none = hold the note before) and its move
    let idea: Vec<(Option<[bool; 4]>, Gesture)> = (0..8)
        .map(|i| {
            let hold = i % 4 != 0 && rng.chance(mood.hold);
            (
                (!hold).then(|| rng.weighted_of(&mood.cells)),
                rng.weighted_of(&GESTURES),
            )
        })
        .collect();
    let mut p = nearest(&chords[0].tones(lo, hi), (lo + hi) / 2 + rng.int(-2, 3));
    let mut notes: Vec<TuneNote> = Vec::new();
    for (bar, chord) in chords.iter().enumerate() {
        let tones = chord.tones(lo, hi);
        let closing = bar % 4 == 3;
        for beat in 0..4 {
            let at = (bar * 4 + beat) as f32;
            if closing && beat >= 2 {
                if beat == 2 {
                    let roots: Vec<i32> = tones
                        .iter()
                        .copied()
                        .filter(|t| pitch_class(*t) == chord.pitch_classes[0])
                        .collect();
                    p = if home && bar == chords.len() - 1 {
                        nearest(&roots, p)
                    } else {
                        nearest(&tones, p)
                    };
                    notes.push(TuneNote {
                        at,
                        dur: 2.0,
                        pitch: p,
                        accent: true,
                    });
                }
                continue;
            }
            let (cell, mut gesture) = idea[(bar % 2) * 4 + beat];
            if bar >= 4 && rng.chance(0.25) {
                gesture = rng.weighted_of(&GESTURES); // the repeat is not a copy
            }
            let Some(cell) = cell else {
                if let Some(last) = notes.last_mut() {
                    last.dur += 1.0;
                }
                continue;
            };
            let onsets: Vec<usize> = (0..4).filter(|i| cell[*i]).collect();
            for (k, step) in onsets.iter().copied().enumerate() {
                p = if k == 0 && beat % 2 == 0 && !tones.is_empty() {
                    nearest(&tones, p)
                } else {
                    let steps = match gesture {
                        Gesture::Up => 1,
                        Gesture::Down => -1,
                        Gesture::Turn => {
                            if k % 2 == 1 {
                                1
                            } else {
                                -1
                            }
                        }
                        Gesture::Arp => {
                            if k % 2 == 0 {
                                2
                            } else {
                                -1
                            }
                        }
                    };
                    scale.walk(p, steps, lo, hi)
                };
                let room = (onsets.get(k + 1).copied().unwrap_or(4) - step) as f32 / 4.0;
                notes.push(TuneNote {
                    at: at + step as f32 / 4.0,
                    dur: room,
                    pitch: p,
                    accent: step == 0 && beat % 2 == 0,
                });
            }
        }
    }
    // long notes and notes on a beat never rub a semitone against the harmony
    for n in &mut notes {
        if n.dur >= 0.7 || n.at.fract() == 0.0 {
            n.pitch = chords[(n.at / BEATS_PER_BAR) as usize].consonant(n.pitch);
        }
    }
    notes
}

/// The octave shift that puts a tune best into an instrument's range.
fn octave_for(tune: &[TuneNote], (low, high): (i32, i32)) -> i32 {
    let min = tune.iter().map(|n| n.pitch).min().unwrap_or(low);
    let max = tune.iter().map(|n| n.pitch).max().unwrap_or(high);
    (-3..=3)
        .min_by_key(|k| {
            (
                (low - (min + 12 * k)).max(0) + (max + 12 * k - high).max(0),
                (min + max + 24 * k - low - high).abs(),
            )
        })
        .unwrap_or(0)
}

/// What a player remembers from bar to bar while accompanying.
#[derive(Default)]
struct Backer {
    voicing: Option<Vec<i32>>,
    long: Option<i32>,
    rested: bool,
}

/// One bar of a piece, as an accompanist sees it.
struct BarCtx<'a> {
    /// The bar's first beat.
    at: f32,
    chord: &'a Chord,
    energy: f32,
    vel: f32,
    /// The piece's last bar: one last chord, left to ring.
    last: bool,
    /// The bar before the last, or the last of a four-bar phrase.
    phrase_end: bool,
    figure: &'a [usize; 8],
    groove: &'a Groove,
    /// The player's place in the group, so two of a kind do not double each other.
    slot: usize,
}

fn back(held: &Held, ctx: &BarCtx, state: &mut Backer, rng: &mut Rng, out: &mut Vec<PartNote>) {
    let mut put = |pitch: i32, vel: f32, at: f32, dur: f32, rim: bool| {
        out.push(PartNote {
            rim,
            pitch,
            vel,
            start: ctx.at + at,
            dur,
        })
    };
    let (low, _) = held.range.unwrap_or((36, 48));
    let v = ctx.vel;
    let bass = fold_into(ctx.chord.root, low, low + 11);
    match held.backing {
        Backing::Strum => {
            let voicing = voice_lead(ctx.chord, state.voicing.as_deref(), 3, low + 7, low + 24);
            if ctx.last || ctx.energy <= 0.35 {
                // one rolled chord, left to ring
                put(bass, v - 0.05, 0.0, 3.6, false);
                for (i, p) in voicing.iter().enumerate() {
                    put(*p, v - 0.1, 0.07 * (i + 1) as f32, 3.5, false);
                }
            } else if ctx.energy <= 0.6 {
                put(bass, v - 0.05, 0.0, 1.8, false);
                for (i, p) in voicing.iter().enumerate() {
                    put(*p, v - 0.12, 2.0 + 0.04 * i as f32, 1.8, false);
                }
                if rng.chance(0.3) {
                    if let Some(top) = voicing.last() {
                        put(*top, v - 0.2, 3.5, 0.4, false);
                    }
                }
            } else {
                // bass, strum, the fifth, strum
                put(bass, v, 0.0, 0.9, false);
                put(
                    fold_into(ctx.chord.root + 7, low, low + 11),
                    v - 0.05,
                    2.0,
                    0.9,
                    false,
                );
                for beat in [1.0, 3.0] {
                    for (i, p) in voicing.iter().enumerate() {
                        put(*p, v - 0.12, beat + 0.025 * i as f32, 0.7, false);
                    }
                }
                if rng.chance(0.35) {
                    for (i, p) in voicing.iter().rev().take(2).enumerate() {
                        put(*p, v - 0.22, 3.5 + 0.02 * i as f32, 0.4, false);
                    }
                }
            }
            state.voicing = Some(voicing);
        }
        Backing::Arpeggio => {
            let tones = ctx.chord.tones(low, low + 19);
            let tone = |k: usize| tones[k.min(tones.len() - 1)];
            if tones.is_empty() {
                return;
            }
            if ctx.last {
                for (i, k) in [0, 1, 2, 3].into_iter().enumerate() {
                    put(tone(k), v - 0.08, 0.09 * i as f32, 3.5, false);
                }
            } else if ctx.energy > 0.6 {
                for (i, k) in ctx.figure.iter().enumerate() {
                    put(
                        tone(*k),
                        v - 0.12 + if i % 4 == 0 { 0.06 } else { 0.0 },
                        i as f32 * 0.5,
                        0.9,
                        false,
                    );
                }
            } else {
                let beats: &[usize] = if ctx.energy > 0.35 {
                    &[0, 1, 2, 3]
                } else {
                    &[0, 1, 2]
                };
                for b in beats {
                    put(
                        tone(ctx.figure[b * 2]),
                        v - 0.12 + if *b == 0 { 0.06 } else { 0.0 },
                        *b as f32,
                        1.8,
                        false,
                    );
                }
            }
        }
        Backing::Drone => {
            if ctx.energy > 0.6 && !ctx.last {
                // a bowed chop, leaning on the off beats
                for beat in 0..4 {
                    let lean = if beat % 2 == 1 { 0.08 } else { 0.0 };
                    put(bass, v - 0.2 + lean, beat as f32, 0.8, false);
                    put(bass + 7, v - 0.25 + lean, beat as f32 + 0.01, 0.8, false);
                }
            } else {
                let len = if ctx.last { 3.2 } else { 3.8 };
                put(bass, v - 0.2, 0.0, len, false);
                put(bass + 7, v - 0.25, 0.02, len, false);
            }
        }
        Backing::Long => {
            // a held note under the tune: the chord's third or fifth, moving as little as it can
            let wanted = ctx.chord.pitch_classes[if ctx.last { 0 } else { 1 + ctx.slot % 2 }];
            let tones: Vec<i32> = (low + 2..=low + 17)
                .filter(|t| pitch_class(*t) == wanted)
                .collect();
            let p = nearest(&tones, state.long.unwrap_or(low + 9));
            if ctx.last {
                put(p, v - 0.15, 0.0, 3.2, false);
            } else if !state.rested && rng.chance(0.25) {
                state.rested = true; // a breath
            } else {
                state.rested = false;
                put(p, v - 0.22, 0.0, 3.6, false);
            }
            state.long = Some(p);
        }
        Backing::Beat => {
            if ctx.last {
                put(36, 0.95, 0.0, 1.0, false);
                put(81, 0.5, 0.03, 0.2, true);
                return;
            }
            let fill = ctx.phrase_end && rng.chance(0.4 + 0.5 * ctx.energy);
            for (s, stroke) in ctx.groove.iter().enumerate() {
                let at = s as f32 / 4.0;
                if fill && s >= 12 {
                    put(
                        84 - (s as i32 - 12),
                        0.4 + (s - 12) as f32 * 0.12,
                        at,
                        0.2,
                        true,
                    );
                    continue;
                }
                match stroke {
                    Stroke::Dum => {
                        if s == 0 || rng.chance(0.95) {
                            put(36, v + if s == 0 { 0.15 } else { 0.0 }, at, 0.6, false);
                        }
                    }
                    Stroke::SoftDum => {
                        if rng.chance(0.8) {
                            put(36, v - 0.3, at, 0.6, false);
                        }
                    }
                    Stroke::Tek => {
                        if rng.chance(0.6 + 0.35 * ctx.energy) {
                            put(
                                if rng.chance(0.3) { 86 } else { 81 },
                                v - 0.15 + if s % 4 == 0 { 0.1 } else { 0.0 },
                                at,
                                0.2,
                                true,
                            );
                        }
                    }
                    Stroke::Rest => {
                        if s % 2 == 1 && rng.chance(0.07 * ctx.energy) {
                            put(88, 0.25, at, 0.12, true);
                        }
                    }
                }
            }
        }
    }
}

impl Piece {
    /// Composes a piece for these players (instrument ids of `held` in data/music.json: lute,
    /// wind_flute, brass_horn, drum, lyre, fiddle) in a mood (`pieces.moods`). The same
    /// players, mood and seed give the same piece.
    pub fn compose(
        music: &Music,
        players: &[&str],
        mood: &str,
        seed: u32,
    ) -> Result<Piece, String> {
        if players.is_empty() || players.len() > MAX_PLAYERS {
            return Err(format!(
                "a piece is for 1 to {MAX_PLAYERS} players, not {}",
                players.len()
            ));
        }
        let held = players
            .iter()
            .map(|p| music.held_index(p))
            .collect::<Result<Vec<_>, _>>()?;
        let mood = music.mood(mood)?;
        let rng = Rng::new(hash32(&mood.id, seed));
        let mut pick = rng.fork("frame");
        let bpm = pick.range(mood.bpm.0, mood.bpm.1).round();
        let mode = &music.modes[*pick.pick(&mood.modes)];
        let scale = Scale::new(*pick.pick(&music.movements.home_keys), &mode.scale);
        let chord = |degree: i32| Chord::build(&scale, degree, ChordType::Triad);
        let (tonic, cadence) = (chord(0), chord(mode.cadence));

        // the harmony: A comes home, B leads back to A
        let degrees_a = pick.pick(&mode.progressions).clone();
        let others: Vec<&Vec<i32>> = mode
            .progressions
            .iter()
            .filter(|p| **p != degrees_a)
            .collect();
        let degrees_b = if others.is_empty() {
            degrees_a.iter().cycle().skip(4).take(8).copied().collect()
        } else {
            (*pick.pick(&others)).clone()
        };
        let mut chords_a: Vec<Chord> = degrees_a.iter().map(|d| chord(*d)).collect();
        let mut chords_b: Vec<Chord> = degrees_b.iter().map(|d| chord(*d)).collect();
        if chords_a[6].degree == 0 {
            chords_a[6] = cadence.clone();
        }
        chords_a[7] = tonic.clone();
        chords_b[7] = cadence.clone();
        let tune_a = tune(&chords_a, &scale, (60, 77), mood, &mut rng.fork("a"), true);
        let tune_b = tune(&chords_b, &scale, (64, 81), mood, &mut rng.fork("b"), false);

        let melodic: Vec<usize> = (0..held.len())
            .filter(|i| music.held[held[*i]].range.is_some())
            .collect();
        let figure = *pick.pick(&music.figures);
        let groove_a = if mood.energy > 0.6 {
            pick.int(0, music.grooves.len() as i32 - 1) as usize
        } else {
            *pick.pick(&music.calm_grooves)
        };
        let groove_b = *pick.pick(&music.calm_grooves);
        let tunes_in_form = mood
            .form
            .iter()
            .filter(|s| matches!(s, Section::A | Section::B))
            .count();
        let vel = 0.5 + 0.3 * mood.energy;

        let mut parts: Vec<Part> = held
            .iter()
            .map(|h| Part {
                held: *h,
                notes: Vec::new(),
            })
            .collect();
        let mut backers: Vec<Backer> = held.iter().map(|_| Backer::default()).collect();
        let mut rngs: Vec<Rng> = (0..held.len())
            .map(|i| rng.fork(&format!("player:{i}")))
            .collect();
        let total_bars: u32 = mood.form.iter().map(|s| s.bars()).sum();
        let (mut bar0, mut tune_no) = (0u32, 0usize);
        let mut line = [None::<i32>; MAX_PLAYERS];
        for section in &mood.form {
            let start = bar0 as f32 * BEATS_PER_BAR;
            let (chords, tune_here): (Vec<Chord>, Option<&Vec<TuneNote>>) = match section {
                Section::Intro => (vec![tonic.clone(), tonic.clone()], None),
                Section::A => (chords_a.clone(), Some(&tune_a)),
                Section::B => (chords_b.clone(), Some(&tune_b)),
                Section::End => (vec![cadence.clone(), tonic.clone()], None),
            };
            // who has the tune: the players take turns, and the first has the last word
            let lead = match (tune_here, section) {
                (Some(_), _) if !melodic.is_empty() => {
                    let i = if tune_no + 1 == tunes_in_form {
                        0
                    } else {
                        tune_no % melodic.len()
                    };
                    Some(melodic[i])
                }
                (None, Section::End) => melodic.first().copied(),
                _ => None,
            };
            let others_back = |me: usize| melodic.iter().any(|m| *m != me);
            for (i, part) in parts.iter_mut().enumerate() {
                let h = &music.held[part.held];
                let prng = &mut rngs[i];
                let is_lead = lead == Some(i);
                // a player who can only hold notes waits out the intro when others set it up
                let waits = *section == Section::Intro
                    && h.backing == Backing::Long
                    && melodic.first() == Some(&i)
                    && others_back(i);
                // a lead accompanies itself with a bass when nobody else does and its hands can
                let own_bass = is_lead
                    && !others_back(i)
                    && matches!(h.backing, Backing::Strum | Backing::Arpeggio);
                if let (true, Some(tune), Some(range)) = (is_lead, tune_here, h.range) {
                    let shift = 12 * octave_for(tune, range);
                    let again = tune_no >= 2
                        || (tune_no == 1 && mood.form.iter().filter(|s| *s == section).count() > 1);
                    for n in tune {
                        let pitch = fold_into(n.pitch + shift, range.0, range.1);
                        let v = vel + 0.08 + if n.accent { 0.07 } else { 0.0 };
                        if again && n.dur >= 1.0 && prng.chance(0.2) {
                            // an ornament on the way back: a flick from the note above
                            part.notes.push(PartNote {
                                rim: false,
                                pitch: scale.step(pitch, 1),
                                vel: v - 0.15,
                                start: start + n.at,
                                dur: 0.08,
                            });
                            part.notes.push(PartNote {
                                rim: false,
                                pitch,
                                vel: v,
                                start: start + n.at + 0.09,
                                dur: n.dur * 0.9 - 0.09,
                            });
                        } else {
                            part.notes.push(PartNote {
                                rim: false,
                                pitch,
                                vel: v,
                                start: start + n.at,
                                dur: n.dur * 0.9,
                            });
                        }
                        line[i] = Some(pitch);
                    }
                }
                if let (true, Section::End, Some((low, high))) = (is_lead, section, h.range) {
                    // the way home: down the scale onto the key note, and stay
                    let roots: Vec<i32> = tonic
                        .tones(low, high)
                        .into_iter()
                        .filter(|t| pitch_class(*t) == tonic.pitch_classes[0])
                        .collect();
                    let home = nearest(&roots, line[i].unwrap_or((low + high) / 2));
                    for step in 0..4 {
                        let pitch = fold_into(scale.step(home, 4 - step), low, high);
                        part.notes.push(PartNote {
                            rim: false,
                            pitch,
                            vel: vel + 0.05,
                            start: start + step as f32,
                            dur: 0.92,
                        });
                    }
                    part.notes.push(PartNote {
                        rim: false,
                        pitch: home,
                        vel: vel + 0.12,
                        start: start + BEATS_PER_BAR,
                        dur: 3.2,
                    });
                }
                for (b, chord) in chords.iter().enumerate() {
                    let bar = bar0 + b as u32;
                    let at = bar as f32 * BEATS_PER_BAR;
                    let last = bar + 1 == total_bars;
                    if is_lead
                        && !own_bass
                        && !(last && matches!(h.backing, Backing::Strum | Backing::Arpeggio))
                    {
                        continue;
                    }
                    if waits {
                        continue;
                    }
                    let (low, _) = h.range.unwrap_or((36, 48));
                    if is_lead && !last {
                        // the lead's own bass under its tune
                        part.notes.push(PartNote {
                            rim: false,
                            pitch: fold_into(chord.root, low, low + 11),
                            vel: vel - 0.2,
                            start: at,
                            dur: 1.8,
                        });
                        if mood.energy > 0.5 {
                            part.notes.push(PartNote {
                                rim: false,
                                pitch: fold_into(chord.root + 7, low, low + 11),
                                vel: vel - 0.25,
                                start: at + 2.0,
                                dur: 1.8,
                            });
                        }
                        continue;
                    }
                    let ctx = BarCtx {
                        at,
                        chord,
                        energy: if *section == Section::Intro {
                            mood.energy * 0.8
                        } else {
                            mood.energy
                        },
                        vel: if *section == Section::Intro {
                            vel - 0.08
                        } else {
                            vel
                        },
                        last,
                        phrase_end: bar + 2 == total_bars || (tune_here.is_some() && b % 4 == 3),
                        figure: &figure,
                        groove: if mood.energy <= 0.35 {
                            &music.resting
                        } else {
                            &music.grooves[if *section == Section::B {
                                groove_b
                            } else {
                                groove_a
                            }]
                            .1
                        },
                        slot: i,
                    };
                    back(h, &ctx, &mut backers[i], prng, &mut part.notes);
                }
            }
            if tune_here.is_some() {
                tune_no += 1;
            }
            bar0 += section.bars();
        }

        for (part, prng) in parts.iter_mut().zip(&mut rngs) {
            part.tidy(prng);
        }
        Ok(Piece {
            mood: mood.id.clone(),
            key: format!("{} {}", PITCH_NAMES[scale.root as usize], mode.name),
            bpm,
            bars: total_bars,
            ring_out: music.pieces.ring_out,
            parts,
        })
    }

    pub fn beat_seconds(&self) -> f32 {
        60.0 / self.bpm
    }

    pub fn beats(&self) -> u32 {
        self.bars * BEATS_PER_BAR as u32
    }

    /// The whole length: the bars and the ring-out after them.
    pub fn seconds(&self) -> f32 {
        self.beats() as f32 * self.beat_seconds() + self.ring_out
    }

    /// One player's part as mono samples, `seconds()` long: to be played where the player is.
    pub fn render_part(&self, music: &Music, part: usize, sample_rate: f32) -> Vec<f32> {
        let p = &self.parts[part];
        let held = &music.held[p.held];
        let total = (self.seconds() * sample_rate).ceil() as usize;
        let seed = hash32(&held.item, part as u32 + 1);
        let mut main = Instrument::new(held.patch.clone(), sample_rate, seed);
        let mut rim = held
            .rim
            .as_ref()
            .map(|r| Instrument::new(r.clone(), sample_rate, seed ^ 0x52494d));
        let gain = db_to_gain(music.pieces.gain_db);
        let rim_gain = db_to_gain(music.pieces.rim_gain_db);
        let mut reverb = Reverb::new(sample_rate, music.mix.reverb_size, music.mix.reverb_damping);
        let mut limiter = Limiter::new(sample_rate);
        let send = music.pieces.reverb;

        // (frame, on, rim, pitch, velocity), offs before ons on the same frame
        let frames_per_beat = self.beat_seconds() * sample_rate;
        let mut events: Vec<(usize, bool, bool, i32, f32)> = Vec::with_capacity(p.notes.len() * 2);
        for n in &p.notes {
            let on = (n.start * frames_per_beat).round() as usize;
            let off = (((n.start + n.dur) * frames_per_beat).round() as usize).max(on + 1);
            events.push((on, true, n.rim, n.pitch, n.vel.clamp(0.05, 1.0)));
            events.push((off, false, n.rim, n.pitch, 0.0));
        }
        events.sort_by_key(|e| (e.0, e.1));

        let mut out = vec![0.0f32; total];
        let mut scratch = [[0.0f32; 512]; 4];
        let (mut pos, mut next) = (0, 0);
        while pos < total {
            while next < events.len() && events[next].0 <= pos {
                let (_, on, is_rim, pitch, vel) = events[next];
                let instrument = if is_rim {
                    rim.as_mut()
                } else {
                    Some(&mut main)
                };
                if let Some(i) = instrument {
                    if on {
                        i.note_on(pitch, vel);
                    } else {
                        i.note_off(pitch);
                    }
                }
                next += 1;
            }
            let until = events
                .get(next)
                .map_or(total, |e| e.0.min(total))
                .min(pos + 512);
            let n = until - pos;
            let [l, r, rl, rr] = &mut scratch;
            for buf in [&mut *l, &mut *r, &mut *rl, &mut *rr] {
                buf[..n].fill(0.0);
            }
            main.render(&mut l[..n], &mut r[..n]);
            if let Some(i) = &mut rim {
                i.render(&mut rl[..n], &mut rr[..n]);
            }
            for k in 0..n {
                let dry = ((l[k] + r[k]) * 0.5 + (rl[k] + rr[k]) * 0.5 * rim_gain) * gain;
                let (wl, wr) = reverb.process(dry * send);
                out[pos + k] = limiter.process(dry + (wl + wr) * 0.5, 0.0).0;
            }
            pos = until;
        }
        out
    }

    /// Every part together in stereo, the players spread from left to right: for listening
    /// to a piece outside the game.
    pub fn render_mix(&self, music: &Music, sample_rate: f32) -> (Vec<f32>, Vec<f32>) {
        let total = (self.seconds() * sample_rate).ceil() as usize;
        let (mut l, mut r) = (vec![0.0f32; total], vec![0.0f32; total]);
        let n = self.parts.len();
        for i in 0..n {
            let pan = if n == 1 {
                0.0
            } else {
                -0.5 + i as f32 / (n - 1) as f32
            };
            let (gl, gr) = pan_gains(pan);
            for (k, s) in self
                .render_part(music, i, sample_rate)
                .into_iter()
                .enumerate()
            {
                l[k] += s * gl * std::f32::consts::SQRT_2;
                r[k] += s * gr * std::f32::consts::SQRT_2;
            }
        }
        let mut limiter = Limiter::new(sample_rate);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            (*a, *b) = limiter.process(*a, *b);
        }
        (l, r)
    }
}

impl Part {
    /// Seconds from the start of the piece of every stroke, for a playing animation.
    pub fn onsets(&self, piece: &Piece) -> Vec<f32> {
        self.notes
            .iter()
            .map(|n| n.start * piece.beat_seconds())
            .collect()
    }

    /// Puts the notes in order, gives them a human touch, and ends a note before the same
    /// note is struck again (one string cannot ring twice).
    fn tidy(&mut self, rng: &mut Rng) {
        for n in &mut self.notes {
            if n.start > 0.01 {
                n.start += rng.jitter(0.012);
            }
            n.vel = (n.vel * (1.0 + rng.jitter(0.06))).clamp(0.05, 1.0);
        }
        self.notes.sort_by(|a, b| a.start.total_cmp(&b.start));
        for i in 0..self.notes.len() {
            let n = self.notes[i];
            let again = self.notes[i + 1..]
                .iter()
                .find(|m| m.rim == n.rim && m.pitch == n.pitch)
                .map(|m| m.start);
            if let Some(next) = again {
                if next < n.start + n.dur {
                    self.notes[i].dur = (next - n.start - 0.01).max(0.02);
                }
            }
        }
    }
}
