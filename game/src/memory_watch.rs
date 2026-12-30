//! What the game's memory does, in the log a player sends us.
//!
//! A player's PC that runs out of memory used to leave only Rust's own
//! "memory allocation of N bytes failed" in `last-run.log`: no size of the
//! process, no hint of what it was doing (Arnd, 2026-12-18, two PCs with
//! 32 GB). Three pieces fix that:
//!
//! - [`Guarded`], the program's allocator: [`std::alloc::System`] with a
//!   report when a request is refused. The report needs no memory of its
//!   own: the process's and the system's memory, the last world census and
//!   the last lines of the game log go straight to stderr, then Rust stops
//!   the program as before.
//! - [`watch`], a thread that reads the process's memory every 2 s. It
//!   keeps a note every 30 s (the cheat menu's log) and writes a line to
//!   stderr each time the process grows past another step, so a log shows
//!   the climb before a crash.
//! - [`census`], called by the frame now and then with the world's counts
//!   (entities, textures, video memory), which both of the above print.
//!
//! The allocator also counts what the Rust heap holds ([`heap`]), so a log
//! tells the game's own memory from the GPU driver's, and with
//! `SOLVANE_BIG_ALLOC_MIB=<n>` prints the call stack of every request of
//! n MiB or more. Who holds it all, and who holds more and more: [`sites`].

pub mod sites;

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

/// How the process and the system stand, in bytes (0 where unknown).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// Memory the process has committed (Windows: private bytes; Linux and
    /// macOS: resident, the nearest figure there).
    pub process: u64,
    /// What of it is in RAM now.
    pub working_set: u64,
    /// The most the process has committed so far.
    pub peak: u64,
    /// What of `process` the Rust heap holds ([`heap`]); the rest is the
    /// GPU driver's, thread stacks and the program itself.
    pub heap: u64,
    /// RAM in the machine, and what is free of it.
    pub ram: u64,
    pub ram_free: u64,
    /// The system's commit limit (RAM and page file) and what is left of it.
    pub commit_limit: u64,
    pub commit_free: u64,
}

const MIB: u64 = 1 << 20;

impl Snapshot {
    /// Reads the figures without allocating (safe inside the allocator).
    pub fn now() -> Self {
        Snapshot {
            heap: heap(),
            ..os::snapshot()
        }
    }

    /// One line for a log, e.g. `process 9120 MiB (peak 9300, in RAM
    /// 8800, Rust heap 7000), system RAM 2100 of 32700 MiB free, commit 3000 of 40000 MiB
    /// free`.
    pub fn write(&self, out: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(
            out,
            "process {} MiB (peak {}, in RAM {}, Rust heap {}), system RAM {} of {} MiB free, commit {} of {} MiB free",
            self.process / MIB,
            self.peak / MIB,
            self.working_set / MIB,
            self.heap / MIB,
            self.ram_free / MIB,
            self.ram / MIB,
            self.commit_free / MIB,
            self.commit_limit / MIB,
        )
    }
}

/// A line built on the stack: formatting into it never allocates. Text past
/// its end is cut.
struct Line {
    buf: [u8; 1024],
    len: usize,
}

impl Line {
    fn new() -> Self {
        Self {
            buf: [0; 1024],
            len: 0,
        }
    }

    fn bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

impl std::fmt::Write for Line {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let room = self.buf.len() - self.len;
        let n = s.len().min(room);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n;
        Ok(())
    }
}

/// The world's counts the frame last gave ([`census`]).
static CENSUS: Mutex<String> = Mutex::new(String::new());

/// Gives the latest world counts to the reports (call it every few
/// seconds from the frame; cheap).
pub fn census(world: &engine::prelude::World) {
    let c = world.resource_census();
    let g = &c.gpu;
    let mut s = String::with_capacity(256);
    let _ = write!(
        s,
        "world: {} entities, {} animated, {} lod sets, {} textures, {} bodies; video memory {} of {} MiB (meshes {}, textures {}, characters {}, ground {}, geometry pages {})",
        c.entities,
        c.animated,
        c.lod_sets,
        c.textures,
        c.bodies,
        g.vram_used_mib,
        g.vram_budget_mib,
        g.mesh_mib,
        g.texture_mib,
        g.character_mib,
        g.ground_layer_mib,
        g.geometry_pages,
    );
    if let Ok(mut held) = CENSUS.try_lock() {
        *held = s;
    }
}

