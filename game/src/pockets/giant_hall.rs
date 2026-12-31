//! A giant of the golden wood that fell long ago and rotted hollow: a hall one
//! walks through from its roots to its broken end (`lod:giant_hall` of a
//! `composed` pocket). Its wall is grown out of the same fluted wood as the
//! giants that stand: ribs side by side round the hollow, which spread as roots
//! at one end, stand out as splinters at the other, and have rotted through
//! here and there in the roof. It lies along +Z, a third of it in the ground.

use super::PreparedLod;
use engine::prelude::*;
use engine::rng::SplitMix64;
use engine::vegetation::great_tree::{self, Joint, Limb, LimbKind};
use std::f32::consts::{PI, TAU};

/// Half its length without roots and splinters, and how wide its hollow is at
/// the roots and at the broken end (m, to the middle of the ribs).
pub(super) const HALF_M: f32 = 16.;
const WIDE_M: [f32; 2] = [4.9, 4.2];
/// Its middle lies so high over the ground (m).
const MIDDLE_M: f32 = 2.7;
/// Ribs round it: near, and from afar.
const RIBS: [usize; 2] = [30, 18];
/// From how far each is seen (m).
const SEEN_M: [f32; 2] = [130., 700.];
/// Where the roof has rotted through: turns from the ridge, z, and half the
/// hole across and along (m). Light falls in there.
const HOLES: [[f32; 4]; 4] = [[-0.07, -8., 0.7, 1.7], [0.05, -1.5, 0.9, 2.3], [-0.03, 6., 0.6, 1.5], [0.13, 11., 0.8, 1.4]];

pub(super) fn lods() -> EngineResult<Vec<PreparedLod>> {
    let levels = RIBS.iter().zip(SEEN_M).map(|(n, seen)| {
        let mut mesh = great_tree::limb_mesh(&ribs(*n))?;
        mesh.set_growth(Growth { moss: 0.95, lichen: 0.35, stains: 0.5 })?;
        Ok((mesh.prepare(), seen))
    });
    Ok(vec![PreparedLod { levels: levels.collect::<EngineResult<_>>()?, length_x: 2. * WIDE_M[0], trunk_radius: WIDE_M[0] }])
}

/// What has grown on its back since: cushions of moss and tufts of grass along
/// the ridge and down both shoulders (`lod:giant_hall_moss`, at the same place).
pub(super) fn moss() -> EngineResult<Vec<PreparedLod>> {
    let look = Ledge { cover: 0.8, moss_per_m: 7., moss_size: 0.6, drape: 0.25, tufts_per_m: 2.5, tuft_height: 0.45, ..Ledge::default() };
    let mut growth = LedgeGrowth::new(look, 0xFA11);
    let wood = great_tree::limb_mesh(&ribs(RIBS[0]))?;
    let thick = thick(RIBS[0]) + 0.6;
    for turn in [-0.13, -0.09, -0.05, -0.015, 0.015, 0.05, 0.09, 0.13_f32] {
        let line: Vec<Vec3> = (0..=20).map(|i| {
            let at = wall(turn, (i as f32 / 10. - 1.) * (HALF_M - 1.));
            at + (at - Vec3::new(0., MIDDLE_M, at.z)).normalize() * thick
        }).collect();
        growth.edge(&line, Vec3::X * turn.signum(), 0.6);
    }
    let levels = growth.settle_on(&wood).build()?.lod_levels();
    let levels = levels.into_iter().map(|l| (l.mesh.prepare(), l.max_distance)).collect();
    Ok(vec![PreparedLod { levels, length_x: 2. * WIDE_M[0], trunk_radius: 0. }])
}

/// How thick a rib is at least (m), so that `n` of them run into each other:
/// from outside one round trunk with flutes in it, not a bundle of poles.
fn thick(n: usize) -> f32 {
    0.55 * TAU * WIDE_M[0] / n as f32 + 0.5
}

/// The middle of the hollow's wall at `z`, `turn` round from the ridge.
fn wall(turn: f32, z: f32) -> Vec3 {
    let along = ((z + HALF_M) / (2. * HALF_M)).clamp(0., 1.);
    let wide = WIDE_M[0] + (WIDE_M[1] - WIDE_M[0]) * along;
    // The trunk was never quite straight, and its fibres wind round it.
    let (sin, cos) = (turn * TAU + along * 0.35).sin_cos();
    Vec3::new(sin * wide + (along * PI).sin() * 0.7, MIDDLE_M + cos * wide, z)
}

