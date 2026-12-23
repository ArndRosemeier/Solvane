//! Reusable, metre-scale pieces for the shallows. The plants pivot at sand level.
//! All the rock's colonies grow from the same shelf, so the entire outcrop
//! can be instanced as a single mesh.
use crate::towns::architecture::{panel, rib, sheet};
use engine::prelude::*;
use solvane_base::rng::Rng;
use std::f32::consts::TAU;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

fn radial(angle: f32) -> Vec3 {
    X * angle.cos() - Z * angle.sin()
}

/// Close a stack of coloured rings. Each course can follow the same folds
/// through the body, even when the profile turns back into a hollow lip.
pub(crate) fn turned(
    mesh: &mut Mesh,
    sides: usize,
    profile: &[(f32, f32, Color)],
    warp: impl Fn(Vec3, f32) -> Vec3,
) -> EngineResult<()> {
    let mut previous = Vec::new();
    for (row, &(radius, height, color)) in profile.iter().enumerate() {
        let mut ring = Vec::with_capacity(sides);
        let mut center = Vec3::ZERO;
        for i in 0..sides {
            let a = TAU * i as f32 / sides as f32;
            let p = warp(radial(a) * radius + Y * height, a);
            let id = mesh.add_point(p)?;
            mesh.set_point_color(id, color)?;
            ring.push(id);
            center += p;
        }
        let cap = if row == 0 || row + 1 == profile.len() {
            let id = mesh.add_point(center / sides as f32)?;
            mesh.set_point_color(id, color)?;
            Some(id)
        } else {
            None
        };
        for i in 0..sides {
            let j = (i + 1) % sides;
            if row > 0 {
                mesh.add_quad(previous[i], previous[j], ring[j], ring[i])?;
            }
            if let Some(id) = cap {
                if row == 0 {
                    mesh.add_triangle(id, ring[j], ring[i])?;
                } else {
                    mesh.add_triangle(id, ring[i], ring[j])?;
                }
            }
        }
        previous = ring;
    }
    Ok(())
}

/// Several small crowns. Long leaves stream with the current (+X), the short
/// outer ones arch back to the sand. Red weed stays below the green canopy.
pub(crate) fn grass(seed: u64) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let mut rng = Rng::new(seed);
    let weed = rng.chance(0.55);
    for crown in 0..3 {
        let red = weed && crown == 2;
        let root = radial(crown as f32 * TAU / 3.) * rng.range([0.06, 0.13]) - Y * 0.075;
        let (base, mid, light) = if red {
            (rgb(78, 26, 42), rgb(172, 49, 48), rgb(242, 120, 71))
        } else {
            (rgb(21, 60, 42), rgb(85, 145, 49), rgb(192, 213, 74))
        };
        let phase = rng.range([0., TAU]);
        for leaf in 0..7 {
            let angle = phase + leaf as f32 * 2.4 + rng.range([-0.3, 0.3]);
            let lean = leaf as f32 / 6.;
            let h = rng.range([0.39, 0.515]) * if red { 0.59 } else { 1. };
            let reach = radial(angle) * (0.055 + lean * 0.15) + X * 0.072;
            let width = rng.range([0.011, 0.021]) * if red { 1.4 } else { 1. };
            let half = Y.cross(radial(angle)) * width;
            let p = root + radial(angle) * 0.025;
            let elbow = p + reach * 0.14 + Y * h * (0.45 - lean * 0.13);
            let bow = p + reach * 0.53 + Y * h * (0.82 - lean * 0.25);
            let tip = p + reach + Y * h * (1. - lean * 0.61);
            let edge = Y.cross(radial(angle + 0.6)) * width * 0.72;
            let c = mid.lerp(light, rng.range([0., 0.54]));
            sheet(
                &mut mesh,
                [p - half, p + half, elbow + half, elbow - half],
                base.lerp(c, 0.4),
            )?;
            sheet(
                &mut mesh,
                [elbow - half, elbow + half, bow + edge, bow - edge],
                c,
            )?;
            panel(
                &mut mesh,
                [bow - edge, bow + edge, tip],
                c.lerp(light, 0.56),
            )?;
        }
    }
    Ok(mesh)
}

