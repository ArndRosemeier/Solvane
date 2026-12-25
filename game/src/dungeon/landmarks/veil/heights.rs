//! The gold over the lake: it stands in pans of rock beside the ways, climbs
//! from one to the next, and runs in the clefts of the mountains, so that one
//! sees it from everywhere in the city.
use super::city::Sheets;
use super::stages::lit;
use super::*;
use crate::dungeon::embers::Embers;
use solvane_areas::dungeon::Pan;
use solvane_areas::noise::noise2;

/// From one point of a pan's sheet to the next, and how far it goes on under
/// the rim.
const CELL_M: f32 = 2.;
const UNDER_M: f32 = 3.;
/// How many runs of gold the mountains have, and how wide one is at the lake.
const RUNS: usize = 17;
const RUN_HALF_M: f32 = 9.;
/// Rows of a sheet that climbs, and points across it.
const STEP_M: f32 = 0.8;
const ACROSS: usize = 9;

/// A strip of gold that climbs: its middle from below upward, and half its
/// width at every point.
struct Climb {
    line: Vec<(Vec2, f32)>,
    low_m: f32,
    high_m: f32,
}

/// Points from `a` to `b`, near enough to follow the ground.
fn steps(a: Vec2, b: Vec2) -> impl Iterator<Item = Vec2> {
    let n = (a.distance(b) / STEP_M).ceil().max(1.) as usize;
    (0..=n).map(move |k| a.lerp(b, k as f32 / n as f32))
}

/// Everything that climbs, on the map.
fn climbs(realm: &Realm, seed: u64) -> Vec<Climb> {
    let mut out: Vec<Climb> = (realm.falls.iter())
        .map(|f| Climb {
            line: steps(f.low.into(), f.high.into()).map(|p| (p, f.half_m)).collect(),
            low_m: f.low_m,
            high_m: f.high_m,
        })
        .collect();
    let mut rng = Rng::new(seed ^ 0x9E11);
    let mid = Vec2::from(realm.at);
    let gate = (Vec2::new(realm.back.at[0], realm.back.at[2]) - mid).to_angle();
    for k in 0..RUNS {
        // Behind the ring of ice the rock is whole.
        let a = gate + TAU * (k as f32 + 0.5 + rng.range([-0.25, 0.25])) / RUNS as f32;
        let (from, to) = (realm.basin_m - 50., realm.ring_m - rng.range([10., 45.]));
        let bend = seed ^ k as u64;
        let half = RUN_HALF_M * rng.range([0.6, 1.2]);
        let n = ((to - from) / STEP_M) as usize;
        let line = (0..n).map(|i| {
            let r = from + i as f32 * STEP_M;
            let off = (noise2(bend, r * 0.022, 3.) - 0.5) * 36. + (noise2(bend, r * 0.08, 9.) - 0.5) * 9.;
            (mid + Vec2::from_angle(a + off / r) * r, half * (1. - 0.72 * i as f32 / n as f32))
        });
        out.push(Climb { line: line.collect(), low_m: realm.lava_m, high_m: f32::MAX });
    }
    out
}

/// Where the gold of the mountains runs, from the middle of the realm, and
/// half its width there.
pub(super) fn runs(realm: &Realm, seed: u64) -> Vec<(Vec2, f32)> {
    let mountains = climbs(realm, seed).into_iter().skip(realm.falls.len());
    mountains.flat_map(|c| c.line).map(|(p, half)| (p - Vec2::from(realm.at), half)).collect()
}

/// The drops that fly at the falls, each from the foot of its wall to its lip.
pub(super) fn drops(w: &Warren, realm: &Realm) -> Vec<Embers> {
    let mut out = vec![];
    for f in &realm.falls {
        let line: Vec<Vec2> = steps(f.low.into(), f.high.into()).collect();
        let first = |over: f32| line.iter().copied().find(|p| w.realm_height(p.x, p.y).is_some_and(|h| h > over));
        if let (Some(foot), Some(lip)) = (first(f.low_m + 1.5), first(f.high_m - 2.5)) {
            out.push(Embers::fall(v(foot.x, f.low_m, foot.y), v(lip.x, f.high_m, lip.y), f.half_m));
        }
    }
    out
}

/// Keeps the columns out of whatever climbs.
pub(super) fn reserve(realm: &Realm, seed: u64, sheaf: &mut Sheaf) {
    const WIDE_M: f32 = 2.5;
    for c in climbs(realm, seed) {
        for w in c.line.windows(4).step_by(3) {
            let (p, half) = w[0];
            let side = (w[3].0 - p).normalize().perp();
            let n = (half / WIDE_M).ceil() as i32;
            for k in -n..=n {
                sheaf.add(p + side * k as f32 * WIDE_M - Vec2::from(realm.at), WIDE_M);
            }
        }
    }
}

