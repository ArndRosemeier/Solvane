//! What sap thieves leave on a giant: rows of taps driven into its bark, and
//! the amber that runs down from each. Laid over the bark of the giant's own
//! model, so it stands wherever that model stands.

use engine::prelude::*;
use engine::rng::SplitMix64;
use engine::vegetation::great_tree::{self, TreePlan};
use std::f32::consts::TAU;

/// How many taps are driven in, and between which heights (m, at scale 1).
const TAPS: usize = 64;
const UP_M: [f32; 2] = [1.3, 11.];
/// They go round this much of the trunk: the side the thieves work on.
const ROUND: f32 = 0.62;
/// From how far out the bark is looked for (m).
const FROM_M: f32 = 14.;
/// One step of the amber on its way down (m).
const STEP_M: f32 = 0.22;
/// Where a run jumps out further than this in one step, it has met a root's
/// back or left the bark: it ends there (m).
const JUMP_M: f32 = 0.7;

/// One sort of amber on the bark: how long and how wide it runs (m), how far
/// it stands off the bark (m), and its colours from dark to light.
struct Runs {
    long_m: [f32; 2],
    wide_m: [f32; 2],
    off_m: f32,
    from: [f32; 3],
    to: [f32; 3],
}
const OLD: Runs = Runs { long_m: [1.2, 6.], wide_m: [0.1, 0.26], off_m: 0.035, from: [74., 30., 8.], to: [142., 66., 16.] };
const FRESH: Runs = Runs { long_m: [0.8, 5.], wide_m: [0.045, 0.1], off_m: 0.075, from: [214., 118., 20.], to: [250., 160., 44.] };

/// Taps and amber for the giant grown from `plan`.
pub(super) fn dressing(plan: &TreePlan, seed: u64) -> EngineResult<Mesh> {
    let bark = Bark::of(&great_tree::foot(plan, UP_M[1] + 3.)?.build());
    let mut rng = SplitMix64::new(0x5A9 ^ seed);
    let (mut wood, mut amber) = (Mesh::new(), Mesh::new());
    let first = rng.range(0., TAU);
    for i in 0..TAPS {
        // Crowded low down, where one reaches without a ladder.
        let up = UP_M[0] + (UP_M[1] - UP_M[0]) * rng.range(0., 1.).powf(1.6);
        let round = first + TAU * ROUND * (i as f32 + rng.range(0., 1.)) / TAPS as f32;
        let Some((at, out)) = bark.at(round, up) else { continue };
        tap(&mut wood, at, out, &mut rng)?;
        // An old, dark crust, and what runs over it today.
        run(&mut amber, &bark, (round, up - 0.05), &OLD, &mut rng)?;
        run(&mut amber, &bark, (round + rng.range(-0.008, 0.008), up - 0.05), &FRESH, &mut rng)?;
    }
    amber.set_surface_material(SurfaceMaterial { roughness: 0.12, emission: 0.22, ..SurfaceMaterial::default() });
    wood.append_translated(&amber, Vec3::ZERO)?;
    Ok(wood)
}

/// A peg as long as an arm, knocked in slantwise so that the sap runs out.
fn tap(m: &mut Mesh, at: Vec3, out: Vec3, rng: &mut SplitMix64) -> EngineResult<()> {
    let long = rng.range(0.5, 0.95);
    let axis = (out + Vec3::Y * rng.range(0.1, 0.5) + out.cross(Vec3::Y) * rng.range(-0.3, 0.3)).normalize();
    let tone = rng.range(0.8, 1.2);
    let c = |v: f32| (v * tone) as u8;
    let peg = Shape::cylinder(Vec3::ZERO, axis, rng.range(0.035, 0.055), long, 6, rgb(c(92.), c(64.), c(40.)))?;
    m.append_translated(&peg, at + axis * (long * 0.5 - 0.1))
}

