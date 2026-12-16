//! Travertine accretes in shelves outside each vent. A broken lip runs
//! down into the next terrace. Shared samples keep the wet edges sealed.
use super::*;

pub(super) fn build(s: &mut Site<'_>) -> EngineResult<()> {
    let mut water = Mesh::new();
    let mut rock = Mesh::new();
    let mut foam = Mesh::new();
    // Two springs feed one low pool. Leave a dry spur at the marker.
    let mut levels: Vec<Vec3> = Vec::new();
    for (x, z, r, step, feeds) in [
        (-5.85, -0.14, 3.18, 0., None),
        (-1.28, -5.12, 3.65, 0.84, Some(0usize)),
        (3.99, -3.84, 2.1, 0., None),
        (7.02, -4.01, 1.43, 0.34, Some(2usize)),
        (4.32, -8.37, 3.54, 0.79, Some(2usize)),
    ] {
        let foot = s.ground(x, z);
        let mut low = foot.y;
        let mut high = foot.y;
        for i in 0..15 {
            let (d, e) = (i as f32 * TAU / 15.).sin_cos();
            let y = s.ground(x + r * d, z + r * e).y;
            low = low.min(y);
            high = high.max(y);
        }
        let down: Option<Vec3> = feeds.map(|i| levels[i]);
        let level = down.map_or(high + 0.38, |q| (q.y + step).max(high + 0.46));
        let top = v(x, level, z);
        levels.push(top);
        pool(&mut rock, &mut water, &mut foam, top, r, low - 0.64, down)?;
        for i in 0..4 {
            s.art.solid(
                s.place(v(x, (level + low - 0.64) * 0.5, z))
                    .with_yaw_deg(i as f32 * 45.),
                v(r * 0.915, (level - low + 0.64) * 0.5, r * 0.378),
            );
        }
        if r > 2.5 {
            s.art.steam.push(s.at.position + top + Vec3::Y * 0.04);
        }
    }
    water.set_surface_material(SurfaceMaterial {
        roughness: 0.14,
        metallic: 0.24,
        emission: 0.045,
        ..SurfaceMaterial::DEFAULT
    });
    s.art.add(water, s.at);
    s.art.add(foam, s.at);
    texture_layer(NaturalLayer::Limestone).apply_scaled(&mut rock, 1.15)?;
    rock.set_growth(Growth {
        moss: 0.115,
        lichen: 0.042,
        stains: 0.49,
    })?;
    s.art.add(rock, s.at);
    // Clinker breaks through the mineral terraces. The high bank screens
    // the rear of the works and the small stones follow the water downhill.
    strand::edge(
        s,
        &[
            (-10.42, -3.91, 2.4, 2.65),
            (-9.8, -7.95, 2.62, 3.81),
            (-6.1, -9.6, 2.11, 2.84),
            (-3.81, -9.41, 1.42, 2.43),
            (-0.15, -11.2, 2.86, 3.2),
            (4.1, -13.21, 2.65, 2.7),
            (7.95, -10.48, 2.34, 3.55),
            (8.64, -7.24, 1.86, 1.7),
            (9.05, -4.55, 1.18, 0.93),
            (6.6, -2.16, 1.14, 0.89),
            (2.88, -1.31, 0.95, 0.61),
            (2.37, -2.97, 0.81, 1.34),
            (-3.29, -2.22, 0.85, 0.77),
            (-8.75, 2.55, 1.24, 1.11),
            (-7.3, 3.48, 1., 0.46),
            (-4.2, 3.16, 0.94, 0.55),
            (-3.15, 2.58, 0.79, 0.62),
        ],
    )?;

    // Copper tap, fed through a buried return and an elevated boiler.
    let p = s.ground(-7.3, -5.7);
    block(
        &mut s.stone,
        p - Vec3::Y * 0.36,
        v(2.31, 1.05, 2.24),
        rgb(185, 162, 124),
    )?;
    s.solid(p - Vec3::Y * 0.36, v(2.31, 1.05, 2.24));
    let foot = p + Vec3::Y * 0.69;
    let valve = foot + Vec3::Y * 1.78;
    drum(
        &mut s.metal,
        foot + Vec3::Y * 1.21,
        Vec3::Y,
        0.92,
        2.42,
        copper(),
    )?;
    for (h, dye) in [
        (0.12, iron()),
        (0.33, brass()),
        (1.11, patina()),
        (2.21, brass()),
        (2.38, iron()),
    ] {
        let o = foot + Vec3::Y * h;
        drum(&mut s.metal, o, Vec3::Y, 1., 0.128, dye)?;
        for j in 0..14 {
            let (a, b) = (TAU * j as f32 / 14.).sin_cos();
            drum(
                &mut s.metal,
                o + v(a, 0., b),
                v(a, 0., b),
                0.041,
                0.058,
                iron(),
            )?;
        }
    }
    s.solid(foot, v(1.78, 2.42, 1.78));
    // Runs of oxide streak the vessel, especially below the seams.
    for i in 0..38 {
        let a = TAU * i as f32 / 38.;
        let n = v(a.cos(), 0., a.sin());
        let h = 0.061 + 0.445 * (a * 17.).sin().abs();
        let anchor = foot + n * 0.903 + Vec3::Y * (if i % 3 == 0 { 1.11 } else { 2.21 });
        drum(
            &mut s.metal,
            anchor - Vec3::Y * h * 0.5,
            Vec3::Y,
            0.043,
            h,
            if i % 4 == 0 {
                patina()
            } else {
                rgb(125, 69, 44)
            },
        )?;
    }
    let tap = valve + Vec3::Z * 5.9;
    bazaar::pipe(&mut s.metal, valve, tap, 0.247, copper())?;
    bazaar::pipe(&mut s.metal, tap, tap - Vec3::Y * 0.77, 0.247, patina())?;
    let joint = valve + Vec3::Z * 1.9;
    bazaar::pipe(&mut s.metal, joint, joint + Vec3::Y * 0.57, 0.091, brass())?;
    s.metal
        .append_translated(&super::super::wheel(0.41)?, joint + Vec3::Y * 0.57)?;
    let stack = foot + Vec3::Y * 6.31;
    bazaar::pipe(&mut s.metal, foot + Vec3::Y * 2.39, stack, 0.346, copper())?;
    s.art.steam.push(s.at.position + stack);
    Ok(())
}

