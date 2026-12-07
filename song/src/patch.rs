//! An instrument as data. There is one voice (`voice.rs`); a frame drum is a sine with a
//! pitch drop and a noise slap, a horn is saws through a moving filter and fixed body
//! resonances, a lute is two plucked strings. A new instrument is a new entry in
//! `data/music.json`, never a new synthesizer.

use crate::dsp::{AdsrSpec, FilterMode, Wave};
use serde::Deserialize;

pub const MAX_OSCILLATORS: usize = 6;
pub const MAX_FORMANT_PEAKS: usize = 4;

/// What one oscillator of a patch sounds like.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// A band-limited wave, optionally several detuned copies spread over the stereo field.
    Wave {
        wave: Wave,
        pw: f32,
        unison: usize,
        spread_cents: f32,
    },
    /// Two-operator FM. `index_env` is extra index at the note start that decays in `index_decay` s (a strike).
    Fm {
        ratio: f32,
        index: f32,
        index_env: f32,
        index_decay: f32,
        feedback: f32,
    },
    Noise {
        pink: bool,
    },
    /// A plucked string: seconds to fall 60 dB, brightness 0..1.
    Pluck {
        decay: f32,
        brightness: f32,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Osc {
    pub source: Source,
    pub level: f32,
    /// Frequency ratio from octave, semitones and cents.
    pub ratio: f32,
    /// Seconds for this oscillator alone to fade 60 dB from the note start (a chiff, a slap,
    /// a bell's high partials). None = it lasts as long as the note.
    pub fade: Option<f32>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    pub mode: FilterMode,
    pub cutoff: f32,
    #[serde(default)]
    pub resonance: f32,
    /// 0..1: how much the cutoff follows the played pitch.
    #[serde(default)]
    pub key_track: f32,
    /// Octaves of cutoff sweep at the envelope's top.
    #[serde(default)]
    pub env_amount: f32,
    #[serde(default)]
    pub env: Option<AdsrSpec>,
    /// Octaves of extra cutoff at full velocity: louder is brighter.
    #[serde(default)]
    pub velocity: f32,
}

/// Fixed resonances after the filter: the body of an instrument (a horn's bell, a
/// soundbox, a vowel). They do not follow the pitch, which is what makes them a body.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Formant {
    /// (Hz, gain) per peak.
    pub peaks: Vec<(f32, f32)>,
    pub resonance: f32,
    /// How much of the unfiltered sound passes beside the peaks.
    #[serde(default)]
    pub dry: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lfo {
    /// Hz
    pub rate: f32,
    /// Seconds before it fades in (vibrato that comes late).
    #[serde(default)]
    pub delay: f32,
    /// Semitones of vibrato.
    #[serde(default)]
    pub pitch: f32,
    /// Octaves of cutoff movement.
    #[serde(default)]
    pub cutoff: f32,
    /// 0..1 tremolo depth.
    #[serde(default)]
    pub amp: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub id: String,
    pub name: String,
    pub poly: usize,
    /// Always sound this note, whatever is played (drums).
    pub fixed_note: Option<i32>,
    /// Playable range: notes outside are moved into it by octaves.
    pub range: Option<(i32, i32)>,
    pub oscillators: Vec<Osc>,
    pub amp: AdsrSpec,
    pub filter: Option<Filter>,
    pub formant: Option<Formant>,
    /// (semitones, seconds): a pitch offset at the note start that decays away. Positive
    /// drops into the note (drums), negative scoops up (horns).
    pub pitch_env: Option<(f32, f32)>,
    pub lfo: Option<Lfo>,
    pub drive: f32,
    pub level: f32,
    /// 0..1: how strongly velocity scales loudness.
    pub velocity: f32,
}

/// One oscillator as written in the data file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOsc {
    #[serde(rename = "type")]
    kind: String,
    level: f32,
    #[serde(default)]
    octave: f32,
    #[serde(default)]
    semi: f32,
    #[serde(default)]
    detune: f32,
    fade: Option<f32>,
    wave: Option<Wave>,
    pw: Option<f32>,
    unison: Option<usize>,
    spread: Option<f32>,
    ratio: Option<f32>,
    index: Option<f32>,
    index_env: Option<f32>,
    index_decay: Option<f32>,
    feedback: Option<f32>,
    pink: Option<bool>,
    decay: Option<f32>,
    brightness: Option<f32>,
}

