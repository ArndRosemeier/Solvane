//! What beasts and weather leave in a place nobody built: nests of driftwood
//! and straw, eggs and their shells, moulted feathers, trees fallen across a
//! gap, webs hung between them and what the webs caught.
use super::forms::dimmed;
use super::room::Room;
use super::works::drift;
use super::*;
use solvane_areas::noise::Rng;

/// Straw and down in a nest's hollow.
const STRAW: [[u8; 3]; 2] = [[232, 206, 146], [176, 142, 92]];

/// A nest `r` metres to its rim and `high` over `at`: sticks laid round and
/// round each other, straw in the hollow.
pub(super) fn nest(
    m: &mut Casting,
    at: Vec3,
    r: f32,
    high: f32,
    tint: Color,
    rng: &mut Rng,
) -> EngineResult<()> {
    let sticks = (r * 34. + high * 32.) as usize;
    for i in 0..sticks {
        let up = (i as f32 + rng.f32()) / sticks as f32;
        let a = TAU * (i as f32 * 0.618 + rng.f32() * 0.1);
        let d = Vec3::new(a.sin(), 0., a.cos());
        // Widest a third of the way up, and woven inwards over the hollow.
        let out = r * (0.86 + 0.3 * (up * PI).sin().sqrt() - 0.24 * up) * rng.range([0.93, 1.06]);
        let along = (d.cross(Y) * if i % 5 == 0 { -1. } else { 1. }
            + d * rng.range([-0.45, 0.45])
            + Y * rng.range([-0.2, 0.32]))
        .normalize();
        let half = r.sqrt() * rng.range([0.42, 0.85]);
        let c = at + d * out + Y * (high * (0.04 + 0.86 * up));
        let thick = (0.035 + 0.022 * r) * rng.range([0.55, 1.3]);
        let bend = d * half * 0.22;
        root(
            &mut m.enamel,
            [
                (c - along * half - bend, thick * 0.6),
                (c, thick),
                (c + along * half - bend, thick * 0.35),
            ],
            0.5,
            dimmed(tint, rng.range([0.62, 1.12])),
        )?;
    }
    let straw = STRAW.map(|c| rgb(c[0], c[1], c[2]));
    drift(
        &mut m.cloth,
        at + Y * high * 0.42,
        [r * 0.92, r * 0.9],
        high * 0.3,
        (r * 977.) as u64 ^ (at.x * 31.).to_bits() as u64,
        straw,
    )?;
    m.stops.push((
        at + Y * high * 0.5,
        Vec3::new(r * 0.82, high * 0.5, r * 0.82),
    ));
    Ok(())
}

/// An egg `h` tall on its blunt end; `hatched` leaves the lower half, its
/// edge broken.
pub(super) fn egg(
    m: &mut Mesh,
    foot: Vec3,
    h: f32,
    hatched: bool,
    color: Color,
) -> EngineResult<()> {
    let r = h * 0.38;
    if hatched {
        return turned(
            m,
            foot,
            [
                (0., r * 0.3, 0.),
                (h * 0.08, r * 0.7, 0.),
                (h * 0.25, r * 0.96, 0.),
                (h * 0.42, r, h * 0.05),
                (h * 0.56, r * 0.95, h * 0.09),
                (h * 0.42, r * 0.92, h * 0.05),
                (h * 0.2, r * 0.8, 0.),
                (h * 0.06, r * 0.3, 0.),
            ],
            14,
            color,
        );
    }
    turned(
        m,
        foot,
        [
            (0., r * 0.3, 0.),
            (h * 0.07, r * 0.68, 0.),
            (h * 0.22, r * 0.95, 0.),
            (h * 0.4, r, 0.),
            (h * 0.6, r * 0.86, 0.),
            (h * 0.8, r * 0.56, 0.),
            (h * 0.94, r * 0.26, 0.),
            (h, r * 0.05, 0.),
        ],
        16,
        color,
    )
}

