//! Roads that wind: a map draws a road as a few straight runs between
//! corners, and a road laid exactly so reads as ruled lines with hard
//! corners. A road with `wind_m` gets its corners rounded into curves and a
//! gentle wander along its runs, as a track grows that follows the easy
//! ground. It keeps to its line as drawn where it must: at its ends, at
//! bridges and fords, where another road joins or crosses it, at places,
//! and beside rivers, lakes and the coast.
//!
//! The wander leans to the low side of the broad land, so a road follows a
//! valley's floor and the foot of a slope instead of climbing it.
//!
//! Done once, as the continent is made (`Continent::with_recipes`, before
//! anything reads the roads), so every reader of its map (the land, towns,
//! the atlas, life) sees the same road.

use super::{dist, inside, polyline_distance, Road, WorldMap, P2};
use crate::noise::smoothstep;
use solvane_base::rng::name_hash32;

/// Spacing of the wound line's points at most, metres: the step the land
/// lays a drawn road on (`Continent::bake_roads` takes a wound road's points
/// as they are).
const STEP_M: f32 = 10.0;
/// The longest stretch a corner's curve takes from each run, as a share of
/// the run (two corners on one run never meet).
const CORNER_SHARE: f32 = 0.42;
/// A corner's curve reaches this many times the road's `wind_m` along each run.
const CORNER_REACH: f32 = 4.5;
/// The wander's wavelengths (metres) and weights: one long sweep and a bend
/// within it (at 40 m of wander no bend is tighter than about 75 m in radius).
const WAVES: [(f32, f32); 2] = [(520.0, 0.7), (230.0, 0.3)];
/// Over this distance from a road's ends the wander grows from nothing.
const END_EASE_M: f32 = 140.0;
/// Over this distance past a calm spot the wander grows from nothing.
const CALM_EASE_M: f32 = 90.0;
/// How far past a cut site's footprint (`ground: cut`) roads keep their line.
const CUT_SITE_KEEP_M: f32 = 250.0;

/// Where a road keeps to its drawn line: a point or a line it must not wander
/// near, with the distance it keeps entirely calm.
enum Calm<'a> {
    Point(P2, f32),
    Line(&'a [P2], f32, bool),
    /// Inside a ring and within the distance of it: ground made for the road
    /// as drawn (a hand-built patch, a district's cut blocks).
    Within(&'a [P2], f32),
}

impl Calm<'_> {
    /// 0 where the road must keep its drawn line, rising to 1 well away.
    fn freedom(&self, p: P2) -> f32 {
        let (d, r) = match self {
            Calm::Point(at, r) => (dist(*at, p), *r),
            Calm::Line(line, r, closed) => (polyline_distance(line, p, *closed), *r),
            Calm::Within(ring, _) if inside(ring, p) => return 0.0,
            Calm::Within(ring, r) => (polyline_distance(ring, p, true), *r),
        };
        smoothstep(r, r + CALM_EASE_M, d)
    }
}

/// Wind every road of the map that asks for it, over the broad land
/// `height` (metres at x, z). Inside the rings of `keep` (and the distance
/// given with each round it) every road keeps its drawn line: ground laid
/// out for the roads as drawn, such as a hand-built patch or a district
/// whose gorges and tunnels are cut along them.
pub fn wind_roads(map: &mut WorldMap, keep: &[(Vec<P2>, f32)], height: &dyn Fn(f32, f32) -> f32) {
    let wound: Vec<Option<Vec<P2>>> = (0..map.roads.len())
        .map(|i| {
            let road = &map.roads[i];
            (road.wind_m > 0.0).then(|| {
                let mut calm = calms(map, i);
                calm.extend(keep.iter().map(|(ring, m)| Calm::Within(ring, *m)));
                wind(road, &calm, name_hash32(0, &road.id), height)
            })
        })
        .collect();
    for (road, line) in map.roads.iter_mut().zip(wound) {
        if let Some(line) = line {
            road.line = line;
        }
    }
}

