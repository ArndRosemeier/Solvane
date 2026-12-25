//! The great sundial of the Sun-Terrace: a dragon's fin of red stone, a fan of
//! pale paving before it and nine bronze hour marks. It is no clockwork and
//! is not animated: the marks lie where the sun of the world throws the
//! shadow of the fin's tip, so the shadow the light draws tells the hour.
use super::super::machines::{brass, iron, Bench};
use super::super::Art;
use crate::dungeon::landmarks::forms::{beam, boss, dimmed, hoop, turned};
use crate::dungeon::landmarks::hewn::{self, Dress};
use crate::land::quad;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use std::f32::consts::TAU;

/// The tip over the paving. Its foot point is the dial's own origin.
const TIP_M: f32 = 4.4;
/// The hours with a mark: before and after them the shadow is longer than the paving.
const HOURS: std::ops::RangeInclusive<u32> = 8..=16;
/// The paving's middle, from under the tip, and how far it reaches.
const MIDDLE: Vec3 = Vec3::new(2., 0., -6.9);
const REACH: f32 = 10.7;
/// How high the paving stands over the ground: a step, not a wall.
const KERB: f32 = 0.16;
/// Under the tip, on the map of Veridia: beside the Sun-Terrace, east of the road.
const SPOT: Vec2 = Vec2::new(-1236.5, 4457.);

/// No plant and no loose stone on the paving: a bush there would hide the shadow.
pub(in crate::towns::landmarks) fn clears(p: Vec2) -> bool {
    p.distance_squared(SPOT + Vec2::new(MIDDLE.x, MIDDLE.z)) < (REACH + 2.) * (REACH + 2.)
}

fn gold() -> Color {
    rgb(255, 206, 120)
}

/// Where the shadow of the tip lies at `hour`, seen from under the tip. The
/// sky runs the same course every day, so a mark is right the whole year.
fn shadow(hour: f32) -> Vec3 {
    let sun = engine::sky::sky_path(hour);
    Vec3::new(-sun.x, 0., -sun.z) * (TIP_M / sun.y)
}

pub(super) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    let foot = SPOT;
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for ring in 0..=6 {
        for i in 0..24 {
            let (s, c) = (TAU * i as f32 / 24.).sin_cos();
            let r = REACH * ring as f32 / 6.;
            let y = land.drawn_height(foot.x + MIDDLE.x + c * r, foot.y + MIDDLE.z + s * r);
            (low, high) = (low.min(y), high.max(y));
        }
    }
    raise(
        art,
        Place::new(foot.x, high + KERB, foot.y),
        high + KERB - low,
    )
}

/// The dial with the top of its paving at `at`, on ground that lies up to
/// `drop` metres under it. It is never turned: it reads the sky.
pub(in crate::towns::landmarks) fn raise(art: &mut Art, at: Place, drop: f32) -> EngineResult<()> {
    let mut b = Bench::new(0x5019_D1A1);
    paving(art, &mut b, at, drop)?;
    marks(&mut b)?;
    hour_stones(art, &mut b, at)?;
    plinth(art, &mut b, at)?;
    b.publish(art, at, "travertine_floor", 2.4)?;
    let mut fin = Bench::new(0xF1_F1);
    blade(&mut fin)?;
    fin.publish(art, at, "dragon_husk", 1.3)
}

