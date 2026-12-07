//! Renders the weave offline and measures it:
//!   cargo run -p solvane_song --release -- <out dir> [--pieces] [--data data/music.json]
//! Writes a WAV per listening scenario and prints, per scenario: loudness, peak, notes a
//! bar per lane, semitone rubs between songs on the beats, who had the spotlight, the
//! keys, and each lane's level while it sounds (what the lane gains in the data are set by).

use solvane_song::measure::{clashes, loudness, piece_rubs, wav16};
use solvane_song::{Event, Lane, Music, Piece, Style, Weaver, LANES};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

const SR: u32 = 44_100;
const BLOCK: usize = 128;

#[derive(Default, Clone)]
struct Step {
    at: f32,
    songs: Option<Vec<Style>>,
    combat: Option<bool>,
    held: Option<&'static str>,
    thrust: bool,
    vex: bool,
}

struct Scenario {
    name: String,
    seconds: u32,
    seed: u32,
    wav: bool,
    steps: Vec<Step>,
}

fn scenarios() -> Vec<Scenario> {
    use Style::*;
    let all = Style::ALL.to_vec();
    let step = |at: f32| Step {
        at,
        ..Default::default()
    };
    let mut list = vec![
        Scenario {
            name: "travel-calm".into(),
            seconds: 75,
            seed: 3,
            wav: true,
            steps: vec![
                Step {
                    songs: Some(vec![Reel, Chorale]),
                    held: Some("lute"),
                    ..step(0.0)
                },
                Step {
                    songs: Some(vec![Reel, Chorale, Canon]),
                    ..step(30.0)
                },
            ],
        },
        Scenario {
            name: "fight".into(),
            seconds: 75,
            seed: 7,
            wav: true,
            steps: vec![
                Step {
                    songs: Some(vec![Reel, Chorale]),
                    held: Some("brass_horn"),
                    ..step(0.0)
                },
                Step {
                    combat: Some(true),
                    songs: Some(vec![Reel, Chorale, FireDance]),
                    ..step(9.0)
                },
                Step {
                    songs: Some(vec![FireDance, Fanfare, Chorale]),
                    ..step(24.0)
                },
                Step {
                    thrust: true,
                    ..step(30.0)
                },
                Step {
                    vex: true,
                    ..step(37.0)
                },
                Step {
                    thrust: true,
                    ..step(45.0)
                },
                Step {
                    combat: Some(false),
                    ..step(60.0)
                },
            ],
        },
        Scenario {
            name: "five-songs-flute".into(),
            seconds: 60,
            seed: 11,
            wav: true,
            steps: vec![Step {
                songs: Some(all.clone()),
                combat: Some(true),
                held: Some("wind_flute"),
                ..step(0.0)
            }],
        },
        Scenario {
            name: "drum-bard".into(),
            seconds: 45,
            seed: 5,
            wav: true,
            steps: vec![
                Step {
                    songs: Some(vec![FireDance, Canon, Fanfare]),
                    combat: Some(true),
                    held: Some("drum"),
                    ..step(0.0)
                },
                Step {
                    thrust: true,
                    ..step(20.0)
                },
            ],
        },
        Scenario {
            name: "empty-hands".into(),
            seconds: 45,
            seed: 9,
            wav: true,
            steps: vec![Step {
                songs: Some(vec![Reel, Canon, Chorale]),
                ..step(0.0)
            }],
        },
        Scenario {
            name: "long-all-calm".into(),
            seconds: 300,
            seed: 13,
            wav: false,
            steps: vec![Step {
                songs: Some(vec![FireDance, Chorale, Reel, Canon]),
                held: Some("lute"),
                ..step(0.0)
            }],
        },
    ];
    for s in Style::ALL {
        for combat in [true, false] {
            list.push(Scenario {
                name: format!("solo-{}{}", s.key(), if combat { "" } else { "-calm" }),
                seconds: 36,
                seed: 2,
                wav: false,
                steps: vec![Step {
                    songs: Some(vec![s]),
                    combat: Some(combat),
                    held: Some("lute"),
                    ..step(0.0)
                }],
            });
        }
    }
    list
}

