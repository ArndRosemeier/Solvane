//! The one source of randomness for the music: seeded, so the same seed and the
//! same player choices give the same notes. `fork(label)` gives an independent
//! stream from the seed and the label only, never from how much was drawn, so one
//! song drawing more numbers does not reshuffle the others.

/// 32-bit FNV-1a with a murmur3 finish, mixed with a seed.
pub fn hash32(text: &str, seed: u32) -> u32 {
    let mut h = seed ^ 0x811c_9dc5;
    for b in text.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h
}

#[derive(Clone, Debug)]
pub struct Rng {
    seed: u32,
    state: u32,
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            state: if seed == 0 { 0x9e37_79b9 } else { seed },
        }
    }

    /// Uniform in [0, 1). mulberry32.
    pub fn unit(&mut self) -> f32 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) >> 8) as f32 / 16_777_216.0
    }

    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.unit()
    }

    /// Uniform integer in [min, max], both inclusive.
    pub fn int(&mut self, min: i32, max: i32) -> i32 {
        min + (self.unit() * (max - min + 1) as f32).floor() as i32
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    /// Symmetric in [-amount, amount).
    pub fn jitter(&mut self, amount: f32) -> f32 {
        (self.unit() * 2.0 - 1.0) * amount
    }

    /// One of `items`. Panics on an empty list: callers pass tables that are checked at load.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        assert!(!items.is_empty(), "Rng::pick on an empty list");
        &items[((self.unit() * items.len() as f32) as usize).min(items.len() - 1)]
    }

    /// Index into `weights`, with probability proportional to each weight.
    pub fn weighted(&mut self, weights: &[f32]) -> usize {
        let total: f32 = weights.iter().map(|w| w.max(0.0)).sum();
        assert!(total > 0.0, "Rng::weighted without a positive weight");
        let mut r = self.unit() * total;
        for (i, w) in weights.iter().enumerate() {
            r -= w.max(0.0);
            if r < 0.0 {
                return i;
            }
        }
        weights.len() - 1
    }

    /// The value of the chosen `(value, weight)` pair.
    pub fn weighted_of<T: Copy>(&mut self, pairs: &[(T, f32)]) -> T {
        let w: Vec<f32> = pairs.iter().map(|p| p.1).collect();
        pairs[self.weighted(&w)].0
    }

    pub fn fork(&self, label: &str) -> Rng {
        Rng::new(hash32(label, self.seed))
    }
}
