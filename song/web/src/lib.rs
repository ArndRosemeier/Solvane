//! The song weaver for a web page: plain C-style exports, so the page needs no glue
//! code and an AudioWorklet can run it. One weaver per module instance. Text crosses as
//! UTF-8 bytes: the page writes into memory it asked for (`song_alloc`), and reads the
//! last answer (an error, events, a description) at `song_text_ptr`/`song_text_len`.
//! `data/music.json` and the bard's song names are compiled in, so the page plays the
//! game's own data.

use serde_json::{json, Value};
use solvane_song::{Event, Lane, Music, Piece, Style, Weaver};
use std::sync::{Arc, Mutex};

const MUSIC_JSON: &str = include_str!("../../../data/music.json");
const BARD_JSON: &str = include_str!("../../../data/classes/bard.json");

#[derive(Default)]
struct State {
    music: Option<Arc<Music>>,
    weaver: Option<Weaver>,
    text: Vec<u8>,
    out_l: Vec<f32>,
    out_r: Vec<f32>,
    piece_l: Vec<f32>,
    piece_r: Vec<f32>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(State::default))
}

/// Runs `f`; an error becomes the text and the answer 1 (0 = fine).
fn answer(f: impl FnOnce(&mut State) -> Result<(), String>) -> i32 {
    with(|s| match f(s) {
        Ok(()) => 0,
        Err(e) => {
            s.text = e.into_bytes();
            1
        }
    })
}

fn music(s: &mut State) -> Result<Arc<Music>, String> {
    if s.music.is_none() {
        s.music = Some(Arc::new(Music::parse(MUSIC_JSON)?));
    }
    Ok(s.music.clone().expect("set just above"))
}

fn weaver(s: &mut State) -> Result<&mut Weaver, String> {
    s.weaver
        .as_mut()
        .ok_or_else(|| "no weaver yet: call weaver_new first".to_string())
}

/// Reads text the page wrote at `ptr`.
///
/// # Safety
/// `ptr` and `len` must name memory from `song_alloc` that the page filled.
unsafe fn text_at(ptr: *const u8, len: usize) -> Result<String, String> {
    String::from_utf8(std::slice::from_raw_parts(ptr, len).to_vec())
        .map_err(|e| format!("text from the page is not UTF-8: {e}"))
}

#[no_mangle]
pub extern "C" fn song_alloc(len: usize) -> *mut u8 {
    let mut buf = vec![0u8; len.max(1)].into_boxed_slice();
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// # Safety
/// `ptr` and `len` must come from one `song_alloc` call, freed once.
#[no_mangle]
pub unsafe extern "C" fn song_free(ptr: *mut u8, len: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
        ptr,
        len.max(1),
    )));
}

#[no_mangle]
pub extern "C" fn song_text_ptr() -> *const u8 {
    with(|s| s.text.as_ptr())
}

#[no_mangle]
pub extern "C" fn song_text_len() -> usize {
    with(|s| s.text.len())
}

/// What the page shows, as JSON text: the bard's songs with their styles, the
/// instruments a hand can hold, the moods of town musicians' pieces.
#[no_mangle]
pub extern "C" fn song_info() -> i32 {
    answer(|s| {
        let music = music(s)?;
        let bard: Value =
            serde_json::from_str(BARD_JSON).map_err(|e| format!("data/classes/bard.json: {e}"))?;
        let mut songs = Vec::new();
        for ability in bard["abilities"]
            .as_array()
            .ok_or("data/classes/bard.json has no abilities")?
        {
            let id = ability["id"].as_str().unwrap_or_default();
            if let Some(style) = music.songs.get(id) {
                let info = music.style_info(*style);
                songs.push(json!({
                    "id": id, "name": ability["name"], "level": ability["level"],
                    "style": style.key(), "style_index": *style as usize, "melodic": style.melodic(),
                    "style_name": info.name, "lane": info.lane, "text": info.text,
                }));
            }
        }
        if songs.len() != music.songs.len() {
            return Err("data/music.json names a song the bard does not have".into());
        }
        let held: Vec<Value> =
            music.held.iter().map(|h| json!({ "item": h.item, "name": h.patch.name, "drum": h.range.is_none(), "prop": h.prop })).collect();
        let moods: Vec<Value> = music
            .pieces
            .moods
            .iter()
            .map(|m| json!({ "id": m.id, "name": m.name }))
            .collect();
        s.text = json!({ "songs": songs, "held": held, "moods": moods, "bar_seconds": music.bar_seconds() }).to_string().into_bytes();
        Ok(())
    })
}

#[no_mangle]
pub extern "C" fn weaver_new(sample_rate: f32, seed: u32) -> i32 {
    answer(|s| {
        if !(8000.0..=192_000.0).contains(&sample_rate) {
            return Err(format!("sample rate {sample_rate} is not 8000..192000"));
        }
        let mut w = Weaver::new(music(s)?, sample_rate, seed);
        w.listen();
        s.weaver = Some(w);
        Ok(())
    })
}

/// `style` is a style's index (`style_index` in `song_info`).
#[no_mangle]
pub extern "C" fn weaver_song(style: u32, on: u32) -> i32 {
    answer(|s| {
        let style = *Style::ALL
            .get(style as usize)
            .ok_or(format!("no style {style}"))?;
        weaver(s)?.set_song(style, on != 0);
        Ok(())
    })
}

