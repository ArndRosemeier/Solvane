//! The hospice is a machine. Each numbered recess feeds the same
//! copper main. VII still has a dyer's strip of blue linen in the catch.
use super::{beam, stone, Cloister, Site, RELIQUARY, VII};
use crate::{
    land::quad,
    title::{lathe, Facing},
};
use engine::prelude::*;
use std::f32::consts::TAU;

fn pipe(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: Color) -> EngineResult<()> {
    let d = b - a;
    m.append_translated(
        &Mesh::cylinder((a + b) * 0.5, d.normalize(), r, d.length(), 10, c)?,
        Vec3::ZERO,
    )
}

fn plate(m: &mut Mesh, at: Vec3, number: &str) -> EngineResult<()> {
    let gold = rgb(221, 162, 85);
    let dark = rgb(33, 22, 18);
    m.add_box(at, [0.84, 0.34, 0.06], gold)?;
    let face = at - Vec3::Z * 0.036;
    m.add_box(face, [0.76, 0.28, 0.017], rgb(159, 110, 63))?;
    for side in [-1., 1.] {
        m.add_box(face + Vec3::X * 0.336 * side, [0.044, 0.044, 0.02], dark)?;
    }
    // The player faces +v. Positive u points to screen left.
    for (i, c) in number.bytes().rev().enumerate() {
        let p = face + Vec3::X * ((i as f32 - (number.len() - 1) as f32 * 0.5) * 0.119)
            - Vec3::Z * 0.022;
        let y = Vec3::Y * 0.094;
        let x = Vec3::X * 0.047;
        let gold = dark;
        match c {
            b'V' => {
                for s in [-1., 1.] {
                    beam(m, p - y, p + y + x * s, 0.022, gold)?;
                }
            }
            b'X' => {
                for s in [-1., 1.] {
                    beam(m, p - y - x * s, p + y + x * s, 0.022, gold)?;
                }
            }
            _ => beam(m, p - y, p + y, 0.025, gold)?,
        }
    }
    Ok(())
}

