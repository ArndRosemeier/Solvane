//! The view trembles when a foot of somebody very large comes down near by
//! (`sounds::Footfall`): a knock and its echo, a few centimetres at most.

/// How far the view is knocked beside such a foot (m), how fast it swings (a second), and how
/// soon that dies away.
const KNOCK_M: f32 = 0.035;
const SWINGS: f32 = 9.0;
const FADES: f32 = 7.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tremble {
    felt: f32,
    since_s: f32,
}

impl Tremble {
    /// A foot came down, and so much of it is felt here (0 to 1).
    pub fn foot(&mut self, felt: f32) {
        if felt >= self.left() {
            *self = Tremble { felt: felt.min(1.0), since_s: 0.0 };
        }
    }

    fn left(self) -> f32 {
        self.felt * (-FADES * self.since_s).exp()
    }

    /// How far the eye is off its place now (m, along the up), `dt` after the last time.
    pub fn after(&mut self, dt: f32) -> f32 {
        self.since_s += dt;
        KNOCK_M * self.left() * (std::f32::consts::TAU * SWINGS * self.since_s).sin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_knock_is_small_and_dies_away_and_the_nearer_foot_counts() {
        let mut t = Tremble::default();
        assert_eq!(t.after(0.1), 0.0);
        t.foot(1.0);
        let swing: Vec<f32> = (0..60).map(|_| t.after(1.0 / 60.0).abs()).collect();
        assert!(swing.iter().all(|m| *m <= KNOCK_M) && swing[..6].iter().any(|m| *m > KNOCK_M * 0.4));
        assert!(swing[50..].iter().all(|m| *m < KNOCK_M * 0.01));
        t.foot(0.8);
        let near = t;
        t.foot(0.2);
        assert_eq!(t, near);
    }
}
