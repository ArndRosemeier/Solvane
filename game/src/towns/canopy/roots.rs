//! The court's tree grows out of the river, with buttresses set into
//! both banks. Work in city metres until the town is installed.
use super::*;
use great_tree::{Joint, Limb, LimbKind};
use std::f32::consts::{PI, TAU};

pub(super) fn grow(
    land: &Continent,
    origin: Vec3,
    solids: &mut Vec<Solid>,
) -> EngineResult<PreparedMesh> {
    let bed = |p: Vec3| land.height(origin.x + p.x, origin.z + p.z) - origin.y;
    let top = city::HEART;
    let foot = top.with_y(bed(top) - 5.);
    let height = top.y - foot.y;
    let mut limbs = Vec::new();
    // Interlock the flutes all the way up to the ribs of the hall.
    // Sink each tip separately, including those on the sloping river floor.
    for i in 0..12 {
        let phase = i as f32 * TAU / 12.;
        let axis = |a: f32| Vec3::new(a.sin(), 0., a.cos());
        let end = foot + axis(phase - 1.2) * (8. + 2. * (3. * phase).sin());
        let end = end.with_y(bed(end) - 5.);
        let joints: Vec<_> = (0..=32)
            .map(|k| {
                let t = k as f32 / 32.;
                let spread = 3.2 + 5.3 * (1. - t).powi(5);
                let dir = axis(phase - t * 1.2);
                let center = top - Vec3::Y * (height * t) + dir * spread;
                Joint {
                    center: center.lerp(end, t.powi(5)),
                    radius: 0.78 + 1.52 * (t * PI).sin().max(0.).sqrt() + 1.25 * t,
                }
            })
            .collect();
        for j in &joints[26..] {
            solids.push(Solid::post(
                j.center - Vec3::Y * j.radius,
                j.radius,
                j.radius * 2.,
            ));
        }
        limbs.push(Limb {
            kind: LimbKind::Bough,
            parent: None,
            joints,
        });
    }
    solids.push(Solid::post(foot, 5.4, height - 1.));
    for side in [-1., 1.] {
        for n in -2i32..=2 {
            let arm = n as f32;
            let phi = 1.7 * arm + side;
            let p = top + Vec3::new(side * (52. + 5. * phi.sin()), 0., arm * 11. + side * 4.);
            let end = p.with_y(bed(p) - 6.);
            // Start inside the nearest actual flute, including on the bends.
            let turn = if side > 0. { 3 - n } else { 9 + n };
            let start = limbs[turn as usize].joints[4 + n.unsigned_abs() as usize].center;
            let joints = buttress(start, end, phi);
            for j in &joints {
                if j.center.y - bed(j.center) < 3. + j.radius {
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
    }
    Ok(great_tree::limb_mesh(&limbs)?.prepare())
}

fn buttress(start: Vec3, end: Vec3, phase: f32) -> Vec<Joint> {
    let a = start - Vec3::Y * (20. + 3. * phase.cos());
    let b = end + Vec3::Y * (16. + 4. * phase.sin());
    (0..=28)
        .map(|k| {
            let t = k as f32 / 28.;
            let mid = a.lerp(b, t);
            let arch = start
                .lerp(a, t)
                .lerp(mid, t)
                .lerp(mid.lerp(b.lerp(end, t), t), t);
            let sway = Vec3::Z * (2.4 * (phase + TAU * t).sin()) + Vec3::Y * (2. * phase.cos());
            Joint {
                center: arch + sway * (PI * t).sin(),
                radius: 1.3 + 0.72 * (PI * t).sin() + 1.45 * t.powi(5),
            }
        })
        .collect()
}
