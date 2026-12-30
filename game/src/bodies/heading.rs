//! Which way a body looks while it moves. The fight turns whom it means at
//! once, twenty times a second; a body comes round to it with its own weight.
//! Everything that is drawn at a heading of the game's own turns by this.

/// How fast a body comes round, over how far it still has to (a second), how
/// fast at most (degrees a second), and how soon it gets there (a second a
/// second): it sets off within a few frames, never from one to the next.
const EAGER: f32 = 14.0;
const FASTEST: f32 = 540.0;
const SETS_OFF: f32 = 8000.0;
/// A body this tall (m) turns like that; a taller one more slowly, as a long
/// pendulum swings more slowly than a short one: a dragon takes twice as long.
const MAN_M: f32 = 1.8;

/// A heading and how fast it turns (degrees).
#[derive(Clone, Copy, Debug)]
pub struct Heading {
    deg: f32,
    turning: f32,
    /// How quick it is, over a man (1 or less).
    quick: f32,
}

impl Heading {
    pub fn new(deg: f32) -> Self {
        Heading { deg, turning: 0.0, quick: 1.0 }
    }

    /// Turns as a body so tall does.
    pub fn tall(mut self, tall_m: f32) -> Self {
        self.quick = (MAN_M / tall_m.max(MAN_M)).sqrt();
        self
    }

    /// Looks this way at once (it was put somewhere else).
    pub fn face(&mut self, deg: f32) {
        (self.deg, self.turning) = (deg, 0.0);
    }

    /// The surface underfoot turned the frame it is read against, not the
    /// body (`thirteenth_hour::carried`).
    pub fn carry(&mut self, by_deg: f32) {
        self.deg += by_deg;
    }

    pub fn deg(self) -> f32 {
        self.deg
    }

    /// Goes on toward `to_deg`, the short way round.
    pub fn turn(&mut self, to_deg: f32, dt: f32) -> f32 {
        if dt > 0.0 {
            let left = engine::angle::turn_deg(self.deg, to_deg);
            // As fast as it can still stop in time, and never past it.
            let sets_off = SETS_OFF * self.quick * self.quick;
            let brakes = (sets_off * left.abs()).sqrt();
            let want = (left.abs() * EAGER * self.quick).min(brakes).min(FASTEST * self.quick).copysign(left);
            self.turning += (want - self.turning).clamp(-sets_off * dt, sets_off * dt);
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

    #[test]
    fn a_dragon_comes_round_more_slowly_than_a_man() {
        let takes = |tall_m: f32| {
            let mut h = Heading::new(0.0).tall(tall_m);
            (0..600).take_while(|_| engine::angle::turn_deg(h.turn(180.0, 1.0 / 60.0), 180.0).abs() > 5.0).count()
        };
        let (man, dragon) = (takes(1.8), takes(7.2));
        assert!(dragon as f32 > man as f32 * 1.7 && dragon < 90, "{man} and {dragon} frames");
    }
}
