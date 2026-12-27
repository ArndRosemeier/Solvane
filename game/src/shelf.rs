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
//! `SOLVANE_SHELF=0` makes everything anew and keeps nothing (to time a
//! first start).

use engine_shelf::{Keep, Print, Shelf};
use std::path::PathBuf;
use std::sync::OnceLock;

/// The most it takes on the disk.
const ROOM: u64 = 2 << 30;

/// The piece `name` as made with `print`, from the disk or by `make`. Not
/// on the main thread.
pub fn fetch<T: Keep, E>(name: &str, print: Print, make: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    let Some(shelf) = shelf() else { return make() };
    let mut made = false;
    let began = std::time::Instant::now();
    let piece = shelf.fetch(name, print, || {
        made = true;
        make()
    });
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
            let open = || Shelf::open(folder(), program()?, ROOM);
            // (The game is whole without it, only slow to start.)
            open().map_err(|e| crate::glog!("solvane: nothing is kept on disk between starts: {e}")).ok()
        })
        .as_ref()
}

fn folder() -> PathBuf {
    solvane_rules::save::default_save_root().join("made")
}

/// This program and the files it reads.
fn program() -> std::io::Result<Print> {
    let print = Print::default().and_file(&std::env::current_exe()?)?;
    let game = crate::game_root();
    let folders = ["../data", "../assets", "assets"];
    folders.iter().try_fold(print, |print, f| print.and_stamps(&game.join(f)))
}