fn run(out: &std::path::Path, data: &std::path::Path, only_pieces: bool) -> Result<(), String> {
    let music = Arc::new(Music::load(data)?);
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    if only_pieces {
        return pieces(out, &music);
    }
    for sc in scenarios() {
        let mut w = Weaver::new(music.clone(), SR as f32, sc.seed);
        w.listen();
        w.record_notes();
        let total = (sc.seconds * SR) as usize;
        let (mut l, mut r) = (vec![0.0f32; total], vec![0.0f32; total]);
        let mut steps = sc.steps.iter().peekable();
        let (mut lane_power, mut lane_on) = ([0.0f64; LANES], [0u32; LANES]);
        let mut f = 0;
        while f < total {
            while let Some(st) = steps.next_if(|st| st.at * SR as f32 <= f as f32) {
                if let Some(h) = st.held {
                    w.set_held(Some(music.held_index(h)?));
                }
                if let Some(c) = st.combat {
                    w.set_combat(c);
                }
                if let Some(songs) = &st.songs {
                    for s in Style::ALL {
                        w.set_song(s, songs.contains(&s));
                    }
                }
                if st.thrust {
                    w.thrust();
                }
                if st.vex {
                    w.vex();
                }
            }
            let n = BLOCK.min(total - f);
            w.process(&mut l[f..f + n], &mut r[f..f + n]);
            for (i, level) in w.lane_levels().into_iter().enumerate() {
                if level > 1e-4 {
                    lane_power[i] += (level as f64).powi(2);
                    lane_on[i] += 1;
                }
            }
            f += n;
        }
        let (rms, peak) = loudness(&l, &r);
        let beats = sc.seconds as f64 * music.bpm as f64 / 60.0;
        let bars = beats / 4.0;
        let notes = w.take_notes();
        let mut per_lane = [0usize; LANES];
        for n in notes.iter().filter(|n| n.start < beats) {
            per_lane[n.lane as usize] += 1;
        }
        let (rubs, checks) = clashes(&notes, beats);
        let mut featured: BTreeMap<String, u32> = BTreeMap::new();
        let mut keys: Vec<String> = Vec::new();
        for e in w.take_events() {
            if let Event::Bar {
                featured: f, key, ..
            } = e
            {
                *featured
                    .entry(f.map_or("nobody", |s| s.key()).to_string())
                    .or_default() += 1;
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
        let lanes = |f: &dyn Fn(usize) -> Option<String>| {
            Lane::ALL
                .iter()
                .filter_map(|l| f(*l as usize).map(|v| format!("{}:{v}", l.key())))
                .collect::<Vec<_>>()
                .join(" ")
        };
        println!("{:<22} rms {rms:.1} dB  peak {peak:.2}  rubs {rubs}/{checks}  spotlight {featured:?}  keys {}: {}", sc.name, keys.len(), keys.join(", "));
        println!(
            "   notes a bar: {}",
            lanes(&|i| (per_lane[i] > 0).then(|| format!("{:.1}", per_lane[i] as f64 / bars)))
        );
        println!(
            "   lane dB while sounding: {}",
            lanes(&|i| (lane_on[i] > 0)
                .then(|| format!("{:.0}", 10.0 * (lane_power[i] / lane_on[i] as f64).log10())))
        );
        if sc.name.starts_with("long") || sc.name == "fight" {
            let win = (music.bar_seconds() * SR as f32) as usize;
            let per_bar: Vec<String> = l
                .chunks_exact(win)
                .zip(r.chunks_exact(win))
                .map(|(a, b)| format!("{:.0}", loudness(a, b).0))
                .collect();
            println!("   loudness per bar: {}", per_bar.join(" "));
        }
        if sc.wav {
            let path = out.join(format!("{}.wav", sc.name));
            std::fs::write(&path, wav16(&l, &r, SR))
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    pieces(out, &music)
}

/// Town musicians' pieces: each instrument alone, and some groups, in every mood.
fn pieces(out: &std::path::Path, music: &Music) -> Result<(), String> {
    let solos: Vec<Vec<&str>> = music.held.iter().map(|h| vec![h.item.as_str()]).collect();
    let groups: Vec<Vec<&str>> = vec![
        vec!["lute", "drum"],
        vec!["fiddle", "lyre", "drum"],
        vec!["wind_flute", "lute"],
        vec!["brass_horn", "drum"],
        vec!["fiddle", "wind_flute", "lute", "drum"],
    ];
    println!();
    for (m, mood) in music.pieces.moods.iter().enumerate() {
        for (g, players) in solos.iter().chain(&groups).enumerate() {
            let seed = (m * 100 + g) as u32 + 1;
            let piece = Piece::compose(music, players, &mood.id, seed)?;
            let started = std::time::Instant::now();
            let parts: Vec<Vec<f32>> = (0..players.len())
                .map(|i| piece.render_part(music, i, SR as f32))
                .collect();
            let took = started.elapsed().as_secs_f32();
            let (rubs, checks) = piece_rubs(music, &piece);
            let levels: Vec<String> = parts
                .iter()
                .zip(players)
                .zip(&piece.parts)
                .map(|((samples, name), part)| {
                    let loud: Vec<f32> =
                        samples.iter().copied().filter(|s| s.abs() > 1e-4).collect();
                    let (rms, peak) = loudness(&loud, &loud);
                    format!(
                        "{name} {} notes {rms:.0} dB peak {peak:.2}",
                        part.notes.len()
                    )
                })
                .collect();
            println!(
                "{:<14} {:<32} {} at {} bpm, {} bars, {:.0} s (rendered in {took:.2} s)  rubs {rubs}/{checks}  {}",
                mood.id,
                players.join("+"),
                piece.key,
                piece.bpm,
                piece.bars,
                piece.seconds(),
                levels.join("; ")
            );
            if players.len() != 1 || m == 1 {
                let (l, r) = piece.render_mix(music, SR as f32);
                let path = out.join(format!("piece-{}-{}.wav", mood.id, players.join("-")));
                std::fs::write(&path, wav16(&l, &r, SR))
                    .map_err(|e| format!("{}: {e}", path.display()))?;
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out: Option<PathBuf> = None;
    let mut data = PathBuf::from("data/music.json");
    let mut only_pieces = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), out.is_some()) {
            ("--data", _) => match it.next() {
                Some(p) => data = PathBuf::from(p),
                None => {
                    eprintln!("error: --data needs a path");
                    return ExitCode::FAILURE;
                }
            },
            ("--pieces", _) => only_pieces = true,
            (dir, false) if !dir.starts_with("--") => out = Some(PathBuf::from(dir)),
            _ => {
                eprintln!("usage: song-render <out dir> [--pieces] [--data data/music.json]");
                return ExitCode::FAILURE;
            }
        }
    }
    let Some(out) = out else {
        eprintln!("usage: song-render <out dir> [--pieces] [--data data/music.json]");
        return ExitCode::FAILURE;
    };
    match run(&out, &data, only_pieces) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
