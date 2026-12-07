//! The signal building blocks: oscillators, filter, envelope, noise, plucked string,
//! delay, reverb and dynamics. (Ported from Arnd's ProcMuse engine.)

use std::f32::consts::{PI, TAU};

pub fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

pub fn gain_to_db(gain: f32) -> f32 {
    20.0 * gain.max(1e-9).log10()
}

/// Equal-power pan: (left, right) gains for pan in [-1, 1].
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * 0.25 * PI;
    (a.cos(), a.sin())
}

/// Per-step gain that falls 60 dB in `seconds` when applied `steps_per_second` times a
/// second: THE decay-time formula (oscillator fades, plucked strings, reverb loops).
pub fn t60_gain(seconds: f32, steps_per_second: f32) -> f32 {
    10f32.powf(-3.0 / (seconds * steps_per_second))
}

/// Fast tanh approximation, bounded to [-1, 1]: the one saturation curve.
pub fn soft_clip(x: f32) -> f32 {
    if x > 3.0 {
        return 1.0;
    }
    if x < -3.0 {
        return -1.0;
    }
    let x2 = x * x;
    x * (27.0 + x2) / (27.0 + 9.0 * x2)
}

/// Drive in [0, 1]: pre-gain with level compensation, so it changes tone more than loudness.
pub fn drive(x: f32, amount: f32) -> f32 {
    if amount <= 0.0 {
        return x;
    }
    let g = 1.0 + amount * 8.0;
    soft_clip(x * g) / soft_clip(g)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wave {
    Sine,
    Saw,
    Square,
    Triangle,
}

fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// Band-limited oscillator. Phase in cycles [0, 1).
#[derive(Clone, Debug)]
pub struct Oscillator {
    pub wave: Wave,
    pub phase: f32,
    /// Phase increment per sample (frequency / sample rate).
    pub inc: f32,
    /// Pulse width for a square, in (0, 1).
    pub pw: f32,
}

impl Oscillator {
    pub fn new(wave: Wave, phase: f32) -> Self {
        Self {
            wave,
            phase,
            inc: 0.0,
            pw: 0.5,
        }
    }

    pub fn sample(&mut self) -> f32 {
        let p = self.phase;
        let dt = self.inc;
        let v = match self.wave {
            Wave::Sine => (TAU * p).sin(),
            Wave::Saw => 2.0 * p - 1.0 - poly_blep(p, dt),
            Wave::Square => {
                let mut v = if p < self.pw { 1.0 } else { -1.0 };
                v += poly_blep(p, dt);
                let mut q = p - self.pw;
                if q < 0.0 {
                    q += 1.0;
                }
                v - poly_blep(q, dt)
            }
            Wave::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
        };
        let np = p + dt;
        self.phase = np - np.floor();
        v
    }
}

/// Two-operator FM (phase modulation) with modulator feedback.
#[derive(Clone, Debug, Default)]
pub struct FmOperator {
    pub phase: f32,
    pub mod_phase: f32,
    pub inc: f32,
    pub ratio: f32,
    /// Modulation index in radians.
    pub index: f32,
    pub feedback: f32,
    last_mod: f32,
}

impl FmOperator {
    pub fn new(ratio: f32, feedback: f32) -> Self {
        Self {
            ratio,
            feedback,
            ..Default::default()
        }
    }

    pub fn sample(&mut self) -> f32 {
        let m = (TAU * self.mod_phase + self.feedback * self.last_mod).sin();
        self.last_mod = m;
        let out = (TAU * self.phase + self.index * m).sin();
        self.phase += self.inc;
        self.phase -= self.phase.floor();
        self.mod_phase += self.inc * self.ratio;
        self.mod_phase -= self.mod_phase.floor();
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterMode {
    Lowpass,
    Highpass,
    Bandpass,
}

/// Topology-preserving state-variable filter (Zavalishin). Stable under fast modulation.
#[derive(Clone, Debug)]
pub struct Svf {
    pub mode: FilterMode,
    ic1: f32,
    ic2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}

impl Svf {
    pub fn new(mode: FilterMode) -> Self {
        Self {
            mode,
            ic1: 0.0,
            ic2: 0.0,
            a1: 1.0,
            a2: 0.0,
            a3: 0.0,
            k: 2.0,
        }
    }

    /// Peak gain of the band-pass is 1/k; `k` for a resonance.
    pub fn k_for(resonance: f32) -> f32 {
        2.0 - 1.96 * resonance.clamp(0.0, 1.0)
    }

    /// Cutoff in Hz, resonance in [0, 1). Call at control rate.
    pub fn set(&mut self, cutoff: f32, resonance: f32, sample_rate: f32) {
        let fc = cutoff.clamp(10.0, sample_rate * 0.45);
        let g = (PI * fc / sample_rate).tan();
        self.k = Self::k_for(resonance);
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    pub fn process(&mut self, x: f32) -> f32 {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        match self.mode {
            FilterMode::Lowpass => v2,
            FilterMode::Bandpass => v1,
            FilterMode::Highpass => x - self.k * v1 - v2,
        }
    }

    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }
}

#[derive(Clone, Debug)]
pub struct OnePole {
    pub y: f32,
    pub coef: f32,
}

impl OnePole {
    pub fn new(coef: f32) -> Self {
        Self { y: 0.0, coef }
    }
    pub fn set_cutoff(&mut self, hz: f32, sample_rate: f32) {
        self.coef = 1.0 - (-TAU * hz / sample_rate).exp();
    }
    pub fn process(&mut self, x: f32) -> f32 {
        self.y += self.coef * (x - self.y);
        self.y
    }
}

/// One-pole high-pass at about 20 Hz.
#[derive(Clone, Debug)]
pub struct DcBlocker {
    x1: f32,
    y1: f32,
    r: f32,
}

impl DcBlocker {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            x1: 0.0,
            y1: 0.0,
            r: 1.0 - TAU * 20.0 / sample_rate,
        }
    }
    pub fn process(&mut self, x: f32) -> f32 {
        let y = x - self.x1 + self.r * self.y1;
        self.x1 = x;
        self.y1 = y;
        y
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

/// Attack, decay, sustain, release in seconds (sustain is a level 0..1).
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
pub struct AdsrSpec(pub f32, pub f32, pub f32, pub f32);

/// Envelope with a linear attack and exponential decay and release.
#[derive(Clone, Debug)]
pub struct Adsr {
    pub value: f32,
    stage: Stage,
    attack_inc: f32,
    decay_coef: f32,
    release_coef: f32,
    sustain: f32,
}

impl Adsr {
    pub fn new(spec: AdsrSpec, sample_rate: f32) -> Self {
        Self {
            value: 0.0,
            stage: Stage::Idle,
            attack_inc: 1.0 / (spec.0 * sample_rate).max(1.0),
            decay_coef: (-6.9 / (spec.1 * sample_rate).max(1.0)).exp(),
            release_coef: (-6.9 / (spec.3 * sample_rate).max(1.0)).exp(),
            sustain: spec.2,
        }
    }

    pub fn gate_on(&mut self) {
        self.stage = Stage::Attack;
    }

    pub fn gate_off(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }

    pub fn idle(&self) -> bool {
        self.stage == Stage::Idle
    }

    pub fn released(&self) -> bool {
        matches!(self.stage, Stage::Release | Stage::Idle)
    }

    pub fn sample(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => return 0.0,
            Stage::Attack => {
                self.value += self.attack_inc;
                if self.value >= 1.0 {
                    self.value = 1.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.value = self.sustain + (self.value - self.sustain) * self.decay_coef;
                if self.value - self.sustain < 1e-4 {
                    self.value = self.sustain;
                    self.stage = if self.sustain <= 1e-4 {
                        Stage::Idle
                    } else {
                        Stage::Sustain
                    };
                }
            }
            Stage::Sustain => {}
            Stage::Release => {
                self.value *= self.release_coef;
                if self.value < 1e-4 {
                    self.value = 0.0;
                    self.stage = Stage::Idle;
                }
            }
        }
        self.value
    }

    pub fn reset(&mut self) {
        self.value = 0.0;
        self.stage = Stage::Idle;
    }
}

/// Seeded noise: white, or pink through Paul Kellet's economy filter.
#[derive(Clone, Debug)]
pub struct Noise {
    s: u32,
    b: [f32; 3],
}

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self {
            s: if seed == 0 { 0x1234_5678 } else { seed },
            b: [0.0; 3],
        }
    }

    /// White noise in [-1, 1). xorshift32.
    pub fn white(&mut self) -> f32 {
        let mut x = self.s;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.s = x;
        x as f32 / 2_147_483_648.0 - 1.0
    }

    pub fn pink(&mut self) -> f32 {
        let w = self.white();
        self.b[0] = 0.99765 * self.b[0] + w * 0.099_046;
        self.b[1] = 0.963 * self.b[1] + w * 0.296_516_4;
        self.b[2] = 0.57 * self.b[2] + w * 1.052_691_3;
        (self.b[0] + self.b[1] + self.b[2] + w * 0.1848) * 0.25
    }
}

/// Karplus-Strong plucked string with a fractional delay and damping.
#[derive(Clone, Debug)]
pub struct Pluck {
    buf: Vec<f32>,
    write: usize,
    delay: f32,
    last: f32,
    feedback: f32,
    damping: f32,
}

impl Pluck {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            buf: vec![0.0; (sample_rate / 20.0).ceil() as usize + 2],
            write: 0,
            delay: 100.0,
            last: 0.0,
            feedback: 0.99,
            damping: 0.5,
        }
    }

    /// Excites the string. `decay` is roughly the seconds to fall 60 dB; `brightness` 0..1.
    pub fn trigger(
        &mut self,
        freq: f32,
        sample_rate: f32,
        decay: f32,
        brightness: f32,
        noise: &mut Noise,
    ) {
        self.delay = (sample_rate / freq).clamp(2.0, (self.buf.len() - 2) as f32);
        self.feedback = t60_gain(decay.max(0.05 / freq), freq);
        self.damping = brightness;
        let len = self.delay.ceil() as usize;
        let c = 0.15 + 0.85 * brightness;
        let mut lp = 0.0;
        for (i, b) in self.buf.iter_mut().enumerate() {
            if i < len {
                lp += c * (noise.white() - lp);
                *b = lp;
            } else {
                *b = 0.0;
            }
        }
        self.write = len % self.buf.len();
        self.last = 0.0;
    }

    pub fn sample(&mut self) -> f32 {
        let n = self.buf.len();
        let mut rp = self.write as f32 - self.delay;
        while rp < 0.0 {
            rp += n as f32;
        }
        let i0 = rp.floor() as usize;
        let frac = rp - i0 as f32;
        let a = self.buf[i0 % n];
        let b = self.buf[(i0 + 1) % n];
        let s = a + (b - a) * frac;
        let filtered = s * (0.5 + 0.5 * self.damping) + self.last * (0.5 - 0.5 * self.damping);
        self.last = s;
        self.buf[self.write] = filtered * self.feedback;
        self.write = (self.write + 1) % n;
        s
    }
}

