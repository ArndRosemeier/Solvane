//! The lantern houses of the Concord: a rusticated foot, four turned columns
//! that carry arches, a bracketed cornice and a tent of standing-seam copper
//! gone green. A caged flame hangs in each. The same cage, smaller, stands on
//! the parapet's posts. Target: `calibration/concord_span/reference/lantern_house.jpg`.

use super::*;
use crate::land::quad;
use crate::towns::landmarks::stonework::section;
use std::f32::consts::TAU;

/// Half the way between two columns, and half the opening under an arch.
const COLUMN: f32 = 1.15;
const REACH: f32 = 0.84;
const FLOOR: f32 = 2.56;
const SPRINGS: f32 = 4.54;
const CROWN: f32 = 5.75;
const EAVES: f32 = 6.38;
const TENT: f32 = 2.45;

fn bronze() -> Color {
    rgb(104, 72, 44)
}

fn toned(c: Color, rng: &mut Rng, by: f32) -> Color {
    let k = 1. - rng.range([0., by]);
    Color { r: c.r * k, g: c.g * k, b: c.b * k, a: c.a }
}

/// A flat piece with six faces: `p` runs round its back, then round its front.
fn wedge(m: &mut Mesh, p: [Vec3; 8], c: Color) -> EngineResult<()> {
    let mid = p.iter().sum::<Vec3>() / 8.;
    for [i, j, k, l] in [[0, 1, 2, 3], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]] {
        face(m, [p[i], p[j], p[k], p[l]], (p[i] + p[j] + p[k] + p[l]) * 0.25 - mid, c)?;
    }
    Ok(())
}

/// Four corners in a plane, seen from the side `out` points to.
fn face(m: &mut Mesh, p: [Vec3; 4], out: Vec3, c: Color) -> EngineResult<()> {
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
    if n.dot(out) < 0. {
        return quad(m, &Mat4::IDENTITY, [p[3], p[2], p[1], p[0]], -n, c);
    }
    quad(m, &Mat4::IDENTITY, p, n, c)
}

/// The four sides, each as its own way along and its way out.
fn sides() -> [[Vec3; 2]; 4] {
    [[Vec3::X, Vec3::Z], [Vec3::NEG_Z, Vec3::X], [Vec3::NEG_X, Vec3::NEG_Z], [Vec3::Z, Vec3::NEG_X]]
}

/// Square courses one on the other: foot and head over the ground, and how
/// wide each is.
fn courses(m: &mut Mesh, p: Vec3, rows: &[(f32, f32, f32, f32)], bevel: f32, c: Color) -> EngineResult<()> {
    for &(y, w, top, wide) in rows {
        section(m, p + Vec3::Y * y, [w; 2], p + Vec3::Y * top, [wide; 2], bevel, c)?;
    }
    Ok(())
}

/// A caged flame, not a lit block: glass behind six bars and three hoops,
/// under a hood. `at` is the middle of its foot.
pub(super) fn cage(trim: &mut Mesh, glow: &mut Mesh, at: Vec3, size: f32) -> EngineResult<()> {
    let up = |y: f32| at + Vec3::Y * (y * size);
    let turned = |m: &mut Mesh, y: f32, r: f32, top: f32, t: f32, c| taper(m, up(y), up(top), r * size, t * size, c, 6);
    turned(glow, 0.14, 0.17, 0.95, 0.21, rgb(255, 138, 44))?;
    turned(trim, 0., 0.2, 0.1, 0.36, bronze())?;
    turned(trim, 0.1, 0.36, 0.16, 0.36, rgb(118, 81, 39))?;
    turned(trim, 0.93, 0.38, 1., 0.42, rgb(118, 81, 39))?;
    turned(trim, 1., 0.42, 1.12, 0.26, rgb(58, 118, 104))?;
    turned(trim, 1.12, 0.26, 1.34, 0.07, rgb(58, 118, 104))?;
    turned(trim, 1.34, 0.055, 1.46, 0.03, bronze())?;
    // The bars stand before the edges of the six-sided plates.
    let round = |k: usize, y: f32| {
        let (sin, cos) = (TAU * k as f32 / 6.).sin_cos();
        up(y) + Vec3::new(cos, 0., sin) * (0.3 * size)
    };
    for k in 0..6 {
        beam(trim, round(k, 0.12), round(k, 0.97), 0.035 * size, bronze())?;
        beam(trim, round(k, 0.56), round(k + 1, 0.56), 0.028 * size, bronze())?;
    }
    Ok(())
}

