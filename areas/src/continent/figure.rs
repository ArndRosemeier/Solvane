//! Figures cut through the turf of a chalk hillside, like the White Horse of
//! Uffington: outlines in `data/world/<continent>/figures.json`. A figure
//! brings the hillside it lies on, a long down with one steeper face, and
//! bares the chalk within its outlines ([`Figure::bare`], which the paint,
//! the grass and the planting follow).

use super::Grid;
use crate::noise::noise2;
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use solvane_base::flat::{self, Frame};
use std::path::Path;

/// `figures.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FiguresFile {
    #[serde(default, rename = "note")]
    _note: Option<String>,
    pub figures: Vec<FigureSpec>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FigureSpec {
    /// The map place it is known by.
    pub id: String,
    pub at: P2,
    pub faces_deg: f32,
    pub width_m: f32,
    pub hill_m: f32,
    pub shapes: Vec<Vec<P2>>,
}

/// The figures of a continent. Each is a place on its map.
pub(crate) fn load(path: &Path, places: &[crate::world::Place]) -> Result<Vec<Figure>, AreaError> {
    let file: FiguresFile = crate::read(path)?;
    file.figures
        .into_iter()
        .map(|s| match places.iter().find(|p| p.id == s.id) {
            None => Err(format!("figure {} is no place of the map", s.id)),
            Some(p) if p.at != s.at => Err(format!(
                "figure {} lies at {:?}, its place at {:?}",
                s.id, s.at, p.at
            )),
            Some(_) => Figure::new(s),
        })
        .collect::<Result<_, _>>()
        .map_err(|e| AreaError(format!("{}: {e}", path.display())))
}

/// Metres between the samples of the bared turf: finer than the ground's
/// own paint, so an edge is as sharp as the ground can show.
const CELL_M: f32 = 0.5;
/// How far past the drawing the turf is kept short, clear of trees and stones.
const LAWN_M: f32 = 14.0;
/// The face climbs this many heights of the drawing from its foot to its crest.
const FACE: f32 = 1.45;
/// The down's back falls away over this many metres past the crest.
const BACK_M: [f32; 2] = [45.0, 270.0];
/// Its ends fall away this far out from the drawing's sides.
const ENDS_M: [f32; 2] = [18.0, 150.0];

/// A figure on its hill.
#[derive(Debug, Clone)]
pub struct Figure {
    pub id: String,
    pub at: P2,
    pub faces_deg: f32,
    hill_m: f32,
    /// Half the drawing: across the slope and up it, metres.
    pub half: P2,
    frame: Frame<f32>,
    /// Outlines in the figure's own metres (right, up the slope).
    pub shapes: Vec<Vec<P2>>,
    grid: Grid,
    cut: Vec<f32>,
}

impl Figure {
    pub(crate) fn new(s: FigureSpec) -> Result<Self, String> {
        let shapes: Vec<Vec<P2>> = s
            .shapes
            .iter()
            .map(|r| {
                r.iter()
                    .map(|p| [p[0] * s.width_m, p[1] * s.width_m])
                    .collect()
            })
            .collect();
        if shapes.is_empty() || shapes.iter().any(|r| r.len() < 3) || s.width_m <= 0.0 {
            return Err(format!("figure {}: nothing drawn", s.id));
        }
        let mut half = [0.0f32; 2];
        for p in shapes.iter().flatten() {
            half = [half[0].max(p[0].abs()), half[1].max(p[1].abs())];
        }
        let pad = CELL_M * 4.0;
        let grid = Grid::new(
            [-half[0] - pad, -half[1] - pad, half[0] + pad, half[1] + pad],
            CELL_M,
        );
        let cut = grid
            .fill(&shapes)
            .into_iter()
            .map(|b| if b { 1.0 } else { 0.0 })
            .collect();
        Ok(Self {
            frame: Frame::new(s.at, s.faces_deg),
            id: s.id,
            at: s.at,
            faces_deg: s.faces_deg,
            hill_m: s.hill_m,
            half,
            shapes,
            grid,
            cut,
        })
    }

    /// A map point in the drawing's own metres: right and up as one sees it
    /// from below.
    pub fn local(&self, x: f32, z: f32) -> P2 {
        let [right, out] = self.frame.to_own([x, z]);
        [right, -out]
    }

    /// The map point of a spot of the drawing.
    pub fn point(&self, [right, up]: P2) -> P2 {
        self.frame.to_world([right, -up])
    }

