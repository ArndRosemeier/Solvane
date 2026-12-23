//! The ground's paint where a dungeon cut the land away. Engine lays a paint
//! set's loose stones at the land's own height, so over a cut they would hang
//! in the air: there the sets that carry stones give way to the bare rock.

use super::*;

/// The cave rock without loose stones, by place in the palette.
#[derive(Default)]
pub(super) struct CutRock {
    /// The sets that carry loose stones.
    stony: Vec<usize>,
    /// The dungeons' own walls (bounds, set). The last one that holds a point wins.
    walls: Vec<([f32; 3], [f32; 3], usize)>,
    /// Every other cave's.
    natural: Option<usize>,
}

impl CutRock {
    pub fn from_palette(pal: &Palette) -> Self {
        let bare = |i: &usize| pal.sets[*i].stones.is_none();
        let walls = pal.linings.iter().filter(|l| bare(&l.walls));
        Self {
            stony: (0..pal.sets.len()).filter(|i| !bare(i)).collect(),
            walls: walls.map(|l| (l.min, l.max, l.walls)).collect(),
            natural: pal.under_land.into_iter().flatten().find(bare),
        }
    }

    /// Whether anything on this ground carries loose stones.
    pub fn strewn(&self, w: &[f32]) -> bool {
        self.stony.iter().any(|&i| w[i] > 0.0)
    }

    /// Trades the sets with stones for the rock at `p`.
    pub fn lay(&self, w: &mut [f32], p: [f32; 3]) {
        let holds = |(min, max, _): &&([f32; 3], [f32; 3], usize)| (0..3).all(|a| (min[a]..=max[a]).contains(&p[a]));
        let Some(rock) = self.walls.iter().rev().find(holds).map(|l| l.2).or(self.natural) else {
            return;
        };
        for &i in &self.stony {
            w[rock] += std::mem::take(&mut w[i]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_loose_stone_is_painted_over_a_cut() {
        let cut = CutRock {
            stony: vec![1],
            walls: vec![([0.; 3], [10.; 3], 2), ([0.; 3], [5.; 3], 3)],
            natural: Some(4),
        };
        for (at, rock) in [([1.; 3], 3), ([8.; 3], 2), ([20.; 3], 4)] {
            let mut w = [0.25, 0.75, 0., 0., 0.];
            assert!(cut.strewn(&w));
            cut.lay(&mut w, at);
            assert!(!cut.strewn(&w));
            assert_eq!((w[0], w[rock]), (0.25, 0.75));
        }
    }
}
