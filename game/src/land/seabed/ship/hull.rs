//! The wreck itself, in the ship's own metres: x from the bow (below zero) to
//! the stern, y up, z out of its torn side. It lies heeled over, its deck
//! turned away, so that the torn side arches over whoever swims in. Every
//! level of detail is built from the same lines, with fewer and longer
//! planks, so nothing jumps when they change.
use crate::land::strand::finds::{board, limb, rust, shade, wooden};
use engine::prelude::*;
use solvane_areas::noise::fbm2;
use solvane_base::ease::smoothstep;
use solvane_base::rng::Rng;
use std::f32::consts::{PI, TAU};

/// Half the keel's length, m.
pub(super) const HALF: f32 = 13.;
/// How far it lies over, and how high its keel lies over the sand.
const HEEL_DEG: f32 = 57.;
const UP_M: f32 = 0.95;
/// The angle from the keel round the bilge to the rail, rad.
const ROUND: f32 = 1.76;
/// Where the deck meets the side.
const DECK: f32 = 0.76;
const SEED: u64 = 0x5417;

/// From the ship's upright lines to how it lies.
fn heeled(p: Vec3) -> Vec3 {
    Quat::from_rotation_x(-HEEL_DEG.to_radians()) * p + Vec3::Y * UP_M
}

/// Half its width at `x`: sharp at the bow, square at the stern.
fn beam(x: f32) -> f32 {
    let u = (x / HALF).clamp(-1., 1.);
    if u < 0. { (3.75 * (1. - u.abs().powf(2.7))).max(0.08) } else { 3.75 * (1. - 0.36 * u * u * u) }
}

/// How high the rail stands over the keel: a raised stern, a rising bow.
fn rail(x: f32) -> f32 {
    let u = x / HALF;
    5.1 + 1.2 * (-u).max(0.).powi(2) + 1.7 * smoothstep(0.42, 0.5, u) + 0.5 * u.max(0.).powi(2)
}

/// A point of the ship's side in its upright lines: `s` runs from the keel
/// (0) round the bilge to the rail (1), `side` is 1 for the torn one.
fn line(x: f32, s: f32, side: f32) -> Vec3 {
    let a = s * ROUND;
    let u = x / HALF;
    // Fore and aft its bottom rises from the keel.
    let foot = 1.3 * ((u - 0.4) / 0.6).clamp(0., 1.).powi(2) + 0.7 * ((-u - 0.6) / 0.4).clamp(0., 1.).powi(2);
    let y = foot + (rail(x) - foot) * (1. - a.cos()) / (1. - ROUND.cos());
    Vec3::new(x, y, side * beam(x) * a.sin().max(0.).powf(0.72))
}

pub(super) fn skin(x: f32, s: f32, side: f32) -> Vec3 {
    heeled(line(x, s, side))
}

/// Out of the ship's side at a point of it.
pub(super) fn out(x: f32, s: f32, side: f32) -> Vec3 {
    let along = skin(x + 0.2, s, side) - skin(x - 0.2, s, side);
    let up = skin(x, (s + 0.02).min(1.), side) - skin(x, (s - 0.02).max(0.), side);
    (along.cross(up) * side).normalize_or(Vec3::Y)
}

/// How whole the planking is at a point: below zero it is gone. The torn side
/// is open amidships and its bow is broken down to a low wall; the other
/// has a few holes.
pub(super) fn planked(x: f32, s: f32, side: f32) -> f32 {
    let torn = fbm2(SEED.wrapping_add_signed(side as i64), x / 1.7, s * 5.2, 3);
    if side < 0. {
        let bow = 0.92 - 0.3 * smoothstep(-4., -10., x) - s;
        return (0.3 + torn).min(bow + 0.25 * torn);
    }
    let gap = (((x + 2.6) / 5.4).powi(2) + ((s - 0.72) / 0.5).powi(2)).sqrt() - 1.;
    let bow = if x < -2.6 { 0.5 + 0.07 * (x * 1.9).sin() - s } else { 1. };
    let hole = ((x - 7.4).powi(2) / 1.4 + ((s - 0.52) / 0.12).powi(2)).sqrt() - 1.;
    // Single planks are missing all over, more of them high up.
    let rot = fbm2(SEED ^ 0x207, x / 1.1, s * 21., 2) + 0.16 - 0.1 * s;
    (gap.min(bow * 2.) + 0.55 * torn).min(hole + 0.5 * torn).min(0.3 + 1.6 * rot.min(0.4))
}

