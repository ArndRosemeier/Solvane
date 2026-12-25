//! The hammer hall: arches of riveted iron under the open sky, the three
//! drop hammers with their anvils, and gold in canals along its rim.
use super::city::{iron, patina, Built};
use super::ironwork::{bronze, cast_body, girder, slack, tackle};
use super::stages::{lit, poured, Piece};
use super::*;
use crate::dungeon::landmarks::forms::{arc_line, beam, hoop, lathe, turned};
use crate::dungeon::landmarks::hewn::{axes, block, SAWN, SPLIT};

/// Half across an arch between the middles of its piers, how high it springs
/// over the floor and how much higher its crown is.
const ARCH_HALF_M: f32 = 28.6;
const SPRING_M: f32 = 9.;
const ARCH_RISE_M: f32 = 17.;
/// Where they stand, along the hall.
const ARCHES_M: [f32; 3] = [-21., -5., 12.];

/// Where the hall's canals run round its middle, in degrees from +x towards
/// +z: clear of the ways in.
const CANALS_DEG: [[f32; 2]; 2] = [[58., 112.], [-88., -48.]];

/// A frame of two curved girders that lean over an anvil, and the hammer on
/// its shaft, `up` metres over the floor. The front looks along +z.
pub(super) fn hammer(up: f32, rng: &mut Rng) -> EngineResult<Piece> {
    let (mut b, mut stops) = (Built::default(), vec![]);
    const TOP_M: f32 = 18.;
    // From behind the anvil up and over it.
    let bow = |t: f32| {
        let a = t * std::f32::consts::FRAC_PI_2;
        v(0., 5. + (TOP_M - 5.) * a.sin(), -6.4 * a.cos())
    };
    for s in BOTH {
        let spread = |t: f32| X * s * (3.9 - 2.5 * t * t);
        let line: Vec<Vec3> = std::iter::once(v(s * 4.3, 0.9, -6.9)).chain((0..=6).map(|k| k as f32 / 6.).map(|t| bow(t) + spread(t))).collect();
        for (k, w) in line.windows(2).enumerate() {
            let half = Vec2::new(0.62, 0.92 - 0.07 * k as f32);
            let run = (w[1] - w[0]).normalize();
            girder(&mut b.bronze, w[0] - run * 0.2, w[1] + run * 0.2, half, -Z + Y * 0.2, rng)?;
        }
        let foot = v(s * 4.3, 0., -6.9);
        block(&mut b.stone, foot + Y * 0.45, axes(s * 6.), v(1.5, 0.95, 1.8), dimmed(basalt(), 0.7), SPLIT, rng)?;
        cast_body(&mut b.bronze, foot + Y * 1.3, &[([0., 1.2, 1.5], patina(rng)), ([0.3, 1.2, 1.5], patina(rng)), ([0.9, 0.9, 1.15], bronze(rng)), ([1.5, 0.84, 1.1], bronze(rng))])?;
        stops.push((foot + Y * 3.4, v(1.3, 3.6, 1.6)));
        // Pipes climb the frame, clamped to it.
        for (k, off) in [0.95, 1.25].into_iter().enumerate() {
            let along = |t: f32| bow(t) + spread(t) + X * s * off * 0.8 - Z * 0.3 * k as f32;
            let pipe = if k == 0 { patina(rng) } else { iron(rng) };
            for i in 0..5 {
                let (p, q) = (along(i as f32 / 6.), along((i + 1) as f32 / 6.));
                beam(&mut b.bronze, p, q, 0.2, pipe)?;
                hoop(&mut b.bronze, q, X, (q - p).cross(X).normalize(), 0.13, 0.1, iron(rng))?;
            }
        }
    }
    // What ties the two together, laced.
    for t in [0f32, 0.3, 0.6, 0.85] {
        let (c, half) = (bow(t), 3.9 - 2.5 * t * t);
        girder(&mut b.bronze, c - X * half, c + X * half, Vec2::new(0.3, 0.36), -Z, rng)?;
    }
    for (p, q) in [(0f32, 0.3f32), (0.3, 0.6), (0.6, 0.85)] {
        for s in BOTH {
            let end = |t: f32, s: f32| bow(t) + X * s * (3.3 - 2.3 * t * t) + Z * 0.2 * s;
            beam(&mut b.bronze, end(p, s), end(q, -s), 0.22, iron(rng))?;
        }
    }
    head(&mut b, up, TOP_M, rng)?;
    let (small, hard) = anvil(2.9, rng)?;
    for (into, from) in [(&mut b.stone, small.stone), (&mut b.bronze, small.bronze), (&mut b.fire, small.fire)] {
        into.append_translated(&from, Vec3::ZERO)?;
    }
    // What lies on it, still hot.
    block(&mut b.fire, v(0.2, 2.98, 0.), axes(17.), v(1.2, 0.12, 0.22), poured(1), SAWN, rng)?;
    b.lamps.push((v(0., 4.2, 2.2), lit(), 34., 18.));
    stops.extend(hard);
    Ok((b, stops))
}

