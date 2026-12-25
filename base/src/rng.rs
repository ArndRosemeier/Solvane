//! The one seeded random generator of the rules, the land and the game.
//! Same seed, same fight, same world, same face.

use engine_procgen::rng::SplitMix64;
pub use engine_procgen::rng::{
    hash_bytes, mix64, name_hash, name_hash32, unit_of_u64, xorshift32, xorshift64,
};

/// A stream of numbers from a seed (splitmix64).
#[derive(Debug, Clone)]
pub struct Rng(SplitMix64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self::raw(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    /// The stream of the bare state `state`. Looks (faces, clothes) were
    /// always rolled this way, and a saved face seed must give its face.
    pub fn raw(state: u64) -> Self {
        Self(SplitMix64(state))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0.next_u64()
    }

    /// Uniform in [0, 1).
    pub fn f32(&mut self) -> f32 {
        self.0.unit()
    }

    pub fn range(&mut self, r: [f32; 2]) -> f32 {
        r[0] + (r[1] - r[0]) * self.f32()
    }

    /// A whole number from `r[0]` to `r[1]`, both included.
    pub fn count(&mut self, r: [u32; 2]) -> u32 {
        let span = r[1].saturating_sub(r[0]) + 1;
        r[0] + (self.next_u64() % span as u64) as u32
    }

    /// True with probability `p`. What is certain either way draws nothing.
    pub fn chance(&mut self, p: f32) -> bool {
        p >= 1.0 || (p > 0.0 && self.f32() < p)
    }

    /// A normal draw (mean 0, sd 1), cut at 2.
    pub fn normal(&mut self) -> f32 {
        let (a, b) = (self.f32().max(1e-6), self.f32());
        ((-2.0 * a.ln()).sqrt() * (std::f32::consts::TAU * b).cos()).clamp(-2.0, 2.0)
    }

    /// One of `list`; an empty one gives and draws nothing.
    pub fn pick<'a, T>(&mut self, list: &'a [T]) -> Option<&'a T> {
        if list.is_empty() {
            None
        } else {
            Some(&list[(self.next_u64() % list.len() as u64) as usize])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every world, every item and every face hangs on these numbers.
    #[test]
    fn the_streams_keep_their_numbers() {
        assert_eq!(Rng::raw(0).next_u64(), 0xE220_A839_7B1D_CDAF);
        let golden = 0x9E37_79B9_7F4A_7C15;
        assert_eq!(Rng::new(golden).next_u64(), 0xE220_A839_7B1D_CDAF);
        let mut r = Rng::new(7);
        assert!(r.chance(1.0) && !r.chance(0.0));
        assert_eq!(
            r.next_u64(),
            Rng::new(7).next_u64(),
            "sure things draw nothing"
        );
    }
}
