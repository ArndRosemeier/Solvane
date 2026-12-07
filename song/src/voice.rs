//! THE voice: renders any `Patch`. Oscillators, filter and envelopes run per sample;
//! pitch, cutoff and LFO are updated every `CONTROL_PERIOD` samples.
//! `Instrument` is a pool of voices playing one patch.

use crate::dsp::{
    drive, pan_gains, t60_gain, Adsr, FilterMode, FmOperator, Noise, Oscillator, Pluck, Svf,
};
use crate::patch::{Patch, Source};
use crate::theory::{fold_into, midi_to_freq};
use std::f32::consts::{SQRT_2, TAU};
use std::sync::Arc;

const CONTROL_PERIOD: u32 = 16;

enum Runtime {
    /// Detuned copies: oscillator, detune ratio, left and right gain.
    Wave(Vec<(Oscillator, f32, f32, f32)>),
    Fm {
        op: FmOperator,
        index: f32,
        index_env: f32,
        index_decay: f32,
        strike: f32,
        strike_coef: f32,
    },
    Noise {
        pink: bool,
    },
    Pluck {
        string: Pluck,
        decay: f32,
        brightness: f32,
    },
}

struct OscRt {
    rt: Runtime,
    /// Frequency ratio from octave, semitones and cents.
    ratio: f32,
    norm: f32,
    fade_gain: f32,
    fade_coef: f32,
}

struct Peak {
    l: Svf,
    r: Svf,
    gain: f32,
}

pub struct Voice {
    patch: Arc<Patch>,
    sr: f32,
    oscs: Vec<OscRt>,
    amp: Adsr,
    fenv: Option<Adsr>,
    filter: Option<(Svf, Svf)>,
    noise: Noise,
    peaks: Vec<Peak>,
    /// The note asked for (before `fixed_note`), for finding the voice again; -1 when silent.
    pub note: i32,
    /// Start stamp, for stealing the oldest voice.
    pub started: u64,
    velocity: f32,
    vel_gain: f32,
    pitch: f32,
    pitch_env: f32,
    pitch_env_coef: f32,
    lfo_phase: f32,
    lfo_age: f32,
    lfo_amp_gain: f32,
    ctrl: u32,
}

impl Voice {
    pub fn new(patch: Arc<Patch>, sample_rate: f32, seed: u32) -> Self {
        let mut noise = Noise::new(seed);
        let oscs = patch
            .oscillators
            .iter()
            .map(|o| {
                let mut norm = o.level;
                let rt = match &o.source {
                    Source::Wave {
                        wave,
                        pw,
                        unison,
                        spread_cents,
                    } => {
                        let n = *unison;
                        norm = o.level / (n as f32).sqrt();
                        Runtime::Wave(
                            (0..n)
                                .map(|i| {
                                    let pos = if n == 1 {
                                        0.0
                                    } else {
                                        i as f32 / (n - 1) as f32 - 0.5
                                    };
                                    let mut osc = Oscillator::new(
                                        *wave,
                                        if n == 1 {
                                            0.0
                                        } else {
                                            (noise.white() + 1.0) * 0.5
                                        },
                                    );
                                    osc.pw = *pw;
                                    let (l, r) = pan_gains(pos * 1.6);
                                    (
                                        osc,
                                        2f32.powf(pos * spread_cents / 1200.0),
                                        l * SQRT_2,
                                        r * SQRT_2,
                                    )
                                })
                                .collect(),
                        )
                    }
                    Source::Fm {
                        ratio,
                        index,
                        index_env,
                        index_decay,
                        feedback,
                    } => Runtime::Fm {
                        op: FmOperator::new(*ratio, *feedback),
                        index: *index,
                        index_env: *index_env,
                        index_decay: *index_decay,
                        strike: 0.0,
                        strike_coef: 0.0,
                    },
                    Source::Noise { pink } => Runtime::Noise { pink: *pink },
                    Source::Pluck { decay, brightness } => Runtime::Pluck {
                        string: Pluck::new(sample_rate),
                        decay: *decay,
                        brightness: *brightness,
                    },
                };
                OscRt {
                    rt,
                    ratio: o.ratio,
                    norm,
                    fade_gain: 1.0,
                    fade_coef: o.fade.map_or(1.0, |f| t60_gain(f, sample_rate)),
                }
            })
            .collect();
        let peaks = patch.formant.as_ref().map_or(Vec::new(), |f| {
            // the band-pass peaks at 1/k; scaling by k makes `gain` the gain at the centre
            let k = Svf::k_for(f.resonance);
            f.peaks
                .iter()
                .map(|(hz, gain)| {
                    let mut l = Svf::new(FilterMode::Bandpass);
                    l.set(*hz, f.resonance, sample_rate);
                    Peak {
                        r: l.clone(),
                        l,
                        gain: gain * k,
                    }
                })
                .collect()
        });
        Self {
            amp: Adsr::new(patch.amp, sample_rate),
            fenv: patch
                .filter
                .as_ref()
                .and_then(|f| f.env)
                .map(|e| Adsr::new(e, sample_rate)),
            filter: patch
                .filter
                .as_ref()
                .map(|f| (Svf::new(f.mode), Svf::new(f.mode))),
            sr: sample_rate,
            oscs,
            noise,
            peaks,
            note: -1,
            started: 0,
            velocity: 0.0,
            vel_gain: 1.0,
            pitch: 60.0,
            pitch_env: 0.0,
            pitch_env_coef: 0.0,
            lfo_phase: 0.0,
            lfo_age: 0.0,
            lfo_amp_gain: 1.0,
            ctrl: 0,
            patch,
        }
    }

