//! How a body under water lies along its way: head first down a dive and up
//! again, level when it swims level, upright when it stops.

use super::heading::Heading;
use engine::glam::Vec3;

/// How fast the way it goes counts (a second). Another player's place comes
/// twenty times a second, so the way between two frames shakes.
const SETTLES: f32 = 5.0;
/// Slower than this (m/s) there is no way to lie along: it treads water.
const GOES_MPS: f32 = 0.35;
/// The steepest a body tilts (degrees).
const STEEPEST_DEG: f32 = 75.0;

/// The tilt of one swimmer.
#[derive(Clone, Copy, Debug)]
pub struct Tilt {
    way: Vec3,
    deg: Heading,
}

impl Default for Tilt {
    fn default() -> Self {
        Tilt { way: Vec3::ZERO, deg: Heading::new(0.0) }
    }
}

impl Tilt {
    /// Comes round to `velocity` (m/s) while `diving` (alive, the head under
    /// water), and back to level otherwise.
    pub fn follow(&mut self, velocity: Vec3, diving: bool, dt: f32) {
        let way = if diving { velocity } else { Vec3::ZERO };
        self.way += (way - self.way) * (1.0 - (-dt * SETTLES).exp());
        let along = self.way.x.hypot(self.way.z);
        let to = if diving && self.mps() > GOES_MPS {
            self.way.y.atan2(along).to_degrees().clamp(-STEEPEST_DEG, STEEPEST_DEG)
        } else {
            0.0
        };
        self.deg.turn(to, dt);
    }

    /// How fast it swims, down and up as well as along (m/s).
    pub fn mps(self) -> f32 {
        self.way.length()
    }

    /// For `Place::with_pitch_deg`, which tips the face down.
    pub fn pitch_deg(self) -> f32 {
        -self.deg.deg()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::prelude::Place;

    const DT: f32 = 1.0 / 60.0;

    fn swims(t: &mut Tilt, v: Vec3, s: f32) -> f32 {
        for _ in 0..(s / DT) as usize {
            t.follow(v, true, DT);
        }
        t.pitch_deg()
    }

    #[test]
    fn a_diver_goes_head_first_and_comes_level_again() {
        let mut t = Tilt::default();
        let down = swims(&mut t, Vec3::new(0.0, -2.0, 2.0), 2.0);
        assert!((down - 45.0).abs() < 1.0, "{down}");
        let ahead = Place::new(0.0, 0.0, 0.0).with_pitch_deg(down).to_matrix().transform_vector3(Vec3::Z);
        assert!(ahead.y < -0.6 && ahead.z > 0.6, "head first down: {ahead}");
        assert!(swims(&mut t, Vec3::new(0.0, 2.0, 2.0), 2.0) < -44.0);
        assert!((swims(&mut t, Vec3::NEG_Y * 3.0, 2.0) - STEEPEST_DEG).abs() < 0.5);
        assert!(swims(&mut t, Vec3::Z * 3.0, 2.0).abs() < 1.0);
        swims(&mut t, Vec3::new(0.0, -2.0, 2.0), 2.0);
        for _ in 0..60 {
            t.follow(Vec3::new(0.0, -2.0, 2.0), false, DT);
        }
        assert!(t.pitch_deg().abs() < 0.5, "out of the water it stands");
    }

    /// Another player's place moves on in steps, twenty a second.
    #[test]
    fn a_way_told_in_steps_does_not_shake_the_body() {
        let (mut t, mut y) = (Tilt::default(), 0.0f32);
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for frame in 0..240 {
            let told = -((frame / 3) as f32) * 0.1;
            let next = y + (told - y) * (1.0 - (-DT * 12.0).exp());
            t.follow(Vec3::new(0.0, (next - y) / DT, 2.0), true, DT);
            y = next;
            if frame > 120 {
                (low, high) = (low.min(t.pitch_deg()), high.max(t.pitch_deg()));
            }
        }
        assert!(high - low < 1.0 && low > 40.0, "{low} to {high}");
    }
}
