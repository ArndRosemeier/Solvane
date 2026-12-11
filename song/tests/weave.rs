//! What must hold for the bard's music, checked without ears: the data loads and covers
//! the game's songs and instruments, the weave is the same for the same seed, it never
//! leaves the output range, songs rarely rub against each other, and a stopped song
//! falls silent. Rendering is at a low sample rate where the sound itself is not judged.

use solvane_song::measure::{clashes, loudness};
use solvane_song::{Event, Lane, Music, Style, Weaver};
use std::path::PathBuf;
use std::sync::Arc;

fn data(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../data")
        .join(file)
}

fn music() -> Arc<Music> {
    Arc::new(Music::load(&data("music.json")).expect("data/music.json loads"))
}

fn json(file: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(data(file)).expect("data file reads"))
        .expect("data file parses")
}

/// Renders `seconds` in blocks, calling `at_block` before each one with the time.
fn render(
    w: &mut Weaver,
    sample_rate: f32,
    seconds: f32,
    mut at_block: impl FnMut(&mut Weaver, f32),
) -> (Vec<f32>, Vec<f32>) {
    let total = (seconds * sample_rate) as usize;
    let (mut l, mut r) = (vec![0.0; total], vec![0.0; total]);
    for (i, (bl, br)) in l.chunks_mut(128).zip(r.chunks_mut(128)).enumerate() {
        at_block(w, (i * 128) as f32 / sample_rate);
        w.process(bl, br);
    }
    (l, r)
}

#[test]
fn every_bard_song_has_a_style() {
    let music = music();
    let bard = json("classes/bard.json");
    let mut songs = 0;
    for ability in bard["abilities"].as_array().expect("abilities") {
        for status in ability["effects"]["statuses"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let is_song = status["tags"]
                .as_array()
                .is_some_and(|t| t.iter().any(|x| x == "song"));
            if is_song {
                let id = status["id"].as_str().expect("status id");
                music.style_of(id).unwrap_or_else(|e| panic!("{e}"));
                // the downbeat is the song's pulse: rules pulse every 3 s unless a status says otherwise
                let tick = status["periodic"]["tick"].as_f64().unwrap_or(3.0);
                assert_eq!(
                    tick as f32,
                    music.bar_seconds(),
                    "song `{id}` pulses every {tick} s, a bar is {} s",
                    music.bar_seconds()
                );
                songs += 1;
            }
        }
    }
    // what is heard when used is a bard ability
    let abilities: Vec<&str> = bard["abilities"]
        .as_array()
        .expect("abilities")
        .iter()
        .filter_map(|a| a["id"].as_str())
        .collect();
    assert!(!music.gestures.is_empty(), "gestures");
    for ability in music.gestures.keys() {
        assert!(
            abilities.contains(&ability.as_str()),
            "gesture `{ability}` is not a bard ability"
        );
    }
    assert!(songs >= 5, "the bard has songs");
    assert_eq!(
        songs,
        music.songs.len(),
        "data/music.json names a song the bard does not have"
    );
}

#[test]
fn every_instrument_item_can_be_held() {
    let music = music();
    let items = json("items.json");
    let instruments: Vec<&str> = items["bases"]
        .as_array()
        .expect("bases")
        .iter()
        .filter(|b| b["kind"] == "instrument")
        .map(|b| b["id"].as_str().expect("item id"))
        .collect();
    assert!(!instruments.is_empty());
    for id in &instruments {
        music.held_index(id).unwrap_or_else(|e| panic!("{e}"));
    }
    for h in &music.held {
        let is_item = instruments.contains(&h.item.as_str());
        assert!(
            is_item != h.prop,
            "data/music.json: `{}` is an instrument item or a `prop` of town musicians, one of the two",
            h.item
        );
    }
}