fn ribs(n: usize) -> Vec<Limb> {
    let mut out = Vec::new();
    for i in 0..n {
        let turn = i as f32 / n as f32;
        let mut rng = SplitMix64::new(0xFA11 + i as u64);
        let up = wall(turn, 0.).y;
        if up < -0.4 {
            continue;
        }
        let thick = thick(n) + rng.range(0., 0.25);
        let deep = rng.range(-0.22, 0.16);
        let start = -HALF_M;
        // It broke off unevenly, and here and there a long splinter stands out.
        let splinter = rng.range(0., 1.) < 0.25;
        let end = HALF_M + if splinter { rng.range(1.2, 3.) } else { rng.range(-1.6, 0.4) };
        let side = if turn > 0.5 { turn - 1. } else { turn };
        let gap = HOLES.iter().find_map(|[at, z, across, along]| {
            // The ribs beside a hole must not close it.
            let off = ((side - at).abs() * TAU * WIDE_M[1] - thick * 0.75).max(0.) / across;
            (off < 1.).then(|| along * (1. - off * off).sqrt() + 0.4).map(|half| [z - half, z + half])
        });
        let mut pieces = match gap {
            Some([a, b]) => vec![[start, a], [b, end]],
            None => vec![[start, end]],
        };
        pieces.retain(|[a, b]| b - a > 1.5);
        for (k, [a, b]) in pieces.iter().enumerate() {
            let mut joints = if k == 0 { root(turn, *a, thick, &mut rng) } else { vec![] };
            let steps = ((b - a) / 1.6).ceil().max(2.) as usize;
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                // Where it broke or rotted it runs out in a splinter.
                let runs_out = if splinter { 3.4 } else { 1.1 };
                let blunt = if splinter { 0.08 } else { 0.42 };
                let tip = (blunt + (1. - t) * (b - a) / runs_out).min(1.);
                let begin = if k == 0 { 1. } else { (t * (b - a) / 1.8 + 0.12).min(1.) };
                let wobble = Vec3::new(rng.range(-0.07, 0.07), rng.range(-0.07, 0.07), 0.);
                let at = wall(turn, a + (b - a) * t);
                let outward = (at - Vec3::new(0., MIDDLE_M, at.z)).normalize();
                joints.push(Joint { center: at + outward * deep + wobble, radius: thick * tip * begin * rng.range(0.94, 1.06) });
            }
            out.push(Limb { kind: LimbKind::Root, parent: None, joints });
        }
    }
    out
}

/// The root a rib was before the tree fell: from its tip out in the air, or
/// deep in the ground, in to the trunk.
fn root(turn: f32, z: f32, thick: f32, rng: &mut SplitMix64) -> Vec<Joint> {
    let foot = wall(turn, z);
    let out = (foot - Vec3::new(0., MIDDLE_M, z)).normalize();
    let long = rng.range(2.2, 5.2);
    let side = out.cross(Vec3::Z) * rng.range(-0.9, 0.9);
    [1., 0.72, 0.45, 0.2].iter().map(|t: &f32| Joint {
        center: foot + (out + side * *t) * (long * t.powf(1.3)) - Vec3::Z * (1.9 * t.sqrt() + rng.range(-0.2, 0.2)),
        radius: thick * (1.15 - t).max(0.13) + 0.05,
    }).collect()
}

/// What of it stops a walker: its ribs, and nothing in the way through.
pub(super) fn body(lod: &PreparedLod) -> crate::land::Footing {
    let Some((mesh, _)) = lod.levels.first() else { return crate::land::Footing::None };
    let way = [Vec3::new(0.5, 1.5, -HALF_M - 5.), Vec3::new(0.5, 1.5, HALF_M + 4.)];
    crate::land::with_way(crate::land::made_body(mesh.built(), 0.6), way, 1.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_walks_through_a_fallen_giant_and_light_falls_in() {
        for n in RIBS {
            let all = ribs(n);
            // Nothing of it hangs into the hall below a head's height, or bars its ends.
            let joints = || all.iter().flat_map(|l| &l.joints);
            // (The far shape is never seen from inside.)
            for j in joints().filter(|j| n == RIBS[0] && j.center.z.abs() < HALF_M) {
                let from_middle = Vec2::new(j.center.x, j.center.y - 1.5).length() - j.radius;
                assert!(from_middle > 1.7, "{j:?}");
            }
            // Some of the roof is gone, and none of the walls.
            assert!(all.iter().any(|l| l.joints[0].center.z > -HALF_M));
            assert!(joints().any(|j| j.center.y > 6.) && joints().any(|j| j.center.y < 0.5));
        }
    }
}
