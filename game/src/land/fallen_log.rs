//! A fallen log lies along the ground under it, both ends down. Laid level,
//! as they were until 2026-12-25, one end stood in the air and the other in
//! the hill wherever the land sloped at all.

use engine::prelude::*;

/// The steepest a log lies: on more it would have rolled away, degrees.
const STEEPEST_DEG: f32 = 22.0;
/// How far the ground may rise into a log or fall away under it, metres.
const UNEVEN_M: f32 = 0.16;

/// `p` turned so that a log `half` metres to either side of its middle (at
/// scale 1, along its x) and `radius` thick lies on `ground`: as `p` is
/// turned if it fits there, else across that. `None` where it fits no way,
/// over a brow, a gully or the edge of a bank.
pub(super) fn lay(p: Place, half: f32, radius: f32, ground: impl Fn(f32, f32) -> f32) -> Option<Place> {
    [0.0, 90.0, 45.0, 135.0].into_iter().find_map(|turn| {
        let p = Place { yaw_degrees: p.yaw_degrees + turn, pitch_degrees: 0.0, roll_degrees: 0.0, ..p };
        let along = p.to_matrix().transform_vector3(Vec3::X).normalize();
        let reach = half * p.scale;
        let under = |t: f32| {
            let at = p.position + along * (t * reach);
            ground(at.x, at.z)
        };
        let (low, high) = (under(-1.0), under(1.0));
        let roll = (high - low).atan2(2.0 * reach).to_degrees();
        if roll.abs() > STEEPEST_DEG {
            return None;
        }
        // The land between the ends, against the straight line of the log.
        let off = [-0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75]
            .map(|t| under(t) - (low + (high - low) * (t + 1.0) * 0.5));
        let hump = off.into_iter().fold(0.0, f32::max);
        let hollow = -off.into_iter().fold(0.0, f32::min);
        if hump > UNEVEN_M || hollow > UNEVEN_M {
            return None;
        }
        // Bedded in a little, and halfway into what gap is left.
        let bed = (0.35 * radius * p.scale).min(0.15) + 0.5 * hollow;
        let at = Vec3::new(p.position.x, (low + high) * 0.5 - bed, p.position.z);
        Some(Place { position: at, roll_degrees: roll, ..p })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a log's ends (of its middle line) are from the ground.
    fn ends(place: &Place, half: f32, ground: impl Fn(f32, f32) -> f32) -> [f32; 2] {
        [-half, half].map(|x| {
            let at = place.to_matrix().transform_point3(Vec3::X * x);
            at.y - ground(at.x, at.z)
        })
    }

    #[test]
    fn a_log_lies_along_its_slope_and_never_over_an_edge() {
        let slope = |x: f32, z: f32| 0.25 * x - 0.1 * z;
        for yaw in [0., 37., 90., 200., 311.] {
            let p = Place::new(4., slope(4., 9.), 9.).with_yaw_deg(yaw).with_scale(1.1);
            let laid = lay(p, 3., 0.3, slope).unwrap();
            for off in ends(&laid, 3., slope) {
                assert!((-0.2..0.0).contains(&off), "yaw {yaw}: an end is {off} m off the ground");
            }
        }
        // A bank a metre high: along its edge, never out over it.
        let bank = |x: f32, _: f32| if x < 0.6 { 1. } else { 0. };
        let laid = lay(Place::new(0., 1., 0.), 3., 0.3, bank).unwrap();
        assert!(ends(&laid, 3., bank).iter().all(|off| off.abs() < 0.2));
        // A summit has room for none.
        assert!(lay(Place::new(0., 0., 0.), 3., 0.3, |x, z| -0.4 * x.hypot(z)).is_none());
    }
}