/// The forks spread in a fan, with the youngest, pale growth at their ends.
fn fan(mesh: &mut Mesh, rng: &mut Rng, root: Vec3) -> EngineResult<()> {
    let plane = radial(rng.range([-0.56, 0.56]));
    // Narrow, stout red fingers and finer orange fans share the same fork.
    let fan = rng.chance(0.5);
    let (arms, width, radius, red) = if fan {
        (3, 0.35, 0.016, rgb(227, 89, 29))
    } else {
        (2, 0.22, 0.029, rgb(183, 41, 46))
    };
    let tip = red.lerp(rgb(255, 184, 107), 0.62);
    let fork = root + Y * 0.14;
    rib(mesh, [(root, 0.049), (fork, 0.029)], red)?;
    for n in -arms..=arms {
        let spread = n as f32 / arms as f32;
        let reach = plane * spread * width;
        let rise = Y * (rng.range([0.32, 0.385]) - spread.abs() * 0.17);
        let bend = fork + reach * 0.54 + rise * 0.39;
        let split = fork + reach * 0.84 + rise * 0.67 + Z * rng.range([-0.06, 0.06]);
        let end = fork + reach + rise;
        rib(
            mesh,
            [
                (fork, radius),
                (bend, radius * 0.85),
                (split, radius * 0.68),
                (end, radius * 0.44),
            ],
            red,
        )?;
        for (start, side) in [(bend, -1.), (split, 1.)] {
            let twig = start + plane * (side * 0.046) + Y * 0.045 + Z * rng.range([-0.046, 0.046]);
            rib(
                mesh,
                [(start, 0.011), (twig, 0.009), (twig + Y * 0.044, 0.005)],
                tip,
            )?;
        }
    }
    Ok(())
}

fn sponges(mesh: &mut Mesh, rng: &mut Rng, root: Vec3) -> EngineResult<()> {
    let count = rng.count([2, 4]);
    for n in 0..count {
        let out = radial(n as f32 * TAU / count as f32);
        let h = rng.range([0.24, 0.39]);
        let r = rng.range([0.037, 0.062]);
        let violet = rgb(99, 56, 119).lerp(rgb(166, 96, 182), rng.f32());
        let lip = rgb(222, 164, 220);
        turned(
            mesh,
            7,
            &[
                (0.85, 0., rgb(60, 39, 73)),
                (1., 0.63, violet),
                (0.87, 0.96, violet),
                (0.73, 1., lip),
                (0.54, 0.98, lip),
                (0.46, 0.76, rgb(41, 20, 52)),
            ],
            |p, _| root + p * Vec3::new(r, h, r) + out * (0.053 + p.y * 0.076),
        )?;
    }
    Ok(())
}

pub(crate) fn outcrop(seed: u64) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let mut rng = Rng::new(seed);
    let phase = rng.range([0., TAU]);
    let dark = rgb(39, 51, 61);
    let crust = rgb(72, 97, 82).lerp(rgb(137, 120, 83), rng.f32());
    turned(
        &mut mesh,
        14,
        &[
            (0.69, -0.10, dark),
            (0.63, 0.12, rgb(65, 73, 76)),
            (0.57, 0.19, dark),
            (0.58, 0.29, rgb(70, 83, 91)),
            (0.43, 0.36, crust),
            (0.18, 0.38, rgb(75, 96, 84)),
        ],
        |p, a| {
            let fold = (a * 5. + phase).sin() + 0.6 * (a * 3. - phase).cos();
            Vec3::new(
                p.x * (1. + 0.10 * fold),
                p.y + fold * 0.021,
                p.z * (0.76 + 0.08 * fold),
            )
        },
    )?;
    mesh.set_growth(Growth {
        moss: 0.18,
        lichen: 0.54,
        stains: 0.12,
    })?;

    let side = if rng.chance(0.5) { X } else { -X };
    fan(&mut mesh, &mut rng, Y * 0.26 - side * 0.18 - Z * 0.07)?;
    sponges(&mut mesh, &mut rng, Y * 0.24 + side * 0.23 + Z * 0.05)?;

    // Scalloped plates protrude from the rock face in overlapping steps.
    for i in 0..rng.count([2, 3]) {
        let root = side * (i as f32 - 1.) * 0.22 + Y * (0.15 + i as f32 * 0.081) + Z * 0.39;
        let r = rng.range([0.185, 0.265]);
        let gold = rgb(195, 115, 43).lerp(rgb(220, 159, 49), rng.f32());
        turned(
            &mut mesh,
            14,
            &[
                (0.32, -0.061, rgb(111, 63, 29)),
                (1., 0., gold),
                (0.98, 0.018, rgb(255, 224, 138)),
                (0.76, 0.011, gold),
                (0.23, -0.006, rgb(168, 96, 38)),
            ],
            |p, a| {
                let wave = (5. * a + phase + i as f32).cos();
                root + Vec3::new(p.x * r, p.y + wave * 0.017, p.z * r * (1. + wave * 0.13))
            },
        )?;
    }
    Ok(mesh)
}

