//! Sparse, world-aligned floor memory. A tile holds 8 by 8 half-metre cells.
use serde::{Deserialize, Serialize};
use solvane_base::flat;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DungeonChart {
    // Mutate only via DungeonChart::survey. Sorted so saves need no string keys.
    tiles: Vec<([i32; 3], u64)>,
}

impl DungeonChart {
    pub const STEP: f32 = 0.5;

    fn cell(v: f32) -> i32 {
        (v / Self::STEP).floor() as i32
    }

    fn tile(&self, x: i32, y: i32, z: i32) -> ([i32; 3], u64, Result<usize, usize>) {
        let key = [x.div_euclid(8), y, z.div_euclid(8)];
        let bit = 1 << (x.rem_euclid(8) + z.rem_euclid(8) * 8);
        (key, bit, self.tiles.binary_search_by_key(&key, |t| t.0))
    }

    /// Allow a step up or down a slope without uncovering a different storey.
    pub fn seen(&self, [x, y, z]: [f32; 3]) -> bool {
        let (x, y, z) = (Self::cell(x), y.round() as i32, Self::cell(z));
        [0, -1, 1].into_iter().any(|dy| {
            let (_, bit, index) = self.tile(x, y + dy, z);
            index.is_ok_and(|i| self.tiles[i].1 & bit != 0)
        })
    }

    /// Only visible cells enter the chart. The caller tests the live dungeon geometry.
    pub fn survey(&mut self, feet: [f32; 3], mut visible: impl FnMut([f32; 2]) -> bool) {
        const REACH: f32 = 10.;
        let [x, y, z] = feet;
        for i in Self::cell(x - REACH)..=Self::cell(x + REACH) {
            for j in Self::cell(z - REACH)..=Self::cell(z + REACH) {
                let (key, bit, index) = self.tile(i, y.round() as i32, j);
                if index.is_ok_and(|k| self.tiles[k].1 & bit != 0) {
                    continue;
                }
                let p = [i, j].map(|v| (v as f32 + 0.5) * Self::STEP);
                if flat::dist(p, feet) <= REACH && visible(p) {
                    match index {
                        Ok(k) => self.tiles[k].1 |= bit,
                        Err(k) => self.tiles.insert(k, (key, bit)),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::chart::Chart;
    use std::sync::Arc;

    #[test]
    fn dungeon_memory_is_personal_and_survives_a_save() {
        let new = |map| Chart::new(map, [-20., -20., 20., 20.], 2.);
        let mut a = new("home");
        let p = [-0.25, -10., -4.25];
        let mut floor = a.dungeon("mine");
        Arc::make_mut(&mut floor).survey(p, |[x, _]| x < 0.);
        a.remember_dungeon("mine", floor);
        let mut b = new("home");
        b.absorb(&a);
        assert!(!b.dungeon("mine").seen(p));
        let saved = serde_json::from_str(&serde_json::to_string(&a.to_save()).unwrap()).unwrap();
        b.merge_saved(&saved);
        let chart = b.dungeon("mine");
        assert!(chart.seen(p) && chart.seen([-0.25, -9., -4.25]));
        assert!(!chart.seen([0.25, -10., -4.25]));
        assert!(!chart.seen([-0.25, -6., -4.25]));
        assert!(!chart.seen([-11., -10., -4.25]));
        assert!(!b.dungeon("crypt").seen(p));
        let mut other = new("elsewhere");
        other.merge_saved(&saved);
        assert!(!other.dungeon("mine").seen(p));
        let old = serde_json::to_string(&other.to_save()).unwrap();
        assert!(!old.contains("dungeons"));
        assert!(!serde_json::from_str::<Chart>(&old).unwrap().dungeon("mine").seen(p));
    }
}
