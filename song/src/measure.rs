//! Measurements of what was composed and rendered: what the tests pin and what
//! `song-render` prints, since nobody can listen in CI.

use crate::data::{Lane, Music};
use crate::piece::Piece;
use crate::weaver::Note;

/// Semitone rubs between notes of different tuned lanes sounding on a beat:
/// (rubs, pairs checked). The drums and the vexing stab are left out (the stab is
/// dissonant on purpose).
pub fn clashes(notes: &[Note], beats: f64) -> (usize, usize) {
    let tonal: Vec<&Note> = notes
        .iter()
        .filter(|n| !matches!(n.lane, Lane::Dum | Lane::Tek | Lane::Jingles | Lane::Stab))
        .collect();
    let (mut rubs, mut checks) = (0, 0);
    let mut b = 0.0;
    while b < beats {
        let sounding: Vec<&&Note> = tonal
            .iter()
            .filter(|n| n.start <= b + 0.01 && n.start + n.dur as f64 > b + 0.05)
            .collect();
        for (i, a) in sounding.iter().enumerate() {
            for c in &sounding[i + 1..] {
                if a.lane == c.lane {
                    continue;
                }
                checks += 1;
                let iv = (a.pitch - c.pitch).rem_euclid(12);
                if iv == 1 || iv == 11 {
                    rubs += 1;
                }
            }
        }
        b += 1.0;
    }
    (rubs, checks)
}

/// The same for a town musicians' piece: semitone rubs between the tuned players' notes
/// sounding on a beat, (rubs, pairs checked).
pub fn piece_rubs(music: &Music, piece: &Piece) -> (usize, usize) {
    let tuned: Vec<(usize, &crate::piece::PartNote)> = piece
        .parts
        .iter()
        .enumerate()
        .filter(|(_, p)| music.held[p.held].range.is_some())
        .flat_map(|(i, p)| p.notes.iter().map(move |n| (i, n)))
        .collect();
    let (mut rubs, mut checks) = (0, 0);
    for beat in 0..piece.beats() {
        let b = beat as f32;
        let sounding: Vec<&(usize, &crate::piece::PartNote)> = tuned
            .iter()
            .filter(|(_, n)| n.start <= b + 0.02 && n.start + n.dur > b + 0.05)
            .collect();
        for (i, a) in sounding.iter().enumerate() {
            for c in &sounding[i + 1..] {
                if a.0 == c.0 {
                    continue;
                }
                checks += 1;
                let iv = (a.1.pitch - c.1.pitch).rem_euclid(12);
                if iv == 1 || iv == 11 {
                    rubs += 1;
                }
            }
        }
    }
    (rubs, checks)
}

/// (RMS in dB, peak) of a stereo buffer.
pub fn loudness(l: &[f32], r: &[f32]) -> (f32, f32) {
    let mut sum = 0.0f64;
    let mut peak = 0.0f32;
    for (a, b) in l.iter().zip(r) {
        sum += (*a as f64).powi(2) + (*b as f64).powi(2);
        peak = peak.max(a.abs()).max(b.abs());
    }
    let n = (2 * l.len()).max(1) as f64;
    ((10.0 * (sum / n + 1e-12).log10()) as f32, peak)
}

/// A 16-bit stereo WAV file.
pub fn wav16(l: &[f32], r: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_len = (l.len() * 4) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for (a, b) in l.iter().zip(r) {
        for s in [a, b] {
            out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
        }
    }
    out
}