fn pool(
    rock: &mut Mesh,
    water: &mut Mesh,
    foam: &mut Mesh,
    top: Vec3,
    r: f32,
    floor: f32,
    down: Option<Vec3>,
) -> EngineResult<()> {
    const N: usize = 96;
    let axis = |a: f32| v(a.cos(), 0., a.sin());
    let step = TAU / N as f32;
    let radius = |a: f32| {
        let seed = top.x;
        let lobes = 0.105 * (3. * a + seed).cos()
            + 0.064 * (a * 5. - seed).sin()
            + 0.038 * (a * 11. + seed).sin();
        let flutes = 0.026 * (a * 27. + seed).cos();
        (r * (1. + lobes + flutes), flutes)
    };
    let rim = |a: f32| {
        let n = axis(a);
        let (reach, flutes) = radius(a);
        let p = top + n * reach;
        let lip = 0.085 + 0.042 * (a * 9.).cos() + flutes;
        let flare = r.min(2.) * (0.39 + 0.11 * (a * 7. + top.z).sin());
        let stain = (a * 18. + top.z).cos();
        let h = top.y - floor;
        [
            (p + n * flare * 1.22).with_y(floor),
            p + n * flare - Vec3::Y * h * (0.52 + flutes),
            p + n * flare * 0.81 - Vec3::Y * h * (0.36 + flutes * 1.3),
            p + n * flare * 0.29 - Vec3::Y * h * (0.29 + flutes),
            p + n * (0.09 + flutes * 2.) - Vec3::Y * (0.24 + stain * 0.056),
            p + n * 0.04 - Vec3::Y * 0.082,
            p - n * 0.04 + Vec3::Y * lip,
            p - n * 0.19 + Vec3::Y * (lip + 0.026),
            p - n * 0.37 - Vec3::Y * 0.073,
        ]
    };
    let teal = rgb(15, 86, 96);
    let cream = rgb(255, 244, 211);
    let ochre = rgb(190, 119, 51);
    drum(water, top - Vec3::Y * 0.045, Vec3::Y, 0.275, 0.09, teal)?;
    for i in 0..N {
        let a = i as f32 * step;
        let (p, q) = (rim(a), rim(a + step));
        let n = axis(a + step * 0.5);
        let stain = (0.45 + 0.36 * (a * 5.).sin() + 0.18 * (a * 28.).cos()).clamp(0., 1.);
        for k in 0..8 {
            let dye = cream.lerp(
                ochre,
                stain * [0.94, 0.74, 0.54, 0.73, 0.77, 0.41, 0.17, 0.34][k],
            );
            let normal = (p[k + 1] - p[k]).cross(q[k] - p[k]).normalize_or(n);
            quad(
                rock,
                &Mat4::IDENTITY,
                [p[k], q[k], q[k + 1], p[k + 1]],
                normal,
                dye,
            )?;
        }
        // Long, pale pendant ribs break off in clumps at the ochre tide line.
        if i % 7 != 4 {
            let tip = p[6].lerp(p[4], 0.87) + n * 0.053;
            let drip = tip - Vec3::Y * (0.095 + 0.27 * stain);
            let across = v(-n.z, 0., n.x);
            let left = p[6] - across * 0.103;
            let right = p[6] + across * 0.103;
            for sign in [-1., 1.] {
                let w = across * sign;
                let toe = drip + w * 0.019;
                let side = if sign < 0. { left } else { right };
                quad(
                    rock,
                    &Mat4::IDENTITY,
                    [side, p[6] + n * 0.089, drip + n * 0.052, toe],
                    (n + w * 0.48).normalize(),
                    cream.lerp(ochre, 0.53 * stain),
                )?;
            }
        }
        // Quiet patches alternate with a broken scum line tucked against
        // the shelf. It follows the real lip, even round deep indentations.
        if (a * 7. + top.z).sin() > -0.18 {
            let strand = |theta: f32, w: f32| {
                let d = radius(theta).0 - 0.375 - 0.044 * (theta * 14.).cos();
                top + axis(theta) * (d - w) + Vec3::Y * 0.018
            };
            let width = 0.024 + 0.048 * stain;
            quad(
                foam,
                &Mat4::IDENTITY,
                [
                    strand(a, 0.),
                    strand(a + step, 0.),
                    strand(a + step, width),
                    strand(a, width * 0.65),
                ],
                Vec3::Y,
                rgb(199, 226, 194),
            )?;
        }
        // Winding caustics lose contrast as the shelf drops away.
        for j in 0..10 {
            let point = |theta: f32, k: usize| {
                let t = k as f32 / 10.;
                let d = 0.22 + (radius(theta).0 - 0.394) * t + 0.024 * (theta * 6. + t * 20.).sin();
                top + axis(theta) * d - Vec3::Y * (0.012 * (theta * 5. + t * 36.).sin().abs())
            };
            let row = [
                point(a, j),
                point(a + step, j),
                point(a + step, j + 1),
                point(a, j + 1),
            ];
            let dye = teal.lerp(
                rgb(168, 222, 193),
                ((j as f32 / 10.).powi(3) + 0.041 * (a * 6. + j as f32).sin()).clamp(0., 1.),
            );
            quad(
                water,
                &Mat4::IDENTITY,
                row,
                (row[1] - row[0])
                    .cross(row[3] - row[0])
                    .normalize_or(Vec3::Y),
                dye,
            )?;
        }
    }
    if let Some(lower) = down {
        let out = (lower - top).with_y(0.).normalize();
        let angle = out.z.atan2(out.x);
        let width = 0.61 / r;
        let flow = |i: usize, j: usize| {
            let f = i as f32 / 16. - 0.5;
            let a = angle + f * width;
            let lip = rim(a);
            let d = lip[6] + axis(a) * 0.20 + Vec3::Y * 0.037;
            let end =
                top.lerp(lower, 0.735).with_y(lower.y - 0.042) + v(-out.z, 0., out.x) * (0.88 * f);
            match j {
                0 => lip[8],
                1 => lip[7] + Vec3::Y * 0.022,
                2 => d,
                _ => {
                    let t = (j as f32 - 2.) / 5.;
                    let x = d.lerp(end, t);
                    x.with_y(d.y + (end.y - d.y) * t * t)
                }
            }
        };
        for i in 0..16 {
            for j in 0..7 {
                let p = [
                    flow(i, j),
                    flow(i + 1, j),
                    flow(i + 1, j + 1),
                    flow(i, j + 1),
                ];
                let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(out);
                let tint = if i % 3 == 0 {
                    rgb(232, 246, 236)
                } else {
                    rgb(148, 205, 203)
                };
                quad(foam, &Mat4::IDENTITY, p, n, tint)?;
            }
        }
        let toe = flow(8, 7);
        for i in 0..16 {
            let a = i as f32 * TAU / 16.;
            let p = toe + v(a.sin() * 0.49, 0.045, a.cos() * 0.34);
            drum(
                foam,
                p,
                Vec3::Y,
                0.074 + 0.041 * (3. * a).sin(),
                0.012,
                rgb(213, 245, 233),
            )?;
        }
    }
    Ok(())
}
