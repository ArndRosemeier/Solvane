//! Hears a recording the way a friend would: through the microphone's
//! cleaning, Opus and a network that loses and delays.
//!
//! ```text
//! cargo run --release -p solvane_voice --example through -- in.wav out.wav [loss %] [late ms] [open]
//! ```
//!
//! `in.wav`: 16 bit, mono, 48 kHz. `open`: sent as an open microphone would,
//! not as a held key.

use solvane_voice::{Listener, Speaker, Talk, FRAME, RATE};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [from, to, rest @ ..] = args.as_slice() else {
        return Err("give a recording and where to write what is heard".into());
    };
    let number = |i: usize| rest.get(i).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
    let (loss, late) = (number(0), number(1));
    let talk = if rest.iter().any(|a| a == "open") {
        Talk::Open
    } else {
        Talk::Held
    };

    let sound = read(from)?;
    let (mut speaker, mut listener) = (Speaker::new(0)?, Listener::new()?);
    let mut dice = 12_345u32;
    let mut roll = |of: u32| {
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (dice >> 16) % of.max(1)
    };
    // Pieces on their way: when they arrive, in samples.
    let mut way: Vec<(usize, Vec<u8>)> = vec![];
    let (mut heard, mut sent, mut bytes) = (vec![], 0, 0);
    let mut spent = std::time::Duration::ZERO;
    for (i, part) in sound.chunks(FRAME / 2).enumerate() {
        let now = i * FRAME / 2;
        let began = std::time::Instant::now();
        speaker.hear(part, 1.0, talk, |piece| {
            (sent, bytes) = (sent + 1, bytes + piece.len());
            if roll(100) >= loss {
                let ms = roll(late + 1) as usize;
                way.push((now + ms * RATE as usize / 1000, piece.to_vec()));
            }
        })?;
        spent += began.elapsed();
        way.retain(|(at, piece)| {
            let there = *at <= now;
            if there {
                listener.take(piece);
            }
            !there
        });
        let mut out = vec![0.0; part.len()];
        listener.fill(&mut out);
        heard.extend(out);
    }
    let seconds = sound.len() as f32 / RATE as f32;
    println!(
        "{seconds:.1} s: {sent} pieces, {:.0} bytes each; the microphone's side took {:.2} % of a core",
        bytes as f32 / sent.max(1) as f32,
        100.0 * spent.as_secs_f32() / seconds
    );
    write(to, &heard)
}

/// The samples of a plain 16 bit WAV file.
fn read(path: &str) -> Result<Vec<f32>, String> {
    let b = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let at = b
        .windows(4)
        .position(|w| w == b"data")
        .ok_or("not a WAV file")?;
    let rate = b
        .get(24..28)
        .map(|r| u32::from_le_bytes([r[0], r[1], r[2], r[3]]));
    if rate != Some(RATE) || b[22] != 1 || b[34] != 16 {
        return Err(format!("{path}: it must be 16 bit, mono, {RATE} Hz"));
    }
    let samples = b[at + 8..].chunks_exact(2);
    Ok(samples
        .map(|s| f32::from(i16::from_le_bytes([s[0], s[1]])) / 32_768.0)
        .collect())
}

fn write(path: &str, sound: &[f32]) -> Result<(), String> {
    let size = sound.len() as u32 * 2;
    let mut b = b"RIFF".to_vec();
    b.extend((36 + size).to_le_bytes());
    b.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    b.extend(RATE.to_le_bytes());
    b.extend((RATE * 2).to_le_bytes());
    b.extend(b"\x02\0\x10\0data");
    b.extend(size.to_le_bytes());
    b.extend(
        sound
            .iter()
            .flat_map(|s| ((s * 32_767.0) as i16).to_le_bytes()),
    );
    std::fs::write(path, b).map_err(|e| format!("{path}: {e}"))
}
