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

/// Reef organisms keep a faint trace of their own pigment in the shade.
/// Set this *after* joining the ribs, so the tips inherit it too. Stone and
/// weed stay unlit, preserving the silhouette of the reef in deep water.
pub(super) fn living(mesh: &mut Mesh) {
    mesh.set_surface_material(SurfaceMaterial {
        roughness: 0.57,
        emission: 0.046,
        detail_scale: 12.,
        ..SurfaceMaterial::DEFAULT
    });
}

/// Several small crowns. Long leaves stream with the current (+X), the short
/// outer ones arch back to the sand. Red weed stays below the green canopy.
pub(crate) fn grass(seed: u64) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let mut rng = Rng::new(seed);
    let weed = seed % 3 != 1;
    for crown in 0..3 {
        let red = weed && crown == 2;
        let root = radial(crown as f32 * TAU / 3.) * rng.range([0.06, 0.13]) - Y * 0.075;
        let (base, mid, light) = if red {
            (rgb(91, 31, 83), rgb(213, 52, 97), rgb(255, 164, 71))
        } else if seed % 3 == 2 {
            (rgb(15, 52, 63), rgb(25, 144, 116), rgb(117, 244, 164))
        } else {
            (rgb(31, 61, 43), rgb(120, 168, 42), rgb(249, 235, 82))
        };
        let phase = rng.range([0., TAU]);
        for leaf in 0..7 {
            let angle = phase + leaf as f32 * 2.4 + rng.range([-0.3, 0.3]);
            let lean = leaf as f32 / 6.;
            let h = rng.range([0.39, 0.515]) * if red { 0.72 } else { 1. };
            let reach = radial(angle) * (0.055 + lean * 0.15) + X * 0.072;
            let width = rng.range([0.016, 0.031]) * if red { 1.36 } else { 1. };
            let half = Y.cross(radial(angle)) * width;
            let p = root + radial(angle) * 0.025;
            let elbow = p + reach * 0.14 + Y * h * (0.45 - lean * 0.13);
            let bow = p + reach * 0.53 + Y * h * (0.82 - lean * 0.25);
            let tip = p + reach + Y * h * (1. - lean * 0.61);
            // The broad outer blades curl over to expose their faces to the sun.
            let edge = (Y.cross(radial(angle + 0.6)) + Y * (lean * 0.43)) * width * 0.84;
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
fn fan(mesh: &mut Mesh, rng: &mut Rng, root: Vec3, seed: u64) -> EngineResult<()> {
    let plane = radial(rng.range([-0.56, 0.56]));
    // Narrow finger coral, broad fans and golden staghorns break the skyline
    // above the ledge. The entire colony shares a single growth plane.
    let (arms, width, radius, body, tip) = match seed % 4 {
        1 => (3, 0.48, 0.021, rgb(252, 53, 38), rgb(255, 168, 88)),
        2 => (2, 0.26, 0.041, rgb(174, 42, 159), rgb(255, 170, 223)),
        3 => (3, 0.39, 0.028, rgb(249, 113, 24), rgb(255, 223, 131)),
        _ => (2, 0.36, 0.034, rgb(231, 53, 102), rgb(255, 202, 151)),
    };
    let normal = Y.cross(plane);
    let fork = root + Y * 0.16;
    rib(mesh, [(root, 0.066), (fork, 0.044)], body)?;
    for n in -arms..=arms {
        let spread = n as f32 / arms as f32;
        let reach = plane * spread * width;
        let rise = Y * (rng.range([0.345, 0.407]) - spread * spread * 0.185);
        let bend = fork + reach * 0.54 + rise * 0.31 + normal * 0.026;
        let split = fork + reach * 0.84 + rise * 0.66 + normal * rng.range([-0.07, 0.07]);
        let end = fork + reach + rise;
        rib(
            mesh,
            [
                (fork, radius),
                (bend, radius * 0.85),
                (split, radius * 0.68),
                (end, radius * 0.44),
            ],
            body.lerp(tip, rng.range([0., 0.14])),
        )?;
        for (start, side) in [(bend, -1.), (split, 1.)] {
            let twig =
                start + plane * (side * 0.061) + Y * 0.056 + normal * rng.range([-0.068, 0.068]);
            rib(
                mesh,
                [
                    (start, radius * 0.64),
                    (twig, radius * 0.58),
                    (twig + Y * 0.065, radius * 0.31),
                ],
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
        let h = rng.range([0.305, 0.51]);
        let r = rng.range([0.054, 0.086]);
        let violet = rgb(102, 52, 191).lerp(rgb(238, 79, 181), rng.f32());
        let lip = rgb(255, 190, 218);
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
            |p, _| root + p * Vec3::new(r, h, r) + out * (0.068 + p.y * 0.121),
        )?;
    }
    Ok(())
}

pub(crate) fn outcrop(seed: u64) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let mut rng = Rng::new(seed);
    let phase = rng.range([0., TAU]);
    let dark = rgb(58, 60, 76);
    let crust = rgb(123, 154, 98).lerp(rgb(214, 172, 104), rng.f32());
    turned(
        &mut mesh,
        14,
        &[
            (0.69, -0.145, dark),
            (0.62, 0.085, rgb(143, 145, 129)),
            (0.46, 0.145, dark),
            (0.61, 0.247, rgb(128, 132, 133)),
            (0.51, 0.308, crust),
            (0.18, 0.338, rgb(116, 95, 116)),
        ],
        |p, a| {
            let fold = (a * 5. + phase).sin() + 0.6 * (a * 3. - phase).cos();
            Vec3::new(
                p.x * (1. + 0.10 * fold),
                p.y + fold * 0.032 + p.x * 0.062,
                p.z * (0.76 + 0.08 * fold),
            )
        },
    )?;
    // Loose, chipped fragments break up the contact with the sand.
    for sign in [-1., 1.] {
        let foot = Vec3::new(0.39 * sign, 0., -0.33);
        turned(
            &mut mesh,
            6,
            &[
                (0.21, -0.11, dark),
                (0.195, 0.084, rgb(150, 128, 111)),
                (0.11, 0.128, crust),
            ],
            |p, a| foot + p + Y * (0.041 * (phase + a * 2.).cos() + p.x * 0.18),
        )?;
    }
    mesh.set_surface_material(SurfaceMaterial::STONE.with_variation(seed as f32, 8.));

    let side = if rng.chance(0.5) { X } else { -X };
    let mut colony = Mesh::new();
    fan(
        &mut colony,
        &mut rng,
        Y * 0.246 - side * 0.18 - Z * 0.07,
        seed,
    )?;
    sponges(&mut colony, &mut rng, Y * 0.211 + side * 0.21 + Z * 0.05)?;

    // Scalloped plates protrude from the rock face in overlapping steps.
    for i in 0..rng.count([2, 3]) {
        let root = side * (i as f32 - 1.) * 0.22 + Y * (0.15 + i as f32 * 0.081) + Z * 0.35;
        let r = rng.range([0.185, 0.265]);
        let gold = rgb(229, 86, 25).lerp(rgb(255, 182, 47), rng.f32());
        turned(
            &mut colony,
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
    living(&mut colony);
    mesh.append_translated(&colony, Vec3::ZERO)?;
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

/// Massive scroll corals. Each cup folds back into a darker bowl. The
/// growing edge is pale, the older underside almost purple in the water.
pub(crate) fn plates(seed: u64) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(seed);
    let (dark, coral, rim) = match seed % 3 {
        1 => (rgb(124, 35, 54), rgb(253, 83, 31), rgb(255, 220, 150)),
        2 => (rgb(103, 44, 75), rgb(253, 132, 34), rgb(255, 243, 181)),
        _ => (rgb(81, 32, 95), rgb(226, 59, 115), rgb(255, 199, 183)),
    };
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
        let width = rng.range([0.46, 0.607]) - 0.13 * age;
        let color = coral.lerp(rim, rng.range([0., 0.22]));
        turned(
            &mut m,
            19,
            &[
                (0.18, -0.095, dark),
                (0.65, 0., coral),
                (1., 0.16, color),
                (0.99, 0.208, rim),
                (0.86, 0.165, color),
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
    living(&mut m);
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_stays_rooted_and_low_enough_to_swim_over() {
        for seed in 0..=4 {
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
    fn coral_grows_above_the_rock_and_keeps_its_footprint() {
        for seed in 1..=4 {
            let ledge = outcrop(seed).unwrap().build();
            // The rock stays dark, including the two fragments at its foot.
            // Living tips stand out above it even when the swimmer is in shade.
            assert!(ledge.positions.iter().enumerate().all(|(i, p)| {
                let glow = ledge.surface_overrides.at_or(i, ledge.surface).emission;
                (p.y >= 0.05 || glow == 0.) && (p.y <= 0.5 || glow > 0.)
            }));
            assert!(ledge.positions.iter().any(|p| p.y > 0.71));
            let scroll = plates(seed).unwrap().build();
            assert!(scroll.triangle_count() <= 2_000);
            assert!(scroll
                .positions
                .iter()
                .all(|p| p.x.hypot(p.z) < 1.16 && p.y < 1.1));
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