/// Circular delay line with fractional (linear) reads.
#[derive(Clone, Debug)]
pub struct DelayLine {
    buf: Vec<f32>,
    w: usize,
}

impl DelayLine {
    pub fn new(max_samples: f32) -> Self {
        Self {
            buf: vec![0.0; (max_samples.ceil() as usize + 2).max(4)],
            w: 0,
        }
    }

    /// The sample written `delay` samples ago.
    pub fn read(&self, delay: f32) -> f32 {
        let n = self.buf.len();
        let mut rp = self.w as f32 - delay.clamp(1.0, (n - 2) as f32);
        if rp < 0.0 {
            rp += n as f32;
        }
        let i0 = (rp as usize).min(n - 1);
        let frac = rp - i0 as f32;
        let a = self.buf[i0];
        let b = self.buf[if i0 + 1 == n { 0 } else { i0 + 1 }];
        a + (b - a) * frac
    }

    pub fn write(&mut self, x: f32) {
        self.buf[self.w] = x;
        self.w = if self.w + 1 == self.buf.len() {
            0
        } else {
            self.w + 1
        };
    }
}

/// Ping-pong echo with a darkening feedback path. Returns the wet signal only.
#[derive(Clone, Debug)]
pub struct StereoDelay {
    dl: DelayLine,
    dr: DelayLine,
    lp_l: OnePole,
    lp_r: OnePole,
    /// Delay in samples.
    pub time: f32,
    pub feedback: f32,
}