#[no_mangle]
pub extern "C" fn weaver_combat(on: u32) -> i32 {
    answer(|s| {
        weaver(s)?.set_combat(on != 0);
        Ok(())
    })
}

/// `held` is an index into `held` of `song_info`, or -1 for empty hands.
#[no_mangle]
pub extern "C" fn weaver_held(held: i32) -> i32 {
    answer(|s| {
        let count = music(s)?.held.len() as i32;
        if held < -1 || held >= count {
            return Err(format!("no held instrument {held}"));
        }
        weaver(s)?.set_held((held >= 0).then_some(held as usize));
        Ok(())
    })
}

#[no_mangle]
pub extern "C" fn weaver_thrust() -> i32 {
    answer(|s| {
        weaver(s)?.thrust();
        Ok(())
    })
}

#[no_mangle]
pub extern "C" fn weaver_vex() -> i32 {
    answer(|s| {
        weaver(s)?.vex();
        Ok(())
    })
}

#[no_mangle]
pub extern "C" fn weaver_volume(db: f32) -> i32 {
    answer(|s| {
        if !(-60.0..=6.0).contains(&db) {
            return Err(format!("volume {db} dB is not -60..6"));
        }
        weaver(s)?.set_volume_db(db);
        Ok(())
    })
}

/// Renders the next `frames` samples; they are at `weaver_left` and `weaver_right`.
#[no_mangle]
pub extern "C" fn weaver_process(frames: usize) -> i32 {
    answer(|s| {
        if frames == 0 || frames > 16_384 {
            return Err(format!("{frames} frames is not 1..16384"));
        }
        s.out_l.resize(frames, 0.0);
        s.out_r.resize(frames, 0.0);
        let State {
            weaver,
            out_l,
            out_r,
            ..
        } = s;
        weaver
            .as_mut()
            .ok_or("no weaver yet: call weaver_new first")?
            .process(out_l, out_r);
        Ok(())
    })
}

#[no_mangle]
pub extern "C" fn weaver_left() -> *const f32 {
    with(|s| s.out_l.as_ptr())
}

#[no_mangle]
pub extern "C" fn weaver_right() -> *const f32 {
    with(|s| s.out_r.as_ptr())
}

/// Seconds the weaver has played.
#[no_mangle]
pub extern "C" fn weaver_time() -> f64 {
    with(|s| s.weaver.as_ref().map_or(0.0, |w| w.time()))
}

/// Puts the events since the last call into the text, as a JSON list, and answers how
/// many there are (0: the text is untouched).
#[no_mangle]
pub extern "C" fn weaver_events() -> usize {
    with(|s| {
        let events = s
            .weaver
            .as_mut()
            .map(|w| w.take_events())
            .unwrap_or_default();
        if events.is_empty() {
            return 0;
        }
        let list: Vec<Value> = events
            .iter()
            .map(|e| match e {
                Event::Note {
                    time,
                    lane,
                    pitch,
                    vel,
                } => {
                    // which row of the page a note belongs to: its song's style, or the bard's own hands
                    let row = match (lane.style(), lane) {
                        (Some(style), _) => style.key(),
                        (None, Lane::Stab) => "stab",
                        (None, _) => "held",
                    };
                    json!({ "type": "note", "time": time, "row": row, "pitch": pitch, "vel": vel })
                }
                other => serde_json::to_value(other).unwrap_or(Value::Null),
            })
            .collect();
        s.text = Value::Array(list).to_string().into_bytes();
        events.len()
    })
}

/// Composes a town musicians' piece and renders it in stereo. `players` is instrument
/// ids separated by commas. The samples are at `piece_left`/`piece_right`
/// (`piece_frames` of them); the text is the piece as JSON (key, bpm, bars, seconds).
///
/// # Safety
/// The pointers and lengths must name text the page wrote into `song_alloc` memory.
#[no_mangle]
pub unsafe extern "C" fn piece_render(
    players: *const u8,
    players_len: usize,
    mood: *const u8,
    mood_len: usize,
    seed: u32,
    sample_rate: f32,
) -> i32 {
    let texts = text_at(players, players_len).and_then(|p| Ok((p, text_at(mood, mood_len)?)));
    answer(|s| {
        let (players, mood) = texts?;
        if !(8000.0..=192_000.0).contains(&sample_rate) {
            return Err(format!("sample rate {sample_rate} is not 8000..192000"));
        }
        let music = music(s)?;
        let players: Vec<&str> = players.split(',').filter(|p| !p.is_empty()).collect();
        let piece = Piece::compose(&music, &players, &mood, seed)?;
        (s.piece_l, s.piece_r) = piece.render_mix(&music, sample_rate);
        let parts: Vec<Value> = piece
            .parts
            .iter()
            .map(|p| json!({ "item": music.held[p.held].item, "notes": p.notes.len() }))
            .collect();
        s.text = json!({ "key": piece.key, "bpm": piece.bpm, "bars": piece.bars, "seconds": piece.seconds(), "parts": parts }).to_string().into_bytes();
        Ok(())
    })
}

#[no_mangle]
pub extern "C" fn piece_frames() -> usize {
    with(|s| s.piece_l.len())
}

#[no_mangle]
pub extern "C" fn piece_left() -> *const f32 {
    with(|s| s.piece_l.as_ptr())
}

#[no_mangle]
pub extern "C" fn piece_right() -> *const f32 {
    with(|s| s.piece_r.as_ptr())
}
