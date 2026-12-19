//! Who holds the Rust heap: live bytes by call site (measurement only).
//!
//! `SOLVANE_HEAP_PROFILE=<folder>` switches it on. Every block of
//! [`EXACT_FROM`] bytes or more is followed from its request to its release;
//! of the smaller ones one in [`SAMPLE`] (chosen by address, so the release
//! finds the same answer) stands for the others. Every 15 s the live blocks
//! are added up by call stack and written to `<folder>/heap-<seconds>.txt`.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Mutex;

const EXACT_FROM: usize = 32 * 1024;
const SAMPLE: u64 = 64;
const SHARDS: usize = 256;
const DEPTH: usize = 48;

static ON: AtomicBool = AtomicBool::new(false);
/// Live bytes by size class (power of two), every block counted.
static CLASSES: [AtomicI64; 48] = [const { AtomicI64::new(0) }; 48];
type Live = HashMap<usize, (usize, u64)>;
static LIVE: [Mutex<Option<Live>>; SHARDS] = [const { Mutex::new(None) }; SHARDS];
static STACKS: [Mutex<Option<HashMap<u64, Vec<usize>>>>; SHARDS] =
    [const { Mutex::new(None) }; SHARDS];

thread_local! {
    /// Set while this thread is inside the profiler: its own blocks are not followed.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

fn hash(p: usize) -> u64 {
    (p as u64 >> 4).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20
}

fn followed(p: usize, size: usize) -> bool {
    size >= EXACT_FROM || hash(p).is_multiple_of(SAMPLE)
}

fn class(size: usize) -> &'static AtomicI64 {
    &CLASSES[(usize::BITS - size.leading_zeros()).min(47) as usize]
}

/// A block was granted.
#[inline]
pub fn granted(p: *mut u8, size: usize) {
    if ON.load(Ordering::Relaxed) {
        take(p as usize, size);
    }
}

/// A block is about to be released (call before the release: its address
/// may be another thread's the moment after).
#[inline]
pub fn releasing(p: *mut u8, size: usize) {
    if ON.load(Ordering::Relaxed) {
        drop_block(p as usize, size);
    }
}

fn take(p: usize, size: usize) {
    let Ok(false) = INSIDE.try_with(|i| i.replace(true)) else {
        return;
    };
    class(size).fetch_add(size as i64, Ordering::Relaxed);
    if followed(p, size) {
        let mut frames = [0usize; DEPTH];
        let mut id = 0u32;
        // SAFETY: the buffer holds DEPTH pointers.
        let n = unsafe {
            RtlCaptureStackBackTrace(2, DEPTH as u32, frames.as_mut_ptr().cast(), &mut id)
        } as usize;
        let key = frames[..n]
            .iter()
            .fold(0xcbf2_9ce4_8422_2325u64, |h, f| {
                (h ^ *f as u64).wrapping_mul(0x100_0000_01b3)
            });
        if let Ok(mut s) = STACKS[(key >> 32) as usize % SHARDS].lock() {
            s.get_or_insert_with(HashMap::new)
                .entry(key)
                .or_insert_with(|| frames[..n].to_vec());
        }
        if let Ok(mut l) = LIVE[hash(p) as usize / SAMPLE as usize % SHARDS].lock() {
            l.get_or_insert_with(HashMap::new).insert(p, (size, key));
        }
    }
    let _ = INSIDE.try_with(|i| i.set(false));
}

fn drop_block(p: usize, size: usize) {
    let Ok(false) = INSIDE.try_with(|i| i.replace(true)) else {
        return;
    };
    class(size).fetch_sub(size as i64, Ordering::Relaxed);
    if followed(p, size) {
        if let Ok(mut l) = LIVE[hash(p) as usize / SAMPLE as usize % SHARDS].lock() {
            if let Some(l) = l.as_mut() {
                l.remove(&p);
            }
        }
    }
    let _ = INSIDE.try_with(|i| i.set(false));
}

#[link(name = "kernel32")]
extern "system" {
    fn RtlCaptureStackBackTrace(
        skip: u32,
        count: u32,
        frames: *mut *mut core::ffi::c_void,
        hash: *mut u32,
    ) -> u16;
    fn GetCurrentProcess() -> isize;
}