/// How far up the frames still stand at `x`.
fn frame_top(x: f32, side: f32, rng: &mut Rng) -> f32 {
    let whole = if side > 0. {
        // Bare ribs still arch over the gap; the bow's are stumps.
        // One gets in where three of them have snapped.
        1. - 0.42 * smoothstep(-6.6, -7.6, x) - if (-3.9..-1.2).contains(&x) { 0.58 } else { 0. }
    } else {
        1. - 0.28 * smoothstep(-4., -10., x)
    };
    let broken = if rng.chance(0.2) { rng.range([0.14, 0.34]) } else { rng.range([0., 0.04]) };
    whole - broken
}

fn oak(rng: &mut Rng) -> Color {
    let base = rgb(226, 184, 128).lerp(rgb(150, 124, 88), rng.range([0., 1.]));
    base.lerp(rgb(148, 156, 84), rng.range([0., 0.45]))
}

/// How fine a level is built: how many strakes a side has, how long its
/// planks are, how many sides round timber has.
struct Fine {
    strakes: usize,
    plank_m: f32,
    sides: usize,
    small: bool,
}

const LEVELS: [Fine; 3] = [
    Fine { strakes: 24, plank_m: 1.35, sides: 7, small: true },
    Fine { strakes: 16, plank_m: 2.2, sides: 5, small: true },
    Fine { strakes: 10, plank_m: 3.4, sides: 4, small: false },
];

/// Round timber through a path, rough and fluted.
fn timber(m: &mut Mesh, path: &[(Vec3, f32)], sides: usize, dye: Color) -> EngineResult<()> {
    let streak = move |a: f32, along: f32| shade(dye, 0.78 + 0.3 * (a * 2. + along * 1.3).sin().abs());
    limb(m, path, sides, streak, |a, along| 1. + 0.09 * (a * 3.).cos() + 0.05 * (along * 5. + a).sin())
}

/// The hull at one level: planks on both sides, ribs, keel, stem, stern,
/// deck and rail.
pub(super) fn hull(level: usize) -> EngineResult<Mesh> {
    let fine = &LEVELS[level];
    let mut m = Mesh::new();
    for side in [1., -1.] {
        planks(&mut m, fine, side)?;
        ribs(&mut m, fine, side)?;
        rails(&mut m, fine, side)?;
    }
    ends(&mut m, fine)?;
    stubs(&mut m, fine)?;
    deck(&mut m, fine)?;
    wooden(&mut m)?;
    m.set_growth(Growth { moss: 0.3, lichen: 0.35, stains: 0.45 })?;
    Ok(m)
}

fn planks(m: &mut Mesh, fine: &Fine, side: f32) -> EngineResult<()> {
    let mut rng = Rng::new(SEED ^ side as i64 as u64);
    for k in 0..fine.strakes {
        let s = 0.03 + 0.96 * (k as f32 + 0.5) / fine.strakes as f32;
        let mut x = -HALF + rng.range([0.05, 0.5]);
        while x < HALF - 0.1 {
            let next = (x + fine.plank_m * rng.range([0.75, 1.25])).min(HALF);
            let mid = 0.5 * (x + next);
            let whole = planked(mid, s, side);
            if whole > 0. {
                let step = 0.97 / fine.strakes as f32;
                let wide = skin(mid, s + 0.5 * step, side).distance(skin(mid, s - 0.5 * step, side));
                // Those at the edge of a hole are sprung and splintered.
                let sprung = if whole < 0.16 { rng.range([0., 0.42]) } else if rng.chance(0.08) { rng.range([0.04, 0.16]) } else { rng.range([0., 0.03]) };
                let (a, b) = if rng.chance(0.5) { (sprung, 0.) } else { (0., sprung) };
                let normal = out(mid, s, side);
                let dye = shade(oak(&mut rng), rng.range([0.58, 1.2]));
                let thick = 0.085 + 0.02 * (k % 2) as f32;
                board(m, skin(x, s, side) + normal * a, skin(next, s, side) + normal * b, normal, [wide * 0.95, thick], &mut rng, dye)?;
            }
            x = next + 0.012;
        }
    }
    Ok(())
}