/// A moulted feather `long` metres about `at`: its tip towards `dir`, its back
/// towards `up`.
pub(super) fn feather(
    m: &mut Mesh,
    at: Vec3,
    [dir, up]: [Vec3; 2],
    long: f32,
    tints: [Color; 2],
) -> EngineResult<()> {
    const PARTS: usize = 8;
    let side = dir.cross(up).normalize_or(X);
    let spine = |t: f32| {
        at + dir * long * (t - 0.5)
            + up * (0.01 + long * 0.16 * (t - 0.35).powi(2) + 0.02 * t)
            + side * long * 0.06 * (t * PI).sin()
    };
    let path: [(Vec3, f32); 5] = std::array::from_fn(|i| {
        let t = i as f32 / 4.;
        (spine(t), long * 0.011 * (1.1 - t))
    });
    root(m, path, 0., rgb(240, 230, 206))?;
    for (k, wide) in [(-1., 0.085), (1., 0.05)] {
        for over in [false, true] {
            let mut last: Option<[PointId; 2]> = None;
            for i in 0..=PARTS {
                let t = 0.16 + 0.84 * i as f32 / PARTS as f32;
                let w = long
                    * wide
                    * ((t - 0.1).max(0.).powf(0.4) * (1.02 - t).max(0.).powf(0.45))
                    * 1.5;
                // Split where the wind parted it.
                let w = if i == 3 || i == 6 { w * 0.72 } else { w };
                let c = tints[0].lerp(tints[1], if i % 3 == 2 { 0.85 } else { t * 0.4 });
                let edge = spine(t) + side * k * w - dir * w * 0.5 + up * 0.35 * w;
                let row = [spine(t), edge].map(|p| {
                    let id = m.add_point(p + up * if over { 0.004 } else { 0. })?;
                    m.set_point_color(id, c)?;
                    Ok::<_, EngineError>(id)
                });
                let [a, b] = row;
                let row = [a?, b?];
                if let Some([p, q]) = last {
                    let quad = if over == (k > 0.) {
                        [p, q, row[1], row[0]]
                    } else {
                        [row[0], row[1], q, p]
                    };
                    m.add_quad(quad[0], quad[1], quad[2], quad[3])?;
                }
                last = Some(row);
            }
        }
    }
    Ok(())
}

/// A trunk fallen from `a` to `b`, `r` metres thick at its foot, with the
/// stubs of its branches; a few still hang down with their twigs.
pub(super) fn fallen(
    m: &mut Mesh,
    a: Vec3,
    b: Vec3,
    r: f32,
    tint: Color,
    rng: &mut Rng,
) -> EngineResult<()> {
    let run = b - a;
    let long = run.length();
    let dir = run / long;
    let side = dir.cross(Y).normalize_or(X);
    let spot = |t: f32| {
        a + run * t - Y * long * 0.02 * (PI * t).sin() + side * long * 0.012 * (t * 7.).sin()
    };
    let path: [(Vec3, f32); 6] = std::array::from_fn(|i| {
        let t = i as f32 / 5.;
        (spot(t), r * (1. - 0.55 * t))
    });
    root(m, path, 0.9, tint)?;
    let stubs = (long * 1.3) as usize;
    for i in 0..stubs {
        let t = 0.14 + 0.82 * (i as f32 + rng.f32()) / stubs as f32;
        let turn = Vec2::from_angle(i as f32 * 2.4 + rng.f32());
        let out = (side * turn.x + Y * turn.y + dir * 0.45).normalize();
        let reach = rng.range([0.35, 1.1]) * if i % 4 == 0 { 2.4 } else { 1. };
        let thick = r * (1. - 0.55 * t) * rng.range([0.16, 0.3]);
        let droop = Y * -reach * reach * 0.12;
        let from = spot(t);
        let mid = from + out * (r + reach * 0.5);
        let tip = from + out * (r + reach) + droop;
        root(
            m,
            [(from, thick * 1.3), (mid, thick), (tip, thick * 0.3)],
            0.5,
            dimmed(tint, rng.range([0.7, 1.1])),
        )?;
        if i % 4 == 0 {
            for j in 0..4 {
                let start = mid.lerp(tip, 0.25 * j as f32);
                let twig = (out * 0.6 + side * rng.range([-0.9, 0.9]) - Y * rng.range([0.2, 1.]))
                    .normalize()
                    * rng.range([0.4, 0.95]);
                root(
                    m,
                    [
                        (start, thick * 0.4),
                        (start + twig * 0.6, 0.018),
                        (start + twig - Y * 0.12, 0.008),
                    ],
                    0.3,
                    dimmed(tint, 0.8),
                )?;
            }
        }
    }
    Ok(())
}

/// Silk, in the colour of the light that is on it.
pub(super) fn silk() -> Color {
    rgb(226, 232, 238)
}

