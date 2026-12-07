//! Prints a town musicians' piece as text, bar by bar: to read what was composed.
//!   cargo run -p solvane_song --example piece_text -- tavern_lively 3 fiddle lute drum
use solvane_song::{Music, Piece};

const NAMES: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [mood, seed, players @ ..] = args.as_slice() else {
        return Err("usage: piece_text <mood> <seed> <instrument>...".into());
    };
    let music = Music::load(std::path::Path::new("data/music.json"))?;
    let players: Vec<&str> = players.iter().map(String::as_str).collect();
    let piece = Piece::compose(
        &music,
        &players,
        mood,
        seed.parse().map_err(|e| format!("seed: {e}"))?,
    )?;
    println!(
        "{} in {}, {} bpm, {} bars, {:.0} s",
        piece.mood,
        piece.key,
        piece.bpm,
        piece.bars,
        piece.seconds()
    );
    for (part, name) in piece.parts.iter().zip(&players) {
        println!("\n{name}");
        for bar in 0..piece.bars {
            let notes: Vec<String> = part
                .notes
                .iter()
                .filter(|n| (n.start / 4.0 + 0.01).floor() as u32 == bar)
                .map(|n| {
                    format!(
                        "{}{}{}",
                        if n.rim { "t" } else { "" },
                        NAMES[n.pitch.rem_euclid(12) as usize],
                        n.pitch / 12 - 1
                    )
                })
                .collect();
            println!("  {:>2} | {}", bar + 1, notes.join(" "));
        }
    }
    Ok(())
}
