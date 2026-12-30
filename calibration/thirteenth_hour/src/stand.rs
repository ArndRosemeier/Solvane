//! Which way somebody faces who may stand on a floor, a wall or a ceiling.
//! A heading is one number of degrees, as everywhere in the game, and is
//! read against the frame of the surface underfoot. The frame follows from
//! the up alone, so a friend's screen needs nothing but the place and the
//! number; whoever walks over a curve has the number corrected for the turn
//! of the frame (`carried`), so that straight on stays straight on.
use engine::{flat::yaw_of, prelude::*};

/// No frame can follow every up without a point where it breaks. This one
/// breaks at the far top corner of Ada's room, where nobody walks by chance,
/// and never on a floor, a wall or the arch.
const BREAKS: Vec3 = Vec3::new(-1., -1., 1.);
/// How fast a view may tip over (degrees a second), as Engine's walkers do.
const TIPS: f32 = 180.;

/// Turns a Y-up heading or velocity onto the surface whose up this is. On
/// level ground it changes nothing.
pub fn walking_frame(up: Vec3) -> Quat {
    let calm = -BREAKS.normalize();
    Quat::from_rotation_arc(calm, up) * Quat::from_rotation_arc(Vec3::Y, calm)
}

/// How a body faces that stands along `up` with this heading.
pub fn standing(up: Vec3, yaw_deg: f32) -> Quat {
    walking_frame(up) * Quat::from_rotation_y(yaw_deg.to_radians())
}

/// How many degrees a heading changes when the up goes from one to the other
/// and whoever has it turns no more than that.
pub fn carried(from: Vec3, to: Vec3) -> f32 {
    if from == to {
        return 0.;
    }
    let ahead = Quat::from_rotation_arc(from, to) * (walking_frame(from) * Vec3::Z);
    yaw_of(walking_frame(to).inverse() * ahead)
}

/// The up somebody is seen with, frame by frame: the surface's own, never
/// tipping faster than a body does.
#[derive(Clone, Copy, Debug)]
pub struct Upright(Vec3);

impl Default for Upright {
    fn default() -> Self {
        Self(Vec3::Y)
    }
}

impl Upright {
    pub fn up(self) -> Vec3 {
        self.0
    }

    /// Put down here at once: headings are read against this surface already.
    pub fn put(&mut self, up: Vec3) {
        self.0 = up;
    }

    /// Follows the surface. What to add to every heading that is read against
    /// it. Outside (`None`) it is upright at once and headings stay: one
    /// walks out on level ground, or was put somewhere else.
    #[must_use]
    pub fn follow(&mut self, surface: Option<Vec3>, dt: f32) -> f32 {
        let before = self.0;
        self.0 = match surface {
            None => {
                self.0 = Vec3::Y;
                return 0.;
            }
            Some(up) => {
                let most = TIPS.to_radians() * dt;
                let angle = before.angle_between(up);
                if angle <= most {
                    up
                } else {
                    // Straight over the head: any axis across it will do.
                    let axis = before.cross(up).try_normalize();
                    let axis = axis.unwrap_or_else(|| before.any_orthonormal_vector());
                    (Quat::from_axis_angle(axis, most) * before).normalize()
                }
            }
        };
        carried(before, self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wherever the way leads, the heading that was corrected on it points
    /// where the walker went on looking, also hard by the frame's break.
    #[test]
    fn a_heading_is_carried_and_never_turned() {
        let ring = |tilt: Vec3, i: i32| {
            let round = Quat::from_axis_angle(tilt.normalize(), i as f32 * 0.02);
            round * tilt.normalize().any_orthonormal_vector()
        };
        for tilt in [
            Vec3::Z,
            Vec3::X,
            Vec3::new(1., 0.3, -0.4),
            Vec3::new(1., -1., 0.001),
        ] {
            let (mut up, mut yaw) = (ring(tilt, 0), 40.);
            let mut facing = standing(up, yaw) * Vec3::Z;
            for i in 1..=314 {
                let next = ring(tilt, i);
                yaw += carried(up, next);
                let now = standing(next, yaw) * Vec3::Z;
                assert!(
                    now.dot(next).abs() < 0.001 && now.dot(facing) > 0.9997,
                    "{tilt} {i}"
                );
                (up, facing) = (next, now);
            }
        }
        assert!(walking_frame(Vec3::Y).angle_between(Quat::IDENTITY) < 0.001);
    }

    #[test]
    fn a_view_tips_over_smoothly_and_rights_itself_outside() {
        let mut upright = Upright::default();
        let mut last = Vec3::Y;
        for _ in 0..70 {
            let _ = upright.follow(Some(Vec3::NEG_Y), 1. / 60.);
            assert!(upright.up().angle_between(last) < 0.06);
            last = upright.up();
        }
        assert!(last.y < -0.999);
        let _ = upright.follow(None, 1. / 60.);
        assert_eq!(upright.up(), Vec3::Y);
    }
}
