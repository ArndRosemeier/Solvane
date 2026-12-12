//! The millers' garden spills down to the brook. Pale dog roses in the
//! hedge, nasturtiums in the herb boxes, spikes of loosestrife in the wet.
//! See calibration/regions/brambleford/concept/c2 and the mill paint-over.
use super::{beam, quad, towpath, Shop};
use engine::prelude::*;
use engine::rng::SplitMix64;
use solvane_areas::continent::Continent;
use std::f32::consts::TAU;

fn leaf(m: &mut Mesh, p: Vec3, tip: Vec3, normal: Vec3, tint: Color) -> EngineResult<()> {
    let cross = (tip - p).cross(normal) * 0.33;
    let centre = p.lerp(tip, 0.44) + normal * 0.025;
    let face = [p, centre - cross, tip, centre + cross];
    quad(m, &Mat4::IDENTITY, face, normal, tint)?;
    quad(
        m,
        &Mat4::IDENTITY,
        face,
        -normal,
        tint.lerp(rgb(109, 131, 55), 0.38),
    )
}

/// Five cupped petals, with the darker throat tucked into the leaves.
pub(super) fn flower(m: &mut Mesh, p: Vec3, normal: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let n = normal.normalize();
    let x = Vec3::Y.cross(n).normalize();
    let y = n.cross(x);
    let at = |a: f32| (a.cos() * x + a.sin() * y) * r;
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        let dir = at(a);
        let side = at(a + TAU * 0.25) * 0.43;
        let shoulder = p + dir * 0.60 + n * (0.16 * r);
        quad(
            m,
            &Mat4::IDENTITY,
            [
                p,
                shoulder + side,
                p + dir + n * (0.45 * r),
                shoulder - side,
            ],
            n - dir * (0.4 / r),
            tint.lerp(rgb(255, 230, 174), i as f32 * 0.07),
        )?;
    }
    let heart = p + n * r * 0.064;
    quad(
        m,
        &Mat4::IDENTITY,
        [
            heart - x * r * 0.28,
            heart + y * r * 0.28,
            heart + x * r * 0.28,
            heart - y * r * 0.28,
        ],
        n,
        rgb(238, 153, 29),
    )
}

/// A woody climbing rose tied onto the round door frame, or trailing
/// down from the mill's oversailing corners. Every bloom meets a stem.
pub(super) fn rose(
    m: &mut Mesh,
    n: Vec3,
    anchor: impl Fn(f32) -> Vec3,
    seed: u64,
    dye: Color,
) -> EngineResult<()> {
    let mut rng = SplitMix64::new(seed);
    let x = Vec3::Y.cross(n);
    let mut a = anchor(0.);
    for i in 1..=16 {
        let b = anchor(i as f32 / 16.);
        beam(m, a, b, 0.04, rgb(62, 78, 27))?;
        for j in 0..4 {
            let p = a.lerp(b, j as f32 * 0.25);
            let d = if j % 2 == 0 { 1. } else { -1. };
            let tip =
                p + x * d * rng.range(0.055, 0.18) + Vec3::Y * rng.range(-0.15, 0.12) + n * 0.07;
            let col = rgb(38, 77, 34).lerp(rgb(131, 159, 48), rng.range(0., 0.82));
            leaf(m, p, tip, n, col)?;
            if j == 1 || (j == 2 && i % 3 == 0) {
                flower(m, tip, n + Vec3::Y * 0.35, rng.range(0.06, 0.103), dye)?;
            }
        }
        a = b;
    }
    Ok(())
}

impl Shop {
    /// Train the vines down the corner braces, clear of the wheel's sweep.
    pub(super) fn climbers(&mut self, half: f32, depth: f32) -> EngineResult<()> {
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                let n = Vec3::Z * side;
                let corner = Vec3::new(
                    super::MILL_X + end * half,
                    6.63,
                    super::MID_Z + side * depth,
                );
                let anchor = |t: f32| {
                    corner
                        + Vec3::new(
                            end * (-0.065 + 0.081 * (t * 12.).sin()),
                            -2.95 * t,
                            side * 0.129,
                        )
                };
                rose(
                    &mut self.trim,
                    n,
                    anchor,
                    if end > 0. { 37 } else { 91 },
                    rgb(223, 72, 81),
                )?;
            }
        }
        Ok(())
    }
}

