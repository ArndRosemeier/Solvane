//! Seeded hashing and 2D gradient noise. Pure and the same on every
//! machine, so one seed is one world.

pub use solvane_base::ease::smoothstep;
use solvane_base::rng::mix64;
pub use solvane_base::rng::{unit_of_u64 as unit, Rng};

use std::cell::Cell;

/// A 64-bit hash of a seed and two cell coordinates.
pub fn hash3(seed: u64, a: i64, b: i64) -> u64 {
    mix64(
        seed ^ (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F),
    )
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Lattice points whose direction a thread keeps (a power of two).
const DIRECTIONS: usize = 1 << 12;

/// One kept direction: which of the 2^24 it is, plus one (0: none), its
/// cosine and its sine.
type Direction = Cell<(u32, f32, f32)>;

thread_local! {
    static KEPT: [Direction; DIRECTIONS] = const { [const { Cell::new((0, 0.0, 0.0)) }; DIRECTIONS] };
}

/// The direction [`unit`] of a hash stands for, as (cos, sin). Neighbouring
/// points ask for the same few lattice points again and again, and a sine
/// costs more than all the rest of the noise.
fn direction(h: u64) -> (f32, f32) {
    let which = (h >> 40) as u32 + 1;
    KEPT.with(|kept| {
        let slot = &kept[which as usize % DIRECTIONS];
        let (known, cos, sin) = slot.get();
        if known == which {
            return (cos, sin);
        }
        let a = unit(h) * std::f32::consts::TAU;
        let (cos, sin) = (a.cos(), a.sin());
        slot.set((which, cos, sin));
        (cos, sin)
    })
}

fn grad(seed: u64, ix: i64, iz: i64, dx: f32, dz: f32) -> f32 {
    let (cos, sin) = direction(hash3(seed, ix, iz));
    cos * dx + sin * dz
}

/// Gradient noise, about -0.7..0.7.
pub fn noise2(seed: u64, x: f32, z: f32) -> f32 {
    let (fx, fz) = (x.floor(), z.floor());
    let (ix, iz) = (fx as i64, fz as i64);
    let (dx, dz) = (x - fx, z - fz);
    let n00 = grad(seed, ix, iz, dx, dz);
    let n10 = grad(seed, ix + 1, iz, dx - 1.0, dz);
    let n01 = grad(seed, ix, iz + 1, dx, dz - 1.0);
    let n11 = grad(seed, ix + 1, iz + 1, dx - 1.0, dz - 1.0);
    let (u, v) = (fade(dx), fade(dz));
    let a = n00 + (n10 - n00) * u;
    let b = n01 + (n11 - n01) * u;
    a + (b - a) * v
}

/// Fractal sum, scaled to about -1..1.
pub fn fbm2(seed: u64, x: f32, z: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 1.0, 1.0, 0.0);
    for o in 0..octaves.max(1) {
        sum += amp * noise2(seed.wrapping_add(o as u64 * 7919), x * freq, z * freq);
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    (sum / norm) * 1.4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_direction_is_the_direction() {
        let mut rng = Rng::new(3);
        // Few hashes asked often and many that push each other out.
        let hashes: Vec<u64> = (0..DIRECTIONS as u64 * 3).map(|_| rng.next_u64()).collect();
        for h in hashes.iter().chain(&hashes[..64]).chain(&hashes[..64]) {
            let a = unit(*h) * std::f32::consts::TAU;
            assert_eq!(direction(*h), (a.cos(), a.sin()));
        }
    }
}