/// The collar the shaft runs in, the shaft, and the hammer's own head: a
/// block with a face below and two cheeks to its sides.
fn head(b: &mut Built, up: f32, top: f32, rng: &mut Rng) -> EngineResult<()> {
    let collar = [([-1.5, 1.3, 1.3], patina(rng)), ([-1.2, 1.75, 1.6], patina(rng)), ([-0.5, 1.75, 1.6], bronze(rng)), ([0.6, 1.5, 1.4], bronze(rng)), ([0.9, 1.7, 1.55], patina(rng)), ([1.3, 1.5, 1.35], patina(rng)), ([2.1, 0.8, 0.7], iron(rng))];
    cast_body(&mut b.bronze, Y * top, &collar)?;
    let c = Y * (up + 1.9);
    girder(&mut b.bronze, c + Y * 1.2, Y * (top - 1.), Vec2::new(0.82, 0.74), -Z, rng)?;
    let dark = |rng: &mut Rng| dimmed(rgb(96, 84, 80), rng.range([0.6, 0.95]));
    let body = [
        ([-1.9, 0.95, 0.95], dark(rng)),
        ([-1.55, 1.3, 1.25], dark(rng)),
        ([-1.1, 1.3, 1.25], bronze(rng)),
        ([-0.95, 1.55, 1.5], bronze(rng)),
        ([0.85, 1.55, 1.5], dark(rng)),
        ([1.05, 1.25, 1.2], patina(rng)),
        ([1.5, 1.15, 1.1], patina(rng)),
        ([1.7, 0.9, 0.85], iron(rng)),
    ];
    cast_body(&mut b.bronze, c, &body)?;
    for s in BOTH {
        // A cheek, drawn in and flared like the end of a mallet.
        let tones = [dark(rng), bronze(rng), dark(rng)];
        let cheek = [(1.4, 0.8, 0.), (1.75, 0.8, 0.), (2.05, 1.12, 0.), (2.75, 1.2, 0.), (2.95, 1.05, 0.)];
        lathe(&mut b.bronze, c, [X * s, Y], &cheek, 8, |k| tones[k % 3])?;
        for (x, r) in [(1.62, 0.86), (2.4, 1.2)] {
            hoop(&mut b.bronze, c + X * s * x, Y, Z, r, 0.17, patina(rng))?;
        }
        block(&mut b.bronze, c + X * s * 2.96, [X, Y, Z], v(0.09, 0.5, 0.5), patina(rng), SAWN, rng)?;
        // Straps down its front and back, with bolts.
        for z in BOTH {
            block(&mut b.bronze, c + v(s * 0.72, -0.05, z * 1.52), [X, Y, Z], v(0.2, 1.02, 0.08), patina(rng), SAWN, rng)?;
            for y in [-0.75, -0.25, 0.25, 0.75] {
                block(&mut b.bronze, c + v(s * 0.72, y, z * 1.62), [X, Y, Z], Vec3::splat(0.09), iron(rng), SAWN, rng)?;
            }
        }
        slack(&mut b.bronze, v(s * 1.25, top - 1.2, 0.9), c + v(s * 2.4, 1.2, 0.3), 0., rng)?;
    }
    for z in BOTH {
        block(&mut b.bronze, c + v(0., 0.1, z * 1.52), [X, Y, Z], v(0.3, 0.62, 0.1), bronze(rng), SAWN, rng)?;
    }
    // The face, hot from the last blow.
    cast_body(&mut b.fire, c - Y * 2.02, &[([0., 0.78, 0.78], poured(0)), ([0.16, 0.84, 0.84], poured(0))])
}