#[test]
#[ignore = "slow: 171 ms here, over the 100 ms fast-test limit"]
fn the_same_seed_gives_the_same_sound() {
    let music = music();
    let play = |seed: u32| {
        let mut w = Weaver::new(music.clone(), 8000.0, seed);
        w.set_held(Some(music.held_index("lute").unwrap()));
        for s in [Style::Reel, Style::Chorale, Style::FireDance] {
            w.set_song(s, true);
        }
        render(&mut w, 8000.0, 12.0, |w, t| {
            if (4.0..4.02).contains(&t) {
                w.thrust();
            }
        })
    };
    let (a, b, c) = (play(5), play(5), play(6));
    assert!(a == b, "same seed, same calls: same samples");
    assert!(a != c, "another seed plays something else");
}

#[test]
#[ignore = "slow: 314 ms here, over the 100 ms fast-test limit"]
fn five_songs_in_a_fight_stay_in_range() {
    let music = music();
    let mut w = Weaver::new(music.clone(), 16_000.0, 11);
    w.set_combat(true);
    w.set_held(Some(music.held_index("wind_flute").unwrap()));
    for s in Style::ALL {
        w.set_song(s, true);
    }
    let (l, r) = render(&mut w, 16_000.0, 24.0, |w, t| {
        if (9.0..9.01).contains(&t) {
            w.vex();
            w.thrust();
        }
    });
    assert!(
        l.iter().chain(&r).all(|s| s.is_finite()),
        "no NaN or infinity"
    );
    let (rms, peak) = loudness(&l, &r);
    assert!(peak <= 1.0, "peak {peak}");
    assert!(
        (-30.0..-12.0).contains(&rms),
        "five songs are neither silent nor a wall: {rms} dB"
    );
}

#[test]
#[ignore = "slow: 641 ms here, over the 100 ms fast-test limit"]
fn more_songs_are_richer_not_louder() {
    let music = music();
    let level = |styles: &[Style]| {
        let mut w = Weaver::new(music.clone(), 16_000.0, 3);
        w.set_held(Some(music.held_index("lute").unwrap()));
        for s in styles {
            w.set_song(*s, true);
        }
        let (l, r) = render(&mut w, 16_000.0, 36.0, |_, _| {});
        loudness(&l, &r).0
    };
    let two = level(&[Style::Reel, Style::Chorale]);
    let five = level(&Style::ALL);
    assert!(
        five - two < 6.0,
        "five songs ({five} dB) against two ({two} dB)"
    );
}

#[test]
#[ignore = "slow: 2080 ms here, over the 100 ms fast-test limit"]
fn songs_rarely_rub_against_each_other() {
    let music = music();
    let (mut rubs, mut checks) = (0, 0);
    for (seed, combat) in [(1, false), (2, true), (3, false)] {
        let mut w = Weaver::new(music.clone(), 4000.0, seed);
        w.record_notes();
        w.set_combat(combat);
        w.set_held(Some(music.held_index("lute").unwrap()));
        for s in Style::ALL {
            w.set_song(s, true);
        }
        render(&mut w, 4000.0, 240.0, |_, _| {});
        let (r, c) = clashes(&w.take_notes(), 240.0 * music.bpm as f64 / 60.0);
        rubs += r;
        checks += c;
    }
    assert!(checks > 5000, "songs sound together: {checks} pairs");
    assert!(
        (rubs as f32) < 0.015 * checks as f32,
        "{rubs} semitone rubs in {checks} pairs on the beats"
    );
}