/// A count of its own cache lines, so that no other thread's writes slow it.
#[repr(align(128))]
struct Share(AtomicU64);

/// Bytes the program's allocator holds now (the Rust heap; the GPU driver's
/// own memory is not in it), in shares: with one count for everyone, every
/// request of every thread waited for the same cache line, and loading asks
/// for memory on all cores at once. What one thread takes another may give
/// back, so a share alone means nothing (it wraps below zero); their sum does.
static HEAP: [Share; 64] = [const { Share(AtomicU64::new(0)) }; 64];

/// The share this thread counts in. Two threads may have the same one.
#[inline]
fn share() -> &'static AtomicU64 {
    // Where a thread's own variables lie tells the threads apart. (While a
    // thread ends they may be gone: then the first share takes it.)
    let own = TRACING.try_with(|t| std::ptr::from_ref(t) as usize).unwrap_or(0) as u64;
    let mixed = (own >> 6).wrapping_mul(0xD6E8_FEB8_6659_FD93) >> 58;
    &HEAP[mixed as usize].0
}

/// The Rust heap now, in bytes (see [`Guarded`]).
pub fn heap() -> u64 {
    let all = HEAP.iter().map(|s| s.0.load(Ordering::Relaxed));
    // Read one after another while others write: never below nothing.
    (all.fold(0, u64::wrapping_add) as i64).max(0) as u64
}