fn ribs(m: &mut Mesh, fine: &Fine, side: f32) -> EngineResult<()> {
    let mut rng = Rng::new(SEED ^ 0x21B ^ side as i64 as u64);
    let step = 0.92;
    for i in 0..(2. * (HALF - 1.) / step) as usize {
        let x = 1. - HALF + i as f32 * step;
        let top = frame_top(x, side, &mut rng);
        let dye = oak(&mut rng);
        let lean = rng.range([-0.12, 0.12]);
        // (The far level leaves out what stands behind planks.)
        if !fine.small && planked(x, 0.7, side) > 0.2 {
            continue;
        }
        let path: [(Vec3, f32); 9] = std::array::from_fn(|j| {
            let s = 0.02 + (top - 0.02) * j as f32 / 8.;
            (skin(x + lean * s, s, side) - out(x, s, side) * 0.2, 0.17 - 0.007 * j as f32)
        });
        timber(m, &path, fine.sides, dye)?;
    }
    Ok(())
}

/// Broken beams that stick out over the rim of the low bow.
pub(super) const STUBS: usize = 7;

pub(super) fn stub(i: usize) -> [Vec3; 2] {
    let mut rng = Rng::new(SEED ^ 0x57B ^ i as u64);
    let x = -HALF + 1.7 + 1.45 * i as f32 + rng.range([-0.2, 0.2]);
    let foot = skin(x, 0.5, 1.) - Vec3::new(0.7, 0.35, 0.9);
    let long = rng.range([2., 3.3]);
    [foot, foot + Vec3::new(0.62, rng.range([0.3, 0.55]), 0.6).normalize() * long]
}

fn stubs(m: &mut Mesh, fine: &Fine) -> EngineResult<()> {
    let mut rng = Rng::new(SEED ^ 0x57C);
    for i in 0..STUBS {
        let [a, b] = stub(i);
        let thick = rng.range([0.22, 0.34]);
        let dye = oak(&mut rng);
        timber(m, &[(a, thick), (a.lerp(b, 0.45), thick * 0.95), (a.lerp(b, 0.8), thick * 0.8), (b, thick * 0.5)], fine.sides + 1, dye)?;
        // Its end is splintered.
        let along = (b - a).normalize();
        for k in 0..4 {
            let d = Quat::from_axis_angle(along, k as f32 * 1.6 + rng.f32()) * along.any_orthonormal_vector() * thick * 0.4;
            let from = a.lerp(b, 0.82) + d;
            timber(m, &[(from, thick * 0.32), (from + along * rng.range([0.5, 1.1]) + d * 0.4, 0.03)], 4, dye)?;
        }
    }
    Ok(())
}