impl StereoDelay {
    pub fn new(sample_rate: f32, time: f32, feedback: f32) -> Self {
        let mut lp_l = OnePole::new(1.0);
        let mut lp_r = OnePole::new(1.0);
        lp_l.set_cutoff(4500.0, sample_rate);
        lp_r.set_cutoff(4500.0, sample_rate);
        Self {
            dl: DelayLine::new(sample_rate * 2.5),
            dr: DelayLine::new(sample_rate * 2.5),
            lp_l,
            lp_r,
            time,
            feedback,
        }
    }

    pub fn process(&mut self, input: f32) -> (f32, f32) {
        let yl = self.dl.read(self.time);
        let yr = self.dr.read(self.time);
        let fbl = self.lp_l.process(yl) * self.feedback;
        let fbr = self.lp_r.process(yr) * self.feedback;
        self.dl.write(soft_clip(input + fbr));
        self.dr.write(soft_clip(fbl));
        (yl, yr)
    }
}

#[derive(Clone, Debug)]
struct Allpass {
    d: DelayLine,
    length: f32,
    g: f32,
}

impl Allpass {
    fn process(&mut self, x: f32) -> f32 {
        let z = self.d.read(self.length);
        let v = x + self.g * z;
        self.d.write(v);
        z - self.g * v
    }
}

