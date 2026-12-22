//! Loops of the world's planning shared out over the cores.
//!
//! The answers come back in the order of the questions, so a plan is the
//! same whatever the machine: ask only what does not depend on another
//! answer. For planning behind the loading screen (or on a worker), never
//! on the main thread while the game plays (see AGENTS.md, "The main
//! thread stays clear of heavy work").

use rayon::prelude::*;

/// `ask` for every item, in order.
pub(crate) fn map<T: Sync, R: Send>(items: &[T], ask: impl Fn(&T) -> R + Sync + Send) -> Vec<R> {
    items.par_iter().map(ask).collect()
}

/// `ask` for 0 up to `n`, in order.
pub(crate) fn each<R: Send>(n: usize, ask: impl Fn(usize) -> R + Sync + Send) -> Vec<R> {
    (0..n).into_par_iter().map(ask).collect()
}