/// An anvil `tall` metres high on a stepped block of basalt, its horn along
/// +x: a foot that flares, a waist, and a table with a heel.
pub(super) fn anvil(tall: f32, rng: &mut Rng) -> EngineResult<Piece> {
    let mut b = Built::default();
    let t = tall;
    let dark = |by: f32, rng: &mut Rng| dimmed(rgb(100, 90, 88), by * rng.range([0.85, 1.05]));
    for (k, (out, top)) in [(0.98, 0.04), (0.86, 0.09)].into_iter().enumerate() {
        let shade = dimmed(basalt(), 0.6 + 0.12 * k as f32);
        turned(&mut b.stone, Y * -0.5, [(0., t * out, 0.), (0.5 + t * (top - 0.02), t * out, 0.), (0.5 + t * top, t * (out - 0.03), 0.)], 11 - k, shade)?;
    }
    let foot = Y * t * 0.07;
    let body = [
        ([0., 0.66, 0.44], patina(rng)),
        ([0.1, 0.66, 0.44], patina(rng)),
        ([0.16, 0.6, 0.39], patina(rng)),
        ([0.22, 0.47, 0.31], dimmed(patina(rng), 0.8)),
        ([0.32, 0.34, 0.235], dark(0.7, rng)),
        ([0.45, 0.29, 0.21], dark(0.75, rng)),
        ([0.56, 0.34, 0.23], dark(0.8, rng)),
        ([0.64, 0.5, 0.27], dark(0.85, rng)),
        ([0.69, 0.66, 0.29], dark(0.9, rng)),
        ([0.9, 0.67, 0.295], dark(1., rng)),
        ([0.93, 0.65, 0.28], dark(1.15, rng)),
    ];
    let body = body.map(|(r, c)| (r.map(|p| p * t), c));
    cast_body(&mut b.bronze, foot, &body)?;
    // The horn, out of a collar.
    let horn = [(0., 0.215, 0.), (0.12, 0.22, 0.), (0.32, 0.19, 0.), (0.55, 0.135, 0.), (0.74, 0.075, 0.), (0.86, 0.02, 0.)].map(|(x, r, g)| (x * t, r * t, g));
    let shade = dark(0.95, rng);
    lathe(&mut b.bronze, foot + v(t * 0.6, t * 0.75, 0.), [X, Y], &horn, 18, |_| shade)?;
    hoop(&mut b.bronze, foot + v(t * 0.68, t * 0.75, 0.), Y, Z, t * 0.215, t * 0.05, patina(rng))?;
    // Straps over the foot, and the marks of whoever cast it.
    for (x, z) in [(-0.42, 1.), (0., 1.), (0.42, 1.), (-0.42, -1.), (0., -1.), (0.42, -1.)] {
        block(&mut b.bronze, foot + v(x * t, t * 0.06, z * t * 0.44), [X, Y, Z], v(t * 0.05, t * 0.075, t * 0.02), bronze(rng), SAWN, rng)?;
        block(&mut b.bronze, foot + v(x * t * 0.9, t * 0.79, z * t * 0.295), [X, Y, Z], v(t * 0.12, t * 0.05, t * 0.012), dark(0.7, rng), SAWN, rng)?;
    }
    let stops = vec![(Y * t * 0.5, v(t * 0.66, t * 0.5, t * 0.34)), (Y * t * 0.1, v(t * 0.7, t * 0.16, t * 0.7))];
    Ok((b, stops))
}

