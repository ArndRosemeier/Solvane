//! Shared, instanced pieces. The origin of a shelter is its entrance,
//! facing +Z. The foot of each shell sinks into the sand a little.
use super::super::reef::{living, turned};
use engine::prelude::*;
use std::f32::consts::TAU;

pub(super) fn star() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let gold = rgb(255, 215, 132);
    let rose = rgb(242, 100, 64);
    turned(
        &mut m,
        50,
        &[
            (0.17, -0.032, rgb(120, 49, 62)),
            (0.23, 0.008, gold),
            (0.21, 0.033, rose),
            (0.14, 0.058, rgb(255, 141, 85)),
            (0.056, 0.072, rose),
            (0.023, 0.076, gold),
        ],
        |p, a| {
            let spoke = (0.5 + 0.5 * (5. * a).cos()).powi(4);
            let width = (0.38 + 0.62 * spoke) * (1. + 0.08 * (2. * a).sin());
            Vec3::new(p.x * width, p.y, p.z * width)
        },
    )?;
    for arm in 0..5 {
        let a = TAU * arm as f32 / 5.;
        let dir = Vec3::new(a.cos(), 0., -a.sin());
        for (r, h, size) in [
            (0.064, 0.068, 0.017),
            (0.113, 0.059, 0.014),
            (0.16, 0.048, 0.010),
        ] {
            turned(
                &mut m,
                5,
                &[(size, -0.009, rose), (size * 0.52, size, gold)],
                |p, _| p + dir * r + Vec3::Y * h,
            )?;
        }
    }
    living(&mut m);
    Ok(m)
}

pub(super) fn scallop() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let pink = rgb(255, 142, 146);
    let pearl = rgb(255, 235, 194);
    turned(
        &mut m,
        56,
        &[
            (0.072, -0.024, rgb(136, 59, 80)),
            (0.152, 0.014, pearl),
            (0.141, 0.026, pink),
            (0.115, 0.047, pearl),
            (0.107, 0.051, pink),
            (0.047, 0.067, rgb(248, 112, 106)),
            (0.014, 0.058, pearl),
        ],
        |p, a| {
            let rib = (14. * a).cos();
            let k = 1. + 0.034 * rib;
            Vec3::new(
                p.x * k * (1. - 2.9 * p.z),
                p.y + 0.006 * rib,
                p.z * k * 0.89,
            )
        },
    )?;
    living(&mut m);
    Ok(m)
}

/// A tapering tube winding away from the apricot lip.
pub(super) fn whelk() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let profile: Vec<_> = (0..=40)
        .map(|i| {
            let t = i as f32 / 40.;
            let r = 0.084 * (1. - t).powi(2) + 0.005;
            let c = match i {
                0 => rgb(120, 58, 66),
                1 => rgb(255, 165, 102),
                _ if i % 4 == 0 => rgb(212, 137, 123),
                _ => rgb(255, 231, 195),
            };
            (if i == 0 { r * 0.72 } else { r }, t, c)
        })
        .collect();
    turned(&mut m, 9, &profile, |p, _| {
        let t = p.y;
        let (s, c) = (2.25 * TAU * t).sin_cos();
        let r = 0.09 * (1. - t).powi(2) + p.x;
        Vec3::new(r * c, 0.048 + 0.115 * t - p.z, r * s)
    })?;
    living(&mut m);
    Ok(m)
}

/// A discarded jar on its side. Return along the inner wall to leave a
/// deep, dark opening and chip the rim in two places.
pub(super) fn jar() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let clay = rgb(191, 83, 50);
    let band = rgb(247, 170, 92);
    let shade = rgb(73, 35, 43);
    turned(
        &mut m,
        28,
        &[
            (0.22, -0.76, clay),
            (0.35, -0.58, clay),
            (0.37, -0.46, band),
            (0.375, -0.43, clay),
            (0.37, -0.39, band),
            (0.36, -0.35, clay),
            (0.30, -0.11, clay),
            (0.34, -0.075, clay),
            (0.34, 0., band),
            (0.271, 0., clay),
            (0.26, -0.11, shade),
            (0.30, -0.48, rgb(26, 18, 28)),
            (0.19, -0.69, shade),
        ],
        |p, a| {
            let chip = (3. * a + 0.4).cos().max(0.).powi(10);
            let bite = if p.y > -0.15 { 0.14 * chip } else { 0. };
            Vec3::new(p.x, 0.26 - p.z, p.y - bite)
        },
    )?;
    m.set_surface_material(SurfaceMaterial::STONE);
    Ok(m)
}

/// A low overhanging slate with two stones holding it off the sand.
pub(super) fn slate() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let dark = rgb(56, 68, 83);
    let light = rgb(173, 164, 132);
    for side in [-1., 1.] {
        turned(
            &mut m,
            8,
            &[
                (0.127, -0.07, dark),
                (0.10, 0.17, dark),
                (0.081, 0.24, light),
            ],
            |p, _| p + Vec3::new(side * 0.29, 0., -0.18),
        )?;
    }
    turned(
        &mut m,
        11,
        &[
            (0.38, 0.17, dark),
            (0.43, 0.245, light),
            (0.30, 0.32, rgb(106, 146, 125)),
        ],
        |p, a| Vec3::new(p.x, p.y + 0.023 * (a * 3.).sin(), p.z * 0.83 - 0.21),
    )?;
    m.set_surface_material(SurfaceMaterial::STONE);
    Ok(m)
}