#[test]
#[ignore = "slow: 772 ms here, over the 100 ms fast-test limit"]
fn the_spotlight_goes_round_and_the_key_moves() {
    let music = music();
    let mut w = Weaver::new(music.clone(), 4000.0, 13);
    w.listen();
    for s in [Style::Reel, Style::Chorale, Style::Canon, Style::Fanfare] {
        w.set_song(s, true);
    }
    render(&mut w, 4000.0, 300.0, |_, _| {});
    let mut led = [0; 5];
    let mut keys = Vec::new();
    let mut bars = 0;
    for e in w.take_events() {
        if let Event::Bar {
            featured,
            key,
            time,
            bar,
            ..
        } = e
        {
            assert!(
                (time - bar as f64 * 3.0).abs() < 0.05,
                "bar {bar} lands on its pulse, not at {time} s"
            );
            bars += 1;
            if let Some(f) = featured {
                led[f as usize] += 1;
            }
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    }
    assert_eq!(bars, 100);
    for s in [Style::Reel, Style::Chorale, Style::Canon, Style::Fanfare] {
        assert!(
            led[s as usize] >= 12,
            "{} led only {} of {bars} bars",
            s.key(),
            led[s as usize]
        );
    }
    assert_eq!(
        led[Style::FireDance as usize],
        0,
        "the fire dance accompanies"
    );
    assert!(keys.len() >= 3, "five minutes stay in {keys:?}");
}

#[test]
#[ignore = "slow: up to 81 ms here, too close to the 100 ms fast-test limit"]
fn a_stopped_song_falls_silent_at_the_bar_line() {
    let music = music();
    let mut w = Weaver::new(music.clone(), 8000.0, 4);
    w.set_combat(true);
    w.set_song(Style::FireDance, true);
    w.set_song(Style::Chorale, true);
    // stop both in the middle of the third bar; they leave at 9 s and ring out
    render(&mut w, 8000.0, 16.0, |w, t| {
        if t >= 7.0 {
            w.set_song(Style::FireDance, false);
            w.set_song(Style::Chorale, false);
        }
    });
    assert_eq!(
        w.active_voices(),
        0,
        "every voice has rung out 7 s after the songs left"
    );
    let levels = w.lane_levels();
    for lane in [Lane::Dum, Lane::Drone, Lane::Choir] {
        assert!(
            levels[lane as usize] < 1e-4,
            "{} still sounds: {}",
            lane.key(),
            levels[lane as usize]
        );
    }
}

#[test]
fn wrong_data_is_an_error_that_names_it() {
    let text = std::fs::read_to_string(data("music.json")).unwrap();
    let broken = |from: &str, to: &str| {
        assert!(
            text.contains(from),
            "the test's anchor `{from}` is in the data"
        );
        Music::parse(&text.replacen(from, to, 1)).expect_err("broken data must not load")
    };
    assert!(broken(
        "\"maqsum\": \"D.t...t.D...t...\"",
        "\"maqsum\": \"t.t...t.D...t...\""
    )
    .contains("must start with D"));
    assert!(broken("\"bpm\": 80", "\"bpm\": 80, \"swing\": 1").contains("swing"));
    assert!(
        broken("\"instrument\": \"harp\"", "\"instrument\": \"choir\"")
            .contains("`harp` is not played")
    );
    assert!(broken("\"instrument\": \"lute\"", "\"instrument\": \"kazoo\"").contains("kazoo"));
    assert!(broken("[2, 1, 1]", "[2, 1, 2]").contains("5 beats"));
    assert!(broken("\"poly\": 12", "\"poly\": 99").contains("instrument `harp`"));
    assert!(music()
        .style_of("kelins_lullaby")
        .unwrap_err()
        .contains("kelins_lullaby"));
}

// ------------------------------------------------------------------ town musicians' pieces

use solvane_song::measure::piece_rubs;
use solvane_song::Piece;

#[test]
fn a_piece_has_a_beginning_and_an_end() {
    let music = music();
    for mood in &music.pieces.moods {
        for players in [
            vec!["lute"],
            vec!["drum"],
            vec!["fiddle", "lyre", "drum"],
            vec!["wind_flute", "brass_horn", "lute", "drum"],
        ] {
            let piece =
                Piece::compose(&music, &players, &mood.id, 7).unwrap_or_else(|e| panic!("{e}"));
            let what = format!("{} for {players:?}", mood.id);
            assert_eq!(piece.parts.len(), players.len());
            assert!(
                (45.0..150.0).contains(&piece.seconds()),
                "{what} lasts {} s",
                piece.seconds()
            );
            let beats = piece.beats() as f32;
            for (part, name) in piece.parts.iter().zip(&players) {
                assert!(
                    part.notes.len() > 20,
                    "{what}: {name} plays {} notes",
                    part.notes.len()
                );
                // every player is there for the last chord, and nobody plays past the last bar
                let last_bar = part
                    .notes
                    .iter()
                    .filter(|n| n.start >= beats - 4.05)
                    .count();
                assert!(last_bar >= 1, "{what}: {name} is missing from the last bar");
                let end = part
                    .notes
                    .iter()
                    .map(|n| n.start + n.dur)
                    .fold(0.0, f32::max);
                assert!(
                    end <= beats,
                    "{what}: {name} plays until beat {end} of {beats}"
                );
                assert_eq!(part.onsets(&piece).len(), part.notes.len());
            }
            // the tune comes home: the last note of the first tuned player is the key note
            let tuned = piece
                .parts
                .iter()
                .find(|p| music.held[p.held].range.is_some());
            if let Some(lead) = tuned {
                let last = lead
                    .notes
                    .iter()
                    .filter(|n| n.start >= beats - 4.05)
                    .map(|n| n.pitch.rem_euclid(12))
                    .collect::<Vec<_>>();
                let key_note = solvane_song::theory::PITCH_NAMES
                    .iter()
                    .position(|n| piece.key.starts_with(&format!("{n} ")))
                    .unwrap() as i32;
                assert!(
                    last.contains(&key_note),
                    "{what} in {}: the last bar {last:?} has no key note",
                    piece.key
                );
            }
        }
    }
}

#[test]
#[ignore = "slow: 564 ms here, over the 100 ms fast-test limit"]
fn a_piece_is_the_same_for_the_same_seed_and_fades_to_silence() {
    let music = music();
    let players = ["fiddle", "drum"];
    let a = Piece::compose(&music, &players, "tavern_lively", 3).unwrap();
    assert_eq!(
        a,
        Piece::compose(&music, &players, "tavern_lively", 3).unwrap()
    );
    assert_ne!(
        a.parts[0].notes,
        Piece::compose(&music, &players, "tavern_lively", 4)
            .unwrap()
            .parts[0]
            .notes
    );
    let rate = 8000.0;
    for (i, name) in players.iter().enumerate() {
        let samples = a.render_part(&music, i, rate);
        assert_eq!(samples.len(), (a.seconds() * rate).ceil() as usize);
        assert!(
            samples == a.render_part(&music, i, rate),
            "same piece, same samples"
        );
        assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        let (rms, _) = loudness(&samples, &samples);
        assert!((-45.0..-12.0).contains(&rms), "{} plays at {rms} dB", name);
        let tail = &samples[samples.len() - (0.2 * rate) as usize..];
        assert!(
            tail.iter().all(|s| s.abs() < 0.01),
            "{} has rung out when the piece is over",
            name
        );
    }
}

#[test]
fn players_of_a_piece_rarely_rub_against_each_other() {
    let music = music();
    let (mut rubs, mut checks) = (0, 0);
    for mood in &music.pieces.moods {
        for seed in 0..12 {
            let piece = Piece::compose(
                &music,
                &["fiddle", "wind_flute", "lute", "lyre"],
                &mood.id,
                seed,
            )
            .unwrap();
            let (r, c) = piece_rubs(&music, &piece);
            rubs += r;
            checks += c;
        }
    }
    assert!(checks > 5000, "players sound together: {checks} pairs");
    assert!(
        (rubs as f32) < 0.015 * checks as f32,
        "{rubs} semitone rubs in {checks} pairs on the beats"
    );
}

#[test]
fn a_piece_for_nobody_or_an_unknown_mood_is_an_error() {
    let music = music();
    assert!(Piece::compose(&music, &[], "tavern_lively", 1)
        .unwrap_err()
        .contains("1 to 4 players"));
    assert!(Piece::compose(&music, &["kazoo"], "tavern_lively", 1)
        .unwrap_err()
        .contains("kazoo"));
    let e = Piece::compose(&music, &["lute"], "funeral", 1).unwrap_err();
    assert!(e.contains("funeral") && e.contains("evening_slow"), "{e}");
}
