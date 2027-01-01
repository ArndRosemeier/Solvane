//! A local cut through the same cave air and walls that feet encounter.
//! One bounded window per map. Sampling and ink are done by MapArt.
use crate::{host::Host, nav::WalkMap};
use crate::space::TownCover;
use engine::egui;
use solvane_rules::chart::{Chart, DungeonChart};
use solvane_areas::dungeon::Warren;
use std::sync::Arc;

const PX: usize = 256;
const STEP: f32 = DungeonChart::STEP;
const _: () = assert!(STEP == crate::nav::CELL_M);
pub(super) const SPAN: f32 = PX as f32 * STEP;
pub(super) const RADII: [f32; 3] = [20., 32., 48.];

/// Immutable snapshot of the current level. A gate change replaces its WalkMap.
#[derive(Clone)]
pub struct Floor {
    cave: Option<Arc<Warren>>,
    walls: Option<Arc<WalkMap>>,
    y: f32,
    at: [f32; 2],
    // Mutate only via Floor::survey on the art worker.
    survey: Option<Survey>,
}

#[derive(Clone)]
struct Survey {
    doors: Arc<TownCover>,
    memory: Arc<DungeonChart>,
}

impl Floor {
    pub fn at(
        host: &Host, feet: [f32; 3], cave: Option<&Arc<Warren>>, room: bool, chart: &Chart,
    ) -> Option<Self> {
        if cave.is_none() && !room {
            return None;
        }
        // Built dungeon storeys can have no carved air. Only ordinary town maps
        // use the town fallback and keep their complete floor plan.
        let built = host.interior_map(feet, true);
        let dungeon = cave.is_some() || built.is_some();
        let walls = if dungeon { built } else { Some(host.interior_map(feet, false)?) };
        let mut floor = Self {
            cave: cave.cloned(),
            walls,
            y: feet[1],
            at: [feet[0], feet[2]],
            survey: None,
        };
        if dungeon {
            floor.survey = Some(Survey {
                doors: host.closed_doors(),
                memory: chart.dungeon(floor.id()),
            });
        }
        Some(floor)
    }

    fn id(&self) -> &str {
        // Built cellars share world coordinates, including elevation.
        self.cave.as_ref().map_or("@built", |w| w.id())
    }

    pub(super) fn remember(&self, chart: &mut Chart) {
        if let Some(s) = &self.survey {
            chart.remember_dungeon(self.id(), s.memory.clone());
        }
    }

    pub(super) fn moved_from(&self, prev: &Self) -> bool {
        self.survey.is_some() && solvane_base::flat::dist(self.at, prev.at) >= 1.
    }

    fn survey(&mut self) {
        let Some(s) = &mut self.survey else { return };
        let [x, z] = self.at;
        let eye = [x, self.y + 1., z];
        Arc::make_mut(&mut s.memory).survey([x, self.y, z], |p| {
            let end = [p[0], eye[1], p[1]];
            !s.doors.blocks(eye.into(), end.into())
                && self.walls.as_ref().is_none_or(|m| m.clear(self.at, p))
                // (A bay drawn before a false wall would give it away.)
                && self.cave.as_ref().is_none_or(|w| w.clear_line(eye, end) && !w.plugged(end))
        });
    }

    pub(super) fn known(&self, [x, z]: [f32; 2]) -> bool {
        self.survey.as_ref().is_none_or(|s| s.memory.seen([x, self.y, z]))
    }

    pub fn shows(&self, at: [f32; 3]) -> bool {
        self.known([at[0], at[2]]) && self.same_storey(at)
    }

    /// Filter while the marker still has its height. Camp metadata describes
    /// spawn position, which may be on the other side of a cave mouth.
    pub(crate) fn same_storey(&self, [x, y, z]: [f32; 3]) -> bool {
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
            && match (&self.survey, &other.survey) {
                (Some(a), Some(b)) => Arc::ptr_eq(&a.doors, &b.doors) && self.y.round() == other.y.round(),
                (None, None) => (self.y - other.y).abs() < 1.25,
                _ => false,
            }
    }

    fn cell(&self, x: f32, z: f32) -> Cell {
        // Mask before looking for edges: even a wall outline can spoil a secret.
        if !self.known([x, z]) {
            return Cell::Rock;
        }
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

    pub(super) fn paint(&mut self, centre: [f32; 2]) -> egui::ColorImage {
        self.survey();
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
        let mut floor = Floor {
            cave: Some(Arc::new(crate::dungeon::keep::crypt::test_crypt())),
            walls: None,
            y: pin.y - 21.5,
            at: [pin.x + 15., pin.z - 53.],
            survey: Some(Survey { doors: Arc::default(), memory: Arc::default() }),
        };
        assert_eq!(floor.cell(pin.x + 15., pin.z - 53.), Cell::Rock);
        floor.survey();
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
    fn a_shut_leaf_hides_the_passage_and_its_pins_until_seen() {
        let leaf = engine::settlement::solids::SolidBox {
            center: [2., 2., 0.],
            half: [0.1, 2., 4.],
            yaw_deg: 0.,
            pitch_deg: 0.,
        };
        let mut walls = WalkMap::open([-16., -16., 16., 16.]);
        walls.block_box([0., 3.], [8., 0.5], 0.);
        let mut floor = Floor {
            cave: None,
            walls: Some(Arc::new(walls)),
            y: 1.,
            at: [0., 0.],
            survey: Some(Survey {
                doors: Arc::new(TownCover::new(vec![leaf])),
                memory: Arc::default(),
            }),
        };
        let pin = [4.25, 1., 0.25];
        floor.survey();
        assert_eq!(floor.cell(1.25, 0.25), Cell::Path);
        assert_eq!(floor.cell(pin[0], pin[2]), Cell::Rock);
        assert!(!floor.shows(pin) && !floor.known([0.25, 5.25]));
        let shut = floor.clone();
        floor.survey.as_mut().unwrap().doors = Arc::default();
        assert!(!floor.same(&shut), "opening while standing still must repaint");
        floor.survey();
        assert_eq!(floor.cell(pin[0], pin[2]), Cell::Path);
        assert!(floor.shows(pin) && !shut.shows(pin));
        assert!(!floor.known([0.25, 5.25]), "wall still blocks sight");
        floor.at = [-11., 0.];
        assert!(floor.moved_from(&shut));
        floor.survey();
        assert!(floor.shows(pin), "walking away must keep the passage");
        floor.y += 6.;
        assert!(!floor.known([pin[0], pin[2]]));
    }

    #[test]
    fn minimap_callers_use_the_floor_for_discovery() {
        let map = include_str!("../world_map.rs");
        let dial = include_str!("destination.rs");
        let play = include_str!("../play_loop.rs");
        let compass = include_str!("../quest_ui/compass.rs");
        for caller in [map, dial, play, compass] {
            assert!(!caller.contains(".remember_dungeon("));
            assert!(!caller.contains(".same_storey("));
        }
        assert!(map.contains("f.known(p)") && dial.contains("f.known(m.at)"));
        assert!(play.contains("f.shows(m.feet)") && compass.contains("f.shows(at)"));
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
                at: [0., 0.],
                survey: None,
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