/// The rail over a side, on its short posts.
fn rails(m: &mut Mesh, fine: &Fine, side: f32) -> EngineResult<()> {
    let mut rng = Rng::new(SEED ^ 0x4A1 ^ side as i64 as u64);
    let from = if side > 0. { -7. } else { -1. };
    let foot = |x: f32| line(x, 1., side);
    let high = |x: f32| foot(x) + Vec3::Y * 0.85;
    let flat = heeled(Vec3::Y) - heeled(Vec3::ZERO);
    let mut x = from;
    while x < HALF - 0.4 {
        let next = (x + 1.5).min(HALF - 0.1);
        let step = rail(next) - rail(x) > 0.5;
        // The beam that ties the ribs' heads holds on over the gap.
        let dye = oak(&mut rng);
        let over_gap = side > 0. && x < 1.;
        if !step && !(over_gap && rng.chance(0.4)) {
            let [a, b] = [x, next].map(|x| heeled(foot(x)) + flat * if over_gap { rng.range([-0.16, 0.12]) } else { 0. });
            board(m, a, b, flat, [0.4, 0.17], &mut rng, dye)?;
        }
        if x > 0.8 && !step && rng.chance(0.82) {
            let sag = rng.range([-0.12, 0.02]) * Vec3::Y;
            board(m, heeled(high(x) + sag), heeled(high(next)), flat, [0.24, 0.1], &mut rng, dye)?;
        }
        if x > -1.5 && fine.small {
            for k in 0..3 {
                let at = x + 0.25 + 0.5 * k as f32;
                if at > HALF - 0.2 || step || rng.chance(0.2) {
                    continue;
                }
                let top = if x > 0.8 { 0.83 } else { rng.range([0.3, 0.8]) };
                let path = [(0., 0.075), (0.3 * top, 0.055), (0.55 * top, 0.085), (top, 0.055)].map(|(y, r)| (heeled(foot(at) + Vec3::Y * y), r));
                timber(m, &path, fine.sides.min(6), shade(dye, 0.95))?;
            }
        }
        x = next;
    }
    Ok(())
}

/// Keel and keelson, the stem, the flat stern with its windows, the rudder.
fn ends(m: &mut Mesh, fine: &Fine) -> EngineResult<()> {
    let mut rng = Rng::new(SEED ^ 0xE4D);
    let mut x = -HALF;
    while x < HALF {
        let next = x + 2.6;
        let at = |x: f32, y: f32| heeled(Vec3::new(x, y, 0.));
        let dye = oak(&mut rng);
        let out = heeled(Vec3::NEG_Y) - heeled(Vec3::ZERO);
        board(m, at(x, -0.16), at(next, -0.16), out, [0.4, 0.42], &mut rng, dye)?;
        board(m, at(x, 0.24), at(next, 0.24), -out, [0.42, 0.3], &mut rng, dye)?;
        x = next;
    }
    let stem: [(Vec3, f32); 6] = std::array::from_fn(|i| {
        let t = i as f32 / 5.;
        let y = -0.1 + 5.2 * t;
        (heeled(Vec3::new(-HALF - 1.7 * (t * PI * 0.5).sin(), y, 0.)), 0.27 - 0.08 * t)
    });
    timber(m, &stem, fine.sides, oak(&mut rng))?;
    let rows = if fine.small { 15 } else { 8 };
    for k in 0..rows {
        let s = 0.22 + 0.77 * (k as f32 + 0.5) / rows as f32;
        let [a, b] = [-1., 1.].map(|side| line(HALF - 0.05, s, side));
        let wide = 0.77 * 7.4 / rows as f32;
        let window = (0.62..0.8).contains(&s);
        let parts: &[[f32; 2]] = if window { &[[0., 0.12], [0.36, 0.64], [0.88, 1.]] } else { &[[0., 1.]] };
        for &[from, to] in parts {
            let dye = shade(oak(&mut rng), 0.92);
            board(m, heeled(a.lerp(b, from)), heeled(a.lerp(b, to)), Vec3::X, [wide * 0.96, 0.1], &mut rng, dye)?;
        }
    }
    let rudder = |y: f32| heeled(Vec3::new(HALF + 0.45, y, 0.));
    board(m, rudder(0.), rudder(3.4), heeled(Vec3::Z) - heeled(Vec3::ZERO), [0.95, 0.17], &mut rng, rgb(160, 134, 94))
}

