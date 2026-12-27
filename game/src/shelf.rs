//! What the loading made on an earlier start, kept on disk
//! ([`engine_shelf`]).
//!
//! Every piece carries a print of this program itself and of all the files
//! it may have read: the path, length and time of everything in `data` and
//! the asset folders. An update, a changed data file or another picture
//! makes all pieces anew, so there is no version to raise by hand. `print`
//! of [`fetch`] is only for what else a piece depends on: where it lies, a
//! switch from the environment.
//!
//! Only what the loading makes is written. What is made while somebody plays
//! (the next town on the way) is read if it is there: writing it would push
//! out what the next start needs.
//!
//! Only a game somebody plays uses it ([`play_from_disk`]). A test, a demo
//! or a verify run is another build more often than not: it would throw away
//! what the player's next start needs. `SOLVANE_SHELF=1` lets such a run use
//! it (with a `SOLVANE_SAVES` of its own), and `SOLVANE_SHELF=0` lets a game
//! make everything anew and keep nothing (to time a first start).

pub mod ground;

use engine_shelf::{Keep, Print, Shelf};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

/// The most it takes on the disk.
const ROOM: u64 = 2 << 30;
/// Of that, for what is small and changes while somebody plays.
const SMALL_ROOM: u64 = 128 << 20;

static PLAYED: AtomicBool = AtomicBool::new(false);
static LOADED: AtomicBool = AtomicBool::new(false);

/// Lets this program use the disk, before it makes anything. `played`:
/// somebody plays it (`SOLVANE_SHELF` says otherwise).
pub fn play_from_disk(played: bool) {
    PLAYED.store(engine::env::flag("SOLVANE_SHELF", played), Relaxed);
}

/// The world shows: what is asked for from now on is read, but not written.
pub fn loaded() {
    LOADED.store(true, Relaxed);
}

/// The piece `name` as made with `print`, from the disk or by `make`. Not
/// on the main thread.
pub fn fetch<T: Keep, E>(name: &str, print: Print, make: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    fetch_for(loading(), name, print, make)
}

/// Whether what is asked for now is for the start.
pub fn loading() -> bool {
    !LOADED.load(Relaxed)
}

/// [`fetch`] of what was asked for earlier: it is written too if that was
/// [`loading`] (`for_start`), though the world shows by the time it is made.
pub fn fetch_for<T: Keep, E>(for_start: bool, name: &str, print: Print, make: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    take(shelf(), name, print, for_start, make)
}

/// [`fetch`] for something small that changes while somebody plays and that
/// the next start wants as it was last.
pub fn fetch_always<T: Keep, E>(name: &str, print: Print, make: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    take(small().as_ref(), name, print, true, make)
}

/// The piece `name` as made with `print`, if the disk has it.
fn find<T: Keep>(name: &str, print: Print) -> Option<T> {
    shelf()?.find(name, print)
}

fn put<T: Keep>(name: &str, print: Print, piece: &T) {
    if let Some(shelf) = small() {
        shelf.put(name, print, piece);
    }
}

fn take<T: Keep, E>(
    shelf: Option<&Shelf>,
    name: &str,
    print: Print,
    write: bool,
    make: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    let Some(shelf) = shelf else { return make() };
    let mut made = false;
    let began = std::time::Instant::now();
    let make = || {
        made = true;
        make()
    };
    let piece = match write {
        true => shelf.fetch(name, print, make),
        false => shelf.find(name, print).map_or_else(make, Ok),
    };
    if !made {
        crate::gnote!("solvane: {name} came from the disk in {:.2} s", began.elapsed().as_secs_f32());
    }
    piece
}

/// The same, with the room the big pieces leave.
fn small() -> Option<Shelf> {
    Some(shelf()?.with_room(ROOM))
}

fn shelf() -> Option<&'static Shelf> {
    static SHELF: OnceLock<Option<Shelf>> = OnceLock::new();
    SHELF
        .get_or_init(|| {
            if !PLAYED.load(Relaxed) {
                return None;
            }
            let _timed = crate::loading::timeline::span("the print of the program");
            let open = || Shelf::open(folder(), program()?, ROOM - SMALL_ROOM).map(|s| s.writing(later));
            // (The game is whole without it, only slow to start.)
            open().map_err(|e| crate::glog!("solvane: nothing is kept on disk between starts: {e}")).ok()
        })
        .as_ref()
}

/// Pieces on their way to the disk.
static WRITING: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

/// Packed and written while the loading goes on.
fn later(job: Box<dyn FnOnce() + Send>) {
    count(1);
    let job = move || {
        job();
        count(-1);
    };
    if let Err(e) = engine::parallel::spawn_background("shelf", job) {
        count(-1);
        crate::glog!("solvane: a piece is not kept on disk: {e}");
    }
}

fn count(by: isize) {
    let mut now = WRITING.0.lock().unwrap_or_else(|e| e.into_inner());
    *now = now.saturating_add_signed(by);
    WRITING.1.notify_all();
}

/// Waits for what is still being written, `most` at the longest: the last
/// thing the game does.
pub fn finish(most: Duration) {
    let now = WRITING.0.lock().unwrap_or_else(|e| e.into_inner());
    let _ = WRITING.1.wait_timeout_while(now, most, |n| *n > 0);
}

/// Beside the saves; on Windows in the part of the profile that stays on
/// this computer.
fn folder() -> PathBuf {
    let local = engine::env::path("LOCALAPPDATA").filter(|_| engine::env::path("SOLVANE_SAVES").is_none());
    local.map_or_else(solvane_rules::save::default_save_root, |p| p.join("Solvane")).join("made")
}

/// This program and the files it reads.
fn program() -> std::io::Result<Print> {
    let print = Print::default().and_program()?;
    let game = crate::game_root();
    let folders = ["../data", "../assets", "assets"];
    folders.iter().try_fold(print, |print, f| print.and_stamps(&game.join(f)))
}
