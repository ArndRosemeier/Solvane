//! Shared castings. Each is uploaded once, including all six copies of a cage.
use super::{foundry::*, *};
use crate::{dungeon::add_turned_box, towns::landmarks::beam};
use std::f32::consts::TAU;

fn ring(m: &mut Mesh, x: f32, r: f32, w: f32, h: f32, color: Color) -> EngineResult<()> {
    for k in 0..48 {
        let a = k as f32 * TAU / 48.;
        let n = v(0., a.cos(), a.sin());
        add_turned_box(
            m,
            X * x + n * r,
            [X, n, X.cross(n)],
            v(w, h, (r + h * 0.5) * 0.132) * 0.5,
            color,
        )?;
    }
    Ok(())
}
pub(in crate::dungeon) fn wheel(radius: f32, water: bool) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let w = if water { 1.7 } else { 0.38 };
    let n = if water { 36 } else { 40 };
    for s in BOTH {
        for j in 0..n {
            let a = (j as f32 + 0.5) * TAU / n as f32;
            let d = v(0., a.cos(), a.sin());
            m.add_box(
                X * s * (w + 0.26) + d * (radius - 0.51),
                Vec3::splat(0.15),
                brass(),
            )?;
            if j % 3 == 0 {
                m.add_box(X * s * (w + 0.32) + d * 1.25, Vec3::splat(0.17), copper())?;
            }
        }
        ring(&mut m, s * w, radius - 0.44, 0.43, 0.65, copper())?;
        ring(&mut m, s * (w + 0.22), radius - 0.26, 0.12, 0.12, brass())?;
        ring(&mut m, s * w, radius * 0.65, 0.28, 0.31, iron())?;
        ring(&mut m, s * w, 1.26, 0.6, 0.46, brass())?;
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            let d = v(0., a.cos(), a.sin());
            let t = X.cross(d);
            let p = X * s * w;
            beam(&mut m, p, p + d * (radius - 0.5), 0.38, copper())?;
            beam(
                &mut m,
                p + d * (radius * 0.65),
                p + d * (radius * 0.79) + t * (radius * 0.43),
                0.21,
                brass(),
            )?;
            m.add_box(
                p + X * s * 0.24 + d * (radius - 0.52),
                Vec3::splat(0.27),
                brass(),
            )?;
        }
    }
    for i in 0..n {
        let a = i as f32 * TAU / n as f32;
        let d = v(0., a.cos(), a.sin());
        let t = X.cross(d);
        add_turned_box(
            &mut m,
            d * radius,
            [X, d, t],
            v(w, if water { 0.87 } else { 0.32 }, 0.17),
            if water { iron() } else { brass() },
        )?;
        if water {
            add_turned_box(
                &mut m,
                d * (radius + 0.73) - t * 0.27,
                [X, d, t],
                v(w + 0.02, 0.11, 0.36),
                brass(),
            )?;
        }
    }
    Ok(m)
}

pub(super) fn chain() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..(RUN / 0.8) as usize {
        let p = Y * (i as f32 * 0.8);
        let side = if i % 2 == 0 { X } else { Z };
        for s in BOTH {
            beam(
                &mut m,
                p - Y * 0.39 + side * s * 0.18,
                p + Y * 0.39 + side * s * 0.18,
                0.12,
                iron(),
            )?;
            beam(
                &mut m,
                p + Y * s * 0.39 - side * 0.18,
                p + Y * s * 0.39 + side * 0.18,
                0.14,
                brass(),
            )?;
        }
    }
    Ok(m)
}

pub(super) fn basket(freight: bool) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.add_box(-Y * 0.15, v(4.8, 0.3, 3.8), iron())?;
    for j in -8..=8 {
        m.add_box(v(0., 0., j as f32 * 0.21), v(4.7, 0.02, 0.035), copper())?;
    }
    // Rails stand a centimetre past the deck and the posts, so no face
    // shares a plane with theirs. The lowest row hangs below the deck.
    for s in BOTH {
        for y in [-0.25, 0.13, 1.25, 3.25] {
            let col = if y > 1. { brass() } else { copper() };
            m.add_box(v(0., y, s * 1.825), v(4.82, 0.12, 0.16), col)?;
            if y > 3. || y < 0. {
                m.add_box(v(s * 2.31, y, 0.), v(0.17, 0.12, 3.77), col)?;
            } else if s > 0. {
                m.add_box(v(2.31, y, 0.), v(0.16, 0.12, 3.7), col)?;
            }
        }
        for k in BOTH {
            let p = v(k * 2.29, 0., s * 1.8);
            beam(&mut m, p, p + Y * 3.35, 0.19, copper())?;
            beam(&mut m, p + Y * 3.3, Y * 4., 0.22, brass())?;
            for y in [0.2, 1.2, 3.1] {
                m.add_box(p + Y * y, Vec3::splat(0.28), brass())?;
            }
        }
        for j in -5..=5 {
            let p = v(j as f32 * 0.38, 0., s * 1.8);
            beam(&mut m, p, p + Y * 1.25, 0.065, iron())?;
        }
        beam(
            &mut m,
            v(2.32, 0., s * 1.8),
            v(2.32, 1.26, 0.),
            0.12,
            brass(),
        )?;
        beam(
            &mut m,
            v(2.32, 1.26, 0.),
            v(2.32, 3.26, s * 1.8),
            0.1,
            copper(),
        )?;
    }
    // The hanger rides on a sprocket tooth (0.34 thick): keep it thicker.
    m.add_box(v(1.6, 4., 0.), v(3.3, 0.36, 0.36), iron())?;
    if freight {
        m.add_box(Y * 0.64, v(4., 1.26, 3.), copper())?;
        for i in -3..=3 {
            let x = i as f32 * 0.5;
            m.add_box(
                v(x, 1.35, 0.),
                v(0.48, 0.38 + (x * 2.).cos() * 0.32, 2.4),
                iron(),
            )?;
        }
    }
    Ok(m)
}
pub(super) fn gate() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in -5..=5 {
        let p = Z * i as f32 * 0.32;
        beam(&mut m, p - Y * 0.76, p + Y * 0.76, 0.07, iron())?;
    }
    for y in [-0.72, 0., 0.72] {
        m.add_box(Y * y, v(0.16, 0.115, 3.61), brass())?;
    }
    for i in -3..=3 {
        let a = i as f32 * 0.38;
        let base = v(-0.15, 0., 0.);
        beam(
            &mut m,
            base,
            base + v(0., a.cos(), a.sin()) * 0.66,
            0.12,
            brass(),
        )?;
    }
    for i in -7..=7 {
        let p = v(-0.11, -0.72, i as f32 * 0.23);
        m.add_box(p, Vec3::splat(0.069), brass())?;
    }
    for s in BOTH {
        beam(
            &mut m,
            Y * 0.72 + Z * 1.72 * s,
            -Y * 0.72 - Z * 1.72 * s,
            0.12,
            copper(),
        )?;
    }
    Ok(m)
}
