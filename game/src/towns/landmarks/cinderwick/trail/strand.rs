//! The abandoned gear sits in clinker, scree and colonies of fern. Keep all
//! sizes in metres. Only the small loose stone and fronds are walk-through.
use super::*;

pub(super) fn edge(s: &mut Site<'_>, outcrops: &[(f32, f32, f32, f32)]) -> EngineResult<()> {
    let mut basalt = Mesh::new();
    let mut ferns = Mesh::new();
    for (i, &(x, z, r, h)) in outcrops.iter().enumerate() {
        let p = s.ground(x, z);
        let seed = x * 0.49 + z * 2.7;
        stone(&mut basalt, p, r, h, seed)?;
        if h > 0.27 {
            s.solid(p - Vec3::Y * r, v(1.52 * r, r + h * 0.83, 1.35 * r));
        }
        // Debris fans away from each outcrop into the gaps between them.
        for j in 0..8 {
            let a = seed + j as f32 * 2.4;
            let loose = 0.07 + 0.17 * (a * 5.).sin().abs();
            let d = r * (0.78 + 0.08 * (j % 3) as f32) + loose * 1.72;
            let q = s.ground(x + d * a.cos(), z + d * a.sin());
            if j == 6 || j == 5 {
                flowers(&mut ferns, q - Vec3::Y * 0.062, a)?;
            }
            stone(&mut basalt, q, loose, loose * (0.56 + 0.36 * a.sin()), a)?;
            if j == 0 || (j == 3 && i % 5 == 0) {
                fern(
                    &mut ferns,
                    q - Vec3::Y * 0.07,
                    0.65 + 0.35 * a.sin().abs(),
                    a,
                )?;
            }
        }
    }
    texture_layer(NaturalLayer::RockFace).apply_scaled(&mut basalt, 1.9)?;
    basalt.set_growth(Growth {
        moss: 0.73,
        lichen: 0.079,
        stains: 0.78,
    })?;
    s.art.add(basalt, s.at);
    s.art.add(ferns, s.at);
    // Keep the vertex alloys, using only the forged layer's pits and roughness.
    s.metal
        .set_material_maps(texture_layer(MedievalLayer::Iron).material_maps())?;
    s.metal.set_growth(Growth {
        moss: 0.07,
        lichen: 0.021,
        stains: 0.89,
    })?;
    Ok(())
}

fn stone(m: &mut Mesh, p: Vec3, r: f32, h: f32, seed: f32) -> EngineResult<()> {
    let n = if r > 0.33 { 10 } else { 6 };
    let point = |i: usize, j: usize| {
        let a = TAU * (i % n) as f32 / n as f32 + seed;
        let k = (a * 7. + seed * 4.).sin();
        let d = r * [1.02, 0.94, 0.69, 0.21, 0.003][j] * (1. + 0.14 * k);
        let y = if j == 0 {
            -r * 1.25
        } else if j == 4 {
            h
        } else {
            h * [0., 0.22, 0.72, 0.95, 1.][j] * (1. + k * 0.15 + a.sin() * 0.13)
        };
        p + v(a.cos() * d + 0.23 * y * seed.cos(), y, a.sin() * d * 0.91)
    };
    for i in 0..n {
        for j in 0..4 {
            let q = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            let normal = (q[3] - q[0]).cross(q[1] - q[0]).normalize_or(Vec3::Y);
            let tint = rgb(143, 132, 132).lerp(
                rgb(233, 203, 174),
                0.47 + 0.37 * (i as f32 * 5.7 + seed).cos(),
            );
            quad(m, &Mat4::IDENTITY, q, normal, tint)?;
        }
    }
    Ok(())
}

fn fern(m: &mut Mesh, root: Vec3, size: f32, seed: f32) -> EngineResult<()> {
    for k in 0..6 {
        let a = seed + 2.4 * k as f32;
        let out = v(a.cos(), 0., a.sin());
        let side = Vec3::Y.cross(out);
        let len = size * (0.76 + 0.22 * (a * 4.3).sin());
        let at = |t: f32| root + len * (out * t + Vec3::Y * (2.37 * t - 1.94 * t * t));
        for j in 0..7 {
            let t = j as f32 / 7.;
            let base = at(t);
            let crest = at(t + 1. / 7.);
            let tip = side * 0.014;
            quad(
                m,
                &Mat4::IDENTITY,
                [base - tip, base + tip, crest + tip, crest - tip],
                Vec3::Y,
                rgb(130, 152, 42),
            )?;
            for d in [-1., 1.] {
                let w = side * d * len * (0.146 - 0.123 * t);
                let p = [
                    base,
                    base.lerp(crest, 0.34) + w * 0.57,
                    crest + w + Vec3::Y * 0.021,
                    base.lerp(crest, 0.88),
                ];
                let tint = rgb(46, 92, 34).lerp(rgb(182, 185, 59), t);
                for normal in [Vec3::Y, -Vec3::Y] {
                    quad(m, &Mat4::IDENTITY, p, normal, tint)?;
                }
            }
        }
    }
    Ok(())
}
fn flowers(m: &mut Mesh, base: Vec3, a: f32) -> EngineResult<()> {
    for k in 0..7 {
        let t = a + 2.4 * k as f32;
        let dir = v(t.cos(), 0., t.sin());
        let root = base + dir * 0.058;
        let tip = root + dir * 0.135 + Vec3::Y * (0.46 + 0.19 * (7. * t).sin());
        let side = Vec3::Y.cross(dir);
        for n in [dir, -dir] {
            quad(
                m,
                &Mat4::IDENTITY,
                [root, root + side * 0.021, tip + side * 0.013, tip],
                n,
                rgb(97, 129, 42),
            )?;
        }
        let dye = if a.sin() > 0. {
            rgb(228, 147, 31)
        } else {
            rgb(185, 101, 178)
        };
        for j in 0..4 {
            let b = tip.lerp(root, j as f32 * 0.071);
            let d = if j % 2 == 0 { side } else { -side };
            let petal = [
                b - d * 0.042,
                b + Vec3::Y * 0.056,
                b + d * 0.038,
                b + d * 0.014 - Vec3::Y * 0.028,
            ];
            for n in [dir, -dir] {
                quad(m, &Mat4::IDENTITY, petal, n, dye)?;
            }
        }
    }
    Ok(())
}