/// Rings of wedge-shaped slabs with open joints, a darker ring among them.
fn paving(art: &mut Art, b: &mut Bench, at: Place, drop: f32) -> EngineResult<()> {
    let deep = drop + 0.35;
    let rings = [
        (0.05, 1.9, 7),
        (1.9, 3.7, 14),
        (3.7, 5.5, 22),
        (5.5, 7.3, 28),
        (7.3, 8.6, 34),
        (8.6, 9.5, 46),
        (9.5, REACH, 38),
    ];
    for (ring, (r0, r1, n)) in rings.into_iter().enumerate() {
        let gap = 0.011;
        for i in 0..n {
            let turn = 0.37 * ring as f32;
            let (a0, a1) = (
                (i as f32) / n as f32 * TAU + turn,
                (i + 1) as f32 / n as f32 * TAU + turn,
            );
            let shade = b.rng.range([0.8, 1.]);
            let dark = ring == 5;
            let dye = dimmed(
                if dark {
                    rgb(112, 88, 80)
                } else {
                    rgb(255, 246, 232)
                },
                shade,
            );
            let y = -b.rng.range([0., 0.007]);
            let p = |a: f32, r: f32, y: f32, side: f32| {
                // A joint is as wide at the inner end of a slab as at the outer.
                let a = a + side * gap / r.max(0.4);
                MIDDLE + Vec3::new(a.cos() * r, y, a.sin() * r)
            };
            let steps = if n < 10 { 5 } else { 2 };
            for k in 0..steps {
                let t = |k: usize| a0 + (a1 - a0) * k as f32 / steps as f32;
                let side = |k: usize| {
                    if k == 0 {
                        1.
                    } else if k == steps {
                        -1.
                    } else {
                        0.
                    }
                };
                let c = |k: usize, r: f32, y: f32| p(t(k), r, y, side(k));
                let (i0, i1) = (r0 + gap, r1 - gap);
                quad(
                    &mut b.stone,
                    &Mat4::IDENTITY,
                    [c(k, i0, y), c(k + 1, i0, y), c(k + 1, i1, y), c(k, i1, y)],
                    Vec3::Y,
                    dye,
                )?;
                let out = c(k, r1, 0.) + c(k + 1, r1, 0.) - MIDDLE * 2.;
                let foot = if ring + 1 == rings.len() {
                    y - deep
                } else {
                    y - 0.05
                };
                quad(
                    &mut b.stone,
                    &Mat4::IDENTITY,
                    [
                        c(k, i1, y),
                        c(k + 1, i1, y),
                        c(k + 1, i1, foot),
                        c(k, i1, foot),
                    ],
                    out,
                    dye,
                )?;
                quad(
                    &mut b.stone,
                    &Mat4::IDENTITY,
                    [
                        c(k, i0, y),
                        c(k + 1, i0, y),
                        c(k + 1, i0, y - 0.05),
                        c(k, i0, y - 0.05),
                    ],
                    -out,
                    dye,
                )?;
            }
            for (a, s) in [(a0, 1.), (a1, -1.)] {
                let want = Vec3::new(a.sin(), 0., -a.cos()) * s;
                let face = [
                    p(a, r0 + gap, y, s),
                    p(a, r1 - gap, y, s),
                    p(a, r1 - gap, y - 0.05, s),
                    p(a, r0 + gap, y - 0.05, s),
                ];
                quad(&mut b.stone, &Mat4::IDENTITY, face, want, dye)?;
            }
        }
    }
    // The bed that shows in the joints.
    turned(
        &mut b.stone,
        MIDDLE - Vec3::Y * (deep - 0.05),
        [(0., REACH - 0.05, 0.), (deep - 0.09, REACH - 0.05, 0.)],
        64,
        rgb(120, 104, 88),
    )?;
    // What feet meet: strips of the round, none reaching past its edge by more than a hand.
    let strips = 14;
    for i in 0..strips {
        let wide = REACH / strips as f32;
        let x = -REACH + (2 * i + 1) as f32 * wide;
        let long = (REACH * REACH - x * x).sqrt();
        let middle = at.position + MIDDLE + Vec3::new(x, -deep * 0.5, 0.);
        art.solid(
            Place::new(middle.x, middle.y, middle.z),
            Vec3::new(wide, deep * 0.5, long),
        );
    }
    Ok(())
}

