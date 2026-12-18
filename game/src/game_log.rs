//! The game's own log lines (what it writes to the console), kept in
//! memory too so the cheat menu can show them while playing.
//!
//! Use [`crate::glog!`] where one would write `eprintln!`: the line goes to
//! stderr as before and into a ring of the last [`KEEP`] lines, with the
//! seconds since the game started. Any thread may log.
//!
//! Routine notes (a town came in, start-up timing, a clip bake) use
//! [`crate::gnote!`]: they are kept for the cheat menu but stay off the
//! console, so the terminal shows only what matters (Arnd, 2026-12-17).
//! `SOLVANE_VERBOSE=1`, verify runs and demos print them too.

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// How many lines are kept.
pub const KEEP: usize = 2000;

struct Ring {
    start: Instant,
    lines: VecDeque<(f32, String)>,
}

fn ring() -> &'static Mutex<Ring> {
    static RING: OnceLock<Mutex<Ring>> = OnceLock::new();
    RING.get_or_init(|| {
        Mutex::new(Ring {
            start: Instant::now(),
            lines: VecDeque::new(),
        })
    })
}

/// Writes `line` to stderr and keeps it (see the module docs).
pub fn line(line: String) {
    eprintln!("{line}");
    keep(line);
}

/// Keeps `line` for the cheat menu; prints it only when [`verbose`].
pub fn note(line: String) {
    if verbose() {
        eprintln!("{line}");
    }
    keep(line);
}

/// Whether routine notes go to the console as well: `SOLVANE_VERBOSE=1`,
/// a verify run or a demo (test runs read their console).
pub fn verbose() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        engine::env::flag("SOLVANE_VERBOSE", false)
            || engine::env::verify_run()
            || engine::env::text("SOLVANE_DEMO").is_some()
    })
}

fn keep(line: String) {
    if let Ok(mut r) = ring().lock() {
        let t = r.start.elapsed().as_secs_f32();
        r.lines.push_back((t, line));
        while r.lines.len() > KEEP {
            r.lines.pop_front();
        }
    }
}

/// The kept lines, oldest first, each `[seconds] text`.
pub fn lines() -> Vec<String> {
    ring().lock().map_or_else(
        |_| vec![],
        |r| {
            (r.lines.iter())
                .map(|(t, l)| format!("[{t:7.1}] {l}"))
                .collect()
        },
    )
}

/// Hands the last `n` kept lines, oldest first, to `out` as (seconds, text),
/// without allocating; nothing when another thread holds the log (the
/// out-of-memory report in [`crate::memory_watch`] uses it).
pub fn write_last(n: usize, out: &mut dyn FnMut(f32, &str)) {
    if let Ok(r) = ring().try_lock() {
        let skip = r.lines.len().saturating_sub(n);
        for (t, l) in r.lines.iter().skip(skip) {
            out(*t, l);
        }
    }
}

/// `eprintln!` that the cheat menu's log page also shows.
#[macro_export]
macro_rules! glog {
    ($($arg:tt)*) => {
        $crate::game_log::line(format!($($arg)*))
    };
}

/// A routine note: kept for the cheat menu's log page, on the console
/// only when [`game_log::verbose`](crate::game_log::verbose).
#[macro_export]
macro_rules! gnote {
    ($($arg:tt)*) => {
        $crate::game_log::note(format!($($arg)*))
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn lines_are_kept_with_their_time() {
        crate::glog!("game log test {}", 7);
        assert!(super::lines()
            .iter()
            .any(|l| l.ends_with("game log test 7")));
    }

    #[test]
    fn notes_are_kept_for_the_cheat_menu() {
        crate::gnote!("game note test {}", 8);
        assert!(super::lines()
            .iter()
            .any(|l| l.ends_with("game note test 8")));
    }
}
