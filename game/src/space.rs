//! The fight's space in the game: distance in 3D, and sight over the land
//! and through the dungeons carved into it.
//!
//! Sight is checked against the land's own height function
//! (the same one the streamed ground is built from), so a hill between two
//! units blocks spells; near a dungeon a line of sight must stay in the open
//! air or in the warren's carved air (`Warren::open`), so rock between two
//! caves blocks it. Prepared towns add Engine's static collision boxes.
//! Cover hides a unit only when it blocks both lines between two units:
//! eye to eye and low to low, so a beast under a stair stays in the fight.
//! Other scenery and moving objects are outside this test.

use engine::walk_surface::WalkSurface;
use crate::towns::MapTowns;
use engine::glam::{IVec2, Mat3, Vec2, Vec3};
use engine::prelude::Place;
use engine::settlement::solids::SolidBox;
use solvane_areas::continent::Continent;
use solvane_areas::Area;
use solvane_base::flat;
use solvane_rules::fight::{Depths, Pos, Space, PET_TALL_M};
use std::collections::HashMap;
use std::sync::Arc;

/// Eye height above the feet, metres.
const EYE_M: f32 = 1.5;
/// The low sight line above the feet, metres: a small beast's head, or the
/// body below a railing that hides the eyes.
const LOW_M: f32 = 0.5;
/// Sight passes when the ground stays this far below the line.
const CLEAR_M: f32 = 0.3;
/// Lava burns feet this far over it, metres.
const LAVA_LICKS_M: f32 = 0.25;
/// Farther below it one is in a cave.
const LAVA_DEEP_M: f32 = 8.0;
/// Steps along a line of sight near a dungeon (metres).
const CAVE_STEP_M: f32 = 0.5;

pub struct LandSpace {
    pub area: Arc<Area>,
    /// The continent the area is set into, with its dungeons (the game's).
    pub continent: Option<Arc<Continent>>,
}

impl LandSpace {
    /// Share the stream's precomputed town cover across the host and its peers.
    pub fn with_towns(self, towns: Arc<MapTowns>) -> impl Space {
        Settled { land: self, towns }
    }

    fn height(&self, x: f32, z: f32) -> f32 {
        match &self.continent {
            Some(c) => c.height(x, z),
            None => self.area.height(x, z),
        }
    }
}

impl Space for LandSpace {
    fn in_lava(&self, [x, y, z]: Pos) -> bool {
        self.continent.as_ref().is_some_and(|c| {
            let deep = |level: f32| (-LAVA_DEEP_M..LAVA_LICKS_M).contains(&(y - level));
            c.lava_at(x, z).is_some_and(deep)
                || c.dungeons_at(x, z).any(|w| w.lava_level([x, y, z]).is_some_and(deep))
        })
    }

    fn ground_y(&self, [x, y, z]: Pos) -> f32 {
        // A pursuing pet has no Engine controller to report its height.
        // Use the same floors and nominal swimming height as a companion.
        match &self.continent {
            Some(c) => crate::dungeon::body_y(c, x, z, y, PET_TALL_M),
            None => self.area.height(x, z),
        }
    }

    fn depths(&self, pos: Pos, tall: f32) -> Depths {
        match &self.continent {
            Some(c) => crate::dungeon::depths(c, pos[0], pos[2], pos[1], tall),
            None => Depths::dry(self.ground_y(pos)),
        }
    }

    fn distance(&self, a: Pos, b: Pos) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    fn sees(&self, a: Pos, b: Pos) -> bool {
        let (ya, yb) = (eye(a).y, eye(b).y);
        let cave = self.continent.as_ref().and_then(|c| {
            c.dungeon_near([a[0], ya, a[2]])
                .or_else(|| c.dungeon_near([b[0], yb, b[2]]))
        });
        if let Some(w) = cave {
            let len = self.distance([a[0], ya, a[2]], [b[0], yb, b[2]]);
            let steps = (len / CAVE_STEP_M).ceil().clamp(1.0, 400.0) as usize;
            return (1..steps).all(|i| {
                let t = i as f32 / steps as f32;
                let p = [
                    a[0] + (b[0] - a[0]) * t,
                    ya + (yb - ya) * t,
                    a[2] + (b[2] - a[2]) * t,
                ];
                w.open(p) > 0.05 || self.height(p[0], p[2]) + CLEAR_M < p[1]
            });
        }
        let flat = flat::dist(a, b);
        let steps = (flat / 2.0).ceil().clamp(1.0, 64.0) as usize;
        (1..steps).all(|i| {
            let t = i as f32 / steps as f32;
            let (x, z) = (a[0] + (b[0] - a[0]) * t, a[2] + (b[2] - a[2]) * t);
            self.height(x, z) + CLEAR_M < ya + (yb - ya) * t
        })
    }
}

