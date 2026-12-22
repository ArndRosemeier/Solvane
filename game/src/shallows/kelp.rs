//! Long ribbons in the green shallows, pale sea fans at the last light.
//! +X is down-current. The foot stays planted as the whole tuft sways.
use super::reef::turned;
use crate::towns::architecture::{panel, rib, sheet};
use engine::prelude::*;
use solvane_base::rng::Rng;
use std::f32::consts::{PI, TAU};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

fn radial(a: f32) -> Vec3 {
    X * a.cos() + Z * a.sin()
}

/// The older blades sag out from the base. The newest reach almost
/// straight up. Each has a raised midrib, rolled edges and a fine tip.
fn ribbon(
    m: &mut Mesh,
    rng: &mut Rng,
    palette: [Color; 3],
    age: f32,
    a: f32,
    height: f32,
) -> EngineResult<()> {
    let dir = radial(a);
    let dark = palette[0];
    let green = palette[1].lerp(palette[2], rng.range([0., 0.3]));
    let phase = rng.range([0., TAU]);
    let bend = rng.range([0.29, 0.52]);
    let width = rng.range([0.087, 0.141]);
    let length = height * (1. - age * age * 0.68);
    let section = |t: f32| {
        let arc = (PI * t).sin();
        let angle = phase + t * TAU * 1.63;
        let twist = radial(a + 1.35 + 0.68 * angle.sin() + 0.47 * t);
        let normal = Y.cross(twist);
        let out = 0.052 + (0.075 + age * 0.36) * (1.57 * t).sin();
        let center = Y * (length * t - 0.034)
            + dir * out
            + X * (t * t * bend + angle.sin() * t * 0.135)
            + Z * (0.092 * t * (angle * 0.75).cos());
        let w = width * (0.065 + arc.max(0.).powf(0.52));
        let frill = 0.22 * (t * TAU * 5.45 + phase).sin();
        let edge = |side: f32| {
            center
                + w * (twist * side * (1. + side * frill) + normal * (0.27 + side * frill * 1.31)
                    - Y * frill.abs())
        };
        [edge(-1.), center, edge(1.)]
    };
    let mut before = section(0.);
    for i in 1..=20 {
        let t = i as f32 / 20.;
        let now = section(t);
        let color = dark
            .lerp(green, (t * 3.).min(1.))
            .lerp(palette[2], 0.42 * t * t);
        for j in 0..2 {
            let shade = if j == 0 {
                color
            } else {
                color.lerp(palette[2], 0.14)
            };
            sheet(m, [before[j], before[j + 1], now[j + 1], now[j]], shade)?;
        }
        before = now;
    }
    Ok(())
}

pub(super) fn model(seed: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(seed);
    let colors = match seed % 5 {
        2 => [rgb(68, 25, 48), rgb(163, 49, 61), rgb(240, 118, 67)],
        3 => [rgb(60, 43, 20), rgb(141, 95, 34), rgb(243, 192, 71)],
        _ => [rgb(15, 60, 45), rgb(69, 127, 45), rgb(197, 218, 58)],
    };
    let phase = rng.range([0., TAU]);
    let height = rng.range([2.51, 2.95]);
    for i in 0..7 {
        let a = phase + i as f32 * 2.4 + rng.range([-0.16, 0.16]);
        let dir = radial(a);
        rib(
            &mut m,
            [
                (dir * 0.05 + Y * 0.11, 0.031),
                (dir * 0.116 + Y * 0.067, 0.028),
                (dir * 0.195 - Y * 0.112, 0.016),
            ],
            colors[0],
        )?;
        ribbon(&mut m, &mut rng, colors, i as f32 / 6., a, height)?;
    }
    Ok(m)
}

// Fractured, interlocking basalt. Fit each shoulder to the same tilted
// plane as its crown, then break a few chips out of the lip.
fn basalt(m: &mut Mesh, foot: Vec3, r: f32, h: f32, phase: f32) -> EngineResult<()> {
    let dark = rgb(23, 31, 45);
    let blue = rgb(48, 65, 84);
    let top = rgb(77, 98, 105);
    turned(
        m,
        7,
        &[
            (r * 0.91, -0.36, dark),
            (r * 1.06, 0.14, blue),
            (r, h - 0.12, dark),
            (r * 0.91, h - 0.05, blue),
            (r * 0.77, h, top),
        ],
        |p, a| {
            let split = 1. + 0.106 * (a * 4. + phase).sin();
            let y = p.y + p.x * 0.23 - p.z * 0.093 + (3. * a + phase).cos() * 0.039;
            foot + Vec3::new(p.x * split + 0.089 * p.y, y, p.z * split)
        },
    )
}