pub(super) fn prepare(s: Site, out: &mut stone::Stone) -> EngineResult<()> {
    let mut stonework = Mesh::new();
    let mut bronze = Mesh::new();
    let mut liquid = Mesh::new();
    let mut amber = Mesh::new();
    let brass = rgb(181, 113, 49);
    let patina = rgb(56, 102, 92);
    let aqua = rgb(70, 213, 218);
    let dark = rgb(35, 32, 31);
    let gray = rgb(116, 109, 95);
    let h = Cloister::CRYPT_FLOOR;
    let flask = lathe(
        &[
            (0.031, 0.),
            (0.078, 0.03),
            (0.094, 0.12),
            (0.092, 0.38),
            (0.041, 0.46),
            (0.042, 0.55),
        ],
        12,
        aqua,
        Facing::Out,
        &|_, _| true,
    )?;
    let seal = lathe(
        &[(0.05, 0.), (0.049, 0.03), (0.044, 0.049)],
        10,
        brass,
        Facing::Out,
        &|_, _| true,
    )?;
    let mut stand = |p: Vec3| -> EngineResult<()> {
        for y in [0., 0.53] {
            bronze.append_translated(&seal, p + Vec3::Y * y)?;
        }
        liquid.append_translated(&flask, p)?;
        Ok(())
    };
    // Small glass ampoules on the corbel below the halo.
    for sign in [-1., 1.] {
        for j in 0..5 {
            stand(Vec3::new(sign * (1.9 + j as f32 * 0.24), 1.16, 115.9))?;
        }
    }
    drop(stand);
    // Numerals are read from the aisle looking along +v. Stagger the
    // mortar and the small votives. Leave the cross passage open.
    for (i, (x, numeral)) in [
        (-9.8, "I"),
        (-8.55, "II"),
        (-7.3, "III"),
        (-6.05, "IV"),
        (-4.8, "V"),
        (-3.55, "VI"),
        (VII[0], "VII"),
        (5.25, "VIII"),
        (6.5, "IX"),
        (7.75, "X"),
        (9., "XI"),
        (10.25, "XII"),
    ]
    .into_iter()
    .enumerate()
    {
        let p = |y: f32, z: f32| Vec3::new(x, y, z);
        let shade = gray.lerp(dark, (i * 7 % 5) as f32 * 0.061);
        stonework.add_box(p(1.47, 88.82), [1.2, 2.94, 0.32], dark)?;
        stonework.add_box(p(1.36, 88.619), [1.02, 2.48, 0.095], shade)?;
        for dir in [-1., 1.] {
            stonework.add_box(
                p(1.52, 88.52) + Vec3::X * dir * 0.546,
                [0.123, 2.88, 0.29],
                gray,
            )?;
            for y in [0.26, 2.44, 2.64] {
                stonework.add_box(
                    p(y, 88.515) + Vec3::X * dir * 0.546,
                    [0.15, 0.104, 0.33],
                    shade,
                )?;
            }
            beam(
                &mut bronze,
                p(1.91, 88.53),
                p(2.16, 88.53) + Vec3::X * 0.25 * dir,
                0.036,
                brass,
            )?;
        }
        stonework.add_box(p(0.74, 88.44), [1.11, 0.12, 0.54], gray)?;
        stonework.add_box(p(2.88, 88.59), [1.22, 0.18, 0.55], shade)?;
        out.solids
            .push((s.place(x, h + 1.47, 88.59, 0.), Vec3::new(0.6, 1.47, 0.41)));
        plate(&mut bronze, p(1.37, 88.49), numeral)?;
        for sign in [-1., 1.] {
            let vertical = Vec3::X * 0.405 * sign;
            beam(
                &mut bronze,
                p(1.63, 88.55) + vertical,
                p(2.39, 88.55) + vertical,
                0.023,
                brass,
            )?;
            for y in [1.61, 2.41] {
                bronze.add_box(p(y, 88.532) + vertical, [0.083, 0.083, 0.04], brass)?;
                bronze.add_box(p(y, 88.509) + vertical, [0.029, 0.029, 0.021], patina)?;
            }
        }
        for y in [1.61, 2.41] {
            bronze.add_box(p(y, 88.547), [0.82, 0.023, 0.02], brass)?;
        }
        let feed = p(2.31, 88.31);
        liquid.append_translated(&flask, feed)?;
        for y in [0., 0.53] {
            bronze.append_translated(&seal, feed + Vec3::Y * y)?;
        }
        pipe(&mut bronze, p(2.86, 88.31), p(3.12, 88.31), 0.041, patina)?;
        for j in 0..3 {
            let at = p(0.8, 88.31) + Vec3::X * (j as f32 - 1.) * 0.217;
            let tip = at + Vec3::Y * (0.08 + 0.026 * ((i + 3 * j) % 7) as f32);
            pipe(&mut stonework, at, tip, 0.052, rgb(223, 190, 126))?;
            pipe(
                &mut stonework,
                at,
                at + Vec3::Y * 0.024,
                0.092,
                rgb(214, 181, 137),
            )?;
            let drip = at - Vec3::Z * 0.143;
            beam(&mut stonework, at, drip, 0.028, rgb(212, 188, 153))?;
            beam(
                &mut stonework,
                drip,
                drip - Vec3::Y * (0.039 + 0.022 * ((i + 2 * j) % 5) as f32),
                0.023,
                rgb(219, 192, 156),
            )?;
            if (i + j) % 3 != 0 {
                amber.add_box(
                    tip + Vec3::Y * 0.038,
                    [0.027, 0.078, 0.027],
                    rgb(255, 155, 56),
                )?;
            }
        }
        if i == 6 {
            for j in 0..11 {
                let cloth = |k: usize, y: f32| {
                    p(y, 88.14 - 0.032 * ((k as f32) * 1.3).sin())
                        + Vec3::X * (0.028 * k as f32 - 0.154)
                };
                quad(
                    &mut stonework,
                    &Mat4::IDENTITY,
                    [
                        cloth(j, 0.82),
                        cloth(j + 1, 0.82),
                        cloth(j + 1, 0.23 + (j % 3) as f32 * 0.02),
                        cloth(j, 0.23),
                    ],
                    -Vec3::Z,
                    rgb(27, 38, 148),
                )?;
            }
            let centre = p(0.52, 88.102);
            for k in 0..12 {
                let (sn, cs) = (TAU * k as f32 / 12.).sin_cos();
                let ray = Vec3::new(sn, cs, 0.);
                beam(
                    &mut bronze,
                    centre + ray * 0.038,
                    centre + ray * (if k % 2 == 0 { 0.095 } else { 0.062 }),
                    0.008,
                    brass,
                )?;
            }
            for j in -5..=5 {
                let edge = p(0.235, 88.127) + Vec3::X * j as f32 * 0.026;
                beam(
                    &mut stonework,
                    edge,
                    edge - Vec3::Y * (0.046 + 0.018 * (j as f32).sin()),
                    0.009,
                    rgb(40, 54, 112),
                )?;
            }
            out.lamps.push(
                Lamp::point(s.point(x, h + 1.94, 86.97), rgb(245, 220, 189), 1.38, 3.4)
                    .shadows(false),
            );
        }
    }
    for side in [-1., 1.] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
        // All the glass chambers drain into the crypt. Copper collars
        // hold the parallel lines away from the crown of the arch.
        for (z, r, c) in [(88.31, 0.083, brass), (88.16, 0.041, patina)] {
            pipe(&mut bronze, at(10.5, 3.12, z), at(2.3, 3.12, z), r, c)?;
            pipe(&mut bronze, at(2.3, 3.12, z), at(2.3, 0.18, z), r, c)?;
            for j in 0..9 {
                let x = 2.4 + j as f32;
                pipe(
                    &mut bronze,
                    at(x, 3.12, z),
                    at(x + 0.07, 3.12, z),
                    r + 0.019,
                    dark,
                )?;
            }
        }
        // Opposite wall, empty niches between the two stair flights.
        for j in 0..4 {
            let u = 3.4 + j as f32 * 2.;
            for y in [0.74, 1.64, 2.54] {
                let a = at(u, y, 83.17);
                stonework.add_box(a, [1.95, 0.85, 0.23], dark)?;
                stonework.add_box(a + Vec3::Y * 0.37, [1.96, 0.12, 0.69], gray)?;
                stonework.add_box(a + Vec3::X * 0.91 * side, [0.15, 0.83, 0.58], gray)?;
                bronze.add_box(a + Vec3::new(0., 0.33, 0.36), [0.4, 0.12, 0.04], brass)?;
            }
        }
        out.solids.push((
            s.place(side * 6.4, h + 1.6, 83.24, 0.),
            Vec3::new(4., 1.5, 0.26),
        ));
    }

    // The gilded disc in the nave has cracked clean through down here.
    let center = Vec3::new(RELIQUARY[0], 5.94, 116.28);
    stone::choir::sun(&mut bronze, center, Vec3::Y, 1., true)?;
    let polar = |i: usize, r: f32| {
        let (sn, cs) = (i as f32 * TAU / 48.).sin_cos();
        center + Vec3::new(sn * r, cs * r, 0.074)
    };
    for i in 0..48 {
        if matches!(i,5..=9|25..=27|41..=43) {
            continue;
        }
        let a = polar(i, 2.33);
        let b = polar(i + 1, 2.33);
        let c = polar(i + 1, 1.42);
        let d = polar(i, 1.42);
        quad(
            &mut amber,
            &Mat4::IDENTITY,
            [a, b, c, d],
            -Vec3::Z,
            rgb(197, 98 + ((i * 13) % 67) as u8, 36),
        )?;
        beam(&mut bronze, c, d, 0.057, brass)?;
        beam(&mut bronze, a, d, 0.044, dark)?;
        if i % 7 == 3 || matches!(i, 4 | 10 | 24 | 28 | 40 | 44) {
            let crack = |r: f32, offset: f32| polar(i, r) + Vec3::new(offset, 0., -0.18);
            let joints = [
                crack(1.43, 0.),
                crack(1.92, -0.14),
                crack(2.23, 0.05),
                crack(2.65, -0.04),
            ];
            for pair in joints.windows(2) {
                beam(&mut bronze, pair[0], pair[1], 0.057, patina)?;
            }
        }
    }
    for sign in [-1., 1.] {
        beam(
            &mut bronze,
            center + Vec3::X * sign * 2.7,
            Vec3::new(sign * 6., 11., 116.75),
            0.095,
            brass,
        )?;
        for j in 0..5 {
            let top = Vec3::new(
                sign * (3.25 + j as f32 * 0.37),
                3. + ((j * 7) % 4) as f32 * 0.65,
                116.47,
            );
            pipe(&mut bronze, top, Vec3::new(top.x, 0., top.z), 0.13, brass)?;
            pipe(&mut bronze, top, top + Vec3::Y * 0.11, 0.172, patina)?;
        }
        out.lamps.push(
            Lamp::point(
                s.point(sign * 2.8, h + 4.5, 114.96),
                rgb(255, 176, 77),
                6.,
                7.,
            )
            .shadows(false),
        );
    }
    for (y, width, depth) in [
        (0., 6.6, 1.74),
        (0.18, 6.2, 1.59),
        (0.36, 5.86, 1.35),
        (0.98, 6.44, 1.68),
    ] {
        stonework.add_box([0., y + 0.09, 116.17], [width, 0.18, depth], gray)?;
    }
    stonework.add_box([0., 0.76, 116.17], [5.76, 0.48, 1.26], dark)?;
    out.solids.push((
        s.place(0., h + 0.58, 116.17, 0.),
        Vec3::new(3.3, 0.58, 0.87),
    ));
    // Soft reflected light from the mosaic gives the Abbot a face
    // against the bright glass, even with the player's lantern off.
    out.lamps.push(
        Lamp::point(s.point(-1.6, h + 3.38, 102.2), rgb(217, 209, 187), 4.8, 7.1).shadows(false),
    );
    bronze.set_surface_material(SurfaceMaterial {
        metallic: 0.64,
        roughness: 0.41,
        emission: 0.009,
        ..SurfaceMaterial::METAL
    });
    liquid.set_surface_material(SurfaceMaterial {
        emission: 0.036,
        roughness: 0.12,
        ..SurfaceMaterial::DEFAULT
    });
    amber.set_surface_material(SurfaceMaterial {
        emission: 0.021,
        roughness: 0.29,
        ..SurfaceMaterial::DEFAULT
    });
    for mesh in [stonework, bronze, liquid, amber] {
        out.pieces.push((mesh.prepare(), s.place(0., h, 0., 0.)));
    }
    Ok(())
}