/// The bronze in the paving: the course of the tip's shadow through the day,
/// a disc with its numeral at every hour and a stud at every half.
fn marks(b: &mut Bench) -> EngineResult<()> {
    let up = Vec3::Y * 0.004;
    let (first, last) = (*HOURS.start() as f32 - 0.1, *HOURS.end() as f32 + 0.1);
    let n = 160;
    let on = |k: usize| shadow(first + (last - first) * k as f32 / n as f32) + up;
    for k in 0..n {
        // The line stops at every disc.
        let mid = on(k).lerp(on(k + 1), 0.5);
        if HOURS.clone().all(|h| shadow(h as f32).distance(mid) > 0.42) {
            beam(&mut b.alloy, on(k), on(k + 1), 0.036, gold())?;
        }
    }
    for hour in HOURS {
        let p = shadow(hour as f32);
        let grand = if hour == 12 { 1.12 } else { 1. };
        turned(
            &mut b.brass,
            p - Vec3::Y * 0.05,
            [
                (0., 0.45 * grand, 0.),
                (0.064, 0.45 * grand, 0.),
                (0.078, 0.43 * grand, 0.),
                (0.078, 0.39 * grand, 0.),
                (0.062, 0.375 * grand, 0.),
            ],
            32,
            brass(),
        )?;
        // Its field of dark bronze, and the numeral read by one who faces the fin.
        let field: Vec<Vec3> = (0..32)
            .map(|i| {
                let (s, c) = (TAU * i as f32 / 32.).sin_cos();
                p + Vec3::new(c, 0., s) * 0.378 * grand + Vec3::Y * 0.021
            })
            .collect();
        for i in 0..32 {
            quad(
                &mut b.alloy,
                &Mat4::IDENTITY,
                [
                    p + Vec3::Y * 0.021,
                    field[i],
                    field[(i + 1) % 32],
                    field[(i + 1) % 32],
                ],
                Vec3::Y,
                iron(),
            )?;
        }
        let ahead = (-p).normalize();
        numeral(
            b,
            p + Vec3::Y * 0.014,
            ahead,
            (hour - 1) % 12 + 1,
            0.42 * grand,
        )?;
        if hour < *HOURS.end() {
            boss(
                &mut b.brass,
                shadow(hour as f32 + 0.5) - Vec3::Y * 0.01,
                0.055,
                brass(),
            )?;
        }
    }
    Ok(())
}

/// A Roman numeral lying on the ground at `p`, its top towards `ahead`.
fn numeral(b: &mut Bench, p: Vec3, ahead: Vec3, n: u32, tall: f32) -> EngineResult<()> {
    let text = [
        "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
    ][n as usize - 1];
    let side = ahead.cross(Vec3::Y);
    let wide = |c: char| if c == 'I' { 0.3 } else { 0.72 };
    let all: f32 = text.chars().map(wide).sum();
    let size = tall * (1.55 / all).min(1.);
    let mut x = -all * 0.5;
    let mut stroke = |a: [f32; 2], z: [f32; 2]| {
        let on = |q: [f32; 2]| p + side * q[0] * size + ahead * q[1] * size;
        beam(&mut b.brass, on(a), on(z), 0.042, gold())
    };
    for c in text.chars() {
        let w = wide(c);
        let (l, r, m) = (x + w * 0.16, x + w * 0.84, x + w * 0.5);
        match c {
            'I' => stroke([m, -0.5], [m, 0.5])?,
            'V' => {
                stroke([l, 0.5], [m, -0.5])?;
                stroke([r, 0.5], [m, -0.5])?;
            }
            _ => {
                stroke([l, 0.5], [r, -0.5])?;
                stroke([r, 0.5], [l, -0.5])?;
            }
        }
        x += w;
    }
    Ok(())
}