/// Low mounded leaves against the ground, with pale and pink spires
/// breaking the taller grasses at the water's edge.
pub(super) fn clump(m: &mut Mesh, p: Vec3, n: Vec3, h: f32, seed: u64) -> EngineResult<()> {
    let mut rng = SplitMix64::new(seed);
    let tint = match seed % 4 {
        0 => rgb(210, 99, 157),
        1 => rgb(233, 169, 61),
        _ => rgb(246, 236, 205),
    };
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let d = Vec3::new(a.sin(), 0., a.cos());
        let tip = p + d * rng.range(0.12, 0.33) + Vec3::Y * rng.range(0.22, 0.41);
        let normal = (Vec3::Y - d * 0.55).normalize();
        leaf(
            m,
            p,
            tip,
            normal,
            rgb(45, 76, 23).lerp(rgb(136, 161, 53), rng.range(0., 1.)),
        )?;
    }
    for i in 0..3 {
        let end = p
            + n * rng.range(-0.14, 0.14)
            + Vec3::Y * h * rng.range(0.83, 1.14)
            + Vec3::Y.cross(n) * (i as f32 - 1.) * 0.16;
        beam(m, p, end, 0.022, rgb(82, 114, 42))?;
        for j in 0..4 {
            let axis = Mat4::from_rotation_y(j as f32 * 2.4).transform_vector3(n);
            flower(
                m,
                p.lerp(end, 1. - 0.101 * j as f32),
                axis + Vec3::Y * 0.53,
                0.055 + 0.009 * j as f32,
                tint,
            )?;
        }
    }
    Ok(())
}

/// Find the dry lip of the actual river in several small drifts. Never
/// assume the water height or a fixed bank width, even close to the mill.
pub(super) fn brook(m: &mut Mesh, land: &Continent, base: Place) -> EngineResult<()> {
    let frame = base.to_matrix();
    for (i, x) in [-14., -10.7, -6.8, -3.6, 4.2, 6.3, 9.8, 14.4, 18.3]
        .into_iter()
        .enumerate()
    {
        for j in 0..3 {
            let seed = 3 * i + j;
            let a = x + j as f32 * 0.34;
            let offset = 0.15 + 0.16 * (seed % 4) as f32;
            for k in 0..16 {
                let mut p = Vec3::new(a, 0., 2.55 + k as f32 * 0.28 + offset);
                let at = frame.transform_point3(p);
                if towpath(at.x, at.z) > 0. {
                    break;
                }
                let y = land.height(at.x, at.z);
                if y < land.water_level(at.x, at.z).unwrap_or(base.position.y) + 0.04 {
                    continue;
                }
                p.y = y - base.position.y - 0.09;
                clump(m, p, Vec3::Z, 0.53 + offset * 0.65, seed as u64)?;
                break;
            }
        }
    }
    Ok(())
}

/// The Great Mill's sheaf, on a painted wooden roundel slung from the
/// projecting beam ends. Above head height, well to the side of the wheel.
pub(super) fn sheaf(shop: &mut Shop) -> EngineResult<()> {
    use super::drum;
    let centre = Vec3::new(4.87, 2.96, -0.72);
    let wood = rgb(213, 166, 110);
    let iron = rgb(60, 48, 38);
    let brass = rgb(226, 167, 63);
    for side in [-1., 1.] {
        let p = centre + Vec3::new(side * 0.30, 0.64, 0.);
        beam(&mut shop.oak, p, p - Vec3::Z * 0.91, 0.11, wood)?;
        beam(&mut shop.trim, p, p - Vec3::Y * 0.28, 0.045, iron)?;
    }
    for (m, r, z, d, col) in [
        (&mut shop.oak, 0.555, 0., 0.14, wood),
        (&mut shop.trim, 0.51, 0.07, 0.032, brass),
    ] {
        drum(m, centre + Vec3::Z * z, Vec3::Z, r, d, col)?;
    }
    drum(
        &mut shop.trim,
        centre + Vec3::Z * 0.09,
        Vec3::Z,
        0.471,
        0.032,
        rgb(29, 82, 74),
    )?;
    let point = |x, y| centre + Vec3::new(x, y, 0.119);
    for i in -1..=1 {
        let s = i as f32;
        let ear = |t: f32| point(s * (0.14 + 0.085 * t), 0.05 + 0.235 * t - 0.058 * s.abs());
        beam(
            &mut shop.trim,
            point(-s * 0.13, -0.31),
            ear(1.3),
            0.027,
            brass,
        )?;
        for k in 0..6 {
            let t = k as f32 * 0.18;
            let d = if k % 2 == 0 { -1. } else { 1. };
            beam(
                &mut shop.trim,
                ear(t),
                ear(t + 0.23) + Vec3::X * d * 0.052,
                0.039,
                rgb(255, 209, 97),
            )?;
        }
    }
    beam(
        &mut shop.trim,
        point(-0.109, -0.15),
        point(0.109, -0.11),
        0.062,
        rgb(215, 84, 38),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mill_sign_leaves_the_race_and_path_open() {
        let mut shop = Shop::default();
        sheaf(&mut shop).unwrap();
        for m in [&shop.oak, &shop.trim] {
            let (lo, hi) = m.bounds().unwrap();
            assert!(lo.y > 2.3 && hi.y < 3.8);
            assert!(lo.x > super::super::RADIUS + 1. && hi.x < 5.55);
        }
        assert!(shop.trim.face_count() + shop.oak.face_count() < 450);
    }

    #[test]
    fn the_brook_flowers_are_grounded_and_low() {
        let mut m = Mesh::new();
        clump(&mut m, Vec3::NEG_Y * 0.09, Vec3::Z, 0.94, 3).unwrap();
        let (lo, hi) = m.bounds().unwrap();
        assert!(lo.y < 0. && hi.y < 1.10);
        assert!(m.face_count() < 130);
    }
}
