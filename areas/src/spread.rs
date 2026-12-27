//! Loops of the world's planning shared out over the cores.
//!
//! The answers come back in the order of the questions, so a plan is the
//! same whatever the machine: ask only what does not depend on another
//! answer. For planning behind the loading screen (or on a worker), never
//! on the main thread while the game plays (see AGENTS.md, "The main
//! thread stays clear of heavy work").

use rayon::prelude::*;
use std::sync::OnceLock;

/// Runs a loop on the threads that fit whoever asks.
type Share = fn(&mut (dyn FnMut() + Send));

static SHARE: OnceLock<Share> = OnceLock::new();

/// Where the loops run: the game keeps those of its loading threads off the
/// threads its frames wait for (Engine's `parallel::shared_out`). Without it
/// (tools, the tests of the rules) they run on rayon's own.
pub fn share_out_by(share: Share) {
    let _ = SHARE.set(share);
}

fn shared<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    let Some(share) = SHARE.get() else { return work() };
    let (mut work, mut made) = (Some(work), None);
    share(&mut || made = work.take().map(|w| w()));
    made.expect("the loop ran")
}

/// `ask` for every item, in order.
pub(crate) fn map<T: Sync, R: Send>(items: &[T], ask: impl Fn(&T) -> R + Sync + Send) -> Vec<R> {
    shared(|| items.par_iter().map(ask).collect())
}

/// `ask` for 0 up to `n`, in order.
pub(crate) fn each<R: Send>(n: usize, ask: impl Fn(usize) -> R + Sync + Send) -> Vec<R> {
    shared(|| (0..n).into_par_iter().map(ask).collect())
}
