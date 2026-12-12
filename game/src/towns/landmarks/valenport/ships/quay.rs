//! Quayside close views, after calibration/landmarks/reference/port-street.png.
//! Dress the harbour planner's existing fixtures, never place new ones.
//! All work goes into the wharf's two prepared meshes on the town thread.

use super::{beam, gold, quad, HarbourPlan, Pier};
use crate::land::{add_box, add_cylinder};
use engine::prelude::*;
use engine::settlement::{
    fixtures::{fixture_mesh, fixture_solid},
    town::{Fixture, FixtureKind},
};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Work in the fixture's own axes (+X is seaward). A flat patch of paving
/// under the entire base is essential: Engine seats the foot on its low side.
pub(super) fn dress(
    h: &HarbourPlan,
    fixtures: &[Fixture],
    origin: Vec3,
    oak: &mut Mesh,
    trim: &mut Mesh,
) -> EngineResult<()> {
    for f in fixtures
        .iter()
        .filter(|f| {
            matches!(
                f.kind,
                FixtureKind::Crane | FixtureKind::Cargo | FixtureKind::Nets
            )
        })
        .take(18)
    {
        let Some((a, b)) = fixture_solid(f.kind) else {
            continue;
        };
        let (s, c) = f.yaw.sin_cos();
        if ![-a, a].into_iter().all(|u| {
            [-b, b]
                .into_iter()
                .all(|v| h.floor(f.x + c * u - s * v, f.z + s * u + c * v) == Some(h.quay_y))
        }) {
            continue;
        }
        let base = Vec3::new(f.x as f32, h.quay_y as f32, f.z as f32);
        let frame = Mat4::from_translation(base - origin) * Mat4::from_rotation_y(-f.yaw as f32);
        match f.kind {
            FixtureKind::Crane => crane(oak, trim, frame, f.id)?,
            FixtureKind::Cargo => canvas(trim, frame, f)?,
            FixtureKind::Nets => net(trim, frame)?,
            _ => {}
        }
    }
    Ok(())
}

fn offset(frame: Mat4, x: f32, y: f32, z: f32) -> Mat4 {
    frame * Mat4::from_translation(Vec3::new(x, y, z))
}

/// Pitch between the boards and pairs of dark square nail heads over
/// the stringers. All three are marks on the same walkable deck.
pub(super) fn seams(m: &mut Mesh, p: &Pier, frame: Mat4) -> EngineResult<()> {
    let len = (p.x1 - p.x0).hypot(p.z1 - p.z0) as f32;
    let width = p.half as f32;
    let n = (len / 0.39).round().clamp(1., 184.) as usize;
    let patch = |m: &mut Mesh, x: f32, z: f32, w: f32, d: f32, color| {
        let at = |a, b| Vec3::new(x + a, 0.006, z + b);
        quad(
            m,
            &frame,
            [at(-w, -d), at(-w, d), at(w, d), at(w, -d)],
            Vec3::Y,
            color,
        )
    };
    for i in 1..n {
        let z = -len * (i as f32 + 0.08 * (i as f32 * 2.3).sin()) / n as f32;
        patch(m, 0., z, width - 0.015, 0.009, rgb(55, 35, 29))?;
        for x in [0.23 - width, width - 0.23] {
            patch(m, x, z - 0.09, 0.028, 0.028, rgb(47, 42, 34))?;
        }
    }
    Ok(())
}