/// A whole house over the middle of its foot at `p`.
pub(super) fn raise(s: &mut Section, p: Vec3, seed: u64) -> EngineResult<()> {
    let light = build([&mut s.stone, &mut s.trim, &mut s.glow], p, seed)?;
    s.art.lanterns.push(s.at + light);
    s.solid(p, Vec3::new(3.2, EAVES, 3.2));
    Ok(())
}

/// Its stone, its metal and its flame. Answers where the light is.
fn build([stone, trim, glow]: [&mut Mesh; 3], p: Vec3, seed: u64) -> EngineResult<Vec3> {
    let mut rng = Rng::new(seed * 977 + 41);
    foot(stone, p, &mut rng)?;
    columns(stone, p, &mut rng)?;
    for [along, out] in sides() {
        arch(stone, p, along, out, &mut rng)?;
    }
    cornice(stone, p, &mut rng)?;
    tent(trim, p, &mut rng)?;
    // The cage hangs on a chain from the ceiling.
    let size = 1.25;
    let low = FLOOR + 0.5;
    cage(trim, glow, p + Vec3::Y * low, size)?;
    let hook = low + 1.44 * size;
    let links = 7;
    let step = (CROWN - hook) / links as f32;
    for k in 0..links {
        let y = p + Vec3::Y * (hook + (k as f32 + 0.5) * step);
        let flat = if k % 2 == 0 { Vec3::new(0.1, step * 1.3, 0.026) } else { Vec3::new(0.026, step * 1.3, 0.1) };
        block(trim, y - Vec3::Y * flat.y * 0.5, flat, bronze())?;
    }
    Ok(p + Vec3::Y * (low + 0.6 * size))
}

fn foot(m: &mut Mesh, p: Vec3, rng: &mut Rng) -> EngineResult<()> {
    courses(m, p, &[(-0.2, 3.44, 0.3, 3.44), (0.3, 3.44, 0.44, 3.14)], 0.05, coping())?;
    // The joints lie in the shade of a core behind the face.
    section(m, p + Vec3::Y * 0.43, [2.88; 2], p + Vec3::Y * 2.21, [2.88; 2], 0.02, shadow())?;
    for (side, [along, out]) in sides().into_iter().enumerate() {
        for k in 0..4 {
            // Between the corner stones, which lie long on every other course.
            let half = if (k + side) % 2 == 0 { 0.93 } else { 1.13 } - 0.012;
            let y = 0.44 + k as f32 * 0.4425;
            let mut from = -half;
            for i in 0..3 {
                let to = if i == 2 { half } else { -half + half * 2. * (i + 1) as f32 / 3. + rng.range([-0.14, 0.14]) };
                let long = to - from - 0.022;
                let proud = rng.range([0.03, 0.055]);
                let foot = p + along * ((from + to) * 0.5) + out * (1.44 + proud - 0.15) + Vec3::Y * (y + 0.011);
                let size = along.abs() * long + out.abs() * 0.3;
                let dye = toned(ashlar(), rng, 0.22);
                section(m, foot, [size.x, size.z], foot + Vec3::Y * 0.4205, [size.x, size.z], 0.022, dye)?;
                from = to;
            }
        }
    }
    // Long and short stones up each corner.
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let mut y = 0.44;
        for k in 0..4 {
            let high = 0.4425;
            let (a, b) = if k % 2 == 0 { (0.62, 0.42) } else { (0.42, 0.62) };
            let mid = p + Vec3::new(x * (1.55 - a * 0.5), y + 0.008, z * (1.55 - b * 0.5));
            section(m, mid, [a, b], mid + Vec3::Y * (high - 0.016), [a, b], 0.035, toned(coping(), rng, 0.16))?;
            y += high;
        }
    }
    courses(
        m,
        p,
        &[(2.2, 3.16, 2.33, 3.46), (2.33, 3.6, 2.5, 3.6), (2.5, 3.5, FLOOR, 3.36)],
        0.035,
        coping(),
    )?;
    // A row of small teeth under the ledge.
    for [along, out] in sides() {
        for k in -6..=6 {
            let at = p + out * 1.6 + along * (k as f32 * 0.235) + Vec3::Y * 2.105;
            section(m, at, [0.12; 2], at + Vec3::Y * 0.17, [0.12; 2], 0.012, ashlar())?;
        }
    }
    Ok(())
}

