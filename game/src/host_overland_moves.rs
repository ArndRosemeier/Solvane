//! The ordinary groups of the open land move on from day to day: the planner
//! says who lives in a cell on which day (`overland_cells/moves.rs`), and here
//! a loaded cell takes over the new day's groups once nobody can see it.
//!
//! Nothing is saved: a world put back plans its cells for its own day. Guests
//! get the host's mobs like any others. The dead keep their time by the id of
//! their group, so one that is still there on the next day has not come back.

use super::*;
use solvane_areas::life::rules::GROUP_GAP_M;

/// From the middle of a cell to its corner (m).
const HALF_CELL_M: f32 = OVERLAND_CELL_M * std::f32::consts::FRAC_1_SQRT_2;

impl OverlandStreamer {
    /// Loaded cells whose groups are those of another day, and that may change now.
    pub(super) fn cells_of_another_day<'a>(&'a self, host: &'a Host, players: &'a [[f32; 3]]) -> impl Iterator<Item = Cell> + 'a {
        let today = host.trade_day();
        self.loaded
            .iter()
            .filter(move |(cell, l)| l.day != today && self.may_move_on(host, **cell, players))
            .map(|(cell, _)| *cell)
    }

    /// Whether nobody is near `cell` and everyone in it sleeps.
    pub(super) fn may_move_on(&self, host: &Host, cell: Cell, players: &[[f32; 3]]) -> bool {
        let far = host.rules().ai.holders.change_m + HALF_CELL_M;
        min_dist_sq(overland_cell_center(cell.0, cell.1), players) > far * far
            && self.loaded[&cell].camps.iter().all(|&c| host.can_evict_sleepy_camp(c))
    }

    /// Those of `cell` who are not among the `new` groups go. Returns the groups that are to come.
    pub(super) fn move_on(&mut self, host: &mut Host, cell: Cell, new: Vec<Prepared>) -> Vec<Prepared> {
        self.deferred.retain(|(of, _)| *of != cell);
        let mut stay = BTreeSet::new();
        self.loaded.get_mut(&cell).expect("a loaded cell").camps.retain(|&c| {
            let id = &host.camps()[c].id;
            if new.iter().any(|n| n.camp.id == *id) {
                stay.insert(id.clone());
                return true;
            }
            host.evict_sleepy_camp(c);
            false
        });
        new.into_iter().filter(|n| !stay.contains(&n.camp.id)).collect()
    }

    /// Whether a group of another cell is too close to `at`: one that has not
    /// moved on yet, because somebody is near it. Those of one day keep apart.
    pub(super) fn crowded(&self, host: &Host, at: [f32; 2]) -> bool {
        let (x, z) = overland_cell(at[0], at[1]);
        (x - 1..=x + 1)
            .flat_map(|x| (z - 1..=z + 1).map(move |z| (x, z)))
            .filter_map(|cell| self.loaded.get(&cell))
            .flat_map(|l| &l.camps)
            .any(|&c| solvane_base::flat::dist(host.camps()[c].at, at) < GROUP_GAP_M)
    }
}