/// Tarpaulin over the tall rows with a short fall over the remaining
/// barrels. Measure the actual seeded stack, without duplicating its RNG.
fn canvas(m: &mut Mesh, f: Mat4, fixture: &Fixture) -> EngineResult<()> {
    let cargo = fixture_mesh(
        std::slice::from_ref(fixture),
        &|_, _| 0.,
        [fixture.x, 0., fixture.z],
        true,
        &|_, _| true,
    );
    let top = cargo.position.iter().map(|p| p[1]).fold(0., f32::max) + 0.036;
    let (cloth, stripe) = match fixture.id % 3 {
        0 => (rgb(41, 104, 104), rgb(200, 190, 141)),
        1 => (rgb(173, 82, 49), rgb(233, 174, 78)),
        _ => (rgb(198, 166, 116), rgb(59, 95, 115)),
    };
    let cord = rgb(151, 115, 68);
    // Across the load from one hem to the other, over the crown.
    let point = |col: i32, row: i32| {
        let x = (col as f32 * 0.262).clamp(-1.077, 1.077);
        let fold = (col as f32 * 2.3 + fixture.id as f32).sin();
        let ridge = 0.025 * fold + 0.055 * (1. - x.abs());
        let (z, y) = match row {
            0 => (-1.428, 0.48 + 0.12 * fold),
            1 => (-1.422, top + ridge),
            2 => (-0.62, top + ridge + 0.04),
            3 => (0.54, top + ridge),
            4 => (1.422, 0.91 + ridge),
            _ => (1.428, 0.56 + 0.06 * fold),
        };
        Vec3::new(
            x,
            if col.abs() == 5 {
                y.min(0.58 + 0.07 * (row as f32).cos())
            } else {
                y
            },
            z,
        )
    };
    for col in -5..5 {
        for row in 0..5 {
            let p = [
                point(col, row),
                point(col, row + 1),
                point(col + 1, row + 1),
                point(col + 1, row),
            ];
            let n = (p[1] - p[0]).cross(p[3] - p[0]);
            let tint = if col == -3 || col == 2 { stripe } else { cloth };
            quad(m, &f, p, n, tint)?;
        }
    }
    for col in [-3, 3] {
        let at = |row| {
            let p = point(col, row);
            f.transform_point3(Vec3::new(p.x, p.y + 0.014, p.z * 1.004))
        };
        for row in 0..5 {
            beam(m, at(row), at(row + 1), 0.026, cord)?;
        }
    }
    Ok(())
}

/// Signal flags on a sagging backstay and a turning wheel on the timber
/// crane. The cradle follows the suspended bale, out over the water.
fn crane(oak: &mut Mesh, m: &mut Mesh, f: Mat4, id: usize) -> EngineResult<()> {
    let at = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
    let dark = rgb(65, 46, 34);
    let iron = rgb(60, 66, 61);
    let hemp = rgb(185, 144, 82);
    let rim = rgb(151, 88, 43);
    beam(oak, at(0., 6.2, 0.), at(0., 8.55, 0.), 0.17, rim)?;
    for y in [0.26, 2.25, 3.46, 3.74, 6.1, 6.45] {
        add_box(m, &offset(f, 0., y, 0.), Vec3::new(0.44, 0.12, 0.44), iron)?;
    }
    add_box(m, &offset(f, 0., 8.47, 0.), Vec3::splat(0.24), gold())?;
    // One wheel on each cheek of the mast; the spindle runs through both.
    let axis = |z| offset(f, 0., 2.85, z) * Mat4::from_rotation_x(FRAC_PI_2);
    add_cylinder(m, &axis(-0.49), Vec3::new(0.25, 0.98, 0.25), gold())?;
    for z in [-0.38, 0.38] {
        let spoke = |i: usize, radius: f32| {
            let a = TAU * i as f32 / 16.;
            at(radius * a.sin(), 2.85 + radius * a.cos(), z)
        };
        for i in 0..16 {
            beam(oak, spoke(i, 0.61), spoke(i + 1, 0.61), 0.105, rim)?;
            if i % 2 == 0 {
                beam(m, at(0., 2.85, z), spoke(i, 0.74), 0.071, hemp)?;
            }
        }
    }
    let stay = |t: f32| Vec3::new(4.44 * t, 8.35 - 1.59 * t - 0.74 * t * (1. - t), 0.);
    for k in 0..8 {
        let corner = |i: usize| f.transform_point3(stay(i as f32 / 8.));
        beam(m, corner(k), corner(k + 1), 0.048, dark)?;
    }
    for i in 0..3 {
        let dye = [rgb(167, 43, 47), rgb(35, 96, 108), rgb(216, 146, 47)][(i + id) % 3];
        let point = |j: f32, v: f32| {
            let t = 0.08 + i as f32 * 0.211 + j * 0.026;
            let flutter = (j * 1.1 + i as f32).sin();
            stay(t)
                + Vec3::new(
                    0.18 * v,
                    -v * (0.78 - 0.055 * flutter),
                    v * (0.13 + 0.17 * flutter),
                )
        };
        for j in 0..6 {
            let x = j as f32;
            let p = [
                point(x, 0.),
                point(x + 1., 0.),
                point(x + 1., 1.),
                point(x, 1.),
            ];
            let n = (p[1] - p[0]).cross(p[3] - p[0]);
            let paint = if j == 2 { rgb(238, 211, 148) } else { dye };
            quad(m, &f, p, n, paint)?;
            quad(m, &f, p, -n, paint)?;
        }
    }
    for s in [-1., 1.] {
        let z = 0.41 * s;
        for x in [3.89, 5.01] {
            beam(m, at(x, 1.26, z), at(x, 2.4, z), 0.065, hemp)?;
            beam(m, at(x, 2.4, z), at(4.44, 3.35, 0.), 0.056, hemp)?;
        }
        beam(m, at(3.88, 1.27, z), at(5.02, 1.27, z), 0.085, dark)?;
        beam(
            oak,
            at(3.94, 1.36, s * 0.56),
            at(4.96, 2.29, s * 0.56),
            0.10,
            rim,
        )?;
    }
    add_box(
        m,
        &offset(f, 4.44, 3.26, 0.),
        Vec3::new(0.21, 0.34, 0.21),
        gold(),
    )?;
    Ok(())
}

