//! The ordinary groups of the open land move on: every few days those of a
//! cell go, and others, or the same kind elsewhere, are there instead.
//!
//! Nothing is kept for it. Each cell counts its own turns from the world's
//! day, so a share of the land changes every day and every host finds the same
//! groups on the same day. The rules that place them are the same on every
//! turn, so how many there are and of what level stays as it was.

use super::*;

/// The world's day, as the planner needs it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Today {
    day: u64,
    /// How many days a group stays; 0: for ever.
    stays: u64,
}

impl Today {
    /// How often the groups of `cell` have moved on by today. Nobody has on day 0.
    pub fn turn(self, seed: u64, (x, z): Cell) -> u64 {
        if self.stays == 0 {
            return 0;
        }
        let ahead = hash3(seed ^ 0x3073, x as i64, z as i64) % self.stays;
        (self.day + ahead) / self.stays
    }
}

/// The seed of a cell's groups on their `turn`; the first is the cell's own.
pub(super) fn seed_of(seed: u64, turn: u64) -> u64 {
    if turn == 0 { seed } else { hash3(seed, turn as i64, 0x3073) }
}

impl CellPlanner {
    /// Plan for world day `day`, with groups that stay for `stays` days.
    pub fn set_day(&mut self, day: u64, stays: u64) {
        let today = Today { day, stays };
        if today == self.today {
            return;
        }
        let (seed, before) = (self.guide.seed, self.today);
        self.today = today;
        self.claims.retain(|&cell, _| today.turn(seed, cell) == before.turn(seed, cell));
        self.order.retain(|cell| self.claims.contains_key(cell));
        self.high.clear();
        self.high_order.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_third_of_the_cells_moves_on_each_day_and_none_twice() {
        let cells: Vec<Cell> = (0..40).flat_map(|x| (-20..20).map(move |z| (x, z))).collect();
        let on = |day| Today { day, stays: 3 };
        assert!(cells.iter().all(|&c| on(0).turn(7, c) == 0));
        for day in 0..6 {
            let moved = cells.iter().filter(|&&c| on(day).turn(7, c) != on(day + 1).turn(7, c)).count();
            assert!((0.28..0.39).contains(&(moved as f32 / cells.len() as f32)), "day {day}: {moved}");
            assert!(cells.iter().all(|&c| on(day + 3).turn(7, c) == on(day).turn(7, c) + 1));
        }
        assert_eq!(seed_of(5, 0), 5);
        assert_ne!(seed_of(5, 1), seed_of(5, 2));
    }
}
