//! The top of the city: gold that has run off the great anvil and stands
//! about it, cracks it has opened in the floor, and posts with chains along
//! the edge of the rock.
use super::city::{iron, patina, Built};
use super::ironwork::{cast_body, post, slack};
use super::stages::{lit, poured, Piece};
use super::*;
use crate::dungeon::landmarks::forms::{beam, hoop};
use crate::dungeon::landmarks::hewn::{block, SAWN, SPLIT};
use solvane_areas::noise::noise2;

/// How far from the middle the posts stand, and how many go round.
const EDGE_M: f32 = 27.6;
const POSTS: usize = 22;
/// The way up comes in here, in degrees from +x towards +z, and is this wide.
const WAY_DEG: f32 = -91.;
const WAY_HALF_DEG: f32 = 21.;
/// Over the heads of the paving.
const OVER_M: f32 = 0.11;

/// A sheet of gold round `mid`, thin and cooler at its ragged shore, and the
/// cracks it runs away in. Both lie on the floor, whose height `ground` tells.
pub(super) fn pool(m: &mut Mesh, mid: Vec2, seed: u64, ground: impl Fn(Vec2) -> f32) -> EngineResult<()> {
    let lie = |p: Vec2, over: f32| v(mid.x + p.x, ground(mid + p) + over, mid.y + p.y);
    const ROUND: usize = 72;
    const RINGS: usize = 12;
    let shore = |k: usize| {
        let d = Vec2::from_angle(-TAU * (k % ROUND) as f32 / ROUND as f32);
        let rough = noise2(seed, d.x * 2.1 + 9., d.y * 2.1) * 0.75 + noise2(seed ^ 5, d.x * 7. + 9., d.y * 7.) * 0.35;
        d * (10.6 + 4. * rough)
    };
    let rows = (0..=RINGS)
        .map(|r| {
            let t = (r as f32 / RINGS as f32).max(0.02);
            (0..=ROUND)
                .map(|k| {
                    let p = shore(k) * t;
                    put(m, lie(p, OVER_M), p, [1. - 0.35 * t.powi(6), t.powi(5), 0.05])
                })
                .collect()
        })
        .collect::<EngineResult<Vec<Vec<_>>>>()?;
    quads(m, &rows)?;
    let mut rng = Rng::new(seed ^ 0xC4AC);
    for k in 0..13 {
        let from = shore(k * ROUND / 13 + 2) * 0.93;
        let long = rng.range([5., 12.]);
        crack(m, &lie, from, from.normalize(), long, rng.range([0.16, 0.34]), &mut rng)?;
    }
    Ok(())
}

/// One crack from `from` along `run`, in jags, thinner and cooler to its end;
/// the longer ones fork.
fn crack(m: &mut Mesh, lie: &impl Fn(Vec2, f32) -> Vec3, from: Vec2, run: Vec2, long: f32, half: f32, rng: &mut Rng) -> EngineResult<()> {
    const STEP_M: f32 = 0.7;
    let n = (long / STEP_M) as usize + 2;
    let mut p = from;
    let mut rows = Vec::with_capacity(n);
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let turn = run.rotate(Vec2::from_angle(rng.range([-0.75, 0.75])));
        let side = turn.perp() * (half * (1. - t).powf(0.7) * rng.range([0.7, 1.3])).max(0.012);
        let down = k as f32 * STEP_M;
        let row = [side, -side].map(|s| {
            let q = p + s;
            put(m, lie(q, OVER_M - 0.012 - half * 0.03), Vec2::new(s.dot(turn.perp()), down), [1. - 0.6 * t, 0.6, 0.05])
        });
        rows.push(row.into_iter().collect::<EngineResult<Vec<_>>>()?);
        if k == n / 2 && long > 7. {
            let off = run.rotate(Vec2::from_angle(if rng.f32() < 0.5 { 0.8 } else { -0.8 }));
            crack(m, lie, p, off, long * 0.45, half * 0.6, rng)?;
        }
        p += turn * STEP_M;
    }
    quads(m, &rows)
}

