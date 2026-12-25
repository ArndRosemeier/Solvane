//! Which way a body looks while it moves. The fight turns whom it means at
//! once, twenty times a second; a body comes round to it with its own weight.
//! Everything that is drawn at a heading of the game's own turns by this.

/// How fast a body comes round, over how far it still has to (a second), how
/// fast at most (degrees a second), and how soon it gets there (a second a
/// second): it sets off within a few frames, never from one to the next.
const EAGER: f32 = 14.0;
const FASTEST: f32 = 540.0;
const SETS_OFF: f32 = 8000.0;

/// A heading and how fast it turns (degrees).
#[derive(Clone, Copy, Debug, Default)]
pub struct Heading {
    deg: f32,
    turning: f32,
}

impl Heading {
    pub fn new(deg: f32) -> Self {
        Heading { deg, turning: 0.0 }
    }

    pub fn deg(self) -> f32 {
        self.deg
    }

    /// Goes on toward `to_deg`, the short way round.
    pub fn turn(&mut self, to_deg: f32, dt: f32) -> f32 {
        if dt > 0.0 {
            let left = engine::angle::turn_deg(self.deg, to_deg);
            // As fast as it can still stop in time, and never past it.
            let brakes = (SETS_OFF * left.abs()).sqrt();
            let want = (left.abs() * EAGER).min(brakes).min(FASTEST).copysign(left);
            self.turning += (want - self.turning).clamp(-SETS_OFF * dt, SETS_OFF * dt);
            let step = self.turning * dt;
            self.deg += if step.abs() > left.abs() && step * left > 0.0 { left } else { step };
        }
        self.deg
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::jitter::Track;
    use engine::glam::Vec3;

    #[test]
    fn a_body_comes_round_soon_and_without_a_jerk() {
        for hz in [30.0f32, 60.0, 144.0] {
            let mut h = Heading::new(170.0);
            let mut track = Track::new(2.0);
            for i in 0..(hz * 2.0) as usize {
                let to = if (i as f32) < hz { 175.0 } else { 0.0 };
                track.step(Vec3::ZERO, h.turn(to, 1.0 / hz), 1.0 / hz);
            }
            assert!(engine::angle::turn_deg(h.deg(), 0.0).abs() < 1.0, "{hz} Hz: at {}", h.deg());
            assert!(track.finds().is_empty(), "{hz} Hz: {:?}", track.finds());
        }
    }
}