/// Behind every mark a low stone on the rim with the hour's sun on it, and a
/// fire bowl between the first and the last pair.
fn hour_stones(art: &mut Art, b: &mut Bench, at: Place) -> EngineResult<()> {
    let rim = |p: Vec3| MIDDLE + (p - MIDDLE).with_y(0.).normalize() * (REACH - 0.62);
    for hour in HOURS {
        // Spread along the rim by the way the shadow points, so none crowds the next.
        let way = shadow(hour as f32).normalize();
        let along = way.dot(MIDDLE);
        let far = along + (along * along - MIDDLE.length_squared() + (REACH - 0.62).powi(2)).sqrt();
        let foot = way * far;
        let side = Vec3::Y.cross(way);
        let half = Vec3::new(0.62, 0.3, 0.42);
        let dress = Dress {
            chip_m: 0.07,
            worn: 0.8,
        };
        let shade = b.rng.range([0.82, 1.]);
        hewn::block(
            &mut b.stone,
            foot + Vec3::Y * (half.y - 0.06),
            [side, Vec3::Y, way],
            half,
            dimmed(rgb(255, 240, 222), shade),
            dress,
            &mut b.rng,
        )?;
        let yaw = solvane_base::flat::yaw_to(Vec3::ZERO, way);
        let q = at.position + foot + Vec3::Y * (half.y - 0.06);
        art.solid(Place::new(q.x, q.y, q.z).with_yaw_deg(yaw), half);
        // The sun on its top, risen as far as the hour's own.
        let top = foot + Vec3::Y * (half.y * 2. - 0.05);
        hoop(
            &mut b.alloy,
            top + Vec3::Y * 0.01,
            side,
            way,
            0.26,
            0.04,
            gold(),
        )?;
        boss(&mut b.alloy, top, 0.13, gold())?;
        for k in 0..12 {
            let (s, c) = (TAU * k as f32 / 12.).sin_cos();
            let ray = side * c + way * s;
            beam(
                &mut b.alloy,
                top + ray * 0.15,
                top + ray * 0.23,
                0.025,
                gold(),
            )?;
        }
    }
    for (a, z) in [(8., 9.), (15., 16.)] {
        let p = rim((shadow(a) + shadow(z)) * 0.5);
        turned(
            &mut b.alloy,
            p,
            [
                (0., 0.24, 0.),
                (0.05, 0.24, 0.),
                (0.1, 0.07, 0.),
                (0.62, 0.06, 0.),
                (0.68, 0.2, 0.),
                (0.86, 0.36, 0.),
                (0.9, 0.36, 0.),
                (0.86, 0.31, 0.),
                (0.78, 0.1, 0.),
            ],
            16,
            iron(),
        )?;
        turned(
            &mut b.coal,
            p + Vec3::Y * 0.78,
            [(0., 0.2, 0.), (0.05, 0.16, 0.), (0.08, 0.03, 0.)],
            9,
            rgb(60, 46, 40),
        )?;
        let fire = at.position + p + Vec3::Y * 0.86;
        art.emitter(ParticleEmitter::flames(fire, 0.3).with_seed(a as u32));
        art.solid(
            Place::new(fire.x, fire.y - 0.4, fire.z),
            Vec3::new(0.26, 0.46, 0.26),
        );
    }
    Ok(())
}

/// The way the fin runs back from under its tip: straight at the noon sun, so
/// that at noon its shadow is one thin line.
fn back() -> Vec3 {
    -shadow(12.).normalize()
}

/// The fin in its own plane, `t` from its foot to its tip: how far back its
/// front edge and its back edge stand.
fn edges(t: f32) -> (f32, f32) {
    let front = 1.15 * (1. - t).powf(1.7);
    let back = 4.6 * (1. - t).powf(0.72);
    (front, back)
}

fn plinth(art: &mut Art, b: &mut Bench, at: Place) -> EngineResult<()> {
    let back = back();
    let side = Vec3::Y.cross(back);
    let yaw = solvane_base::flat::yaw_to(Vec3::ZERO, back);
    for (k, (reach, wide)) in [(2.5, 1.25), (2.2, 0.95)].into_iter().enumerate() {
        let y = 0.24 * k as f32;
        let n = 6;
        for i in 0..n {
            for s in [-1., 1.] {
                let half = Vec3::new(wide * 0.5 - 0.004, 0.13, reach / n as f32 - 0.005);
                let c = back * (2.85 + reach * ((2 * i + 1) as f32 / n as f32 - 1.))
                    + side * s * wide * 0.5
                    + Vec3::Y * (y + 0.11);
                let shade = b.rng.range([0.78, 0.96]);
                hewn::block(
                    &mut b.stone,
                    c,
                    [side, Vec3::Y, back],
                    half,
                    dimmed(rgb(244, 214, 188), shade),
                    Dress {
                        chip_m: 0.045,
                        worn: 0.8,
                    },
                    &mut b.rng,
                )?;
            }
        }
        let q = at.position + back * 2.85 + Vec3::Y * (y + 0.11);
        art.solid(
            Place::new(q.x, q.y, q.z).with_yaw_deg(yaw),
            Vec3::new(wide, 0.13, reach),
        );
    }
    // The fin itself, up to where nobody reaches.
    for (y, front, end, thick) in [(1.05, 0.5, 4.3, 0.2), (2.2, 0.3, 3.1, 0.15)] {
        let q = at.position + back * ((front + end) * 0.5) + Vec3::Y * y;
        art.solid(
            Place::new(q.x, q.y, q.z).with_yaw_deg(yaw),
            Vec3::new(thick, 0.62, (end - front) * 0.5),
        );
    }
    Ok(())
}