/// A ghostly white skeleton grows back in paler ivory at the outer
/// tips. Forking fingers carry fine, uneven combs of side branches.
fn colony(m: &mut Mesh, root: Vec3, axis: Vec3, scale: f32) -> EngineResult<()> {
    let blue = rgb(112, 164, 188);
    let pearl = rgb(242, 236, 206);
    let normal = axis.cross(Y);
    let base = root + Y * (0.176 * scale);
    rib(m, [(root, 0.065 * scale), (base, 0.037 * scale)], blue)?;
    for i in -5..=5 {
        let t = i as f32 / 5.;
        let a = t * 1.17;
        let dir = Y * a.cos() + axis * a.sin();
        let side = axis * a.cos() - Y * a.sin();
        let len = scale * (0.748 + 0.07 * (i as f32 * 2.843).sin());
        let at = |q: f32| {
            base + dir * q * len
                + axis * t * q * 0.073 * scale
                + normal * (0.091 * scale * q * (q * 7. + t * 9.).sin())
        };
        let branch = [at(0.), at(0.32), at(0.53), at(0.72), at(0.9), at(1.)];
        rib(
            m,
            std::array::from_fn::<_, 6, _>(|j| (branch[j], (0.024 - j as f32 * 0.0037) * scale)),
            blue.lerp(pearl, 0.72),
        )?;
        for j in 1..5 {
            let q = j as f32 / 5.;
            let s = if (j as i32 + i) % 2 == 0 { 1. } else { -1. };
            let from = branch[j];
            let joint = from + (side * s * 0.055 + dir * 0.042) * scale;
            let tip = joint + (dir * 0.077 + side * s * 0.022 + normal * t * 0.056) * scale;
            rib(
                m,
                [
                    (from, 0.012 * scale),
                    (joint, 0.009 * scale),
                    (tip, 0.004 * scale),
                ],
                pearl,
            )?;
            // Small scalloped lips, wide enough to catch sparse blue light.
            panel(
                m,
                [joint, tip, tip - (side * s * 0.026 + dir * 0.031) * scale],
                pearl.lerp(blue, q * 0.21),
            )?;
        }
    }
    Ok(())
}

pub(super) fn fan() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.set_surface_material(SurfaceMaterial::STONE.with_variation(119., 4.));
    basalt(&mut m, Vec3::new(-0.15, 0., 0.), 0.56, 0.561, 2.1)?;
    basalt(&mut m, Vec3::new(0.491, -0.1, 0.137), 0.314, 0.56, 1.4)?;
    basalt(&mut m, Vec3::new(-0.514, -0.08, -0.281), 0.293, 0.47, 0.2)?;
    colony(&mut m, Vec3::new(-0.079, 0.447, -0.092), radial(0.17), 1.)?;
    colony(&mut m, Vec3::new(0.527, 0.365, 0.19), radial(1.71), 0.55)?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kelp_and_fan_fit_their_dive_lane() {
        for seed in 0..5 {
            let mesh = model(seed).unwrap();
            let (lo, hi) = mesh.bounds().unwrap();
            assert!(
                lo.y < -0.07 && (2.45..2.95).contains(&hi.y),
                "{seed}: {lo:?} .. {hi:?}"
            );
            let built = mesh.build();
            assert!(built.triangle_count() < 1400);
            assert!(built.positions.iter().all(|p| p.x.hypot(p.z) < 1.17));
        }
        let mesh = fan().unwrap();
        let (lo, hi) = mesh.bounds().unwrap();
        assert!(
            lo.y < -0.23 && (1.2..1.5).contains(&hi.y),
            "{lo:?} .. {hi:?}"
        );
        assert!(mesh.build().positions.iter().all(|p| p.x.hypot(p.z) < 1.));
    }
}
