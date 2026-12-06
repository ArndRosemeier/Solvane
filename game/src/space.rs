//! The fight's space in the game: distance in 3D, and sight over the land.
//!
//! Engine-free: sight is checked against the area's own height function
//! (the same one the streamed ground is built from), so a hill between two
//! units blocks spells. Walls and ruins don't block yet (a later pass asks
//! Engine's rays).

use solvane_areas::Area;
use solvane_rules::fight::{Pos, Space};
use std::sync::Arc;

/// Eye height above the feet, metres.
const EYE_M: f32 = 1.5;
/// Sight passes when the ground stays this far below the line.
const CLEAR_M: f32 = 0.3;

pub struct LandSpace {
    pub area: Arc<Area>,
}

impl Space for LandSpace {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    fn sees(&self, a: Pos, b: Pos) -> bool {
        let flat = (a[0] - b[0]).hypot(a[2] - b[2]);
        let steps = (flat / 2.0).ceil().clamp(1.0, 64.0) as usize;
        let (ya, yb) = (a[1] + EYE_M, b[1] + EYE_M);
        (1..steps).all(|i| {
            let t = i as f32 / steps as f32;
            let (x, z) = (a[0] + (b[0] - a[0]) * t, a[2] + (b[2] - a[2]) * t);
            self.area.height(x, z) + CLEAR_M < ya + (yb - ya) * t
        })
    }
}
