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
//! `SOLVANE_SHELF=0` makes everything anew and keeps nothing (to time a
//! first start).

use engine_shelf::{Keep, Print, Shelf};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::OnceLock;

/// The most it takes on the disk.
const ROOM: u64 = 2 << 30;

static LOADED: AtomicBool = AtomicBool::new(false);

/// The world shows: from now on pieces are read, but none is written.
pub fn loaded() {
    LOADED.store(true, Relaxed);
}

/// The piece `name` as made with `print`, from the disk or by `make`. Not
/// on the main thread.
pub fn fetch<T: Keep, E>(name: &str, print: Print, make: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    let Some(shelf) = shelf() else { return make() };
    let mut made = false;
    let began = std::time::Instant::now();
    let make = || {
        made = true;
        make()
    };
    let piece = if LOADED.load(Relaxed) {
        shelf.find(name, print).map_or_else(make, Ok)
    } else {
        shelf.fetch(name, print, make)
    };
    if !made {
        crate::gnote!("solvane: {name} came from the disk in {:.2} s", began.elapsed().as_secs_f32());
    }
    piece
}

fn shelf() -> Option<&'static Shelf> {
    static SHELF: OnceLock<Option<Shelf>> = OnceLock::new();
    SHELF
        .get_or_init(|| {
            if !engine::env::flag("SOLVANE_SHELF", true) {
                return None;
            }
            let _timed = crate::loading::timeline::span("the print of the program");
            let open = || Shelf::open(folder(), program()?, ROOM).map(|s| s.writing(later));
            // (The game is whole without it, only slow to start.)
            open().map_err(|e| crate::glog!("solvane: nothing is kept on disk between starts: {e}")).ok()
        })
        .as_ref()
}

/// Packed and written while the loading goes on.
fn later(job: Box<dyn FnOnce() + Send>) {
    if let Err(e) = engine::parallel::spawn_background("shelf", job) {
        crate::glog!("solvane: a piece is not kept on disk: {e}");
    }
}

fn folder() -> PathBuf {
    solvane_rules::save::default_save_root().join("made")
}

/// This program and the files it reads.
fn program() -> std::io::Result<Print> {
    let print = Print::default().and_program()?;
    let game = crate::game_root();
    let folders = ["../data", "../assets", "assets"];
    folders.iter().try_fold(print, |print, f| print.and_stamps(&game.join(f)))
}