/// The fin: skin between bony rays, gilded along its edges.
fn blade(b: &mut Bench) -> EngineResult<()> {
    let back = back();
    let side = Vec3::Y.cross(back);
    let (rows, cols) = (30, 36);
    let rays = 6.;
    // Between two rays the skin sinks in and its hem is scalloped.
    let web = |u: f32| (u * rays * std::f32::consts::PI).sin().abs();
    let at = |i: usize, k: usize, s: f32| {
        let (t, u) = (i as f32 / rows as f32, k as f32 / cols as f32);
        let (front, end) = edges(t);
        let bite = if k == cols {
            0.24 * (t * 6.5 * std::f32::consts::PI).sin().abs() * (1. - t)
        } else {
            0.
        };
        let thick =
            (0.2 * (1. - t) + 0.02) * (1. - 0.45 * web(u)) * (1. - (2. * u - 1.).powi(6) * 0.75);
        back * (front + (end - bite - front) * u)
            + Vec3::Y * (0.4 + (TIP_M - 0.4) * t)
            + side * s * thick
    };
    for i in 0..rows {
        for k in 0..cols {
            let u = (k as f32 + 0.5) / cols as f32;
            let vein = ((i * 5 + k * 3) % 7) as f32 / 6.;
            let dye = dimmed(rgb(255, 104, 74), 0.72 + 0.16 * vein + 0.12 * (1. - web(u)));
            for s in [-1., 1.] {
                quad(
                    &mut b.stone,
                    &Mat4::IDENTITY,
                    [
                        at(i, k, s),
                        at(i + 1, k, s),
                        at(i + 1, k + 1, s),
                        at(i, k + 1, s),
                    ],
                    side * s,
                    dye,
                )?;
            }
        }
        for (k, want) in [(0, -back), (cols, back)] {
            quad(
                &mut b.stone,
                &Mat4::IDENTITY,
                [
                    at(i, k, -1.),
                    at(i + 1, k, -1.),
                    at(i + 1, k, 1.),
                    at(i, k, 1.),
                ],
                want,
                rgb(150, 52, 38),
            )?;
            // The gilded edge, thinner towards the tip.
            let mid = |i: usize| (at(i, k, -1.) + at(i, k, 1.)) * 0.5;
            beam(
                &mut b.alloy,
                mid(i),
                mid(i + 1),
                0.15 - 0.11 * i as f32 / rows as f32,
                gold(),
            )?;
        }
    }
    // The rays stand out of the skin on both sides.
    for r in 1..rays as usize {
        let k = r * cols / rays as usize;
        for s in [-1., 1.] {
            for i in 0..rows - 1 {
                let size = 0.11 * (1. - 0.75 * i as f32 / rows as f32);
                beam(&mut b.alloy, at(i, k, s), at(i + 1, k, s), size, gold())?;
            }
        }
    }
    // Horns at the foot, as if the rest of the dragon lay under the terrace.
    for (reach, tall) in [(4.9, 0.85), (5.25, 0.55), (0.55, 0.5)] {
        let foot = back * reach + Vec3::Y * 0.1;
        crate::dungeon::landmarks::forms::shard(
            &mut b.stone,
            foot,
            foot + Vec3::Y * tall + back * 0.3,
            0.17,
            rgb(120, 44, 34),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mark of an hour lies on the line from the sun through the tip, the
    /// marks run round one way, and all lie on the paving.
    #[test]
    fn the_shadow_of_the_tip_falls_on_the_mark_of_the_hour() {
        let tip = Vec3::Y * TIP_M;
        for hour in HOURS {
            let mark = shadow(hour as f32);
            let sun = PhysicalSky::at_hour(hour as f32).sun();
            assert!((tip - mark).normalize().dot(sun) > 0.99999, "at {hour}");
            assert!(mark.distance(MIDDLE) < REACH - 1.2, "{hour} lies at {mark}");
            assert!(
                mark.distance(shadow(hour as f32 + 1.)) > 1.1,
                "{hour} crowds the next"
            );
        }
        let (front, _) = edges(1.);
        assert!(front.abs() < 1e-6, "the tip stands over the origin");
    }
}