    /// How much the hill raises the land (m).
    pub(super) fn rise(&self, x: f32, z: f32) -> f32 {
        if flat::dist([x, z], self.at) > self.half[0].max(self.half[1]) * FACE + BACK_M[1] {
            return 0.0;
        }
        // Coombs and shoulders: a down is never as straight as a ruler.
        let wander = |salt: u64, a: f32| noise2(salt, a / 60.0, 3.7) * 1.4;
        let [u, v] = self.local(x, z);
        let foot = self.half[1] * FACE;
        // Only past the drawing, whose own face is even.
        let off = smoothstep(self.half[0] * 0.9, self.half[0] + 60.0, u.abs());
        let v = v + wander(11, u) * 16.0 * off;
        let up = smoothstep(-foot, foot, v);
        let back = 1.0 - smoothstep(foot + BACK_M[0], foot + BACK_M[1], v + wander(12, u) * 24.0);
        let ends = 1.0
            - smoothstep(
                ENDS_M[0],
                ENDS_M[1],
                u.abs() - self.half[0] + wander(13, v) * 14.0,
            );
        self.hill_m * up * back * ends
    }

    /// How far the turf is off the chalk here (0..1).
    pub fn bare(&self, x: f32, z: f32) -> f32 {
        let [u, v] = self.local(x, z);
        if u.abs() >= self.half[0] + CELL_M || v.abs() >= self.half[1] + CELL_M {
            return 0.0;
        }
        self.grid.sample(&self.cut, u, v)
    }

    /// Whether a point lies on the lawn round the figure, where nothing is
    /// let grow or lie that would hide it.
    pub fn lawn(&self, x: f32, z: f32) -> bool {
        let [u, v] = self.local(x, z);
        u.abs() < self.half[0] + LAWN_M
            && (-self.half[1] - LAWN_M * 2.0..self.half[1] + LAWN_M).contains(&v)
    }
}

impl super::Continent {
    /// The figures cut into its hillsides.
    pub fn figures(&self) -> &[Figure] {
        self.map.figures()
    }

    /// How far a figure bares the chalk at a point (0..1).
    pub fn figure_bare(&self, x: f32, z: f32) -> f32 {
        self.figures()
            .iter()
            .map(|f| f.bare(x, z))
            .fold(0.0, f32::max)
    }

    /// Whether a point lies on the short turf round a figure.
    pub fn figure_lawn(&self, x: f32, z: f32) -> bool {
        self.figures().iter().any(|f| f.lawn(x, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn griffin() -> Figure {
        let path = solvane_base::repo::data().join("world/veridia/figures.json");
        let mut f: FiguresFile = crate::read(&path).unwrap();
        Figure::new(f.figures.remove(0)).unwrap()
    }

    #[test]
    fn the_griffin_is_seen_the_right_way_round_from_below() {
        let f = griffin();
        // It looks to the viewer's left: the eye lies left, the tail right.
        let [vx, vz] = flat::toward(f.faces_deg);
        // Standing below and looking up the slope, right is this way.
        let right = [vz, -vx];
        let p = f.point([10.0, 0.0]);
        let d = [p[0] - f.at[0], p[1] - f.at[1]];
        assert!(
            (d[0] * right[0] + d[1] * right[1] - 10.0).abs() < 1e-3,
            "{d:?} against {right:?}"
        );
        let up = f.point([0.0, 10.0]);
        assert!(
            (up[0] - f.at[0]) * vx + (up[1] - f.at[1]) * vz < -9.9,
            "up is away from the viewer"
        );
        let back = f.local(p[0], p[1]);
        assert!((back[0] - 10.0).abs() < 1e-3 && back[1].abs() < 1e-3);
    }

    #[test]
    fn a_fifth_of_the_griffin_is_chalk_and_none_of_it_lies_outside() {
        let f = griffin();
        let share = f.cut.iter().sum::<f32>() / f.cut.len() as f32;
        assert!((0.12..0.35).contains(&share), "{share}");
        let far = f.point([f.half[0] + 3.0, 0.0]);
        assert_eq!(f.bare(far[0], far[1]), 0.0);
        assert!(f.lawn(far[0], far[1]));
    }

    #[test]
    fn its_hill_is_a_face_one_can_climb_and_ends_in_the_land() {
        let f = griffin();
        let mut steepest: f32 = 0.0;
        for k in -40..40 {
            for u in [-120.0, -60.0, 0.0, 60.0, 120.0] {
                let v = k as f32 * 5.0;
                let ([x0, z0], [x1, z1]) = (f.point([u, v]), f.point([u, v + 1.0]));
                steepest = steepest.max((f.rise(x1, z1) - f.rise(x0, z0)).abs());
            }
        }
        assert!((0.2..0.45).contains(&steepest), "{steepest}");
        let [x, z] = f.point([0.0, 600.0]);
        assert_eq!(f.rise(x, z), 0.0);
    }
}
