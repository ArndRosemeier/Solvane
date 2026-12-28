//! From the microphone to pieces that can be sent.

use crate::{loudness, FIRST, FRAME, HEAD, LAST, PIECE_MAX, RATE};
use nnnoiseless::DenoiseState;
use opus_pure::{Application, OpusEncoder, Signal};
use std::collections::VecDeque;

/// When the player means to be heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Talk {
    /// Not now.
    Off,
    /// The key is held.
    Held,
    /// Whenever they speak.
    Open,
}

/// Bits a second: a clear voice, about 80 bytes a piece.
const BITRATE: i32 = 28_000;
/// The loss Opus arms each piece against (it carries a copy of the one before).
const EXPECTED_LOSS_PERCENT: i32 = 10;
/// How sure the noise filter must be of a voice, to start and to go on.
const VOICE_STARTS: f32 = 0.7;
const VOICE_GOES_ON: f32 = 0.35;
/// Pieces still sent after the last voice: a pause between two words.
const PAUSE: u32 = 20;
/// Pieces still sent after the key is let go, so no last sound is cut off.
const AFTER_KEY: u32 = 8;
/// Pieces from before the voice was noticed: the start of the first word.
const BEFORE: usize = 3;
/// Loudness every voice is brought towards, and how far.
const LEVEL: f32 = 0.1;
const LIFT: std::ops::RangeInclusive<f32> = 0.5..=6.0;
/// Below this it is a breath or the room, and says nothing about the voice's level.
const TOO_QUIET: f32 = 0.004;

/// Turns what one player's microphone hears into pieces to send.
pub struct Speaker {
    clean: Box<DenoiseState<'static>>,
    opus: OpusEncoder,
    /// Samples that do not fill a piece yet.
    pending: Vec<f32>,
    /// The newest pieces not sent, cleaned.
    before: VecDeque<Vec<f32>>,
    number: u16,
    /// Pieces still to send if nothing more is said; 0: silent.
    left: u32,
    lift: f32,
    level: f32,
}

impl Speaker {
    /// `start`: the first piece's number. Another one each time the game
    /// starts, so nobody takes a new voice for late pieces of the old one.
    pub fn new(start: u16) -> Result<Self, String> {
        let mut opus = OpusEncoder::new(RATE as i32, 1, Application::Voip)
            .map_err(|e| format!("the voice encoder did not start: {e}"))?;
        opus.bitrate_bps = BITRATE;
        opus.use_inband_fec = true;
        opus.packet_loss_perc = EXPECTED_LOSS_PERCENT;
        opus.signal_type = Some(Signal::Voice);
        Ok(Speaker {
            clean: DenoiseState::new(),
            opus,
            pending: vec![],
            before: VecDeque::new(),
            number: start,
            left: 0,
            lift: 1.0,
            level: 0.0,
        })
    }

    /// What the microphone heard. `gain` is the player's own setting for it.
    /// Each piece to send goes to `send`.
    pub fn hear(
        &mut self,
        samples: &[f32],
        gain: f32,
        talk: Talk,
        mut send: impl FnMut(&[u8]),
    ) -> Result<(), String> {
        self.pending.extend(samples.iter().map(|s| s * gain));
        let mut pending = std::mem::take(&mut self.pending);
        let whole = pending.len() / FRAME * FRAME;
        for frame in pending[..whole].chunks_exact_mut(FRAME) {
            self.frame(frame, talk, &mut send)?;
        }
        pending.drain(..whole);
        self.pending = pending;
        Ok(())
    }

    /// Whether what is heard now is sent.
    pub fn speaking(&self) -> bool {
        self.left > 0
    }

    /// How loud the voice is now, 0 to 1, for a meter.
    pub fn level(&self) -> f32 {
        self.level
    }

    fn frame(
        &mut self,
        frame: &mut [f32],
        talk: Talk,
        send: &mut impl FnMut(&[u8]),
    ) -> Result<(), String> {
        let voice = self.cleaned(frame);
        self.even_out(frame, voice);
        self.level = (loudness(frame) * 4.0).clamp(self.level * 0.8, 1.0);

        let was = self.left;
        self.left = match talk {
            Talk::Held => AFTER_KEY,
            Talk::Open if voice >= VOICE_STARTS || (was > 0 && voice >= VOICE_GOES_ON) => PAUSE,
            // A key let go ends sooner than a pause for breath.
            Talk::Open | Talk::Off => was.saturating_sub(1),
        };
        if was == 0 && self.left == 0 {
            if self.before.len() == BEFORE {
                self.before.pop_front();
            }
            self.before.push_back(frame.to_vec());
            return Ok(());
        }
        let mut flags = if was == 0 { FIRST } else { 0 };
        if was == 0 {
            // Before the key nothing may be heard; before a voice, its start.
            for earlier in std::mem::take(&mut self.before) {
                if talk == Talk::Open {
                    self.piece(&earlier, flags, send)?;
                    flags = 0;
                }
            }
        }
        if self.left == 0 {
            flags |= LAST;
        }
        self.piece(frame, flags, send)
    }

    /// Takes the noise away. Returns how sure it is that this is a voice.
    pub(crate) fn cleaned(&mut self, frame: &mut [f32]) -> f32 {
        // (The filter was trained on 16 bit samples and expects their size.)
        const SIZE: f32 = 32_768.0;
        let mut out = [0.0; DenoiseState::FRAME_SIZE];
        let mut voice = 0.0f32;
        for part in frame.chunks_exact_mut(DenoiseState::FRAME_SIZE) {
            part.iter_mut().for_each(|s| *s *= SIZE);
            voice = voice.max(self.clean.process_frame(&mut out, part));
            for (s, o) in part.iter_mut().zip(out) {
                *s = o / SIZE;
            }
        }
        voice
    }

    /// Brings a quiet or a loud voice towards one level, slowly, and keeps
    /// what is too loud from breaking.
    pub(crate) fn even_out(&mut self, frame: &mut [f32], voice: f32) {
        let loud = loudness(frame);
        let from = self.lift;
        if voice >= VOICE_STARTS && loud > TOO_QUIET {
            let want = (LEVEL / loud).clamp(*LIFT.start(), *LIFT.end());
            // Down at once, up over a second or two.
            let share = if want < self.lift { 0.2 } else { 0.02 };
            self.lift += (want - self.lift) * share;
        }
        let n = frame.len() as f32;
        for (i, s) in frame.iter_mut().enumerate() {
            let lifted = *s * (from + (self.lift - from) * i as f32 / n);
            // Straight up to 0.7, then bent, never past 1.
            let over = (lifted.abs() - 0.7).max(0.0);
            *s = lifted.clamp(-0.7, 0.7) + lifted.signum() * 0.3 * (over / 0.3).tanh();
        }
    }

    fn piece(
        &mut self,
        frame: &[f32],
        flags: u8,
        send: &mut impl FnMut(&[u8]),
    ) -> Result<(), String> {
        let mut out = [0; PIECE_MAX];
        out[..2].copy_from_slice(&self.number.to_le_bytes());
        out[2] = flags;
        self.number = self.number.wrapping_add(1);
        let n = self
            .opus
            .encode(frame, FRAME, &mut out[HEAD..])
            .map_err(|e| format!("the voice could not be packed: {e}"))?;
        send(&out[..HEAD + n]);
        Ok(())
    }
}