/// The planner provides the drying rack and dark net. Bring out the
/// diagonal knots on both faces and suspended corks along its lower line.
fn net(m: &mut Mesh, f: Mat4) -> EngineResult<()> {
    let hemp = rgb(185, 150, 96);
    for side in [-1., 1.] {
        let at = |u: f32, v: f32| {
            let z = (u - 0.5) * (2.6 + 0.36 * v);
            f.transform_point3(Vec3::new(0.024 * side, 0.46 + 1.57 * v, z))
        };
        for i in 1..13 {
            for sign in [-1., 1.] {
                let start = if sign < 0. { 1. } else { 0. };
                let u = (i as f32 - 4.) / 9.;
                let v0 = (-u * 2.25).max(0.);
                let v1 = ((1. - u) * 2.25).min(1.);
                let knot = |v| at(u + v / 2.25, start + sign * v);
                beam(m, knot(v0), knot(v1), 0.023, hemp)?;
            }
        }
    }
    for i in 0..8 {
        let z = -1.26 + i as f32 * 0.36;
        let y = 0.12 + 0.06 * (i as f32 * 2.7).sin();
        beam(
            m,
            f.transform_point3(Vec3::new(0., y, z)),
            f.transform_point3(Vec3::new(0., 0.48, z)),
            0.034,
            hemp,
        )?;
        add_box(
            m,
            &offset(f, 0., y, z),
            Vec3::new(0.13, 0.19, 0.12),
            if i % 3 == 0 {
                rgb(165, 51, 39)
            } else {
                rgb(220, 166, 69)
            },
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_gear_follows_the_existing_fixture_footprints() {
        for kind in [FixtureKind::Cargo, FixtureKind::Nets] {
            let (a, b) = fixture_solid(kind).unwrap();
            for id in 0..4 {
                let mut m = Mesh::new();
                if kind == FixtureKind::Cargo {
                    let fx = Fixture {
                        kind,
                        id,
                        x: 0.,
                        z: 0.,
                        yaw: 0.,
                        building: None,
                    };
                    canvas(&mut m, Mat4::IDENTITY, &fx).unwrap();
                } else {
                    net(&mut m, Mat4::IDENTITY).unwrap();
                }
                let (lo, hi) = m.bounds().unwrap();
                assert!(lo.y >= 0. && hi.y <= 2.1);
                assert!(lo.x >= -a as f32 && hi.x <= a as f32);
                assert!(lo.z >= -b as f32 && hi.z <= b as f32);
                assert!(m.face_count() < 450);
            }
        }
        let (mut oak, mut trim) = (Mesh::new(), Mesh::new());
        crane(&mut oak, &mut trim, Mat4::IDENTITY, 1).unwrap();
        for m in [&oak, &trim] {
            let (lo, hi) = m.bounds().unwrap();
            assert!(lo.x > -0.9 && hi.x < 5.1 && lo.z > -0.9 && hi.z < 0.9);
        }
        assert!(oak.face_count() + trim.face_count() < 750);
    }

    #[test]
    fn even_the_longest_pier_has_flush_bounded_detail() {
        let p = Pier {
            x0: 0.,
            z0: -72.,
            x1: 0.,
            z1: 0.,
            deck_y: 1.55,
            half: 2.2,
        };
        let mut m = Mesh::new();
        seams(&mut m, &p, Mat4::IDENTITY).unwrap();
        let (lo, hi) = m.bounds().unwrap();
        assert!(lo.x > -2.2 && hi.x < 2.2 && lo.z > -72. && hi.z < 0.);
        assert!(lo.y == hi.y && hi.y < 0.01);
        assert!(m.face_count() <= 184 * 3);
    }
}
