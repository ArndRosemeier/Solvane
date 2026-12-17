//! The heart tree stands on dry ground on the inside of the bend.
//! Its flutes widen into buttresses, turning into the surveyed hillside.
use super::*;
use great_tree::{Joint, Limb, LimbKind};
use std::f32::consts::TAU;

pub(super) fn grow(
    land: &Continent,
    origin: Vec3,
    solids: &mut Vec<Solid>,
) -> EngineResult<PreparedMesh> {
    let bed = |p: Vec3| land.height(origin.x + p.x, origin.z + p.z) - origin.y;
    let top = city::HEART;
    let foot = top.with_y(bed(top) - 5.);
    solids.push(Solid::post(foot, 5.3, top.y - foot.y));
    let mut limbs = Vec::new();
    for i in 0..12 {
        let phase = i as f32 * TAU / 12.;
        let axis = |a: f32| Vec3::new(a.sin(), 0., a.cos());
        let tip = foot + axis(phase - 0.63) * (18. + 5. * (5. * phase).sin());
        let end = tip.with_y(bed(tip) - 5.);
        let joints: Vec<_> = (0..=32)
            .map(|k| {
                let t = k as f32 / 32.;
                let spread = 3.2 + 5.3 * (1. - t).powi(5);
                let flute = axis(phase - t * 0.63) * spread;
                let limb = top.lerp(foot, t) + flute;
                let flare = t.powi(5);
                Joint {
                    center: limb.lerp(end, flare) + Vec3::Y * 4. * t.powi(4) * (1. - t),
                    radius: 0.78 + 2.7 * (1. - (1. - t).powi(4)) - 2.25 * flare,
                }
            })
            .collect();
        for j in &joints[20..] {
            if j.center.y - bed(j.center) < j.radius + 3. {
                solids.push(Solid::post(
                    j.center - Vec3::Y * j.radius,
                    j.radius,
                    j.radius * 2.,
                ));
            }
        }
        limbs.push(Limb {
            kind: LimbKind::Bough,
            parent: None,
            joints,
        });
    }
    Ok(great_tree::limb_mesh(&limbs)?.prepare())
}