/// An instrument as written in the data file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawPatch {
    name: String,
    /// What it is modelled on, for people reading the data.
    #[allow(dead_code)]
    description: String,
    poly: usize,
    fixed_note: Option<i32>,
    range: Option<(i32, i32)>,
    oscillators: Vec<RawOsc>,
    amp: AdsrSpec,
    filter: Option<Filter>,
    formant: Option<Formant>,
    pitch_env: Option<(f32, f32)>,
    lfo: Option<Lfo>,
    #[serde(default)]
    drive: f32,
    level: f32,
    #[serde(default = "default_velocity")]
    velocity: f32,
}

fn default_velocity() -> f32 {
    0.6
}

fn within(what: &str, v: f32, lo: f32, hi: f32) -> Result<(), String> {
    if v.is_finite() && v >= lo && v <= hi {
        Ok(())
    } else {
        Err(format!("{what} = {v} is not in [{lo}, {hi}]"))
    }
}

fn adsr(what: &str, e: AdsrSpec) -> Result<(), String> {
    within(&format!("{what} attack"), e.0, 0.0, 20.0)?;
    within(&format!("{what} decay"), e.1, 0.0, 30.0)?;
    within(&format!("{what} sustain"), e.2, 0.0, 1.0)?;
    within(&format!("{what} release"), e.3, 0.0, 30.0)
}

impl RawOsc {
    fn build(self, i: usize) -> Result<Osc, String> {
        let unused = |names: &[(&str, bool)]| -> Result<(), String> {
            match names.iter().find(|(_, set)| *set) {
                Some((n, _)) => Err(format!(
                    "oscillator {i} ({}) has `{n}`, which that type does not use",
                    self.kind
                )),
                None => Ok(()),
            }
        };
        let need = |name: &str, v: Option<f32>| {
            v.ok_or(format!("oscillator {i} ({}) needs `{name}`", self.kind))
        };
        let wave_f = [
            ("pw", self.pw.is_some()),
            ("unison", self.unison.is_some()),
            ("spread", self.spread.is_some()),
            ("wave", self.wave.is_some()),
        ];
        let fm_f = [
            ("ratio", self.ratio.is_some()),
            ("index", self.index.is_some()),
            ("index_env", self.index_env.is_some()),
            ("index_decay", self.index_decay.is_some()),
            ("feedback", self.feedback.is_some()),
        ];
        let noise_f = [("pink", self.pink.is_some())];
        let pluck_f = [
            ("decay", self.decay.is_some()),
            ("brightness", self.brightness.is_some()),
        ];
        let source = match self.kind.as_str() {
            "wave" => {
                unused(&[&fm_f[..], &noise_f[..], &pluck_f[..]].concat())?;
                let unison = self.unison.unwrap_or(1);
                if !(1..=7).contains(&unison) {
                    return Err(format!("oscillator {i}: unison {unison} is not 1..7"));
                }
                let pw = self.pw.unwrap_or(0.5);
                within(&format!("oscillator {i} pw"), pw, 0.05, 0.95)?;
                Source::Wave {
                    wave: self
                        .wave
                        .ok_or(format!("oscillator {i} (wave) needs `wave`"))?,
                    pw,
                    unison,
                    spread_cents: self.spread.unwrap_or(0.0),
                }
            }
            "fm" => {
                unused(&[&wave_f[..], &noise_f[..], &pluck_f[..]].concat())?;
                Source::Fm {
                    ratio: need("ratio", self.ratio)?,
                    index: need("index", self.index)?,
                    index_env: self.index_env.unwrap_or(0.0),
                    index_decay: self.index_decay.unwrap_or(0.3),
                    feedback: self.feedback.unwrap_or(0.0),
                }
            }
            "noise" => {
                unused(&[&wave_f[..], &fm_f[..], &pluck_f[..]].concat())?;
                if self.octave != 0.0 || self.semi != 0.0 || self.detune != 0.0 {
                    return Err(format!(
                        "oscillator {i} (noise) has a pitch offset, which noise does not use"
                    ));
                }
                Source::Noise {
                    pink: self.pink.unwrap_or(false),
                }
            }
            "pluck" => {
                unused(&[&wave_f[..], &fm_f[..], &noise_f[..]].concat())?;
                let brightness = need("brightness", self.brightness)?;
                within(&format!("oscillator {i} brightness"), brightness, 0.0, 1.0)?;
                Source::Pluck {
                    decay: need("decay", self.decay)?,
                    brightness,
                }
            }
            other => {
                return Err(format!(
                    "oscillator {i} has unknown type `{other}` (wave, fm, noise, pluck)"
                ))
            }
        };
        within(&format!("oscillator {i} level"), self.level, 0.0, 4.0)?;
        if let Some(f) = self.fade {
            within(&format!("oscillator {i} fade"), f, 0.001, 60.0)?;
        }
        Ok(Osc {
            source,
            level: self.level,
            ratio: 2f32.powf(self.octave + self.semi / 12.0 + self.detune / 1200.0),
            fade: self.fade,
        })
    }
}

