//! The mixer: one channel per lane (an instrument with gain, pan and sends), two send
//! effects (reverb, echo) and the master chain (glue compressor, limiter). Voices render
//! into channel buffers in segments, then `finish` mixes the whole block.

use crate::data::{Lane, Mix, LANES};
use crate::dsp::{db_to_gain, pan_gains, Compressor, DcBlocker, Limiter, Reverb, StereoDelay};
use crate::patch::Patch;
use crate::voice::Instrument;
use std::f32::consts::SQRT_2;
use std::sync::Arc;

/// The longest block `finish` mixes at once.
pub const MAX_BLOCK: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelSettings {
    pub gain_db: f32,
    pub pan: f32,
    pub reverb: f32,
    pub echo: f32,
}

struct Channel {
    instrument: Option<Instrument>,
    /// The instrument it replaced, ringing out its released notes so a swap never cuts a tail.
    retiring: Option<Instrument>,
    l: Vec<f32>,
    r: Vec<f32>,
    settings: ChannelSettings,
    /// Smoothed per-block RMS after the fader, for meters and measurements.
    level: f32,
}

pub struct Mixer {
    sample_rate: f32,
    channels: Vec<Channel>,
    reverb: Reverb,
    echo: StereoDelay,
    glue: Compressor,
    limiter: Limiter,
    dc_l: DcBlocker,
    dc_r: DcBlocker,
    volume: f32,
    space: f32,
}

impl Mixer {
    pub fn new(sample_rate: f32, mix: &Mix, bpm: f32, lanes: &[ChannelSettings; LANES]) -> Self {
        Self {
            sample_rate,
            channels: lanes
                .iter()
                .map(|s| Channel {
                    instrument: None,
                    retiring: None,
                    l: vec![0.0; MAX_BLOCK],
                    r: vec![0.0; MAX_BLOCK],
                    settings: *s,
                    level: 0.0,
                })
                .collect(),
            reverb: Reverb::new(sample_rate, mix.reverb_size, mix.reverb_damping),
            echo: StereoDelay::new(
                sample_rate,
                (mix.echo_beats * 60.0 * sample_rate / bpm).round(),
                mix.echo_feedback,
            ),
            glue: Compressor::new(
                sample_rate,
                0.02,
                0.25,
                mix.glue_threshold_db,
                mix.glue_ratio,
            ),
            limiter: Limiter::new(sample_rate),
            dc_l: DcBlocker::new(sample_rate),
            dc_r: DcBlocker::new(sample_rate),
            volume: db_to_gain(mix.volume_db),
            space: mix.space,
        }
    }

    /// Puts an instrument on a lane. The one it replaces lets its notes ring out.
    pub fn set_instrument(&mut self, lane: Lane, patch: Option<Arc<Patch>>, seed: u32) {
        let sr = self.sample_rate;
        let ch = &mut self.channels[lane as usize];
        if ch.instrument.as_ref().map(|i| &i.patch.id) == patch.as_ref().map(|p| &p.id) {
            return;
        }
        if let Some(mut old) = ch.instrument.take() {
            old.all_off();
            ch.retiring = Some(old);
        }
        ch.instrument = patch.map(|p| Instrument::new(p, sr, seed));
    }

    pub fn set_volume_db(&mut self, db: f32) {
        self.volume = db_to_gain(db);
    }

    pub fn note_on(&mut self, lane: Lane, pitch: i32, velocity: f32) {
        if let Some(i) = &mut self.channels[lane as usize].instrument {
            i.note_on(pitch, velocity);
        }
    }

    pub fn note_off(&mut self, lane: Lane, pitch: i32) {
        if let Some(i) = &mut self.channels[lane as usize].instrument {
            i.note_off(pitch);
        }
    }

    /// Each lane's smoothed level after its fader.
    pub fn levels(&self) -> [f32; LANES] {
        let mut out = [0.0; LANES];
        for (o, c) in out.iter_mut().zip(&self.channels) {
            *o = c.level;
        }
        out
    }

    pub fn active_voices(&self) -> usize {
        self.channels
            .iter()
            .map(|c| {
                c.instrument.as_ref().map_or(0, |i| i.active_voices())
                    + c.retiring.as_ref().map_or(0, |i| i.active_voices())
            })
            .sum()
    }

    pub fn begin_block(&mut self, frames: usize) {
        for ch in &mut self.channels {
            ch.l[..frames].fill(0.0);
            ch.r[..frames].fill(0.0);
        }
    }

    /// Renders every lane's voices over [start, end) of the block.
    pub fn render_voices(&mut self, start: usize, end: usize) {
        if end <= start {
            return;
        }
        for ch in &mut self.channels {
            if let Some(i) = &mut ch.instrument {
                i.render(&mut ch.l[start..end], &mut ch.r[start..end]);
            }
            if let Some(i) = &mut ch.retiring {
                i.render(&mut ch.l[start..end], &mut ch.r[start..end]);
                if i.active_voices() == 0 {
                    ch.retiring = None;
                }
            }
        }
    }

    /// Mixes the block into the outputs.
    pub fn finish(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let frames = out_l.len();
        let mut gains = [(0.0f32, 0.0f32, 0.0f32, 0.0f32); LANES];
        for (g, c) in gains.iter_mut().zip(&mut self.channels) {
            let gain = db_to_gain(c.settings.gain_db);
            let (pl, pr) = pan_gains(c.settings.pan);
            *g = (
                gain * pl * SQRT_2,
                gain * pr * SQRT_2,
                c.settings.reverb * gain,
                c.settings.echo * gain,
            );
            let sum: f32 = c.l[..frames]
                .iter()
                .zip(&c.r[..frames])
                .map(|(l, r)| l * l + r * r)
                .sum();
            let rms = (sum / (2.0 * frames as f32)).sqrt() * gain;
            c.level += (rms - c.level) * 0.3;
        }
        let ret = self.space * 1.4;
        for k in 0..frames {
            let (mut l, mut r, mut rv_in, mut echo_in) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for (c, g) in self.channels.iter().zip(&gains) {
                let (xl, xr) = (c.l[k], c.r[k]);
                if xl == 0.0 && xr == 0.0 {
                    continue;
                }
                l += xl * g.0;
                r += xr * g.1;
                let mono = (xl + xr) * 0.5;
                rv_in += mono * g.2;
                echo_in += mono * g.3;
            }
            let (el, er) = self.echo.process(echo_in);
            // echoes also feed the reverb a little, which glues them into the space
            let (rl, rr) = self.reverb.process(rv_in + (el + er) * 0.15);
            l = self.dc_l.process(l + (rl + el * 0.6) * ret);
            r = self.dc_r.process(r + (rr + er * 0.6) * ret);
            let cg = self.glue.gain_for(l.abs().max(r.abs())) * self.volume;
            let (ol, or) = self.limiter.process(l * cg, r * cg);
            out_l[k] = ol;
            out_r[k] = or;
        }
    }
}