/// The same eye points feed terrain, cave and static cover tests.
pub(crate) fn eye(feet: Pos) -> Vec3 {
    Vec3::from_array(feet) + Vec3::Y * EYE_M
}

/// Whether static cover hides `b` from `a`: it must block the eye line and
/// the low line. Testing the eyes alone left a wolf pup under a stair, its
/// eye height inside the railing, unable to bite or be hit while in reach.
pub(crate) fn cover_hides(a: Pos, b: Pos, blocks: impl Fn(Vec3, Vec3) -> bool) -> bool {
    let low = |feet: Pos| Vec3::from_array(feet) + Vec3::Y * LOW_M;
    blocks(eye(a), eye(b)) && blocks(low(a), low(b))
}

/// MapTowns belongs to the stream and can outlive an individual Host.
struct Settled {
    land: LandSpace,
    towns: Arc<MapTowns>,
}

impl Space for Settled {
    fn in_lava(&self, feet: Pos) -> bool {
        self.land.in_lava(feet)
    }
    fn passages(&self) -> solvane_rules::passage::Passages {
        self.towns.passages()
    }
    fn ground_y(&self, pos: Pos) -> f32 {
        self.towns.body_y(pos, PET_TALL_M)
    }
    fn depths(&self, pos: Pos, tall: f32) -> Depths {
        self.towns.depths(pos, tall)
    }
    fn foot_of_the_walls(&self, feet: Pos) -> Option<Pos> {
        let arch = self.towns.inverted_arch()?;
        arch.contains(feet.into()).then(|| arch.threshold().to_array())
    }
    fn along_the_walls(&self, feet: Pos, yaw_deg: f32, metres: f32) -> Option<(Pos, Pos, f32)> {
        let (at, up, yaw) = self.towns.inverted_arch()?.along(feet.into(), yaw_deg, metres)?;
        Some((at.to_array(), up.to_array(), yaw))
    }

    fn distance(&self, a: Pos, b: Pos) -> f32 {
        self.land.distance(a, b)
    }

    fn sees(&self, a: Pos, b: Pos) -> bool {
        !cover_hides(a, b, |p, q| self.towns.blocks_sight(p, q)) && self.land.sees(a, b)
    }
}

/// One of Engine's town colliders, including the gaps left for doors and stairs.
#[derive(engine_shelf::Keep)]
struct CoverBox {
    centre: Vec3,
    half: Vec3,
    to_local: Mat3,
}

impl CoverBox {
    // Clip the finite eye segment against the three local slabs. Sampling can
    // skip a thin wall, and a footprint alone blocks the floor above a door.
    fn blocks(&self, a: Vec3, b: Vec3) -> bool {
        let start = self.to_local * (a - self.centre);
        let delta = self.to_local * (b - a);
        let (mut enter, mut exit) = (0.0_f32, 1.0_f32);
        for axis in 0..3 {
            let (s, d, h) = (start[axis], delta[axis], self.half[axis]);
            if d == 0.0 {
                if s.abs() > h {
                    return false;
                }
                continue;
            }
            let (p, q) = ((-h - s) / d, (h - s) / d);
            enter = enter.max(p.min(q));
            exit = exit.min(p.max(q));
            if enter > exit {
                return false;
            }
        }
        true
    }
}

// One grid per fixed town plan. A nearby pull touches a handful of cells.
// Mutate only via TownCover::new on the town's preparation thread.
#[derive(Default, engine_shelf::Keep)]
pub(crate) struct TownCover {
    boxes: Vec<CoverBox>,
    cells: HashMap<IVec2, Vec<usize>>,
    bounds: Option<(IVec2, IVec2)>,
}

fn cell(p: Vec3) -> IVec2 {
    const CELL_M: f32 = 12.0;
    (Vec2::new(p.x, p.z) / CELL_M).floor().as_ivec2()
}