    pub fn active(&self) -> bool {
        !self.amp.idle()
    }

    pub fn releasing(&self) -> bool {
        self.amp.released()
    }

    pub fn note_on(&mut self, midi: i32, velocity: f32, stamp: u64) {
        let p = &self.patch;
        let note = p
            .fixed_note
            .unwrap_or_else(|| p.range.map_or(midi, |(lo, hi)| fold_into(midi, lo, hi)));
        self.note = midi;
        self.started = stamp;
        self.velocity = velocity;
        self.vel_gain = 1.0 - p.velocity * (1.0 - velocity);
        self.pitch = note as f32;
        if let Some((semitones, decay)) = p.pitch_env {
            self.pitch_env = semitones;
            self.pitch_env_coef = (-1.0 / (decay.max(0.001) * self.sr)).exp();
        }
        self.amp.gate_on();
        if let Some(e) = &mut self.fenv {
            e.gate_on();
        }
        self.lfo_age = 0.0;
        for o in &mut self.oscs {
            o.fade_gain = 1.0;
            match &mut o.rt {
                Runtime::Fm {
                    op,
                    index_env,
                    index_decay,
                    strike,
                    strike_coef,
                    ..
                } => {
                    *strike = *index_env;
                    *strike_coef =
                        (-(CONTROL_PERIOD as f32) / (index_decay.max(0.001) * self.sr)).exp();
                    op.phase = 0.0;
                    op.mod_phase = 0.0;
                }
                Runtime::Pluck {
                    string,
                    decay,
                    brightness,
                } => {
                    string.trigger(
                        midi_to_freq(note as f32) * o.ratio,
                        self.sr,
                        *decay,
                        (*brightness * (0.6 + 0.4 * velocity)).clamp(0.0, 1.0),
                        &mut self.noise,
                    );
                }
                Runtime::Wave(_) | Runtime::Noise { .. } => {}
            }
        }
        self.ctrl = 0;
    }

    pub fn note_off(&mut self) {
        self.amp.gate_off();
        if let Some(e) = &mut self.fenv {
            e.gate_off();
        }
    }

    /// Silences the voice at once (when it is stolen).
    pub fn kill(&mut self) {
        self.amp.reset();
        if let Some(e) = &mut self.fenv {
            e.reset();
        }
        if let Some((l, r)) = &mut self.filter {
            l.reset();
            r.reset();
        }
        for p in &mut self.peaks {
            p.l.reset();
            p.r.reset();
        }
        self.note = -1;
    }

    fn control(&mut self) {
        let p = &self.patch;
        let step = CONTROL_PERIOD as f32 / self.sr;
        let (mut lfo, mut fade) = (0.0, 1.0);
        if let Some(l) = &p.lfo {
            self.lfo_phase += l.rate * step;
            self.lfo_phase -= self.lfo_phase.floor();
            lfo = (TAU * self.lfo_phase).sin();
            self.lfo_age += step;
            fade = if l.delay > 0.0 {
                (self.lfo_age / l.delay - 1.0).clamp(0.0, 1.0)
            } else {
                1.0
            };
            self.lfo_amp_gain = 1.0 - l.amp * fade * (0.5 + 0.5 * lfo);
        }
        let vibrato = p.lfo.as_ref().map_or(0.0, |l| l.pitch);
        let pitch = self.pitch + self.pitch_env + lfo * fade * vibrato;
        let inc = midi_to_freq(pitch) / self.sr;
        for o in &mut self.oscs {
            let base = inc * o.ratio;
            match &mut o.rt {
                Runtime::Wave(copies) => {
                    for (osc, ratio, _, _) in copies {
                        osc.inc = base * *ratio;
                    }
                }
                Runtime::Fm {
                    op,
                    index,
                    strike,
                    strike_coef,
                    ..
                } => {
                    *strike *= *strike_coef;
                    op.inc = base;
                    op.index = *index + *strike;
                }
                Runtime::Noise { .. } | Runtime::Pluck { .. } => {}
            }
        }
        if let (Some(f), Some((fl, fr))) = (&p.filter, &mut self.filter) {
            let oct = f.env_amount * self.fenv.as_ref().map_or(0.0, |e| e.value)
                + f.velocity * self.velocity
                + f.key_track * ((pitch - 60.0) / 12.0)
                + lfo * fade * p.lfo.as_ref().map_or(0.0, |l| l.cutoff);
            let cutoff = f.cutoff * 2f32.powf(oct);
            fl.set(cutoff, f.resonance, self.sr);
            fr.set(cutoff, f.resonance, self.sr);
        }
    }