/// The arches over the hall, each a pair of ribs laced to one another on two
/// piers, with tackle hanging from the crown. `hall` is the middle of it.
pub(super) fn arches(w: &Warren, hall: Vec3, rng: &mut Rng) -> EngineResult<Piece> {
    let (mut b, mut stops) = (Built::default(), vec![]);
    for z in ARCHES_M {
        for s in BOTH {
            pier(w, &mut b, &mut stops, (hall, v(s * ARCH_HALF_M, 0., z)), rng)?;
        }
        let line = arc_line(16, ARCH_HALF_M, ARCH_RISE_M, 0.25);
        let rib = |k: usize, by: f32, z: f32| v(line[k].0 * by, SPRING_M + line[k].1 * by, z);
        for (deep, tall, by, off) in [(0.5, 0.75, 1., 1.15), (0.5, 0.75, 1., -1.15), (0.26, 0.3, 0.9, 0.)] {
            for k in 0..16 {
                let (p, q) = (rib(k, by, z + off), rib(k + 1, by, z + off));
                let run = (q - p).normalize() * 0.12;
                let out = ((p + q) * 0.5 - v(0., SPRING_M, z + off)).normalize();
                girder(&mut b.bronze, p - run, q + run, Vec2::new(deep, tall), out, rng)?;
            }
        }
        for k in 1..16 {
            let [a, c, low] = [rib(k, 1., z + 1.15), rib(k, 1., z - 1.15), rib(k, 0.91, z)];
            beam(&mut b.bronze, a, c, 0.34, patina(rng))?;
            beam(&mut b.bronze, a, low, 0.2, iron(rng))?;
            beam(&mut b.bronze, c, low, 0.2, iron(rng))?;
            let next = rib(k + 1, 1., z - 1.15);
            beam(&mut b.bronze, a, next, 0.17, iron(rng))?;
        }
        for k in [3, 5, 7, 10, 12] {
            let top = rib(k, 0.89, z) - Y * 0.9;
            tackle(&mut b.bronze, top, rng.range([1.8, (top.y - 9.).min(8.)]), rng)?;
        }
    }
    Ok((b, stops))
}

/// A pier of green bronze with half pillars and pipes, down to the rock.
fn pier(w: &Warren, b: &mut Built, stops: &mut Vec<(Vec3, Vec3)>, (hall, at): (Vec3, Vec3), rng: &mut Rng) -> EngineResult<()> {
    let ground = |dx: f32, dz: f32| w.realm_height(hall.x + at.x + dx, hall.z + at.z + dz).map_or(-6., |h| h - hall.y);
    let low = [(-1.6, -2.), (1.6, -2.), (-1.6, 2.), (1.6, 2.)].map(|(x, z)| ground(x, z)).into_iter().fold(0f32, f32::min) - 0.6;
    let foot = at + Y * low;
    let tall = SPRING_M - low;
    block(&mut b.stone, foot + Y * 0.9, axes(0.), v(2.1, 1.3, 2.7), dimmed(basalt(), 0.65), SPLIT, rng)?;
    girder(&mut b.bronze, foot + Y * 1.6, foot + Y * (tall - 0.4), Vec2::new(1.25, 1.85), Z, rng)?;
    let cap = |y: f32, x: f32| ([y, x, x * 1.45], if y > 0.5 { x } else { 0. });
    let rings = [cap(-0.8, 1.4), cap(-0.4, 1.8), cap(0.1, 1.8), cap(0.4, 1.5), cap(0.8, 1.35)].map(|(r, _)| (r, patina(rng)));
    cast_body(&mut b.bronze, foot + Y * tall, &rings)?;
    let inward = -X * at.x.signum();
    for z in [-1.2, 0., 1.2] {
        let c = foot + inward * 1.3 + Z * z;
        let profile = [(1.6, 0.44, 0.), (2.1, 0.44, 0.), (2.3, 0.3, 0.03), (tall - 1.4, 0.27, 0.03), (tall - 1.1, 0.42, 0.), (tall - 0.8, 0.42, 0.)];
        turned(&mut b.bronze, c, profile, 14, if z == 0. { bronze(rng) } else { patina(rng) })?;
    }
    stops.push((foot + Y * tall * 0.5, v(1.75, tall * 0.5, 2.2)));
    Ok(())
}

/// Rings of bronze let into the floor round the middle of the hall.
pub(super) fn inlay(b: &mut Built, rng: &mut Rng) -> EngineResult<()> {
    for r in [4.6, 5.3, 8.8, 12.4, 13.] {
        hoop(&mut b.bronze, Y * 0.015, X, Z, r, 0.15, bronze(rng))?;
    }
    for k in 0..12 {
        let d = Vec2::from_angle(TAU * k as f32 / 12.);
        let at = |r: f32| v(d.x * r, 0.03, d.y * r);
        beam(&mut b.bronze, at(5.5), at(8.6), 0.12, patina(rng))?;
    }
    Ok(())
}