/// What is left of the deck: beams all along the stern, a few over the gap,
/// and planks with holes between them.
fn deck(m: &mut Mesh, fine: &Fine) -> EngineResult<()> {
    let mut rng = Rng::new(SEED ^ 0xDEC);
    let up = heeled(Vec3::Y) - heeled(Vec3::ZERO);
    let at = |x: f32, across: f32| {
        let edge = line(x, DECK, 1.);
        heeled(Vec3::new(x, edge.y + 0.16 * (1. - across * across), edge.z * across))
    };
    for i in 0..9 {
        let x = -1.6 + 1.7 * i as f32;
        let whole = x > 3.;
        let (a, b) = if whole { (-0.98, 0.98) } else { (-0.98, rng.range([-0.55, 0.1])) };
        let dye = oak(&mut rng);
        timber(m, &[(at(x, a), 0.15), (at(x, 0.5 * (a + b)), 0.16), (at(x, b), 0.14)], fine.sides, dye)?;
    }
    let rows = if fine.small { 16 } else { 8 };
    for k in 0..rows {
        let across = -0.93 + 1.86 * (k as f32 + 0.5) / rows as f32;
        let mut x = 2.6 + rng.range([0., 1.4]);
        while x < HALF - 0.5 {
            let next = (x + rng.range([1.5, 2.6])).min(HALF - 0.1);
            if fbm2(SEED ^ 5, x / 2.6, across * 2.4, 2) > -0.16 {
                let dye = shade(oak(&mut rng), 1.06);
                board(m, at(x, across) + up * 0.17, at(next, across) + up * 0.17, up, [5.8 / rows as f32, 0.07], &mut rng, dye)?;
            }
            x = next + 0.02;
        }
    }
    Ok(())
}

/// The fallen mast: where it left the hull and where its top hangs now.
const MAST: [Vec3; 2] = [Vec3::new(1., 5.7, -3.4), Vec3::new(15.4, 10.3, 2.4)];
/// Where the yard crosses it, and the yard's two ends.
const CROSS: f32 = 0.66;
const YARD: [Vec3; 2] = [Vec3::new(7.6, 11.3, -2.2), Vec3::new(13.6, 6.2, 4.8)];

pub(super) fn mast(t: f32) -> Vec3 {
    MAST[0].lerp(MAST[1], t)
}

pub(super) fn yard(t: f32) -> Vec3 {
    YARD[0].lerp(YARD[1], t)
}

/// A rope from `a` to `b` that hangs `sag` metres low in its middle.
fn rope(m: &mut Mesh, a: Vec3, b: Vec3, sag: f32, r: f32) -> EngineResult<()> {
    let path: [(Vec3, f32); 7] = std::array::from_fn(|i| {
        let t = i as f32 / 6.;
        (a.lerp(b, t) - Vec3::Y * sag * 4. * t * (1. - t), r)
    });
    limb(m, &path, 4, |_, _| rgb(126, 112, 74), |_, _| 1.)
}