    /// Adds this voice's sound into the buffers.
    pub fn render(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let drv = self.patch.drive;
        let gain = self.patch.level * self.vel_gain;
        let dry = self.patch.formant.as_ref().map_or(0.0, |f| f.dry);
        for (ol, or) in out_l.iter_mut().zip(out_r.iter_mut()) {
            if self.ctrl == 0 {
                self.control();
            }
            self.ctrl = (self.ctrl + 1) % CONTROL_PERIOD;
            self.pitch_env *= self.pitch_env_coef;
            if let Some(e) = &mut self.fenv {
                e.sample();
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for o in &mut self.oscs {
                let g = o.norm * o.fade_gain;
                o.fade_gain *= o.fade_coef;
                match &mut o.rt {
                    Runtime::Wave(copies) => {
                        for (osc, _, gl, gr) in copies {
                            let s = osc.sample();
                            l += s * *gl * g;
                            r += s * *gr * g;
                        }
                    }
                    Runtime::Fm { op, .. } => {
                        let s = op.sample() * g;
                        l += s;
                        r += s;
                    }
                    Runtime::Noise { pink } => {
                        let s = if *pink {
                            self.noise.pink()
                        } else {
                            self.noise.white()
                        } * g;
                        l += s;
                        r += s;
                    }
                    Runtime::Pluck { string, .. } => {
                        let s = string.sample() * g;
                        l += s;
                        r += s;
                    }
                }
            }
            if let Some((fl, fr)) = &mut self.filter {
                l = fl.process(l);
                r = fr.process(r);
            }
            if !self.peaks.is_empty() {
                let (mut bl, mut br) = (l * dry, r * dry);
                for p in &mut self.peaks {
                    bl += p.l.process(l) * p.gain;
                    br += p.r.process(r) * p.gain;
                }
                l = bl;
                r = br;
            }
            if drv > 0.0 {
                l = drive(l, drv);
                r = drive(r, drv);
            }
            let a = self.amp.sample() * gain * self.lfo_amp_gain;
            *ol += l * a;
            *or += r * a;
            if self.amp.idle() {
                self.note = -1;
                break;
            }
        }
    }
}

/// A pool of voices playing one patch: allocation and stealing.
pub struct Instrument {
    pub patch: Arc<Patch>,
    voices: Vec<Voice>,
    stamp: u64,
}

impl Instrument {
    pub fn new(patch: Arc<Patch>, sample_rate: f32, seed: u32) -> Self {
        let voices = (0..patch.poly)
            .map(|i| {
                Voice::new(
                    patch.clone(),
                    sample_rate,
                    seed.wrapping_add(i as u32 * 7919),
                )
            })
            .collect();
        Self {
            patch,
            voices,
            stamp: 0,
        }
    }

    pub fn note_on(&mut self, midi: i32, velocity: f32) {
        self.stamp += 1;
        // strike the same note again on its own voice; else a free voice; else steal the
        // oldest released one, then the oldest
        let i = self
            .voices
            .iter()
            .position(|v| v.active() && v.note == midi)
            .or_else(|| self.voices.iter().position(|v| !v.active()))
            .unwrap_or_else(|| {
                let any_released = self.voices.iter().any(|v| v.releasing());
                let i = (0..self.voices.len())
                    .filter(|i| !any_released || self.voices[*i].releasing())
                    .min_by_key(|i| self.voices[*i].started)
                    .unwrap_or(0);
                self.voices[i].kill();
                i
            });
        self.voices[i].note_on(midi, velocity, self.stamp);
    }

    pub fn note_off(&mut self, midi: i32) {
        for v in &mut self.voices {
            if v.note == midi && !v.releasing() {
                v.note_off();
            }
        }
    }

    pub fn all_off(&mut self) {
        for v in &mut self.voices {
            v.note_off();
        }
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active()).count()
    }

    pub fn render(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        for v in &mut self.voices {
            if v.active() {
                v.render(out_l, out_r);
            }
        }
    }
}