/// Requests of this many bytes or more print their size and call stack to
/// stderr (`SOLVANE_BIG_ALLOC_MIB`; 0, the default, is off). For hunting
/// what fills the memory.
static BIG: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Set while this thread prints a big request (its own allocations
    /// are not traced).
    static TRACING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[inline]
fn granted(size: usize) {
    share().fetch_add(size as u64, Ordering::Relaxed);
    let big = BIG.load(Ordering::Relaxed);
    if big != 0 && size as u64 >= big {
        trace_big(size);
    }
}

#[cold]
fn trace_big(size: usize) {
    let Ok(false) = TRACING.try_with(|t| t.replace(true)) else {
        return;
    };
    let trace = std::backtrace::Backtrace::force_capture();
    let thread = std::thread::current();
    eprintln!(
        "solvane: big allocation {} MiB on thread {} (heap {} MiB)\n{trace}",
        size >> 20,
        thread.name().unwrap_or("?"),
        heap() >> 20
    );
    let _ = TRACING.try_with(|t| t.set(false));
}

/// The program's allocator: the system's, with a report on stderr when a
/// request is refused (see the module docs), and a count of what it holds
/// ([`heap`]).
pub struct Guarded;

// SAFETY: every call is passed on to `System` unchanged; the report only
// reads and writes to stderr.
unsafe impl GlobalAlloc for Guarded {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract is System's.
        let p = unsafe { System.alloc(layout) };
        if p.is_null() {
            refused(layout.size());
        } else {
            granted(layout.size());
            sites::taken(p, layout.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as above.
        let p = unsafe { System.alloc_zeroed(layout) };
        if p.is_null() {
            refused(layout.size());
        } else {
            granted(layout.size());
            sites::taken(p, layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        sites::given_back(ptr);
        // SAFETY: as above.
        unsafe { System.dealloc(ptr, layout) }
        share().fetch_sub(layout.size() as u64, Ordering::Relaxed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        sites::given_back(ptr);
        // SAFETY: as above.
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if p.is_null() {
            refused(new_size);
        } else {
            share().fetch_sub(layout.size() as u64, Ordering::Relaxed);
            granted(new_size);
            sites::taken(p, new_size);
        }
        p
    }
}

/// How many lines of the game log the report repeats.
const LOG_LINES: usize = 30;

/// The report of a refused request (once; a second refusal while it is
/// written stays quiet). Nothing here allocates.
#[cold]
fn refused(size: usize) {
    static TOLD: AtomicBool = AtomicBool::new(false);
    if TOLD.swap(true, Ordering::SeqCst) {
        return;
    }
    let s = Snapshot::now();
    let mut line = Line::new();
    let _ = write!(
        line,
        "solvane: out of memory: a request for {} KiB was refused after {} s; ",
        size / 1024,
        os::uptime_s()
    );
    let _ = s.write(&mut line);
    let _ = line.write_str("\n");
    os::stderr(line.bytes());
    if let Ok(c) = CENSUS.try_lock() {
        if !c.is_empty() {
            os::stderr(b"solvane: last ");
            os::stderr(c.as_bytes());
            os::stderr(b"\n");
        }
    }
    os::stderr(b"solvane: the game log before it:\n");
    crate::game_log::write_last(LOG_LINES, &mut |t, text| {
        let mut l = Line::new();
        let _ = write!(l, "  [{t:7.1}] ");
        os::stderr(l.bytes());
        os::stderr(text.as_bytes());
        os::stderr(b"\n");
    });
}

/// The process size at which [`watch`] first writes to stderr, and each
/// step after it.
const WARN_FROM: u64 = 6 << 30;
const WARN_STEP: u64 = 2 << 30;

/// The size the next stderr line waits for (see [`watch`]).
static NEXT_WARN: AtomicU64 = AtomicU64::new(WARN_FROM);

/// Starts the thread that watches the process's memory (once).
pub fn watch() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let started = engine::parallel::spawn_background("memory watch", || {
        let mut ticks = 0u32;
        loop {
            let s = Snapshot::now();
            if let Some(line) = step_line(&s) {
                crate::glog!("{line}");
            } else if ticks.is_multiple_of(15) {
                let mut l = String::new();
                let _ = s.write(&mut l);
                crate::gnote!("solvane: memory: {l}");
            }
            if u64::from(ticks) % (sites::EVERY_S / 2) == 0 {
                sites::write(&format!("after {} s", os::uptime_s()));
            }
            ticks = ticks.wrapping_add(1);
            std::thread::sleep(Duration::from_secs(2));
        }
    });
    if let Err(e) = started {
        crate::glog!("solvane: the memory watch did not start: {e}");
    }
}

/// The stderr line for `s` when the process has grown past the next step
/// (and the step moves on), else None.
fn step_line(s: &Snapshot) -> Option<String> {
    let next = NEXT_WARN.load(Ordering::Relaxed);
    if s.process < next {
        return None;
    }
    let passed = (s.process - WARN_FROM) / WARN_STEP;
    NEXT_WARN.store(WARN_FROM + (passed + 1) * WARN_STEP, Ordering::Relaxed);
    let mut l = String::from("solvane: memory grew: ");
    let _ = s.write(&mut l);
    if let Ok(c) = CENSUS.lock() {
        if !c.is_empty() {
            let _ = write!(l, "; {c}");
        }
    }
    Some(l)
}

#[cfg(windows)]
mod os {
    use super::Snapshot;

    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }

    #[repr(C)]
    struct ProcessMemoryCountersEx {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(status: *mut MemoryStatusEx) -> i32;
        fn K32GetProcessMemoryInfo(
            process: isize,
            counters: *mut ProcessMemoryCountersEx,
            cb: u32,
        ) -> i32;
        fn GetCurrentProcess() -> isize;
        fn GetStdHandle(which: u32) -> isize;
        fn WriteFile(
            file: isize,
            buf: *const u8,
            len: u32,
            written: *mut u32,
            overlapped: *mut core::ffi::c_void,
        ) -> i32;
        fn GetTickCount64() -> u64;
    }

    pub fn snapshot() -> Snapshot {
        let mut s = Snapshot::default();
        // SAFETY: plain out-structs sized as the API asks.
        unsafe {
            let mut m: MemoryStatusEx = core::mem::zeroed();
            m.length = core::mem::size_of::<MemoryStatusEx>() as u32;
            if GlobalMemoryStatusEx(&mut m) != 0 {
                s.ram = m.total_phys;
                s.ram_free = m.avail_phys;
                s.commit_limit = m.total_page_file;
                s.commit_free = m.avail_page_file;
            }
            let mut p: ProcessMemoryCountersEx = core::mem::zeroed();
            let cb = core::mem::size_of::<ProcessMemoryCountersEx>() as u32;
            p.cb = cb;
            if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut p, cb) != 0 {
                s.process = p.private_usage as u64;
                s.working_set = p.working_set_size as u64;
                s.peak = p.peak_pagefile_usage as u64;
            }
        }
        s
    }

    pub fn stderr(bytes: &[u8]) {
        const STD_ERROR_HANDLE: u32 = -12i32 as u32;
        // SAFETY: a write of a live slice to the process's own handle.
        unsafe {
            let h = GetStdHandle(STD_ERROR_HANDLE);
            if h == 0 || h == -1 {
                return;
            }
            let mut written = 0u32;
            WriteFile(
                h,
                bytes.as_ptr(),
                bytes.len() as u32,
                &mut written,
                core::ptr::null_mut(),
            );
        }
    }

    /// Seconds since the program started (since the first call, near
    /// enough: [`super::watch`] calls it at start).
    pub fn uptime_s() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static START: AtomicU64 = AtomicU64::new(0);
        // SAFETY: no arguments.
        let now = unsafe { GetTickCount64() };
        let _ = START.compare_exchange(0, now, Ordering::Relaxed, Ordering::Relaxed);
        (now - START.load(Ordering::Relaxed)) / 1000
    }
}

#[cfg(all(not(windows), not(target_os = "macos")))]
mod os {
    use super::Snapshot;

    extern "C" {
        fn open(path: *const core::ffi::c_char, flags: i32, ...) -> i32;
        fn read(fd: i32, buf: *mut core::ffi::c_void, len: usize) -> isize;
        fn close(fd: i32) -> i32;
        fn write(fd: i32, buf: *const core::ffi::c_void, len: usize) -> isize;
    }

    /// Reads a small /proc file into `buf` without allocating.
    fn slurp<'a>(path: &core::ffi::CStr, buf: &'a mut [u8]) -> &'a str {
        // SAFETY: a NUL-terminated path; reads into a live buffer.
        let n = unsafe {
            let fd = open(path.as_ptr(), 0);
            if fd < 0 {
                return "";
            }
            let n = read(fd, buf.as_mut_ptr().cast(), buf.len());
            close(fd);
            n
        };
        core::str::from_utf8(&buf[..n.max(0) as usize]).unwrap_or("")
    }

    /// The number after `key` in a /proc status file, in kB, as bytes.
    fn kb(text: &str, key: &str) -> u64 {
        let Some(at) = text.find(key) else { return 0 };
        let rest = text[at + key.len()..].trim_start_matches([':', ' ', '\t']);
        let digits = rest.split(|c: char| !c.is_ascii_digit()).next().unwrap_or("");
        digits.parse::<u64>().unwrap_or(0) * 1024
    }

    pub fn snapshot() -> Snapshot {
        let mut buf = [0u8; 4096];
        let status = slurp(c"/proc/self/status", &mut buf);
        let mut s = Snapshot {
            process: kb(status, "VmRSS"),
            working_set: kb(status, "VmRSS"),
            peak: kb(status, "VmHWM"),
            ..Snapshot::default()
        };
        let mut buf = [0u8; 4096];
        let info = slurp(c"/proc/meminfo", &mut buf);
        s.ram = kb(info, "MemTotal");
        s.ram_free = kb(info, "MemAvailable");
        s.commit_limit = kb(info, "CommitLimit");
        s.commit_free = s.commit_limit.saturating_sub(kb(info, "Committed_AS"));
        s
    }

    pub fn stderr(bytes: &[u8]) {
        // SAFETY: a write of a live slice to fd 2.
        unsafe {
            write(2, bytes.as_ptr().cast(), bytes.len());
        }
    }

    pub fn uptime_s() -> u64 {
        use std::sync::OnceLock;
        use std::time::Instant;
        static START: OnceLock<Instant> = OnceLock::new();
        // Only `watch` (outside the allocator) makes the first call.
        START.get_or_init(Instant::now).elapsed().as_secs()
    }
}

