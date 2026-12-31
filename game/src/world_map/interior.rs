//! A local cut through the same cave air and walls that feet encounter.
//! One bounded window per map. Sampling and ink are done by MapArt.
use crate::{host::Host, nav::WalkMap};
use engine::egui;
use solvane_areas::dungeon::Warren;
use std::sync::Arc;

const PX: usize = 256;
const STEP: f32 = crate::nav::CELL_M;
pub(super) const SPAN: f32 = PX as f32 * STEP;
pub(super) const RADII: [f32; 3] = [20., 32., 48.];

/// Immutable snapshot of the current level. A gate change replaces its WalkMap.
#[derive(Clone)]
pub struct Floor {
    cave: Option<Arc<Warren>>,
    walls: Option<Arc<WalkMap>>,
    y: f32,
}

impl Floor {
    pub fn at(host: &Host, feet: [f32; 3], cave: Option<&Arc<Warren>>, room: bool) -> Option<Self> {
        if cave.is_none() && !room {
            return None;
        }
        let walls = host.interior_map(feet, cave.is_some());
        if cave.is_none() && walls.is_none() {
            return None;
        }
        Some(Self {
            cave: cave.cloned(),
            walls,
            y: feet[1],
        })
    }

    /// Filter while the marker still has its height. Camp metadata describes
    /// spawn position, which may be on the other side of a cave mouth.
    pub fn shows(&self, [x, y, z]: [f32; 3]) -> bool {
        (y - self.y).abs() <= 3.0
            && self
                .cave
                .as_ref()
                .is_none_or(|w| w.open([x, y + 1., z]) > 0.)
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        fn same_arc<T>(a: &Option<Arc<T>>, b: &Option<Arc<T>>) -> bool {
            match (a, b) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
        }
        same_arc(&self.cave, &other.cave)
            && same_arc(&self.walls, &other.walls)
            && (self.y - other.y).abs() < 1.25
    }

    fn cell(&self, x: f32, z: f32) -> Cell {
        if let Some(m) = &self.walls {
            if m.blocked(x, z) || (self.cave.is_none() && !m.inside(x, z)) {
                return Cell::Rock;
            }
        }
        if let Some(w) = &self.cave {
            // A narrow vertical band keeps ramps readable, without flattening
            // all passages on different storeys onto the same chart.
            if ![1., -0.75, 2.75]
                .into_iter()
                .any(|dy| w.open([x, self.y + dy, z]) > 0.)
            {
                return Cell::Rock;
            }
            if w.water_level(x, z).is_some_and(|h| (h - self.y).abs() < 2.) {
                return Cell::Pool;
            }
        }
        Cell::Path
    }

    pub(super) fn paint(&self, centre: [f32; 2]) -> egui::ColorImage {
        let grid = |v: f32, i: usize| v + (i as f32 + 0.5) * STEP - SPAN * 0.5;
        let cells: Vec<_> = (0..PX * PX)
            .map(|k| self.cell(grid(centre[0], k % PX), grid(centre[1], k / PX)))
            .collect();
        let mut rgba = Vec::with_capacity(PX * PX * 4);
        for (k, cell) in cells.iter().enumerate() {
            let (x, z) = (k % PX, k / PX);
            let edge = x > 0
                && x + 1 < PX
                && z > 0
                && z + 1 < PX
                && [k - 1, k + 1, k - PX, k + PX]
                    .into_iter()
                    .any(|i| (cells[i] == Cell::Rock) != (*cell == Cell::Rock));
            let ink = match (cell, edge) {
                (Cell::Rock, true) => [204, 167, 100],
                (Cell::Rock, false) => [23, 27, 38],
                (Cell::Pool, _) => [44, 119, 135],
                (Cell::Path, true) => [91, 77, 63],
                (Cell::Path, false) => [153, 133, 98],
            };
            rgba.extend_from_slice(&ink);
            rgba.push(255);
        }
        egui::ColorImage::from_rgba_unmultiplied([PX, PX], &rgba)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cell {
    Rock,
    Pool,
    Path,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carved_floor_excludes_the_land_above_it() {
        let pin = crate::dungeon::keep::crypt::PIN;
        let floor = Floor {
            cave: Some(Arc::new(crate::dungeon::keep::crypt::test_crypt())),
            walls: None,
            y: pin.y - 21.5,
        };
        assert!(floor.shows([pin.x + 15., pin.y - 21.5, pin.z - 53.]));
        assert!(!floor.shows([pin.x + 15., pin.y, pin.z - 53.]));
        assert_eq!(floor.cell(pin.x + 15., pin.z - 53.), Cell::Path);
        assert_eq!(floor.cell(pin.x + 120., pin.z - 53.), Cell::Rock);
        let mut upper = floor.clone();
        upper.y = pin.y;
        assert!(!floor.same(&upper));
        assert_eq!(upper.cell(pin.x + 15., pin.z - 53.), Cell::Rock);
    }

    #[test]
    fn replacement_geometry_invalidates_the_picture_and_changes_the_wall() {
        let new = |closed| {
            let mut m = WalkMap::open([-8., -8., 8., 8.]);
            if closed {
                m.block_box([2., 0.], [1., 2.], 0.);
            }
            Floor {
                cave: None,
                walls: Some(Arc::new(m)),
                y: 1.,
            }
        };
        let open = new(false);
        let closed = new(true);
        assert!(open.same(&open.clone()) && !open.same(&closed));
        assert_eq!(closed.cell(2., 0.), Cell::Rock);
        assert_eq!(open.cell(2., 0.), Cell::Path);
        assert!(RADII[2] + 12. < SPAN * 0.5);
    }
}