#[repr(C)]
struct SymbolInfo {
    size_of_struct: u32,
    type_index: u32,
    reserved: [u64; 2],
    index: u32,
    size: u32,
    mod_base: u64,
    flags: u32,
    value: u64,
    address: u64,
    register: u32,
    scope: u32,
    tag: u32,
    name_len: u32,
    max_name_len: u32,
    name: [u8; 2000],
}

#[link(name = "dbghelp")]
extern "system" {
    fn SymSetOptions(options: u32) -> u32;
    fn SymInitialize(process: isize, path: *const u8, invade: i32) -> i32;
    fn SymFromAddr(process: isize, addr: u64, shift: *mut u64, symbol: *mut SymbolInfo) -> i32;
}

fn name(addr: usize) -> String {
    // SAFETY: a zeroed plain struct sized as the API asks; one thread only.
    unsafe {
        let mut s: Box<SymbolInfo> = Box::new(core::mem::zeroed());
        s.size_of_struct = 88;
        s.max_name_len = 2000;
        let mut shift = 0u64;
        if SymFromAddr(GetCurrentProcess(), addr as u64 - 1, &mut shift, &mut *s) == 0 {
            return format!("?{addr:x}");
        }
        let n = (s.name_len as usize).min(1999);
        String::from_utf8_lossy(&s.name[..n]).into_owned()
    }
}

/// Starts the profiler when `SOLVANE_HEAP_PROFILE` names a folder.
pub fn start() {
    let Some(dir) = engine::env::path("SOLVANE_HEAP_PROFILE") else {
        return;
    };
    ON.store(true, Ordering::SeqCst);
    let spawned = std::thread::Builder::new()
        .name("heap profile".into())
        .spawn(move || {
            INSIDE.with(|i| i.set(true));
            // SAFETY: called once, on the one thread that uses dbghelp.
            unsafe {
                SymSetOptions(0x2 | 0x4);
                SymInitialize(GetCurrentProcess(), core::ptr::null(), 1);
            }
            let began = std::time::Instant::now();
            let mut names: HashMap<usize, String> = HashMap::new();
            for round in 1u64.. {
                let due = std::time::Duration::from_secs(round * 15);
                std::thread::sleep(due.saturating_sub(began.elapsed()));
                let text = report(&mut names);
                let file = dir.join(format!("heap-{:03}.txt", round * 15));
                if let Err(e) = std::fs::write(&file, text) {
                    eprintln!("heap profile {}: {e}", file.display());
                }
            }
        });
    if let Err(e) = spawned {
        eprintln!("heap profile: {e}");
    }
}

/// One line per call stack: bytes, blocks, frames from the inside out.
fn report(names: &mut HashMap<usize, String>) -> String {
    let mut by: HashMap<u64, (u64, u64)> = HashMap::new();
    for shard in &LIVE {
        let Ok(l) = shard.lock() else { continue };
        for (size, key) in l.iter().flat_map(|l| l.values()) {
            let w = if *size >= EXACT_FROM { 1 } else { SAMPLE };
            let e = by.entry(*key).or_default();
            e.0 += *size as u64 * w;
            e.1 += w;
        }
    }
    let mut out = String::new();
    let _ = writeln!(out, "heap {} MiB", crate::memory_watch::heap() >> 20);
    for (i, c) in CLASSES.iter().enumerate() {
        let mib = c.load(Ordering::Relaxed) >> 20;
        if mib > 0 {
            let _ = writeln!(out, "class <{} KiB: {mib} MiB", (1u64 << i) as f64 / 1024.0);
        }
    }
    let mut rows: Vec<_> = by.into_iter().collect();
    rows.sort_by_key(|(_, (b, _))| std::cmp::Reverse(*b));
    let mut seen = HashSet::new();
    for (key, (bytes, blocks)) in rows {
        if bytes < 256 * 1024 || !seen.insert(key) {
            continue;
        }
        let frames = STACKS[(key >> 32) as usize % SHARDS]
            .lock()
            .ok()
            .and_then(|s| s.as_ref().and_then(|s| s.get(&key).cloned()))
            .unwrap_or_default();
        let _ = write!(out, "{bytes}\t{blocks}");
        for f in frames {
            let n = names.entry(f).or_insert_with(|| name(f));
            let _ = write!(out, "\t{n}");
        }
        out.push('\n');
    }
    out
}