fn columns(m: &mut Mesh, p: Vec3, rng: &mut Rng) -> EngineResult<()> {
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let at = p + Vec3::new(x * COLUMN, 0., z * COLUMN);
        let up = |y: f32| at + Vec3::Y * y;
        let c = toned(coping(), rng, 0.12);
        section(m, up(FLOOR - 0.01), [0.62; 2], up(2.7), [0.62; 2], 0.03, c)?;
        for (y, r, top, t) in [
            (2.7, 0.27, 2.75, 0.3),
            (2.75, 0.3, 2.81, 0.26),
            (2.81, 0.22, 2.86, 0.205),
            (2.86, 0.195, 4.12, 0.165),
            (4.12, 0.205, 4.17, 0.205),
            (4.17, 0.175, 4.3, 0.22),
            (4.3, 0.22, 4.42, 0.36),
        ] {
            taper(m, up(y), up(top), r, t, c, 14)?;
        }
        section(m, up(4.42), [0.64; 2], up(SPRINGS), [0.68; 2], 0.03, c)?;
        // The pier over it, up to the cornice.
        let c = toned(ashlar(), rng, 0.12);
        section(m, up(SPRINGS), [0.62; 2], up(CROWN), [0.62; 2], 0.025, c)?;
    }
    Ok(())
}

/// One side's arch between two piers: the flat wall over it, and the ring of
/// cut stones a little proud of that.
fn arch(m: &mut Mesh, p: Vec3, along: Vec3, out: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let mid = p + out * COLUMN + Vec3::Y * SPRINGS;
    let at = |x: f32, y: f32, z: f32| mid + along * x + Vec3::Y * y + out * z;
    const DEEP: f32 = 0.2;
    const PARTS: usize = 18;
    let rim = |k: usize| {
        let (sin, cos) = (PI * k as f32 / PARTS as f32).sin_cos();
        [REACH * cos, REACH * sin]
    };
    let c = toned(ashlar(), rng, 0.1);
    for k in 0..PARTS {
        let ([x0, y0], [x1, y1]) = (rim(k), rim(k + 1));
        for z in [-DEEP, DEEP] {
            face(m, [at(x0, y0, z), at(x0, CROWN - SPRINGS, z), at(x1, CROWN - SPRINGS, z), at(x1, y1, z)], out * z, c)?;
        }
        let under = [at(x0, y0, -DEEP), at(x0, y0, DEEP), at(x1, y1, DEEP), at(x1, y1, -DEEP)];
        face(m, under, at(0., 0., 0.) - at(x0 + x1, y0 + y1, 0.), c)?;
    }
    const STONES: usize = 11;
    for k in 0..STONES {
        let key = k == STONES / 2;
        let gap = 0.012;
        let a = PI * k as f32 / STONES as f32 + gap;
        let b = PI * (k + 1) as f32 / STONES as f32 - gap;
        let (inner, outer) = if key { (REACH - 0.05, REACH + 0.3) } else { (REACH - 0.02, REACH + 0.19) };
        let deep = DEEP + if key { 0.085 } else { 0.045 } + rng.range([0., 0.008]);
        let c = toned(coping(), rng, 0.2);
        let ring = |phi: f32, r: f32, z: f32| at(r * phi.cos(), r * phi.sin(), z);
        let back = [ring(a, inner, -deep), ring(a, outer, -deep), ring(b, outer, -deep), ring(b, inner, -deep)];
        let front = [ring(a, inner, deep), ring(a, outer, deep), ring(b, outer, deep), ring(b, inner, deep)];
        wedge(m, [back[0], back[1], back[2], back[3], front[0], front[1], front[2], front[3]], c)?;
    }
    Ok(())
}

fn cornice(m: &mut Mesh, p: Vec3, rng: &mut Rng) -> EngineResult<()> {
    courses(
        m,
        p,
        &[(CROWN, 3.08, 5.87, 3.12), (5.87, 2.94, 6.12, 2.94), (6.12, 3.2, 6.2, 3.52), (6.2, 3.6, 6.31, 3.6)],
        0.03,
        coping(),
    )?;
    for [along, out] in sides() {
        for k in -3..=3 {
            // Corbels: deep at the top, curved away below.
            let x = along * (k as f32 * 0.44);
            let c = toned(coping(), rng, 0.14);
            let at = |far: f32, y: f32| p + x + out * far + Vec3::Y * y;
            let half = along * 0.075;
            for [(a, low), (b, high)] in [[(1.52, 5.89), (1.6, 6.0)], [(1.6, 6.0), (1.72, 6.127)]] {
                let (y, top) = (at(1.44, low), at(1.44, high));
                let (q, r) = (at(a, low), at(b, high));
                wedge(m, [y - half, q - half, r - half, top - half, y + half, q + half, r + half, top + half], c)?;
            }
        }
    }
    Ok(())
}

