//! Seeded hashing and 2D gradient noise. Pure and the same on every
//! machine, so one seed is one world.

pub use solvane_base::ease::smoothstep;
use solvane_base::rng::mix64;
pub use solvane_base::rng::{unit_of_u64 as unit, Rng};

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

fn grad(seed: u64, ix: i64, iz: i64, dx: f32, dz: f32) -> f32 {
    let a = unit(hash3(seed, ix, iz)) * std::f32::consts::TAU;
    a.cos() * dx + a.sin() * dz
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
