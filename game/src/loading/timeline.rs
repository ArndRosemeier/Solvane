//! When each part of the loading ran: the phases of the passage and the work
//! on other threads. Written to `loading.log` beside `hitch.log` once the
//! player has control, so a slow loading names what it waited for.

use super::Phase;
use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::Mutex;
use std::time::Instant;

/// The file it is written to, in the folder the game runs from.
pub const FILE: &str = "loading.log";

struct Entry {
    name: Cow<'static, str>,
    from: Instant,
    to: Option<Instant>,
}

/// One loading: from the start of its work to the player's control.
#[derive(Default)]
struct Timeline {
    /// When the player asked to enter.
    entered: Option<Instant>,
    phases: Vec<(Phase, Instant)>,
    work: Vec<Entry>,
}

static NOW: Mutex<Timeline> = Mutex::new(Timeline { entered: None, phases: Vec::new(), work: Vec::new() });

fn with<R>(f: impl FnOnce(&mut Timeline) -> R) -> R {
    f(&mut NOW.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Work that is timed until this is dropped, on whichever thread.
pub struct Span(usize);

/// Times `name` until the answer is dropped.
#[must_use]
pub fn span(name: impl Into<Cow<'static, str>>) -> Span {
    let name = name.into();
    with(|t| {
        t.work.push(Entry { name, from: Instant::now(), to: None });
        Span(t.work.len() - 1)
    })
}

impl Span {
    /// This one ends here, and `name` begins.
    pub fn next(&mut self, name: impl Into<Cow<'static, str>>) {
        *self = span(name);
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        with(|t| {
            if let Some(e) = t.work.get_mut(self.0) {
                e.to = Some(Instant::now());
            }
        });
    }
}

/// The player asked to enter: the wait begins.
pub fn enter() {
    with(|t| t.entered = Some(Instant::now()));
}

pub(super) fn reached(phase: Phase) {
    with(|t| {
        if t.phases.last().is_none_or(|(p, _)| *p != phase) {
            t.phases.push((phase, Instant::now()));
        }
    });
}

/// The player has control: the wait in seconds, and the whole loading as
/// text (seconds from the click; work begun before it has a minus).
pub fn finish() -> (f32, String) {
    with(|t| t.told(Instant::now()))
}

impl Timeline {
    fn told(&mut self, now: Instant) -> (f32, String) {
        let zero = (self.entered.take())
            .or(self.work.iter().map(|e| e.from).min())
            .unwrap_or(now);
        let at = |i: Instant| {
            if i >= zero {
                (i - zero).as_secs_f32()
            } else {
                -(zero - i).as_secs_f32()
            }
        };
        let mut out = String::new();
        let _ = writeln!(out, "waited {:.1} s", at(now));
        let phases = std::mem::take(&mut self.phases);
        for (i, (p, from)) in phases.iter().enumerate() {
            let to = phases.get(i + 1).map_or(now, |(_, t)| *t);
            let _ = writeln!(out, "phase {:<28} {:>7.2} to {:>7.2}  {:>6.2} s", p.words().0, at(*from), at(to), (to - *from).as_secs_f32());
        }
        // (Work that still runs keeps its place, so that its end finds it.)
        for e in &self.work {
            let to = e.to.unwrap_or(now);
            let going = if e.to.is_none() { "  still going" } else { "" };
            let _ = writeln!(out, "work  {:<28} {:>7.2} to {:>7.2}  {:>6.2} s{going}", e.name, at(e.from), at(to), (to - e.from).as_secs_f32());
        }
        if self.work.iter().all(|e| e.to.is_some()) {
            self.work.clear();
        }
        (at(now), out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_loading_is_told_from_the_click() {
        let zero = Instant::now() + Duration::from_secs(10);
        let s = Duration::from_secs;
        let mut t = Timeline {
            entered: Some(zero),
            phases: vec![(Phase::World, zero), (Phase::Towns, zero + s(2))],
            work: vec![Entry { name: "continent".into(), from: zero - s(3), to: Some(zero + s(1)) }],
        };
        let (waited, told) = t.told(zero + s(5));
        assert_eq!(waited, 5.0);
        let lines: Vec<&str> = told.lines().collect();
        assert_eq!(lines[0], "waited 5.0 s");
        assert!(lines[2].starts_with("phase Raising the towns") && lines[2].ends_with("3.00 s"), "{told}");
        assert!(lines[3].contains("-3.00 to    1.00"), "{told}");
        assert!(t.work.is_empty() && t.phases.is_empty());
    }
}