impl RawPatch {
    /// Checks every number and builds the patch. A wrong value is an error naming it.
    pub(crate) fn build(self, id: &str) -> Result<Patch, String> {
        let at = |e: String| format!("instrument `{id}`: {e}");
        if !(1..=16).contains(&self.poly) {
            return Err(at(format!("poly {} is not 1..16", self.poly)));
        }
        if self.oscillators.is_empty() || self.oscillators.len() > MAX_OSCILLATORS {
            return Err(at(format!(
                "needs 1..{MAX_OSCILLATORS} oscillators, has {}",
                self.oscillators.len()
            )));
        }
        within("level", self.level, 0.0, 4.0).map_err(at)?;
        within("velocity", self.velocity, 0.0, 1.0).map_err(at)?;
        within("drive", self.drive, 0.0, 1.0).map_err(at)?;
        adsr("amp", self.amp).map_err(at)?;
        if let Some((lo, hi)) = self.range {
            if hi - lo < 12 || lo < 0 || hi > 127 {
                return Err(at(format!(
                    "range {lo}..{hi} must span an octave inside 0..127"
                )));
            }
        }
        if let Some(f) = &self.filter {
            within("filter cutoff", f.cutoff, 10.0, 20_000.0).map_err(at)?;
            within("filter resonance", f.resonance, 0.0, 0.99).map_err(at)?;
            if let Some(e) = f.env {
                adsr("filter env", e).map_err(at)?;
            }
        }
        if let Some(f) = &self.formant {
            if f.peaks.is_empty() || f.peaks.len() > MAX_FORMANT_PEAKS {
                return Err(at(format!("formant needs 1..{MAX_FORMANT_PEAKS} peaks")));
            }
            within("formant resonance", f.resonance, 0.0, 0.99).map_err(at)?;
            for (hz, gain) in &f.peaks {
                within("formant peak Hz", *hz, 20.0, 16_000.0).map_err(at)?;
                within("formant peak gain", *gain, 0.0, 4.0).map_err(at)?;
            }
        }
        if let Some((semi, decay)) = self.pitch_env {
            within("pitch_env semitones", semi, -48.0, 48.0).map_err(at)?;
            within("pitch_env seconds", decay, 0.001, 10.0).map_err(at)?;
        }
        if let Some(l) = &self.lfo {
            within("lfo rate", l.rate, 0.01, 40.0).map_err(at)?;
            within("lfo amp", l.amp, 0.0, 1.0).map_err(at)?;
        }
        let oscillators = self
            .oscillators
            .into_iter()
            .enumerate()
            .map(|(i, o)| o.build(i))
            .collect::<Result<Vec<_>, _>>()
            .map_err(at)?;
        Ok(Patch {
            id: id.to_string(),
            name: self.name,
            poly: self.poly,
            fixed_note: self.fixed_note,
            range: self.range,
            oscillators,
            amp: self.amp,
            filter: self.filter,
            formant: self.formant,
            pitch_env: self.pitch_env,
            lfo: self.lfo,
            drive: self.drive,
            level: self.level,
            velocity: self.velocity,
        })
    }
}
