//! Climbing (`world.json` movement: `climb_mult`).
//!
//! Engine takes hold of a wall or cliff the player walks into, climbs it and
//! pulls them up onto the ledge at the top (`Character::climbs`), and says so
//! in the motion report. The host then turns the player to face the wall (so
//! forward climbs up, back climbs down, sideways moves along it), moves them
//! at climbing speed, lets a jump push off, and counts no fall for the height
//! gained by climbing: a fall is measured from where they let go.

use serde::{Deserialize, Serialize};

/// A player on a wall, as Engine reports it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Climbing {
    /// Holding on to a wall.
    pub climbing: bool,
    /// Pulling up onto a ledge (a wall top, a box).
    pub mantling: bool,
    /// The facing that looks at the wall, degrees.
    pub wall_yaw_deg: f32,
}

impl Climbing {
    /// On a wall or pulling up: no fall is counted, the wall sets the facing.
    pub fn holding(&self) -> bool {
        self.climbing || self.mantling
    }
}

/// The facing (degrees, Solvane's yaw: 0 looks along +Z) that looks into a
/// wall whose outward level normal is `(nx, nz)`.
pub fn yaw_into_wall(nx: f32, nz: f32) -> f32 {
    (-nx).atan2(-nz).to_degrees().rem_euclid(360.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facing_looks_into_the_wall() {
        // A wall whose face looks along -X: the climber faces +X (yaw 90).
        assert!((yaw_into_wall(-1.0, 0.0) - 90.0).abs() < 1e-3);
        assert!(yaw_into_wall(0.0, 1.0).abs() % 360.0 - 180.0 < 1e-3);
    }
}