/// macOS has no /proc: the task's resident size from Mach, the machine's RAM
/// from sysctl and free pages from the VM statistics. It has no commit limit
/// (swap grows as needed), so the commit figures repeat RAM.
#[cfg(target_os = "macos")]
mod os {
    use super::Snapshot;
    use core::mem::{size_of, zeroed};

    #[allow(deprecated)] // libc points to the mach2 crate for these calls.
    pub fn snapshot() -> Snapshot {
        let mut s = Snapshot::default();
        // SAFETY: each call fills a zeroed struct of the size it is told.
        unsafe {
            let mut task: libc::mach_task_basic_info = zeroed();
            let mut count = (size_of::<libc::mach_task_basic_info>() / size_of::<libc::natural_t>())
                as libc::mach_msg_type_number_t;
            if libc::task_info(
                libc::mach_task_self(),
                libc::MACH_TASK_BASIC_INFO,
                (&mut task as *mut libc::mach_task_basic_info).cast(),
                &mut count,
            ) == libc::KERN_SUCCESS
            {
                s.process = task.resident_size;
                s.working_set = task.resident_size;
                s.peak = task.resident_size_max;
            }
            let mut ram: u64 = 0;
            let mut len = size_of::<u64>();
            if libc::sysctlbyname(
                c"hw.memsize".as_ptr(),
                (&mut ram as *mut u64).cast(),
                &mut len,
                core::ptr::null_mut(),
                0,
            ) == 0
            {
                s.ram = ram;
            }
            let mut vm: libc::vm_statistics64 = zeroed();
            let mut count = (size_of::<libc::vm_statistics64>() / size_of::<libc::integer_t>())
                as libc::mach_msg_type_number_t;
            if libc::host_statistics64(
                libc::mach_host_self(),
                libc::HOST_VM_INFO64,
                (&mut vm as *mut libc::vm_statistics64).cast(),
                &mut count,
            ) == libc::KERN_SUCCESS
            {
                let page = libc::sysconf(libc::_SC_PAGESIZE).max(0) as u64;
                let free = u64::from(vm.free_count) + u64::from(vm.inactive_count)
                    + u64::from(vm.purgeable_count);
                s.ram_free = free * page;
            }
        }
        s.commit_limit = s.ram;
        s.commit_free = s.ram_free;
        s
    }

