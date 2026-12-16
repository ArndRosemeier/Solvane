//! Travertine lips accrete round three shallow pools. The teal goes pale
//! over the shelves. Vents under the rims release steam into the wind.
use super::*;

pub(super) fn build(s: &mut Site<'_>) -> EngineResult<()> {
    let mut water = Mesh::new();
    let mut rock = Mesh::new();
    let mut level = f32::NEG_INFINITY;
    for (x, z, r) in [(-5.4, 0.2, 3.27), (-0.65, -4.9, 3.69), (5., -8.55, 3.62)] {
        let foot = s.ground(x, z);
        let mut low = foot.y;
        let mut high = foot.y;
        for i in 0..12 {
            let (d, e) = (i as f32 * TAU / 12.).sin_cos();
            let y = s.ground(x + r * d, z + r * e).y;
            low = low.min(y);
            high = high.max(y);
        }
        level = (level + 0.78).max(high + 0.63);
        let top = v(x, level, z);
        pool(&mut rock, &mut water, top, r, low - 0.42)?;
        // Four overlapping chords preserve the rounded outline for both
        // physical movement and the combat cover map.
        for i in 0..4 {
            s.art.solid(
                s.place(v(x, (level + low - 0.42) * 0.5, z))
                    .with_yaw_deg(i as f32 * 45.),
                v(r * 0.888, (level - low + 0.42) * 0.5, r * 0.37),
            );
        }
        s.art.steam.push(s.at.position + top + Vec3::Y * 0.04);
    }
    water.set_surface_material(SurfaceMaterial {
        roughness: 0.105,
        metallic: 0.21,
        emission: 0.19,
        ..SurfaceMaterial::DEFAULT
    });
    s.art.add(water, s.at);
    rock.set_surface_material(SurfaceMaterial::STONE.with_variation(86., 3.));
    s.art.add(rock, s.at);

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

fn pool(rock: &mut Mesh, water: &mut Mesh, top: Vec3, r: f32, floor: f32) -> EngineResult<()> {
    const N: usize = 80;
    let axis = |a: f32| v(a.cos(), 0., a.sin());
    let step = TAU / N as f32;
    let radius = |a: f32| {
        let wave = (a * 7.).sin() * 0.022 + (a * 3.).cos() * 0.037;
        let flutes = (a * 23.).sin() * 0.018;
        (r * (1. + wave + flutes), flutes)
    };
    let rim = |a: f32| {
        let n = axis(a);
        let (reach, flutes) = radius(a);
        let p = top + n * reach;
        let lip = 0.10 + 0.062 * (a * 9.).cos();
        [
            v(p.x, floor, p.z),
            p - Vec3::Y * (0.39 + flutes * 8.),
            p + Vec3::Y * (lip - 0.19),
            p - n * 0.084 + Vec3::Y * lip,
            p - n * 0.29 + Vec3::Y * (lip + 0.051),
            p - n * 0.472 - Vec3::Y * 0.078,
        ]
    };
    let teal = rgb(33, 143, 147);
    let cream = rgb(238, 210, 157);
    let ochre = rgb(176, 96, 39);
    drum(water, top - Vec3::Y * 0.045, Vec3::Y, 0.275, 0.09, teal)?;
    for i in 0..N {
        let a = i as f32 * step;
        let (p, q) = (rim(a), rim(a + step));
        let n = axis(a + step * 0.5);
        let stain = (0.45 + 0.36 * (a * 5.).sin() + 0.18 * (a * 28.).cos()).clamp(0., 1.);
        for k in 0..5 {
            let normal = match k {
                0 | 1 => n,
                2 => (n + Vec3::Y).normalize(),
                3 => Vec3::Y,
                _ => -n,
            };
            let dye = cream.lerp(ochre, stain * [0.94, 0.66, 0.31, 0.11, 0.67][k]);
            quad(
                rock,
                &Mat4::IDENTITY,
                [p[k], q[k], q[k + 1], p[k + 1]],
                normal,
                dye,
            )?;
        }
        // Interrupted highlights break up the surface. Keep their edges
        // shared so no light shines through the shelf from below.
        for j in 0..9 {
            let point = |theta: f32, k: usize| {
                let t = k as f32 / 9.;
                // Terminate in the same scalloped wall, between its
                // inside bevel and outside edge, even in the deepest flute.
                let d = 0.22 + (radius(theta).0 - 0.45) * t + 0.03 * (theta * 6. + t * 20.).sin();
                top + axis(theta) * d - Vec3::Y * (0.014 * (theta * 5. + t * 36.).sin().abs())
            };
            let row = [
                point(a, j),
                point(a + step, j),
                point(a + step, j + 1),
                point(a, j + 1),
            ];
            let dye = teal.lerp(
                rgb(184, 228, 198),
                (j as f32 / 9.).powi(4) * 0.92 + if (j * 7 + i * 19) % 23 == 0 { 0.17 } else { 0. },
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
    Ok(())
}
