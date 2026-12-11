//! The game's own log lines (what it writes to the console), kept in
//! memory too so the cheat menu can show them while playing.
//!
//! Use [`crate::glog!`] where one would write `eprintln!`: the line goes to
//! stderr as before and into a ring of the last [`KEEP`] lines, with the
//! seconds since the game started. Any thread may log.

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

/// `eprintln!` that the cheat menu's log page also shows.
#[macro_export]
macro_rules! glog {
    ($($arg:tt)*) => {
        $crate::game_log::line(format!($($arg)*))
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
}