/// Mast, yard, crow's nest and what is left of the rigging.
pub(super) fn rigging(level: usize) -> EngineResult<Mesh> {
    let fine = &LEVELS[level];
    let mut rng = Rng::new(SEED ^ 0x4167);
    let mut m = Mesh::new();
    let spar = |m: &mut Mesh, at: &dyn Fn(f32) -> Vec3, r: &dyn Fn(f32) -> f32, dye: Color| {
        let path: [(Vec3, f32); 9] = std::array::from_fn(|i| (at(i as f32 / 8.), r(i as f32 / 8.)));
        timber(m, &path, fine.sides + 2, dye)
    };
    spar(&mut m, &mast, &|t| 0.4 - 0.17 * t, rgb(206, 170, 118))?;
    spar(&mut m, &yard, &|t| 0.24 - 0.26 * (t - 0.5).abs(), rgb(192, 164, 112))?;
    // The nest: a floor and staves round the mast, half of them lost.
    let axis = (MAST[1] - MAST[0]).normalize();
    let side = axis.any_orthonormal_vector();
    let turn = |a: f32| side * a.cos() + axis.cross(side) * a.sin();
    let nest = mast(0.86);
    for i in 0..10 {
        let d = turn(TAU * i as f32 / 10.);
        let dye = oak(&mut rng);
        board(&mut m, nest + d * 0.2, nest + d * 0.85, axis, [0.4, 0.08], &mut rng, dye)?;
        if i % 4 != 3 {
            board(&mut m, nest + d * 0.82, nest + d * 0.98 + axis * rng.range([0.6, 0.95]), d, [0.44, 0.07], &mut rng, dye)?;
        }
    }
    if fine.small {
        // Shrouds with their steps, from the mast down to the rail.
        let shroud = |k: f32, t: f32| {
            let foot = skin(3.6 + 1.05 * k, 1., 1.) + Vec3::new(0., 0.15, 0.2);
            foot.lerp(mast(CROSS + 0.05) + Vec3::Z * 0.1 * k, t) - Vec3::Y * 1.3 * t * (1. - t)
        };
        for k in 0..4 {
            let path: [(Vec3, f32); 8] = std::array::from_fn(|i| (shroud(k as f32, i as f32 / 7.), 0.035));
            limb(&mut m, &path, 4, |_, _| rgb(116, 104, 70), |_, _| 1.)?;
        }
        for i in 1..17 {
            let t = i as f32 / 18.;
            let to = if rng.chance(0.25) { 1.6 } else { 3. };
            rope(&mut m, shroud(0., t), shroud(to, t), 0.03, 0.02)?;
        }
        let stern = skin(HALF - 0.6, 1., 1.);
        for (a, b, sag) in [
            (yard(1.), stern, 0.7),
            (yard(0.02), mast(0.97), 0.5),
            (yard(0.97), mast(0.97), 0.25),
            (yard(0.05), skin(-1., 1., 1.), 0.9),
            (mast(0.98), stern + Vec3::new(0.2, 0.1, -2.), 1.1),
        ] {
            rope(&mut m, a, b, sag, 0.034)?;
        }
    }
    wooden(&mut m)?;
    m.set_growth(Growth { moss: 0.45, lichen: 0.3, stains: 0.4 })?;
    Ok(m)
}

/// The anchor's chain, from the gap down over the sand to the anchor's ring.
pub(super) fn chain(near: bool) -> EngineResult<Mesh> {
    let mut rng = Rng::new(SEED ^ 0xC4A);
    let mut m = Mesh::new();
    let [a, b, c, d] = [skin(0.6, 0.5, 1.) + Vec3::Z * 0.15, Vec3::new(1.6, 0.25, 4.4), Vec3::new(3.9, 0.07, 4.2), Vec3::new(5.6, 0.1, 6.6)];
    let at = |t: f32| {
        let k = 1. - t;
        a * k * k * k + b * 3. * k * k * t + c * 3. * k * t * t + d * t * t * t
    };
    let links = 30;
    for i in 0..links {
        let t = (i as f32 + 0.5) / links as f32;
        let along = (at(t + 0.02) - at(t - 0.02)).normalize();
        let wide = (Quat::from_axis_angle(along, i as f32 * 0.5 * PI + rng.range([-0.3, 0.3])) * along.any_orthonormal_vector()).normalize();
        let dye = shade(rust(&mut rng).lerp(rgb(70, 72, 66), 0.6), 0.75);
        // (Two halves of a ring, so that it closes on itself.)
        let ring = |u: f32| at(t).max(Vec3::new(-99., 0.05, -99.)) + along * 0.19 * u.cos() + wide * 0.105 * u.sin();
        let cuts = if near { 5 } else { 3 };
        for half in 0..2 {
            let path: Vec<_> = (0..=cuts).map(|k| (ring(PI * (half as f32 + k as f32 / cuts as f32)), 0.034)).collect();
            limb(&mut m, &path, if near { 5 } else { 3 }, |_, _| dye, |_, _| 1.)?;
        }
    }
    m.set_surface_material(SurfaceMaterial { roughness: 0.8, ..SurfaceMaterial::DEFAULT.with_variation(31., 4.) });
    m.set_growth(Growth { moss: 0.1, lichen: 0.35, stains: 0.6 })?;
    Ok(m)
}