/// Gold in canals along the rim, between kerbs with a rail on the far side.
/// `gold` gets what runs in them, from the middle of the realm.
pub(super) fn canals(realm: &Realm, hall: Vec3, gold: &mut Mesh, rng: &mut Rng) -> EngineResult<Piece> {
    const HALF_M: f32 = 1.6;
    const GOLD_M: f32 = 0.36;
    let (mut b, mut stops) = (Built::default(), vec![]);
    let origin = v(realm.at[0], 0., realm.at[1]);
    let spot = |deg: f32, out: f32| {
        let (sin, cos) = deg.to_radians().sin_cos();
        v(cos * (20.4 + out), 0., sin * (23.6 + out))
    };
    for [from, to] in CANALS_DEG {
        let n = ((to - from) * 0.36 / 1.3) as usize;
        let deg = |k: usize| from + (to - from) * k as f32 / n as f32;
        let mut rows = vec![];
        let mut down = 0.;
        for k in 0..=n {
            if k > 0 {
                down += spot(deg(k), 0.).distance(spot(deg(k - 1), 0.));
            }
            let row = [-1., -0.5, 0., 0.5, 1.].map(|d: f32| {
                let p = hall - origin + spot(deg(k), d * HALF_M) + Y * GOLD_M;
                put(gold, p, Vec2::new(-d * HALF_M, down), [1., d.abs(), 0.5])
            });
            rows.push(row.into_iter().collect::<EngineResult<Vec<_>>>()?);
        }
        quads(gold, &rows)?;
        for k in 0..n {
            let (a, c) = (deg(k), deg(k + 1));
            let run = (spot(c, 0.) - spot(a, 0.)).normalize();
            let side = Y.cross(run);
            let long = spot(c, 0.).distance(spot(a, 0.)) * 0.5;
            for s in BOTH {
                let mid = (spot(a, s * (HALF_M + 0.3)) + spot(c, s * (HALF_M + 0.3))) * 0.5;
                let tall = rng.range([0.4, 0.52]) + if k % 4 == 0 { 0.2 } else { 0. };
                block(&mut b.stone, mid + Y * (tall - 0.45), [side, Y, run], v(0.42, 0.45, long * 1.03), dimmed(basalt(), rng.range([0.5, 0.8])), SPLIT, rng)?;
            }
            if k % 3 == 1 {
                stops.push(((spot(a, 0.) + spot(c, 0.)) * 0.5 + Y * 0.3, v(2.1, 0.55, 2.1)));
            }
            let rail = |deg: f32, y: f32| spot(deg, HALF_M + 1.1) + Y * y;
            for (y, size) in [(0.95, 0.24), (0.5, 0.17)] {
                beam(&mut b.bronze, rail(a, y), rail(c, y), size, if y > 0.7 { patina(rng) } else { bronze(rng) })?;
            }
            if k % 2 == 0 {
                block(&mut b.bronze, rail(a, 0.4), [side, Y, run], v(0.14, 0.75, 0.14), patina(rng), SAWN, rng)?;
                turned(&mut b.bronze, rail(a, 1.12), [(0., 0.2, 0.), (0.12, 0.24, 0.), (0.26, 0.08, 0.)], 8, bronze(rng))?;
            }
        }
        // It wells up out of one culvert and goes down another.
        for (end, turn) in [(from, 1.), (to, -1.)] {
            let run = (spot(end + 1., 0.) - spot(end, 0.)).normalize() * turn;
            block(&mut b.stone, spot(end, 0.) - run * 0.5 + Y * 0.35, [Y.cross(run), Y, run], v(HALF_M + 0.95, 0.85, 0.8), dimmed(basalt(), 0.7), SPLIT, rng)?;
            block(&mut b.bronze, spot(end, 0.) - run * 0.5 + Y * 1.24, [Y.cross(run), Y, run], v(HALF_M + 1.05, 0.09, 0.9), patina(rng), SAWN, rng)?;
        }
        let mid = spot((from + to) * 0.5, 0.);
        b.lamps.push((mid * 0.92 + Y * 2.4, lit(), 36., 20.));
    }
    Ok((b, stops))
}
