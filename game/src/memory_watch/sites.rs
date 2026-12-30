//! Who holds the Rust heap, by call site: a sampling heap profile for
//! hunting leaks. `SOLVANE_HEAP_SITES=<file>` turns it on: every
//! [`EVERY_S`] seconds (and whenever [`write`] is called) it writes
//! `<file>-<n>.txt`, the places in the code that hold the most memory, with
//! how much each gained since the first report. What grows from report to
//! report while the game repeats itself is a leak.
//!
//! One request in about [`STEP`] bytes is noted, with its call stack, until
//! it is given back, so the figures are estimates, good to a few steps.
//! Off, it costs one read of a flag for each request.

use std::backtrace::Backtrace;
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::Mutex;

/// One request is noted for so many bytes asked for.
const STEP: usize = 128 << 10;
/// Seconds between two reports.
pub(super) const EVERY_S: u64 = 60;
/// Frames of a stack that tell a site from another.
const FRAMES: usize = 14;

static ON: AtomicBool = AtomicBool::new(false);

/// How many noted requests have an address of each kind: most that are
/// given back were never noted, and one look here says so without a lock.
static MAYBE: [AtomicU16; 1 << 18] = [const { AtomicU16::new(0) }; 1 << 18];

struct Noted {
    /// What it stands for: its own size, or the step it was picked for.
    bytes: usize,
    stack: Backtrace,
}

static HELD: Mutex<Option<HashMap<usize, Noted>>> = Mutex::new(None);

#[derive(Default)]
struct Reports {
    file: String,
    written: usize,
    /// What later reports are compared with.
    first: Option<BTreeMap<String, usize>>,
}

static REPORTS: Mutex<Option<Reports>> = Mutex::new(None);

thread_local! {
    /// Bytes this thread may still ask for before one request is noted.
    static LEFT: Cell<usize> = const { Cell::new(STEP) };
    /// Set while the profile itself asks for memory.
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn kind(at: usize) -> &'static AtomicU16 {
    let mixed = (at as u64 >> 4).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 46;
    &MAYBE[mixed as usize]
}

/// Runs `work` unless this thread is inside the profile already.
fn alone(work: impl FnOnce()) {
    if BUSY.try_with(|b| b.replace(true)) != Ok(false) {
        return;
    }
    work();
    let _ = BUSY.try_with(|b| b.set(false));
}

#[inline]
pub(super) fn taken(at: *mut u8, size: usize) {
    if ON.load(Ordering::Relaxed) {
        note(at as usize, size);
    }
}

#[inline]
pub(super) fn given_back(at: *mut u8) {
    if ON.load(Ordering::Relaxed) && kind(at as usize).load(Ordering::Acquire) != 0 {
        alone(|| {
            let gone = HELD.lock().ok().and_then(|mut h| h.as_mut()?.remove(&(at as usize)));
            if gone.is_some() {
                kind(at as usize).fetch_sub(1, Ordering::AcqRel);
            }
        });
    }
}

#[cold]
fn note(at: usize, size: usize) {
    let picked = LEFT.try_with(|left| match left.get().checked_sub(size) {
        Some(rest) if rest > 0 => {
            left.set(rest);
            false
        }
        _ => {
            left.set(STEP);
            true
        }
    });
    if picked != Ok(true) {
        return;
    }
    alone(|| {
        let noted = Noted { bytes: size.max(STEP), stack: Backtrace::force_capture() };
        if let Ok(mut held) = HELD.lock() {
            if let Some(held) = held.as_mut() {
                kind(at).fetch_add(1, Ordering::AcqRel);
                if held.insert(at, noted).is_some() {
                    kind(at).fetch_sub(1, Ordering::AcqRel);
                }
            }
        }
    });
}

/// Turns the profile on when `SOLVANE_HEAP_SITES` names a file.
pub(super) fn start() {
    let Some(file) = engine::env::text("SOLVANE_HEAP_SITES") else { return };
    let ready = |file: String| {
        *HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some(HashMap::new());
        *REPORTS.lock().unwrap_or_else(|e| e.into_inner()) = Some(Reports { file, ..Reports::default() });
    };
    ready(file);
    ON.store(true, Ordering::Release);
}

/// The frames of `stack` that say whose request it was, innermost first.
fn site(stack: &Backtrace) -> String {
    let text = stack.to_string();
    // Lines are `  12: some::function` and `at file:line`.
    let names = text.lines().filter_map(|l| {
        let (n, name) = l.trim_start().split_once(": ")?;
        n.bytes().all(|b| b.is_ascii_digit()).then(|| name.trim())
    });
    let ours = names.skip_while(|n| {
        ["backtrace", "memory_watch", "__rust", "__rdl", "__rg", "alloc::", "<alloc::", "core::", "<core::", "hashbrown", "std::", "<std::"]
            .iter()
            .any(|own| n.contains(own) && !n.contains("solvane_game::host"))
    });
    ours.take(FRAMES).map(|n| n.rsplit_once("::h").filter(|(_, h)| h.len() == 16).map_or(n, |(n, _)| n)).collect::<Vec<_>>().join("\n    < ")
}

/// The next report becomes the one that later ones are compared with: called
/// once everything is loaded, only what grows after it stands out.
pub fn compare_from_next() {
    if let Ok(Some(r)) = REPORTS.lock().as_deref_mut().map(Option::as_mut) {
        r.first = None;
    }
}

/// The heap by call site, in the next file (nothing while the profile is off).
pub fn write(label: &str) {
    if !ON.load(Ordering::Acquire) {
        return;
    }
    alone(|| {
        let mut now: BTreeMap<String, usize> = BTreeMap::new();
        {
            let Ok(held) = HELD.lock() else { return };
            for n in held.iter().flat_map(|h| h.values()) {
                *now.entry(site(&n.stack)).or_default() += n.bytes;
            }
        }
        let Ok(mut reports) = REPORTS.lock() else { return };
        let Some(r) = reports.as_mut() else { return };
        let first = r.first.get_or_insert_with(|| now.clone());
        let mib = |b: usize| b as f64 / f64::from(1 << 20);
        let mut out = String::new();
        let _ = writeln!(out, "{label}: {:.0} MiB noted of a heap of {:.0} MiB", mib(now.values().sum()), super::heap() as f64 / f64::from(1 << 20));
        let gain = |s: &String, b: usize| b as i64 - first.get(s).copied().unwrap_or(0) as i64;
        let mut by_gain: Vec<_> = now.iter().map(|(s, b)| (gain(s, *b), *b, s)).collect();
        by_gain.sort_by_key(|(g, b, _)| std::cmp::Reverse((*g, *b)));
        out.push_str("\n== gained the most since the first report\n");
        for (g, b, s) in by_gain.iter().filter(|(g, ..)| *g > 0).take(60) {
            let _ = writeln!(out, "{:+9.1} MiB, now {:.1}: {s}", *g as f64 / f64::from(1 << 20), mib(*b));
        }
        by_gain.sort_by_key(|(_, b, _)| std::cmp::Reverse(*b));
        out.push_str("\n== holds the most\n");
        for (g, b, s) in by_gain.iter().take(80) {
            let _ = writeln!(out, "{:9.1} MiB ({:+.1}): {s}", mib(*b), *g as f64 / f64::from(1 << 20));
        }
        let file = format!("{}-{}.txt", r.file, r.written);
        r.written += 1;
        if let Err(e) = std::fs::write(&file, out) {
            eprintln!("solvane: the heap report {file} could not be written: {e}");
        }
    });
}