impl TownCover {
    pub(crate) fn new(solids: Vec<SolidBox>) -> Self {
        let mut out = Self::default();
        for solid in solids {
            let centre = Vec3::from_array(solid.center.map(|v| v as f32));
            let half = Vec3::from_array(solid.half.map(|v| v as f32));
            // As in Engine's settlement::draw::add_solid, positive SolidBox
            // pitch lifts +Z, while positive Place pitch lowers it.
            let pose = Place::new(0.0, 0.0, 0.0)
                .with_yaw_deg(solid.yaw_deg as f32)
                .with_pitch_deg(-solid.pitch_deg as f32);
            let rotation = Mat3::from_mat4(pose.to_matrix());
            let extent = rotation.abs() * half;
            let (lo, hi) = (cell(centre - extent), cell(centre + extent));
            let (min, max) = out.bounds.get_or_insert((lo, hi));
            *min = (*min).min(lo);
            *max = (*max).max(hi);
            let id = out.boxes.len();
            out.boxes.push(CoverBox {
                centre,
                half,
                to_local: rotation.transpose(),
            });
            for x in lo.x..=hi.x {
                for z in lo.y..=hi.y {
                    out.cells.entry(IVec2::new(x, z)).or_default().push(id);
                }
            }
        }
        out
    }

    pub(crate) fn blocks(&self, a: Vec3, b: Vec3) -> bool {
        let Some((min, max)) = self.bounds else {
            return false;
        };
        let lo = cell(a.min(b)).max(min);
        let hi = cell(a.max(b)).min(max);
        if lo.cmpgt(hi).any() {
            return false;
        }
        for x in lo.x..=hi.x {
            for z in lo.y..=hi.y {
                if let Some(ids) = self.cells.get(&IVec2::new(x, z)) {
                    if ids.iter().any(|&i| self.boxes[i].blocks(a, b)) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(center: [f64; 3], half: [f64; 3], yaw_deg: f64) -> SolidBox {
        SolidBox {
            center,
            half,
            yaw_deg,
            pitch_deg: 0.0,
        }
    }

    #[test]
    fn sight_fits_through_a_door_but_not_its_walls_or_the_floor_above() {
        let cover = TownCover::new(vec![
            panel([-2., 1.5, 0.], [1., 1.5, 0.04], 0.),
            panel([2., 1.5, 0.], [1., 1.5, 0.04], 0.),
            panel([0., 2.6, 0.], [1., 0.4, 0.04], 0.),
            panel([0., 3., 0.], [3., 0.05, 3.], 0.),
        ]);
        let across = |x, y| cover.blocks(eye([x, y, -4.]), eye([x, y, 4.]));
        assert!(!across(0., 0.), "open door");
        assert!(across(-1.1, 0.) && across(1.1, 0.), "both jambs");
        assert!(across(0., 1.), "lintel");
        assert!(!across(2., 3.), "same footprint, storey above");
        assert!(!across(2., -6.), "cave under the town");
        assert!(cover.blocks(eye([0., 0., 1.]), eye([0., 3., 1.])));
        assert!(!cover.blocks(eye([4., 0., 1.]), eye([4., 3., 1.])));
        assert!(
            !cover.blocks(eye([2., 0., -8.]), eye([2., 0., -1.])),
            "wall beyond target"
        );
    }

    #[test]
    fn cover_hides_only_what_it_hides_from_the_eyes_and_below_them() {
        let cover = |bottom: f64, top: f64| {
            TownCover::new(vec![panel([0., (bottom + top) * 0.5, 0.], [3., (top - bottom) * 0.5, 0.05], 0.)])
        };
        let hidden = |c: &TownCover| cover_hides([0., 0., -2.], [0., 0., 2.], |p, q| c.blocks(p, q));
        assert!(hidden(&cover(0., 3.)), "a wall");
        assert!(!hidden(&cover(0., 1.)), "a low wall: the eyes see over it");
        assert!(!hidden(&cover(0.9, 1.9)), "a railing at eye height: the body shows below");
    }

    #[test]
    fn thin_oblique_cover_crosses_cells_and_uses_the_engine_pitch_sign() {
        // The wall extends from negative coordinates across a cell boundary.
        let cover = TownCover::new(vec![panel([-14., 1.5, -14.], [25., 2., 0.01], 45.)]);
        let a = eye([1., 0., -32.]);
        let b = eye([1., 0., -26.]);
        assert!(cover.blocks(a, b) && cover.blocks(b, a));
        assert!(
            !cover.blocks(a, eye([1., 0., -30.])),
            "inside bounds but clear of wall"
        );
        let ramp = TownCover::new(vec![SolidBox {
            pitch_deg: 45.,
            ..panel([0., 0., 0.], [1., 0.05, 4.], 0.)
        }]);
        let along_x = |z| ramp.blocks(eye([-2., 0., z]), eye([2., 0., z]));
        assert!(along_x(1.5), "positive pitch raises the positive Z end");
        assert!(!along_x(-1.5));
    }
}
