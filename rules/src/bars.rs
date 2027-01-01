//! Action bars: two bars of ten abilities each, one shown at a time
//! (Arnd, 2026-12-10; ten instead of eight since 2027-01-01). The player arranges them out of a fight; a newly
//! learned ability takes the first free slot by itself, and one the player
//! took off never comes back on its own.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Abilities on one bar. A change moves the save format with it
/// (`save::migrate_character`) and needs its key in `data/ui.json`.
pub const SLOTS: usize = 10;
/// Bars a character has.
pub const BARS: usize = 2;

/// A character's action bars (saved with it).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct ActionBars {
    /// `slots[bar][slot]`: an ability id, or empty.
    #[serde(default)]
    pub slots: [[Option<String>; SLOTS]; BARS],
    /// Abilities already given a place once (or taken off by the player):
    /// [`ActionBars::settle`] puts only the others on by itself.
    #[serde(default)]
    pub known: BTreeSet<String>,
}

impl ActionBars {
    /// The ability at `bar`, `slot`.
    pub fn get(&self, bar: usize, slot: usize) -> Option<&str> {
        self.slots.get(bar)?.get(slot)?.as_deref()
    }

    /// Where `ability` is (bar, slot), if on a bar.
    pub fn find(&self, ability: &str) -> Option<(usize, usize)> {
        (0..BARS).find_map(|b| {
            (0..SLOTS)
                .find(|&s| self.get(b, s) == Some(ability))
                .map(|s| (b, s))
        })
    }

    /// Puts every ability of `learned` (in learning order) that was never
    /// placed into the first free slot, bar I first. One that finds no room
    /// stays off (the player places it). Returns those that did not fit.
    pub fn settle<'a>(&mut self, learned: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        let mut left = vec![];
        for id in learned {
            if self.known.contains(id) {
                continue;
            }
            self.known.insert(id.to_string());
            if self.find(id).is_some() {
                continue;
            }
            match self.first_free() {
                Some((b, s)) => self.slots[b][s] = Some(id.to_string()),
                None => left.push(id.to_string()),
            }
        }
        left
    }

    fn first_free(&self) -> Option<(usize, usize)> {
        (0..BARS).find_map(|b| {
            (0..SLOTS)
                .find(|&s| self.slots[b][s].is_none())
                .map(|s| (b, s))
        })
    }

    /// Puts `ability` at `bar`, `slot`. Where it was before (if anywhere)
    /// gets what was at the new place: dragging onto a full slot swaps.
    pub fn place(&mut self, ability: &str, bar: usize, slot: usize) {
        if bar >= BARS || slot >= SLOTS {
            return;
        }
        let was = self.slots[bar][slot].take();
        if let Some((b, s)) = self.find(ability) {
            self.slots[b][s] = was;
        }
        self.slots[bar][slot] = Some(ability.to_string());
        self.known.insert(ability.to_string());
    }

    /// Swaps two slots (either may be empty).
    pub fn swap(&mut self, a: (usize, usize), b: (usize, usize)) {
        if a.0 >= BARS || b.0 >= BARS || a.1 >= SLOTS || b.1 >= SLOTS || a == b {
            return;
        }
        let x = self.slots[a.0][a.1].take();
        let y = self.slots[b.0][b.1].take();
        self.slots[a.0][a.1] = y;
        self.slots[b.0][b.1] = x;
    }

    /// Empties `bar`, `slot` (the ability stays known, so it is not put back).
    pub fn clear(&mut self, bar: usize, slot: usize) {
        if let Some(s) = self.slots.get_mut(bar).and_then(|b| b.get_mut(slot)) {
            *s = None;
        }
    }

    /// Checks that every ability on a bar is one of `have` and none is on twice.
    pub fn check<'a>(&self, have: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
        let have: BTreeSet<&str> = have.into_iter().collect();
        let mut seen = BTreeSet::new();
        for id in self.slots.iter().flatten().flatten() {
            if !have.contains(id.as_str()) {
                return Err(format!("{id} is not an ability you have"));
            }
            if !seen.insert(id.as_str()) {
                return Err(format!("{id} is on the bars twice"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("a{i}")).collect()
    }

    #[test]
    fn settle_fills_bar_one_then_two_and_keeps_the_rest_off() {
        let all = ids(2 * SLOTS + 2);
        let mut b = ActionBars::default();
        let left = b.settle(all.iter().map(|s| s.as_str()));
        assert_eq!(b.get(0, 0), Some("a0"));
        assert_eq!(b.get(0, 9), Some("a9"));
        assert_eq!(b.get(1, 0), Some("a10"));
        assert_eq!(b.get(1, 9), Some("a19"));
        assert_eq!(left, vec!["a20".to_string(), "a21".to_string()]);
    }

    #[test]
    fn a_new_ability_takes_the_first_free_slot_and_a_removed_one_stays_off() {
        let all = ids(5);
        let mut b = ActionBars::default();
        b.settle(all.iter().map(|s| s.as_str()));
        b.clear(0, 1);
        b.settle(all.iter().map(|s| s.as_str()));
        assert_eq!(b.get(0, 1), None, "taken off by the player");
        b.settle(["a0", "new"]);
        assert_eq!(b.get(0, 1), Some("new"));
    }

    #[test]
    fn placing_on_a_full_slot_swaps() {
        let mut b = ActionBars::default();
        b.settle(["x", "y"]);
        b.place("y", 0, 0);
        assert_eq!(b.get(0, 0), Some("y"));
        assert_eq!(b.get(0, 1), Some("x"));
        b.place("z", 1, 3);
        assert_eq!(b.find("z"), Some((1, 3)));
        assert!(b.check(["x", "y", "z"]).is_ok());
        assert!(b.check(["x", "y"]).is_err());
    }
}