/// What the road `i` keeps calm near, from the map as drawn.
fn calms(map: &WorldMap, i: usize) -> Vec<Calm<'_>> {
    let road = &map.roads[i];
    let mut out = vec![];
    for c in &road.crossings {
        out.push(Calm::Point(c.at, 40.0));
    }
    // Other roads: where they join, cross or share a run with this one.
    for (j, other) in map.roads.iter().enumerate() {
        let near = other
            .line
            .iter()
            .any(|p| polyline_distance(&road.line, *p, false) < 30.0)
            || road
                .line
                .iter()
                .any(|p| polyline_distance(&other.line, *p, false) < 30.0)
            || !super::crossings(&road.line, &other.line).is_empty();
        if j != i && near {
            out.push(Calm::Line(&other.line, other.width_m * 0.5 + 25.0, false));
        }
    }
    for p in &map.places {
        // A site cut to its own levels (a dungeon's yard) meets the road at
        // the height the drawn road climbs to: its whole approach stays.
        let keep = if p.ground == "cut" {
            CUT_SITE_KEEP_M
        } else {
            30.0
        };
        // Towns read their roads' bearings a little past their footprint
        // (where their gates go): the road keeps its line out to there.
        let reach = p.footprint_m.unwrap_or(0.0) * 1.15 + keep;
        if polyline_distance(&road.line, p.at, false) < reach + 200.0 {
            out.push(Calm::Point(p.at, reach));
        }
    }
    for r in &map.rivers {
        out.push(Calm::Line(&r.line, r.valley_m * 0.5 + 20.0, false));
    }
    for l in &map.lakes {
        out.push(Calm::Line(&l.outline, 30.0, true));
    }
    for ring in map.shorelines() {
        out.push(Calm::Line(ring, 50.0, true));
    }
    out
}

/// How free the road is to leave its drawn line at a point (0..1).
fn freedom(calms: &[Calm], p: P2) -> f32 {
    calms.iter().map(|c| c.freedom(p)).fold(1.0, f32::min)
}

/// The road's line rounded at its corners and wandering along its runs.
fn wind(road: &Road, calms: &[Calm], seed: u32, height: &dyn Fn(f32, f32) -> f32) -> Vec<P2> {
    let line = round_corners(&road.line, road.wind_m * CORNER_REACH, calms);
    let n = line.len();
    if n < 3 {
        return line;
    }
    let mut arcs = vec![0.0f32; n];
    for k in 1..n {
        arcs[k] = arcs[k - 1] + dist(line[k - 1], line[k]);
    }
    let total = arcs[n - 1];
    let phase = |k: u32| (seed.rotate_left(k * 11) % 6283) as f32 / 1000.0;
    let wander = |s: f32| {
        WAVES
            .iter()
            .enumerate()
            .map(|(k, (l, w))| w * (s / l * std::f32::consts::TAU + phase(k as u32 + 1)).sin())
            .sum::<f32>()
    };
    let held: Vec<f32> = line.iter().map(|p| freedom(calms, *p)).collect();
    let mut free = held.clone();
    // A calm spot calms its neighbourhood along the road too, so the wander
    // never turns sharply where the freedom changes.
    smooth(&mut free, 3);
    let side = |k: usize| {
        let (a, b) = (line[k.saturating_sub(1)], line[(k + 1).min(n - 1)]);
        let (tx, tz) = (b[0] - a[0], b[1] - a[1]);
        let len = tx.hypot(tz).max(1e-3);
        [-tz / len, tx / len]
    };
    // The low side: how the land falls across the road, as a lean of -1..1
    // toward it (a fall of 1 in 4 leans all the way), smoothed along the
    // road so one knoll does not pull it about.
    let mut lean: Vec<f32> = (0..n)
        .map(|k| {
            let (p, d) = (line[k], side(k));
            let at = |o: f32| height(p[0] + d[0] * o, p[1] + d[1] * o);
            let fall = (at(-LOOK_M) - at(LOOK_M)) / (2.0 * LOOK_M);
            (fall * 4.0).clamp(-1.0, 1.0)
        })
        .collect();
    smooth(&mut lean, LEAN_PASSES);
    let mut off: Vec<f32> = (0..n)
        .map(|k| {
            let s = arcs[k];
            let ease = smoothstep(0.0, END_EASE_M, s) * smoothstep(0.0, END_EASE_M, total - s);
            let w = (wander(s) * (1.0 - 0.5 * lean[k].abs()) + 0.75 * lean[k]).clamp(-1.0, 1.0);
            road.wind_m * free[k] * ease * w
        })
        .collect();
    smooth(&mut off, 4);
    // Smoothing spreads the wander a little way into calm ground: where the
    // road must keep its line, it keeps it exactly.
    for (o, h) in off.iter_mut().zip(&held) {
        *o *= h.min(1.0);
    }
    off[0] = 0.0;
    off[n - 1] = 0.0;
    (0..n)
        .map(|k| {
            let d = side(k);
            [line[k][0] + d[0] * off[k], line[k][1] + d[1] * off[k]]
        })
        .collect()
}