/// Amber down the bark from a tap: a ridge that thins, wanders and stops.
fn run(m: &mut Mesh, bark: &Bark, (round, up): (f32, f32), sort: &Runs, rng: &mut SplitMix64) -> EngineResult<()> {
    let long = rng.range(sort.long_m[0], sort.long_m[1]).min(up - 0.2);
    let wide = rng.range(sort.wide_m[0], sort.wide_m[1]);
    let steps = (long / STEP_M) as usize;
    let mut turn = round;
    let mut before: Option<(Vec3, [PointId; 3])> = None;
    for i in 0..=steps {
        let along = i as f32 / steps.max(1) as f32;
        let Some((at, out)) = bark.at(turn, up - i as f32 * STEP_M) else { return Ok(()) };
        if before.is_some_and(|(b, _)| flat_gap(b, at) > JUMP_M) {
            return Ok(());
        }
        // It gathers in a drop at its end.
        let half = wide * (1. - 0.6 * along) * rng.range(0.75, 1.25) + if i == steps { 0.02 } else { 0. };
        let side = Vec3::Y.cross(out).normalize_or_zero() * half;
        let [r, g, b] = [0, 1, 2].map(|k| rng.range(sort.from[k], sort.to[k]) as u8);
        let shade = rgb(r, g, b);
        let mut dot = |p: Vec3| -> EngineResult<PointId> {
            let id = m.add_point(p)?;
            m.set_point_color(id, shade)?;
            Ok(id)
        };
        // (Its edges lie in the bark, so no gap shows beside it. The bark that is drawn is rougher than
        // the foot asked here: hence the way off it.)
        let here = [dot(at - side - out * 0.04)?, dot(at + out * (sort.off_m + half * 0.5))?, dot(at + side - out * 0.04)?];
        if let Some((_, over)) = before {
            for k in 0..2 {
                m.add_quad(over[k], here[k], here[k + 1], over[k + 1])?;
            }
        }
        before = Some((at, here));
        turn += rng.range(-0.012, 0.012);
    }
    Ok(())
}

fn flat_gap(a: Vec3, b: Vec3) -> f32 {
    solvane_base::flat::dist(a, b)
}

/// The surface of a giant's foot, asked from outside.
struct Bark {
    faces: Vec<[Vec3; 3]>,
    /// The trunk's middle at each metre up.
    middle: Vec<Vec3>,
}

impl Bark {
    fn of(built: &engine::mesh::BuiltMesh) -> Self {
        let p = &built.positions;
        let faces: Vec<_> = built.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| p[t[k] as usize])).collect();
        let top = UP_M[1] as usize + 2;
        // High up only the trunk is left; the roots below stand all round it.
        let middle = (0..=top).map(|y| {
            let near = p.iter().filter(|v| (v.y - y as f32).abs() < 1. && v.x.hypot(v.z) < 6.);
            let (sum, n) = near.fold((Vec3::ZERO, 0.), |(s, n), v| (s + *v, n + 1.));
            sum / f32::max(n, 1.)
        });
        Self { middle: middle.collect(), faces }
    }

    /// The outermost bark in the direction `round` at a height, and which way
    /// it looks.
    fn at(&self, round: f32, up: f32) -> Option<(Vec3, Vec3)> {
        let m = self.middle[(up.max(0.).round() as usize).min(self.middle.len() - 1)];
        let away = Vec3::new(round.sin(), 0., round.cos());
        let from = Vec3::new(m.x, up, m.z) + away * FROM_M;
        let mut best: Option<(f32, Vec3)> = None;
        for [a, b, c] in &self.faces {
            if (a.y > up && b.y > up && c.y > up) || (a.y < up && b.y < up && c.y < up) {
                continue;
            }
            if let Some(t) = hit(from, -away, [*a, *b, *c]).filter(|t| *t < FROM_M && best.is_none_or(|(d, _)| *t < d)) {
                best = Some((t, (*b - *a).cross(*c - *a)));
            }
        }
        let (t, n) = best?;
        let n = n.normalize_or(away);
        Some((from - away * t, if n.dot(away) < 0. { -n } else { n }))
    }
}

/// How far along `dir` a ray meets a triangle, from either side.
fn hit(from: Vec3, dir: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (e, f) = (b - a, c - a);
    let p = dir.cross(f);
    let det = e.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = from - a;
    let u = s.dot(p) / det;
    let q = s.cross(e);
    let v = dir.dot(q) / det;
    let t = f.dot(q) / det;
    (u >= 0. && v >= 0. && u + v <= 1. && t > 0.).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_post_is_met_on_its_near_side_and_amber_looks_outward() {
        let post = Shape::cylinder(Vec3::Y * 7., Vec3::Y, 2., 14., 24, rgb(90, 70, 50)).unwrap().build();
        let bark = Bark::of(&post);
        let (at, out) = bark.at(0.6, 5.).unwrap();
        assert!((at.x.hypot(at.z) - 2.).abs() < 0.05 && (at.y - 5.).abs() < 0.01, "{at}");
        assert!(out.dot(at.with_y(0.).normalize()) > 0.95);
        let mut m = Mesh::new();
        run(&mut m, &bark, (0.6, 8.), &FRESH, &mut SplitMix64::new(3)).unwrap();
        let built = m.build();
        assert!(built.indices.len() > 30);
        for t in built.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| built.positions[t[k] as usize]);
            assert!((b - a).cross(c - a).dot(a.with_y(0.)) > 0., "turned away");
        }
    }
}