/// A riveted harbour float with a tapered cage and a little signal lamp.
/// The dark fouled keel hangs below the waterline at local Y = 0.
pub(super) fn buoy() -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let gold = rgb(234, 162, 34);
    let rim = rgb(255, 213, 106);
    let bronze = rgb(144, 83, 35);
    let iron = rgb(67, 55, 43);
    let verdigris = rgb(42, 91, 83);
    turned(
        &mut mesh,
        16,
        &[
            (0.13, -0.24, verdigris),
            (0.34, -0.14, verdigris),
            (0.41, -0.016, iron),
            (0.42, 0.045, bronze),
            (0.40, 0.068, rim),
            (0.38, 0.171, gold),
            (0.32, 0.254, gold),
            (0.286, 0.27, rim),
            (0.285, 0.302, iron),
            (0.22, 0.316, bronze),
        ],
        |p, _| p,
    )?;
    for n in 0..8 {
        let d = radial(n as f32 * TAU / 8.);
        rib(
            &mut mesh,
            [
                (d * 0.402 + Y * 0.045, 0.018),
                (d * 0.38 + Y * 0.17, 0.014),
                (d * 0.288 + Y * 0.276, 0.011),
            ],
            bronze,
        )?;
        if n % 2 == 0 {
            rib(
                &mut mesh,
                [
                    (d * 0.238 + Y * 0.272, 0.024),
                    (d * 0.087 + Y * 0.979, 0.015),
                ],
                bronze,
            )?;
        }
    }
    mesh.append_translated(&crate::title::torus(0.165, 0.018, 12, 4, gold)?, Y * 0.62)?;
    turned(
        &mut mesh,
        10,
        &[
            (0.093, 0.94, iron),
            (0.135, 0.99, bronze),
            (0.126, 1.016, rim),
            (0.081, 1.04, bronze),
            (0.081, 1.184, bronze),
            (0.123, 1.194, rim),
            (0.126, 1.21, bronze),
            (0.034, 1.288, gold),
            (0.014, 1.35, rim),
        ],
        |p, _| p,
    )?;
    mesh.set_surface_material(SurfaceMaterial {
        metallic: 0.58,
        roughness: 0.37,
        ..SurfaceMaterial::DEFAULT
    });
    let mut lamp = Mesh::new();
    let lens = rgb(255, 215, 100);
    turned(
        &mut lamp,
        10,
        &[
            (0.074, 1.023, lens),
            (0.099, 1.071, rgb(255, 245, 180)),
            (0.098, 1.15, rgb(255, 245, 180)),
            (0.075, 1.19, lens),
        ],
        |p, _| p,
    )?;
    lamp.set_surface_material(SurfaceMaterial {
        emission: 0.8,
        roughness: 0.21,
        ..SurfaceMaterial::DEFAULT
    });
    mesh.append_translated(&lamp, Vec3::ZERO)?;
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_stays_rooted_and_low_enough_to_swim_over() {
        for seed in 0..4 {
            for (mesh, radius, height, budget) in [
                (grass(seed).unwrap(), 0.45, 0.45, 240),
                (outcrop(seed).unwrap(), 0.85, 0.85, 1500),
            ] {
                let (lo, hi) = mesh.bounds().unwrap();
                assert!(lo.y <= -0.06 && hi.y > 0.24 && hi.y <= height);
                let built = mesh.build();
                assert!(built.positions.iter().all(|p| p.x.hypot(p.z) <= radius));
                assert!(built.triangle_count() <= budget);
            }
        }
    }

    #[test]
    fn brass_marker_straddles_the_surface_without_flicker() {
        let mesh = buoy().unwrap();
        let (lo, hi) = mesh.bounds().unwrap();
        assert!(lo.y < -0.2 && hi.y > 1.3);
        engine::zfight::ZFightCheck::new()
            .with("brass buoy", &mesh)
            .run()
            .assert_clean();
    }
}

/// Massive scroll corals. Each cup folds back into a darker bowl. The
/// growing edge is pale, the older underside almost purple in the water.
pub(crate) fn plates(seed: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(seed);
    let dark = rgb(83, 49, 66);
    let rim = rgb(252, 208, 142);
    let coral = rgb(205, 79, 51).lerp(rgb(227, 145, 54), rng.f32());
    let phase = rng.range([0., TAU]);
    turned(
        &mut m,
        13,
        &[
            (0.39, -0.36, dark),
            (0.43, 0.12, dark),
            (0.27, 0.34, coral),
            (0.16, 0.76, dark),
        ],
        |p, a| p + radial(a) * 0.041 * (a * 5. + phase).sin(),
    )?;
    for i in 0..7 {
        let age = i as f32 / 6.;
        let dir = phase + 2.4 * i as f32;
        let root = Y * (0.1 + age * 0.61) + radial(dir) * (0.29 - age * 0.18);
        let width = rng.range([0.45, 0.61]) - 0.13 * age;
        let color = coral.lerp(rim, rng.range([0., 0.22]));
        turned(
            &mut m,
            19,
            &[
                (0.18, -0.095, dark),
                (0.65, 0., coral),
                (1., 0.18, color),
                (0.99, 0.208, rim),
                (0.91, 0.18, color),
                (0.58, 0.07, coral),
                (0.19, 0.035, dark),
            ],
            |p, a| {
                let wave = (6. * a + dir).sin() + 0.52 * (a * 9. - phase).sin();
                let r = width * (1. + wave * 0.07);
                let edge = (a - dir).cos();
                root + Vec3::new(
                    p.x * r,
                    p.y + p.length() * (wave * 0.031 + edge * 0.095),
                    p.z * r,
                ) + radial(dir) * p.length() * 0.16
            },
        )?;
    }
    Ok(m)
}
