//! Which of many circles on the ground may hold a point.
//!
//! The land asks at millions of points whether something is trodden, dug or
//! kept clear there, and nearly every answer is no. Going through every
//! circle of the continent for each point was a quarter of the time the ground
//! maps took (2026-12-27); this looks at those filed under the point's square.
use std::collections::HashMap;

/// Side of a square, metres: a few camps wide.
const SQUARE_M: f32 = 64.0;

/// Circles filed by the squares they touch, named by their number.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nearby {
    squares: HashMap<(i32, i32), Vec<u32>>,
}

fn square(v: f32) -> i32 {
    (v / SQUARE_M).floor() as i32
}

impl Nearby {
    /// File circles `[x, z, radius]`, in their order.
    pub fn new(circles: impl IntoIterator<Item = [f32; 3]>) -> Self {
        let mut squares: HashMap<_, Vec<u32>> = HashMap::new();
        for (i, [x, z, r]) in circles.into_iter().enumerate() {
            for sz in square(z - r)..=square(z + r) {
                for sx in square(x - r)..=square(x + r) {
                    squares.entry((sx, sz)).or_default().push(i as u32);
                }
            }
        }
        Self { squares }
    }

    /// The numbers of the circles that may hold (x, z), in their order: every
    /// one that does is among them.
    pub fn at(&self, x: f32, z: f32) -> impl Iterator<Item = usize> + '_ {
        let filed = self.squares.get(&(square(x), square(z)));
        filed.into_iter().flatten().map(|i| *i as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_base::{flat, rng::SplitMix64};

    #[test]
    fn every_circle_that_holds_a_point_is_found_in_order() {
        let mut dice = SplitMix64::new(7);
        let mut roll = |span: f32| (dice.unit() - 0.5) * span;
        let circles: Vec<[f32; 3]> = (0..60).map(|_| [roll(900.0), roll(900.0), 2.0 + roll(1.0).abs() * 180.0]).collect();
        let near = Nearby::new(circles.iter().copied());
        let mut held = 0;
        for _ in 0..500 {
            let (x, z) = (roll(1100.0), roll(1100.0));
            let inside = |i: &usize| flat::dist([x, z], [circles[*i][0], circles[*i][1]]) <= circles[*i][2];
            let all: Vec<usize> = (0..circles.len()).filter(inside).collect();
            assert_eq!(near.at(x, z).filter(inside).collect::<Vec<_>>(), all);
            held += all.len();
        }
        assert!(held > 100, "the circles were hardly asked for ({held})");
    }
}