fn strand(m: &mut Mesh, a: Vec3, b: Vec3, slack: f32, r: f32) -> EngineResult<()> {
    let mid = a.lerp(b, 0.5) - Y * slack;
    root(m, [(a, r), (mid, r * 0.8), (b, r)], 0., silk())
}

/// A round web about `c` in the plane of `u` and `v` (its half sizes), with
/// `torn` of its cells gone. Its spokes run on to `hold` times its size.
pub(super) fn web(
    m: &mut Mesh,
    c: Vec3,
    [u, v]: [Vec3; 2],
    hold: f32,
    torn: f32,
    rng: &mut Rng,
) -> EngineResult<()> {
    const RINGS: usize = 9;
    let spokes = 13;
    let angles: Vec<f32> = (0..spokes)
        .map(|i| TAU * (i as f32 + rng.range([-0.22, 0.22])) / spokes as f32)
        .collect();
    let out = |a: f32, t: f32| c + (u * a.cos() + v * a.sin()) * t;
    let thick = (u.length() * 0.0035).clamp(0.007, 0.02);
    for (i, &a) in angles.iter().enumerate() {
        let reach = if i % 3 == 0 { hold } else { hold * 0.93 };
        strand(m, c, out(a, reach), 0.01, thick * 1.35)?;
    }
    for ring in 1..=RINGS {
        let t = 0.1 + 0.86 * (ring as f32 / RINGS as f32).powf(0.9);
        for i in 0..spokes {
            if rng.f32() < torn * (0.4 + 0.8 * t) {
                continue;
            }
            let (a, b) = (out(angles[i], t), out(angles[(i + 1) % spokes], t + 0.015));
            // Each thread hangs in towards the hub.
            let mid = a.lerp(b, 0.5);
            let sag = (c - mid) * 0.07 - Y * 0.015;
            root(
                m,
                [(a, thick), (mid + sag, thick * 0.8), (b, thick)],
                0.,
                silk(),
            )?;
        }
    }
    Ok(())
}

/// Something wrapped and hung: `long` metres, `r` thick, on a thread from `top`.
pub(super) fn cocoon(
    m: &mut Mesh,
    top: Vec3,
    foot: f32,
    long: f32,
    r: f32,
    rng: &mut Rng,
) -> EngineResult<()> {
    let at = Vec3::new(top.x, foot, top.z);
    let lump = |rng: &mut Rng, h: f32, w: f32| (long * h, r * w * rng.range([0.9, 1.1]), r * 0.06);
    let profile = [
        (0., r * 0.12, 0.),
        lump(rng, 0.07, 0.5),
        lump(rng, 0.2, 0.84),
        lump(rng, 0.38, 1.),
        lump(rng, 0.55, 0.9),
        lump(rng, 0.7, 0.98),
        lump(rng, 0.84, 0.62),
        lump(rng, 0.94, 0.3),
        (long, r * 0.08, 0.),
    ];
    turned(m, at, profile, 22, rgb(186, 180, 164))?;
    for i in 0..9 {
        let t = 0.12 + 0.09 * i as f32;
        let tilt = Vec3::new(rng.range([-0.4, 0.4]), 0., rng.range([-0.4, 0.4]));
        let (a, b) = ((X + Y * tilt.x).normalize(), (Z + Y * tilt.z).normalize());
        hoop(
            m,
            at + Y * long * t,
            a,
            b,
            r * (1.02 - (t - 0.45).abs() * 0.5),
            0.022,
            silk(),
        )?;
    }
    for i in 0..3 {
        let a = TAU * i as f32 / 3.;
        let d = Vec3::new(a.cos(), 0., a.sin());
        strand(
            m,
            top + d * 0.3,
            at + Y * long * 0.9 + d * r * 0.2,
            0.,
            0.014,
        )?;
    }
    strand(m, top, at + Y * long * 0.96, 0., 0.03)
}

/// The two ends of a line across the room at height `y`, set off from its
/// middle by `off` and bearing `deg`: each half a metre in the rock.
pub(super) fn across(room: &Room, y: f32, off: Vec3, deg: f32) -> Option<[Vec3; 2]> {
    let a = deg.to_radians();
    let dir = Vec3::new(a.sin(), 0., a.cos());
    let from = off + Y * y;
    Some([
        room.wall(from, dir, 45.)? + dir * 0.6,
        room.wall(from, -dir, 45.)? - dir * 0.6,
    ])
}
