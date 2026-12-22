//! What happened in this world: the events not yet taken by the game, the
//! last ones for the HUD's lines, and those kept for guests.
//!
//! The lists are private here, so nothing can write to one and miss the
//! others: an event goes in by [`Journal::push`] and nowhere else.

use super::Stamped;

/// How many of the last events stay readable after they were taken.
const RECENT: usize = 256;

#[derive(Default)]
pub(super) struct Journal {
    /// Not taken yet, oldest first.
    fresh: Vec<Stamped>,
    /// The last [`RECENT`], taken or not, oldest first.
    recent: Vec<Stamped>,
    /// Kept for the guests' next tick, while this host has any.
    guests: Option<Vec<Stamped>>,
}

impl Journal {
    pub(super) fn push(&mut self, s: Stamped) {
        self.recent.push(s.clone());
        if self.recent.len() > RECENT {
            self.recent.remove(0);
        }
        if let Some(n) = &mut self.guests {
            n.push(s.clone());
        }
        self.fresh.push(s);
    }

    /// The events not taken yet.
    pub(super) fn fresh(&self) -> &[Stamped] {
        &self.fresh
    }

    pub(super) fn recent(&self) -> &[Stamped] {
        &self.recent
    }

    pub(super) fn take(&mut self) -> Vec<Stamped> {
        std::mem::take(&mut self.fresh)
    }

    /// Keeps events for guests (`true`), or lets go of what was kept.
    pub(super) fn keep_for_guests(&mut self, on: bool) {
        match on {
            true => drop(self.guests.get_or_insert_with(Vec::new)),
            false => self.guests = None,
        }
    }

    pub(super) fn take_for_guests(&mut self) -> Vec<Stamped> {
        self.guests.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// Puts the journal's news aside while a guest's copy changes itself to
    /// match the host (the host's own events tell what happened); give the
    /// result back to [`Journal::unhush`].
    pub(super) fn hush(&mut self) -> Hushed {
        Hushed(std::mem::take(self))
    }

    /// Forgets everything since the [`Journal::hush`] that gave `before`.
    pub(super) fn unhush(&mut self, before: Hushed) {
        *self = before.0;
    }

    /// Goes on from an older copy of the same world: what it had not handed
    /// over yet comes after this one's, and its last lines stay readable.
    pub(super) fn carry_on(&mut self, old: &Journal) {
        self.fresh.extend(old.fresh.iter().cloned());
        self.recent.clone_from(&old.recent);
    }

    /// Nothing has happened yet.
    pub(super) fn clear(&mut self) {
        self.fresh.clear();
        self.recent.clear();
    }
}

/// A journal put aside ([`Journal::hush`]).
#[must_use = "give it back to Journal::unhush, or its events are lost"]
pub(super) struct Hushed(Journal);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Event;

    fn gone(unit: usize) -> Stamped {
        Stamped {
            tick: 0,
            event: Event::MobGone { unit },
        }
    }

    fn units(list: &[Stamped]) -> Vec<usize> {
        list.iter()
            .map(|s| match s.event {
                Event::MobGone { unit } => unit,
                _ => unreachable!(),
            })
            .collect()
    }

    /// The last lines are full after a few minutes of play. What a guest's
    /// copy does on its own then must still leave no line, and take none.
    #[test]
    fn a_hushed_change_leaves_no_line_even_when_the_last_lines_are_full() {
        let mut j = Journal::default();
        for u in 0..RECENT + 10 {
            j.push(gone(u));
        }
        let before = units(j.recent());
        assert_eq!(before.len(), RECENT);
        let aside = j.hush();
        j.push(gone(9999));
        j.unhush(aside);
        assert_eq!(units(j.recent()), before);
        assert_eq!(j.fresh().len(), RECENT + 10);
    }

    #[test]
    fn one_event_reaches_the_game_the_last_lines_and_the_guests() {
        let mut j = Journal::default();
        j.keep_for_guests(true);
        j.push(gone(3));
        assert_eq!(units(j.recent()), [3]);
        assert_eq!(units(&j.take_for_guests()), [3]);
        assert_eq!(units(&j.take()), [3]);
        assert!(j.fresh().is_empty());
        j.keep_for_guests(false);
        j.push(gone(4));
        assert!(j.take_for_guests().is_empty());
    }
}
