//! The ground's paint where a dungeon cut the land away. Engine lays a paint
//! set's loose stones at the land's own height, so over a cut they would hang
//! in the air: there the sets that carry stones give way to the bare rock.

use super::*;
use engine::ground_paint::MAX_GROUND_LAYERS;
use solvane_areas::recipes::DungeonLining;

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
        // The land is painted with the palette's first sets only. A dungeon's
        // stone past them lines its own rooms, and the caves' rock lies round
        // its mouth.
        let paints = |i: &usize| *i < MAX_GROUND_LAYERS;
        let natural = pal.under_land.into_iter().flatten().find(|i| bare(i) && paints(i));
        let walls = pal.linings.iter().filter(|l| bare(&l.walls));
        let painted = |l: &DungeonLining| {
            let rock = Some(l.walls).filter(paints).or(natural)?;
            Some((l.min, l.max, rock))
        };
        Self {
            stony: (0..pal.sets.len()).filter(|i| paints(i) && !bare(i)).collect(),
            walls: walls.filter_map(painted).collect(),
            natural,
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
    use solvane_areas::data::PaintSet;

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

    /// Solvane 0.845 stopped at the mouths of the dungeons whose stone came
    /// after the last set the land can be painted with.
    #[test]
    fn stone_past_the_paint_lines_rooms_and_never_the_land() {
        let bare: PaintSet = serde_json::from_str(r#"{"set": "rock", "tile_m": 3}"#).unwrap();
        let stony = r##"{"set": "scree", "tile_m": 3, "stones": {"amount": 1, "size": 0.2, "color": "#808080"}}"##;
        let stony: PaintSet = serde_json::from_str(stony).unwrap();
        let mut sets = vec![bare.clone(); MAX_GROUND_LAYERS + 1];
        sets[0] = stony.clone();
        sets.push(stony);
        let mut pal = Palette { sets, roles: vec![], under_land: Some([1, 1]), under_land_damp: 0., linings: vec![] };
        for (k, walls) in [2, MAX_GROUND_LAYERS, MAX_GROUND_LAYERS + 1].into_iter().enumerate() {
            let x = 10. * k as f32;
            pal.linings.push(DungeonLining {
                min: [x, 0., 0.],
                max: [x + 9., 9., 9.],
                walls,
                floors: walls,
                tint: Default::default(),
                damp: 0.,
            });
        }
        let cut = CutRock::from_palette(&pal);
        for (x, rock) in [(1., 2), (11., 1), (21., 1), (90., 1)] {
            let mut w = [0.; MAX_GROUND_LAYERS];
            w[0] = 1.;
            assert!(cut.strewn(&w));
            cut.lay(&mut w, [x, 1., 1.]);
            assert_eq!((w[0], w[rock]), (0., 1.), "at {x}");
        }
    }
}
