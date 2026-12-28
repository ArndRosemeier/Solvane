//! The main thread's stack must hold the whole way from the program's start
//! into the world. Windows gives a program 1 MB of it unless its linker is
//! told otherwise, and on 2026-12-28 that way (Engine's window, the front
//! end's frame, the play that is put together in it) had grown past that:
//! the game ended with "thread 'main' has overflowed its stack" on Continue.
//! `game/build.rs` asks for 16 MB. A build that lost it (another linker,
//! other flags) says so here at once, not at some later step of play.

/// What Linux and macOS give a program's main thread.
const LEAST: usize = 8 << 20;

/// Call it on the main thread, first of all.
pub fn check() -> Result<(), String> {
    match size() {
        Some(bytes) if bytes < LEAST => Err(format!(
            "the main thread has a stack of {} KB and needs at least {} KB: this build lost the /STACK of game/build.rs",
            bytes >> 10,
            LEAST >> 10,
        )),
        _ => Ok(()),
    }
}

/// How much stack this thread may use, where the program itself decides it.
#[cfg(windows)]
fn size() -> Option<usize> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThreadStackLimits(low: *mut usize, high: *mut usize);
    }
    let (mut low, mut high) = (0usize, 0usize);
    // SAFETY: two live out-values, written before the call returns.
    unsafe { GetCurrentThreadStackLimits(&mut low, &mut high) };
    Some(high - low)
}

/// Elsewhere the system decides, and gives [`LEAST`] or more.
#[cfg(not(windows))]
fn size() -> Option<usize> {
    None
}
