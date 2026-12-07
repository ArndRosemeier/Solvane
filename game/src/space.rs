//! The fight's space in the game: distance in 3D, and sight over the land
//! and through the dungeons carved into it.
//!
//! Engine-free: sight is checked against the land's own height function
//! (the same one the streamed ground is built from), so a hill between two
//! units blocks spells; near a dungeon a line of sight must stay in the open
//! air or in the warren's carved air (`Warren::open`), so rock between two
//! caves blocks it. Walls and ruins don't block yet (a later pass asks
//! Engine's rays).

use solvane_areas::continent::Continent;
use solvane_areas::Area;
use solvane_rules::fight::{Pos, Space};
use std::sync::Arc;

/// Eye height above the feet, metres.
const EYE_M: f32 = 1.5;
/// Sight passes when the ground stays this far below the line.
const CLEAR_M: f32 = 0.3;
/// Steps along a line of sight near a dungeon (metres).
const CAVE_STEP_M: f32 = 0.5;

pub struct LandSpace {
    pub area: Arc<Area>,
    /// The continent the area is set into, with its dungeons (the game's).
    pub continent: Option<Arc<Continent>>,
}

impl LandSpace {
    fn height(&self, x: f32, z: f32) -> f32 {
        match &self.continent {
            Some(c) => c.height(x, z),
            None => self.area.height(x, z),
        }
    }
}

impl Space for LandSpace {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    fn sees(&self, a: Pos, b: Pos) -> bool {
        let (ya, yb) = (a[1] + EYE_M, b[1] + EYE_M);
        let cave = self.continent.as_ref().and_then(|c| {
            c.dungeon_at(a[0], a[2])
                .or_else(|| c.dungeon_at(b[0], b[2]))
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
        let flat = (a[0] - b[0]).hypot(a[2] - b[2]);
        let steps = (flat / 2.0).ceil().clamp(1.0, 64.0) as usize;
        (1..steps).all(|i| {
            let t = i as f32 / steps as f32;
            let (x, z) = (a[0] + (b[0] - a[0]) * t, a[2] + (b[2] - a[2]) * t);
            self.height(x, z) + CLEAR_M < ya + (yb - ya) * t
        })
    }
}