const FDN_BASE: [f32; 8] = [
    1031.0, 1327.0, 1523.0, 1801.0, 2053.0, 2389.0, 2647.0, 2953.0,
];

/// Reverb: an 8-line feedback delay network with input diffusion and per-line damping.
#[derive(Clone, Debug)]
pub struct Reverb {
    lines: Vec<DelayLine>,
    lengths: Vec<f32>,
    damp: Vec<OnePole>,
    diffusers: Vec<Allpass>,
    gains: Vec<f32>,
}

impl Reverb {
    /// `size` 0..1 gives a decay of about 0.4 to 9 s; `damping` 0..1 from bright to dark.
    pub fn new(sample_rate: f32, size: f32, damping: f32) -> Self {
        let scale = sample_rate / 44_100.0;
        let lengths: Vec<f32> = FDN_BASE.iter().map(|n| (n * scale * 1.6).round()).collect();
        let t60 = 0.4 + size * size * 8.6;
        let cutoff = 12_000.0 - damping * 10_500.0;
        Self {
            lines: lengths
                .iter()
                .map(|n| DelayLine::new(n * 1.6 + 8.0))
                .collect(),
            damp: lengths
                .iter()
                .map(|_| {
                    let mut d = OnePole::new(1.0);
                    d.set_cutoff(cutoff, sample_rate);
                    d
                })
                .collect(),
            diffusers: [142.0f32, 107.0, 379.0, 277.0]
                .iter()
                .map(|n| {
                    let length = (n * scale).round();
                    Allpass {
                        d: DelayLine::new(length + 1.0),
                        length,
                        g: 0.6,
                    }
                })
                .collect(),
            gains: lengths
                .iter()
                .map(|n| t60_gain(t60, sample_rate / n))
                .collect(),
            lengths,
        }
    }

    pub fn process(&mut self, input: f32) -> (f32, f32) {
        let mut x = input;
        for ap in &mut self.diffusers {
            x = ap.process(x);
        }
        let mut s = [0.0f32; 8];
        for (i, out) in s.iter_mut().enumerate() {
            *out = self.damp[i].process(self.lines[i].read(self.lengths[i])) * self.gains[i];
        }
        // Householder feedback: y = s - (2/N) sum(s)
        let h = s.iter().sum::<f32>() * 0.25;
        for (line, out) in self.lines.iter_mut().zip(&s) {
            line.write(out - h + x);
        }
        (
            (s[0] + s[2] + s[4] + s[6]) * 0.35,
            (s[1] + s[3] + s[5] + s[7]) * 0.35,
        )
    }
}

/// Gentle bus compressor (stereo-linked: feed it the louder channel's level).
#[derive(Clone, Debug)]
pub struct Compressor {
    pub threshold_db: f32,
    pub ratio: f32,
    env: f32,
    att: f32,
    rel: f32,
}

impl Compressor {
    pub fn new(sample_rate: f32, attack: f32, release: f32, threshold_db: f32, ratio: f32) -> Self {
        Self {
            threshold_db,
            ratio,
            env: 0.0,
            att: (-1.0 / (attack * sample_rate)).exp(),
            rel: (-1.0 / (release * sample_rate)).exp(),
        }
    }

    pub fn gain_for(&mut self, level: f32) -> f32 {
        let coef = if level > self.env { self.att } else { self.rel };
        self.env = level + coef * (self.env - level);
        let over = gain_to_db(self.env) - self.threshold_db;
        if over > 0.0 {
            db_to_gain(-over * (1.0 - 1.0 / self.ratio))
        } else {
            1.0
        }
    }
}

/// Fast peak limiter and soft clipper: the output never exceeds ±1.
#[derive(Clone, Debug)]
pub struct Limiter {
    ceiling: f32,
    gain: f32,
    rel: f32,
}

impl Limiter {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            ceiling: db_to_gain(-0.8),
            gain: 1.0,
            rel: 1.0 - (-1.0 / (0.08 * sample_rate)).exp(),
        }
    }

    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let peak = l.abs().max(r.abs());
        let target = if peak > self.ceiling {
            self.ceiling / peak
        } else {
            1.0
        };
        if target < self.gain {
            self.gain = target;
        } else {
            self.gain += (target - self.gain) * self.rel;
        }
        (
            soft_clip(l * self.gain / self.ceiling) * self.ceiling,
            soft_clip(r * self.gain / self.ceiling) * self.ceiling,
        )
    }
}
