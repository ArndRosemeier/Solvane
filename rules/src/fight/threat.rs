//! The threat a unit holds against others.

use super::UnitId;

/// Threat by unit, those with none left out: a world has thousands of units
/// and each holds threat against a handful (a number for every pair took
/// 67 MB in Veridia). Mutate only via `set`, `add` and `clear`.
#[derive(Clone, Debug, Default)]
pub(super) struct Threat(
    /// By unit, ascending; never 0.
    Vec<(UnitId, f32)>,
);

impl Threat {
    pub fn on(&self, other: UnitId) -> f32 {
        self.find(other).map_or(0.0, |i| self.0[i].1)
    }

    pub fn set(&mut self, other: UnitId, threat: f32) {
        match (self.find(other), threat == 0.0) {
            (Ok(i), true) => drop(self.0.remove(i)),
            (Ok(i), false) => self.0[i].1 = threat,
            (Err(_), true) => {}
            (Err(i), false) => self.0.insert(i, (other, threat)),
        }
    }

    pub fn add(&mut self, other: UnitId, more: f32) {
        self.set(other, self.on(other) + more);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Everyone it holds threat against, by unit number.
    pub fn iter(&self) -> impl Iterator<Item = (UnitId, f32)> + '_ {
        self.0.iter().copied()
    }

    /// The most it holds against anyone.
    pub fn top(&self) -> f32 {
        self.iter().map(|(_, t)| t).fold(0.0, f32::max)
    }

    fn find(&self, other: UnitId) -> Result<usize, usize> {
        self.0.binary_search_by_key(&other, |(u, _)| *u)
    }
}

#[test]
fn threat_keeps_only_those_it_is_held_against() {
    let mut t = Threat::default();
    assert_eq!((t.on(4000), t.top()), (0.0, 0.0));
    t.add(4000, 2.0);
    t.add(7, 1.0);
    t.add(4000, 3.0);
    assert_eq!(t.iter().collect::<Vec<_>>(), [(7, 1.0), (4000, 5.0)]);
    assert_eq!((t.on(7), t.on(8), t.top()), (1.0, 0.0, 5.0));
    t.set(7, 0.0);
    t.set(9, 0.0);
    assert_eq!(t.0.len(), 1, "none is not kept");
    t.clear();
    assert_eq!(t.on(4000), 0.0);
}