/// The sheet of a pan, `lake_m` its zero, from the middle of the realm.
pub(super) fn pan(m: &mut Mesh, realm: &Realm, seed: u64, pan: &Pan) -> EngineResult<()> {
    let reach = pan.half_m + 10.;
    let (low, high) = (pan.line.iter()).fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min((*p).into()), h.max((*p).into())));
    let [n, k] = ((high - low + 2. * reach) / CELL_M).ceil().to_array().map(|v| v as i32);
    let mut ids: HashMap<[i32; 2], PointId> = HashMap::new();
    let mut at = |m: &mut Mesh, c: [i32; 2]| -> EngineResult<PointId> {
        if let Some(id) = ids.get(&c) {
            return Ok(*id);
        }
        let p = low - reach + Vec2::new(c[0] as f32, c[1] as f32) * CELL_M;
        let shore = (1. + pan.out(seed, p.x, p.y) / 3.).clamp(0., 1.);
        let q = p - Vec2::from(realm.at);
        let id = put(m, v(q.x, pan.level_m - realm.lava_m, q.y), q, [1. - 0.2 * shore, shore, 0.])?;
        ids.insert(c, id);
        Ok(id)
    };
    for (i, j) in (0..n).flat_map(|i| (0..k).map(move |j| (i, j))) {
        let c = low - reach + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * CELL_M;
        if pan.out(seed, c.x, c.y) > UNDER_M {
            continue;
        }
        let [a, b, c, d] = [[i, j], [i, j + 1], [i + 1, j + 1], [i + 1, j]].map(|c| at(m, c));
        m.add_quad(a?, b?, c?, d?)?;
    }
    Ok(())
}

/// Whatever climbs, from the middle of the realm, with what tears off it, and
/// the light of the pans.
pub(super) fn climb(w: &Warren, realm: &Realm, (gold, spray): Sheets, lamps: &mut Vec<Lamp>) -> EngineResult<()> {
    let seed = w.file().seed;
    let ground = |p: Vec2| w.realm_height(p.x, p.y).unwrap_or(realm.lava_m);
    // The land is drawn coarser than it is: over a lip the gold clears it.
    let over = |p: Vec2| {
        let round = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|d| ground(p + d * 2.4));
        round.into_iter().fold(ground(p), f32::max) + 0.6
    };
    for c in climbs(realm, seed) {
        // Both its ends lie under the lakes it joins, or it is a plank on them.
        let above = realm.pans.iter().find(|pan| pan.level_m == c.high_m);
        let sunk = |q: Vec2| above.map_or(0., |pan| (0.05 - pan.out(seed, q.x, q.y) * 0.15).clamp(0., 0.4));
        let mut tops = [c.low_m - 0.3; ACROSS];
        let (mut rows, mut coat, mut down, mut last) = (vec![], vec![], 0., c.line[0].0);
        for k in 0..c.line.len() {
            let (p, half) = c.line[k];
            let run = (c.line[(k + 1).min(c.line.len() - 1)].0 - c.line[k.saturating_sub(1)].0).normalize();
            let before = tops[ACROSS / 2];
            let place = |j: usize| {
                let u = 1. - j as f32 / (ACROSS - 1) as f32 * 2.;
                let ragged = 0.55 + 0.45 * noise2(seed ^ 0x77, down * 0.13 + u.signum() * 40., 5.);
                (u, p + run.perp() * (u * half * ragged))
            };
            // It rises as one sheet, before the first rock beside a point does,
            // and only its edges lie against the wall.
            let rock: [f32; ACROSS] = std::array::from_fn(|j| over(place(j).1));
            let mut row = vec![];
            for (j, top) in tops.iter_mut().enumerate() {
                let (u, q) = place(j);
                let beside = if j == 0 || j + 1 == ACROSS { j..j + 1 } else { j - 1..j + 2 };
                // The first row lies in the lake, however near the wall is.
                if k > 0 {
                    *top = rock[beside].iter().fold(*top, |t, r| t.max(*r)).min(c.high_m + 0.05);
                }
                let y = top.min(c.high_m + 0.05 - sunk(q)) - 0.3 * u.powi(6);
                let at = q - Vec2::from(realm.at);
                row.push((v(at.x, y, at.y), u * half));
            }
            down += (tops[ACROSS / 2] - before).hypot(p.distance(last));
            last = p;
            // The coat hangs a hand off it and reaches past its edges.
            let (off, torn) = (Y * 0.25 - v(run.x, 0., run.y) * 0.4, k as f32 / c.line.len() as f32);
            let coated = row.iter().enumerate().map(|(j, &(at, u))| {
                let share = u / half;
                let wide = at + v(run.perp().x, 0., run.perp().y) * (u * 0.7) + off;
                let edge = if j == 0 || j + 1 == ACROSS { 1. } else { share.abs() };
                put(spray, wide, Vec2::new(u * 1.7, down), [1., edge, torn])
            });
            coat.push(coated.collect::<EngineResult<Vec<_>>>()?);
            let row = row.into_iter().map(|(at, u)| put(gold, at, Vec2::new(u, down), [1., 0., 1.6]));
            rows.push(row.collect::<EngineResult<Vec<_>>>()?);
        }
        quads(gold, &rows)?;
        quads(spray, &coat)?;
    }
    for f in &realm.falls {
        let foot = Vec2::from(f.low).lerp(f.high.into(), 0.25);
        lamps.push(Lamp::point(v(foot.x, f.low_m + 7., foot.y), lit(), 60., 34.));
    }
    for pan in &realm.pans {
        for p in pan.line.iter().step_by(2) {
            lamps.push(Lamp::point(v(p[0], pan.level_m + 5., p[1]), lit(), 70., 36.));
        }
    }
    Ok(())
}