/// The tent's half width at the share `t` of its height: flared at the eaves,
/// steep above.
fn slope(t: f32) -> f32 {
    0.17 + 1.83 * (1. - t).powf(2.1)
}

fn tent(m: &mut Mesh, p: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let green = rgb(98, 146, 126);
    courses(m, p, &[(6.31, 3.84, EAVES, 4.)], 0.015, toned(green, rng, 0.2))?;
    const RINGS: usize = 9;
    const SHEETS: usize = 8;
    for [along, out] in sides() {
        let at = |u: f32, k: usize, lift: f32| {
            let t = k as f32 / RINGS as f32;
            let w = slope(t);
            // Off the sheet the way it faces.
            let lean = 1.83 * 2.1 * (1. - t).powf(1.1) / TENT;
            let n = (out + Vec3::Y * lean).normalize();
            p + along * (u * w) + out * w + Vec3::Y * (EAVES + TENT * t) + n * lift
        };
        let edge = |i: usize| i as f32 / SHEETS as f32 * 2. - 1.;
        for i in 0..SHEETS {
            // Every sheet has weathered in its own way, brown where rain
            // does not reach it yet.
            let own = toned(green, rng, 0.3);
            for k in 0..RINGS {
                let brown = rng.range([0., 0.3]) * (1. - k as f32 / RINGS as f32);
                let c = Color { r: own.r + brown * 0.12, g: own.g * (1. - brown * 0.8), b: own.b * (1. - brown), a: 1. };
                let q = [at(edge(i), k, 0.), at(edge(i + 1), k, 0.), at(edge(i + 1), k + 1, 0.), at(edge(i), k + 1, 0.)];
                face(m, q, out + Vec3::Y, c)?;
            }
        }
        let seam = toned(rgb(122, 164, 142), rng, 0.2);
        for i in 0..SHEETS {
            // One of the two ribs of a hip belongs to each side.
            let size = if i == 0 { 0.095 } else { 0.042 };
            for k in 0..RINGS {
                beam(m, at(edge(i), k, 0.012), at(edge(i), k + 1, 0.012), size, seam)?;
            }
        }
    }
    // The finial: a turned stem that holds up the moon.
    let top = p + Vec3::Y * (EAVES + TENT);
    section(m, top - Vec3::Y * 0.03, [0.48; 2], top + Vec3::Y * 0.08, [0.44; 2], 0.03, bronze())?;
    for (y, r, end, t) in [
        (0.08, 0.17, 0.2, 0.08),
        (0.2, 0.06, 0.34, 0.06),
        (0.34, 0.075, 0.4, 0.13),
        (0.4, 0.13, 0.46, 0.075),
        (0.46, 0.045, 0.86, 0.03),
    ] {
        taper(m, top + Vec3::Y * y, top + Vec3::Y * end, r, t, bronze(), 12)?;
    }
    m.append_translated(&Shape::ball((0., 0., 0.), 0.14, rgb(214, 204, 176))?, top + Vec3::Y * 0.96)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 3] = ["stone", "trim", "glow"];

    fn parts() -> [Mesh; 3] {
        let mut parts = [Mesh::new(), Mesh::new(), Mesh::new()];
        build(parts.each_mut(), Vec3::ZERO, 3).unwrap();
        parts
    }

    #[test]
    fn a_lantern_house_looks_outwards() {
        for (name, part) in NAMES.into_iter().zip(&parts()) {
            let found = engine::inside_out::find(&part.build());
            assert!(found.is_empty(), "{name}: {found:?}");
        }
        // The tent runs in one curve from its eaves to its top.
        assert!((0..20).all(|k| slope(k as f32 / 20.) > slope((k + 1) as f32 / 20.)));
    }

    #[test]
    fn no_face_of_a_lantern_house_flickers() {
        crate::flicker::notes();
        let parts = parts();
        let notes = crate::flicker::notes();
        let mut check = engine::zfight::ZFightCheck::new();
        for (name, part) in NAMES.into_iter().zip(&parts) {
            check.add(name, part, Place::default());
        }
        let found = crate::flicker::Flickers::new(&check, &notes, Vec3::ZERO, "none", |_| false);
        assert_eq!(found.print("lantern house", (0, 0.)), 0);
    }
}