/// How far to each side the land is read for its fall across the road, metres.
const LOOK_M: f32 = 30.0;
/// Smoothing passes (of 1-2-1 over 10 m steps) on the lean to the low side.
const LEAN_PASSES: usize = 24;

/// Repeated 1-2-1 smoothing, ends held.
fn smooth(v: &mut [f32], passes: usize) {
    for _ in 0..passes {
        let f = v.to_vec();
        for k in 1..v.len().saturating_sub(1) {
            v[k] = (f[k - 1] + 2.0 * f[k] + f[k + 1]) * 0.25;
        }
    }
}

/// The drawn line, its points about `STEP_M` apart, with each corner where
/// the road is free there made a curve (a quadratic arc from a point on the
/// run before to one on the run after, the corner its control point).
///
/// The straight stretches keep the points the land lays a drawn road on
/// (each run cut into equal steps of at most `STEP_M`), so a road where it
/// keeps its drawn line is graded on the same points as before it wound.
fn round_corners(line: &[P2], reach: f32, calms: &[Calm]) -> Vec<P2> {
    let last = line.len() - 1;
    // How far each corner's curve reaches along its runs (none at the ends).
    let reaches: Vec<f32> = (0..=last)
        .map(|k| {
            if k == 0 || k == last {
                return 0.0;
            }
            let (a, v, b) = (line[k - 1], line[k], line[k + 1]);
            let mut r = reach
                .min(dist(a, v) * CORNER_SHARE)
                .min(dist(v, b) * CORNER_SHARE)
                * freedom(calms, v);
            // The whole curve keeps out of calm ground, not only its corner.
            for _ in 0..4 {
                let ends = [a, b].map(|p| freedom(calms, toward(v, p, r)));
                r *= ends[0].min(ends[1]);
            }
            if r < 2.0 {
                0.0
            } else {
                r
            }
        })
        .collect();
    let mut out = vec![];
    for k in 0..last {
        let v = line[k];
        if reaches[k] > 0.0 {
            out.extend(corner_arc(line[k - 1], v, line[k + 1], reaches[k]));
        }
        let (a, b) = (v, line[k + 1]);
        let len = dist(a, b);
        let n = ((len / STEP_M).ceil() as usize).max(1);
        for i in 0..n {
            let along = len * i as f32 / n as f32;
            if (i == 0 && reaches[k] == 0.0) || (along > reaches[k] && len - along > reaches[k + 1])
            {
                let t = i as f32 / n as f32;
                out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
        }
    }
    out.push(line[last]);
    out
}

/// The point `d` from `v` toward `p`.
fn toward(v: P2, p: P2, d: f32) -> P2 {
    let l = dist(v, p).max(1e-3);
    [v[0] + (p[0] - v[0]) / l * d, v[1] + (p[1] - v[1]) / l * d]
}

/// The curve round the corner `v` between runs from `a` and to `b`, from `r`
/// before the corner to `r` after it, in steps of at most `STEP_M`.
fn corner_arc(a: P2, v: P2, b: P2, r: f32) -> Vec<P2> {
    let (p0, p2) = (toward(v, a, r), toward(v, b, r));
    let steps = ((2.0 * r) / STEP_M).ceil().max(2.0) as usize;
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            [
                u * u * p0[0] + 2.0 * u * t * v[0] + t * t * p2[0],
                u * u * p0[1] + 2.0 * u * t * v[1] + t * t * p2[1],
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn road(line: Vec<P2>, wind_m: f32) -> Road {
        Road {
            id: "test".into(),
            name: "Test".into(),
            class: "track".into(),
            width_m: 3.0,
            surface: "gravel".into(),
            line,
            crossings: vec![],
            wind_m,
        }
    }

    /// Largest turn between two neighbouring steps, degrees.
    fn sharpest(line: &[P2]) -> f32 {
        line.windows(3)
            .map(|w| {
                let u = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
                let v = [w[2][0] - w[1][0], w[2][1] - w[1][1]];
                (u[0] * v[1] - u[1] * v[0])
                    .atan2(u[0] * v[0] + u[1] * v[1])
                    .to_degrees()
                    .abs()
            })
            .fold(0.0, f32::max)
    }

    #[test]
    fn a_winding_road_bends_gently_keeps_its_ends_and_stays_near_its_line() {
        let drawn = vec![[0.0, 0.0], [600.0, 0.0], [900.0, 400.0]];
        let r = road(drawn.clone(), 25.0);
        let line = wind(&r, &[], name_hash32(0, "test"), &|_, _| 0.0);
        assert_eq!(line[0], drawn[0]);
        assert_eq!(*line.last().unwrap(), drawn[2]);
        // The 53 degree corner is a curve: no step turns more than a few degrees.
        assert!(sharpest(&line) < 8.0, "sharpest turn {}", sharpest(&line));
        // It wanders off the straight, but never far.
        let off: Vec<f32> = line
            .iter()
            .map(|p| polyline_distance(&drawn, *p, false))
            .collect();
        let most = off.iter().cloned().fold(0.0, f32::max);
        assert!(most > 8.0 && most < 25.0 * CORNER_REACH, "{most}");
        // Points about a step apart.
        assert!(line.windows(2).all(|w| dist(w[0], w[1]) < STEP_M * 1.6));
    }

    #[test]
    fn a_road_keeps_its_drawn_line_at_a_calm_spot() {
        let drawn = vec![[0.0, 0.0], [1000.0, 0.0]];
        let calm = [Calm::Point([500.0, 0.0], 40.0)];
        let line = wind(
            &road(drawn.clone(), 25.0),
            &calm,
            name_hash32(0, "test"),
            &|_, _| 0.0,
        );
        let at = line
            .iter()
            .min_by(|a, b| dist(**a, [500.0, 0.0]).total_cmp(&dist(**b, [500.0, 0.0])));
        assert!(at.unwrap()[1].abs() < 0.5);
    }

    #[test]
    fn a_road_beside_a_slope_keeps_to_the_low_side() {
        // The land rises to the north (+z): the road leans south.
        let drawn = vec![[0.0, 0.0], [1200.0, 0.0]];
        let line = wind(&road(drawn, 30.0), &[], name_hash32(0, "test"), &|_, z| {
            z * 0.3
        });
        let mid: Vec<f32> = line
            .iter()
            .filter(|p| p[0] > 300.0 && p[0] < 900.0)
            .map(|p| p[1])
            .collect();
        assert!(mid.iter().all(|z| *z < 0.5), "{mid:?}");
        assert!(mid.iter().cloned().fold(0.0, f32::min) < -20.0);
    }
}
