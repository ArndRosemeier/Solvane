//! Rock surfaces are continuous for walking and sampling across chunk edges,
//! but their slope breaks sharply along joints. Keep this separate from
//! the smooth noise used for soil, vegetation and the large-scale watershed.
use crate::noise::{hash3, unit};

/// Linear interpolation on triangles, with a different diagonal per cell.
/// Along a cell boundary the two samples reduce to the same pair of heights.
/// Shear/rotate the coordinates at the call site for the local strike of a bed.
pub(super) fn plane(seed: u64, x: f32, z: f32) -> f32 {
    let (i, j) = (x.floor() as i64, z.floor() as i64);
    let (u, v) = (x - i as f32, z - j as f32);
    let sample = |a, b| unit(hash3(seed, a, b)) - 0.5;
    let (left, right, t) = if hash3(seed ^ 0x7d31, i, j) & 1 == 0 {
        (i, i + 1, u)
    } else {
        (i + 1, i, 1. - u)
    };
    let a = sample(left, j);
    let b = sample(right, j + 1);
    if t >= v {
        a * (1. - t) + b * v + sample(right, j) * (t - v)
    } else {
        a * (1. - v) + b * t + sample(left, j + 1) * (v - t)
    }
}

/// Fold the rock along a long fault. A second family of oblique joints
/// cuts shorter planar gullies through it. The same cut drives weathering.
pub(super) fn fractures(seed: u64, u: f32, v: f32, h: f32) -> (f32, f32) {
    let joint = plane(seed ^ 0x7e1d, 2.45 * u + 0.53 * v, 1.36 * v - 0.28 * u);
    let cut = plane(
        seed ^ 0xf107,
        3.9 * u - 1.7 * v + h * 0.013,
        2.9 * v + 1.3 * u,
    );
    let rib = (joint * 1.32 + cut * 0.23).abs();
    let fault = (cut * 3.4).clamp(-0.74, 0.46);
    (0.22 - rib + 0.22 * fault, rib + 0.26 * fault)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_are_planar_but_meet_at_visible_joints() {
        let mut creases = 0;
        for i in -12..12 {
            let at = |t| plane(31, i as f32 + t, -0.5);
            // Whichever diagonal was chosen passes through the centre.
            assert!((at(0.1) - 2. * at(0.25) + at(0.4)).abs() < 0.00001);
            assert!((at(-0.0001) - at(0.0001)).abs() < 0.00021);
            if (at(0.25) - 2. * at(0.5) + at(0.75)).abs() > 0.08 {
                creases += 1;
            }
        }
        assert!(creases >= 8);
    }
}
