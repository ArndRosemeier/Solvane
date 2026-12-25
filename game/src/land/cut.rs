//! The ground's paint where a dungeon cut the land away. Engine lays a paint
//! set's loose stones, and the ferns, twigs and leaves strewn on it, at the
//! land's own height, so over a cut they would hang in the air: there the sets
//! that carry any give way to the bare rock. On ground too steep for plants none
//! hang: the wall over a mouth keeps its own paint.

use super::*;
use engine::ground_paint::{GroundLayerMask, GroundLayers, MAX_GROUND_LAYERS};
use solvane_areas::recipes::DungeonLining;

/// The cave rock with nothing lying on it, by place in the palette.
#[derive(Default)]
pub(super) struct CutRock {
    /// The sets that carry loose stones.
    stony: Vec<usize>,
    /// The others that are strewn with plants, twigs or leaves.
    grown: Vec<usize>,
    /// The steepest ground anything is strewn on (rise per run).
    steepest: f32,
    /// The dungeons' own walls (bounds, set). The last one that holds a point wins.
    walls: Vec<([f32; 3], [f32; 3], usize)>,
    /// Every other cave's.
    natural: Option<usize>,
}

impl CutRock {
    /// `layers` are the palette's own, with what is strewn on them.
    pub fn of(pal: &Palette, layers: Option<&GroundLayers>) -> Self {
        let rules = layers.map_or(&[][..], |l| l.scatter());
        let strewn = rules.iter().fold(0, |all, rule| all | rule.layer_mask);
        let steepest = rules.iter().map(|rule| rule.max_slope).fold(0., f32::max);
        Self {
            steepest,
            ..Self::from_palette(pal, strewn)
        }
    }

    /// `strewn` are the sets something grows or lies on.
    pub fn from_palette(pal: &Palette, strewn: GroundLayerMask) -> Self {
        let grown = |i: usize| i < MAX_GROUND_LAYERS && strewn >> i & 1 == 1;
        let bare = |i: &usize| pal.sets[*i].stones.is_none() && !grown(*i);
        // The land is painted with the palette's first sets only. A dungeon's
        // stone past them lines its own rooms, and the caves' rock lies round
        // its mouth.
        let paints = |i: &usize| *i < MAX_GROUND_LAYERS;
        let natural = pal
            .under_land
            .into_iter()
            .flatten()
            .find(|i| bare(i) && paints(i));
        let walls = pal.linings.iter().filter(|l| bare(&l.walls));
        let painted = |l: &DungeonLining| {
            let rock = Some(l.walls).filter(paints).or(natural)?;
            Some((l.min, l.max, rock))
        };
        let (stony, grown) = (0..pal.sets.len())
            .filter(|i| paints(i) && !bare(i))
            .partition(|i| pal.sets[*i].stones.is_some());
        Self {
            stony,
            grown,
            steepest: f32::MAX,
            walls: walls.filter_map(painted).collect(),
            natural,
        }
    }

    /// Whether anything lies loose on this ground or is strewn over it.
    pub fn strewn(&self, w: &[f32]) -> bool {
        self.stony.iter().chain(&self.grown).any(|&i| w[i] > 0.0)
    }

    /// Trades the sets that carry any of it for the rock at `p`, where the
    /// land rises by `slope`.
    pub fn lay(&self, w: &mut [f32], p: [f32; 3], slope: f32) {
        let holds = |(min, max, _): &&([f32; 3], [f32; 3], usize)| {
            (0..3).all(|a| (min[a]..=max[a]).contains(&p[a]))
        };
        let Some(rock) = self
            .walls
            .iter()
            .rev()
            .find(holds)
            .map(|l| l.2)
            .or(self.natural)
        else {
            return;
        };
        let grown = if slope <= self.steepest {
            &self.grown[..]
        } else {
            &[]
        };
        for &i in self.stony.iter().chain(grown) {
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
            ..Default::default()
        };
        for (at, rock) in [([1.; 3], 3), ([8.; 3], 2), ([20.; 3], 4)] {
            let mut w = [0.25, 0.75, 0., 0., 0.];
            assert!(cut.strewn(&w));
            cut.lay(&mut w, at, 0.);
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
        let mut pal = Palette {
            sets,
            roles: vec![],
            under_land: Some([1, 1]),
            under_land_damp: 0.,
            linings: vec![],
        };
        for (k, walls) in [2, MAX_GROUND_LAYERS, MAX_GROUND_LAYERS + 1]
            .into_iter()
            .enumerate()
        {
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
        let cut = CutRock::from_palette(&pal, 0);
        for (x, rock) in [(1., 2), (11., 1), (21., 1), (90., 1)] {
            let mut w = [0.; MAX_GROUND_LAYERS];
            w[0] = 1.;
            assert!(cut.strewn(&w));
            cut.lay(&mut w, [x, 1., 1.], 0.);
            assert_eq!((w[0], w[rock]), (0., 1.), "at {x}");
        }
        // Ferns grow on the first lining's stone: it is no bare rock then.
        let cut = CutRock::from_palette(&pal, 1 << 2);
        let mut w = [0.; MAX_GROUND_LAYERS];
        w[2] = 1.;
        assert!(cut.strewn(&w));
        // The wall over a mouth is too steep for ferns and keeps its paint.
        let cut = CutRock {
            steepest: 1.2,
            ..cut
        };
        cut.lay(&mut w, [1.; 3], 3.);
        assert_eq!((w[1], w[2]), (0., 1.));
        cut.lay(&mut w, [1.; 3], 0.5);
        assert_eq!((w[1], w[2]), (1., 0.));
    }
}