/// The posts, the chains from one to the next, and fire on every third.
/// Chains have torn; what is left of them hangs down.
pub(super) fn edge(rng: &mut Rng) -> EngineResult<Piece> {
    let (mut b, mut stops) = (Built::default(), vec![]);
    let deg = |k: usize| WAY_DEG + 360. * (k % POSTS) as f32 / POSTS as f32 + 360. / POSTS as f32 * 0.5;
    let open = |k: usize| {
        let off = (deg(k) - WAY_DEG).rem_euclid(360.);
        off.min(360. - off) < WAY_HALF_DEG
    };
    let foot = |k: usize| {
        let (sin, cos) = deg(k).to_radians().sin_cos();
        v(cos, 0., sin) * EDGE_M
    };
    let tall = |k: usize| if k % 3 == 0 { 2.7 } else { 1.9 };
    for k in (0..POSTS).filter(|&k| !open(k)) {
        let out = foot(k).normalize();
        let axes = [Y.cross(out), out];
        post(&mut b.bronze, foot(k), axes, tall(k), rng)?;
        stops.push((foot(k) + Y * tall(k) * 0.5, v(0.5, tall(k) * 0.5, 0.5)));
        if k % 3 == 0 {
            brazier(&mut b, foot(k) + Y * tall(k), axes, rng)?;
        }
        let next = (k + 1) % POSTS;
        if open(next) {
            continue;
        }
        let hook = |k: usize, to: Vec3| foot(k) + Y * tall(k) * 0.8 + (to - foot(k)).normalize() * tall(k) * 0.2;
        let (from, to) = (hook(k, foot(next)), hook(next, foot(k)));
        if rng.f32() < 0.2 {
            for (at, way) in [(from, to - from), (to, from - to)] {
                slack(&mut b.bronze, at, at + way.normalize() * 0.25 - Y * (at.y - 0.12), 0., rng)?;
            }
        } else {
            slack(&mut b.bronze, from, to, rng.range([0.5, 0.95]), rng)?;
        }
        // What is left of the coping between them.
        for j in 0..4 {
            if rng.f32() < 0.3 {
                continue;
            }
            let c = foot(k).lerp(foot(next), (j as f32 + 0.75) / 4.5) * 1.012;
            let run = (foot(next) - foot(k)).normalize();
            let axes = [run, Y, run.cross(Y)];
            let half = v(0.72, rng.range([0.12, 0.2]), 0.42);
            block(&mut b.stone, c + Y * half.y * 0.6, axes, half, dimmed(basalt(), rng.range([0.5, 0.85])), SPLIT, rng)?;
            if rng.f32() < 0.6 {
                block(&mut b.bronze, c + Y * (half.y * 1.6 + 0.02), axes, v(0.6, 0.05, 0.3), patina(rng), SAWN, rng)?;
            }
        }
    }
    Ok((b, stops))
}

/// A bowl of coals in an iron cage.
fn brazier(b: &mut Built, foot: Vec3, [x, z]: [Vec3; 2], rng: &mut Rng) -> EngineResult<()> {
    cast_body(&mut b.bronze, foot, &[([0., 0.22, 0.22], iron(rng)), ([0.2, 0.3, 0.3], iron(rng)), ([0.45, 0.62, 0.62], patina(rng)), ([0.6, 0.62, 0.62], patina(rng))])?;
    for r in [0.62, 0.74] {
        hoop(&mut b.bronze, foot + Y * (r * 2. - 0.6), x, z, r * 0.95, 0.08, iron(rng))?;
    }
    for k in 0..7 {
        let d = Vec2::from_angle(TAU * k as f32 / 7.);
        let out = x * d.x + z * d.y;
        beam(&mut b.bronze, foot + out * 0.6 + Y * 0.52, foot + out * 0.71 + Y * 0.98, 0.075, iron(rng))?;
    }
    for _ in 0..9 {
        let d = Vec2::from_angle(rng.range([0., TAU])) * rng.range([0., 0.36]);
        let axes = crate::dungeon::landmarks::hewn::axes(rng.range([0., 90.]));
        block(&mut b.fire, foot + v(d.x, rng.range([0.6, 0.76]), d.y), axes, Vec3::splat(rng.range([0.1, 0.18])), poured(rng.f32().round() as usize), SPLIT, rng)?;
    }
    b.lamps.push((foot + Y * 1.3, lit(), 18., 15.));
    Ok(())
}