    pub fn stderr(bytes: &[u8]) {
        // SAFETY: a write of a live slice to fd 2.
        unsafe {
            libc::write(2, bytes.as_ptr().cast(), bytes.len());
        }
    }

    pub fn uptime_s() -> u64 {
        use std::sync::OnceLock;
        use std::time::Instant;
        static START: OnceLock<Instant> = OnceLock::new();
        // Only `watch` (outside the allocator) makes the first call.
        START.get_or_init(Instant::now).elapsed().as_secs()
    }
}

/// Starts the clock [`refused`] reports from and the [`watch`] (call once,
/// first thing in `main`).
pub fn start() {
    start_clock();
    watch();
}

/// [`census`] every 5 s of frame time (`now`, `dt` as the frame gives them).
pub fn census_now_and_then(world: &engine::prelude::World, now: f32, dt: f32) {
    if (now / 5.0).floor() != ((now - dt) / 5.0).floor() || now <= dt {
        census(world);
    }
}

fn start_clock() {
    let _ = os::uptime_s();
    let mib: u64 = engine::env::number("SOLVANE_BIG_ALLOC_MIB").unwrap_or(0);
    BIG.store(mib << 20, Ordering::Relaxed);
    sites::start();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_reads_this_process_and_the_machine() {
        let s = Snapshot::now();
        assert!(s.process > 0 && s.ram > s.ram_free && s.ram > 0, "{s:?}");
        let mut l = String::new();
        s.write(&mut l).unwrap();
        assert!(l.starts_with("process ") && l.contains("commit"), "{l}");
    }

    #[test]
    fn what_one_thread_takes_another_gives_back() {
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| granted(1000)); // seam-ok: a test's own threads
            }
        });
        assert_eq!(heap(), 8000);
        share().fetch_sub(8000, Ordering::Relaxed);
        assert_eq!(heap(), 0);
    }

    #[test]
    fn a_line_on_the_stack_cuts_what_does_not_fit() {
        let mut l = Line::new();
        for _ in 0..200 {
            let _ = l.write_str("0123456789");
        }
        assert_eq!(l.bytes().len(), 1024);
    }

    #[test]
    fn stderr_tells_each_step_once() {
        let small = Snapshot {
            process: WARN_FROM - 1,
            ..Snapshot::default()
        };
        assert!(step_line(&small).is_none());
        let big = Snapshot {
            process: WARN_FROM + WARN_STEP + 5,
            ..Snapshot::default()
        };
        assert!(step_line(&big).unwrap().starts_with("solvane: memory grew: process"));
        assert!(step_line(&big).is_none(), "the same step is told once");
        assert_eq!(NEXT_WARN.load(Ordering::Relaxed), WARN_FROM + 2 * WARN_STEP);
    }
}
