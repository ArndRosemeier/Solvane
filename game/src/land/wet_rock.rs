//! Rock in spray or at a spring. The material works on any stone. Exposed
//! lips can also carry moss in relief, bracken and hanging ivy.
use super::{Footing, ModelSets};
use engine::{
    glam::{EulerRot, Mat3},
    prelude::*,
};
use solvane_areas::noise::{hash3, Rng};

pub(crate) const GROWTH: Growth = Growth {
    moss: 0.58,
    lichen: 0.24,
    stains: 0.63,
};

pub(super) const TURF: &str = "ledge_moss";
pub(super) const IVY: &str = "ledge_ivy";
const LENGTH: f32 = 3.0;

/// One short run built along local X, facing +Z. Share the meshes and
/// leaf atlas between all banks. Neither ground cover nor ivy blocks feet.
pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    let edge = [-Vec3::X * (0.5 * LENGTH), Vec3::X * (0.5 * LENGTH)];
    let mut turf = Vec::new();
    let mut vines = Vec::new();
    for seed in [713, 319, 958] {
        let mut ledge = LedgeGrowth::new(
            Ledge {
                cover: 0.82,
                moss_size: 1.24,
                moss_per_m: 3.8,
                moss: rgb(106, 133, 57),
                drape: 0.44,
                tuft_height: 0.90,
                tufts_per_m: 2.,
                ..Ledge::default()
            },
            seed,
        );
        ledge.edge(&edge, Vec3::Z, 0.25);
        turf.push((ledge.build()?.lod_levels_at(32., 165.), Footing::None));
        let mut ivy = IvyGrowth::new(
            Ivy {
                hang: 4.8,
                sprig: 0.63,
                density: 8.,
                strands_per_m: 4.2,
                color: rgb(141, 174, 84),
                ..Ivy::default()
            },
            seed,
        );
        ivy.hang(&edge, Vec3::Z);
        vines.push((ivy.build()?.lod_levels_at(38., 160.), Footing::None));
    }
    out.push((TURF.into(), true, turf));
    out.push((IVY.into(), true, vines));
    Ok(())
}

/// The edge follows the seam exactly. Face the river, and let the ivy
/// lean out where the cliff slopes into the water below the seam.
pub(super) fn colonise(
    [a, b]: [Vec3; 2],
    foot: Vec3,
    water: f32,
    mut plant: impl FnMut(&'static str, u64, Place),
) {
    let run = a.distance(b);
    if run < 1. || a.y.max(b.y) <= water + 0.2 {
        return;
    }
    let along = (b - a) / run;
    let Some(out) = along.cross(a - foot).try_normalize() else {
        return;
    };
    let up = out.cross(along);
    if up.y < 0.62 {
        return;
    }
    let (yaw, pitch, roll) =
        Quat::from_mat3(&Mat3::from_cols(along, up, out)).to_euler(EulerRot::YXZ);
    let mut rng = Rng::new(hash3(
        a.y.to_bits() as u64,
        (a.x * 10.) as i64,
        (a.z * 10.) as i64,
    ));
    let n = (run / LENGTH).round().clamp(1., 5.) as u32;
    let span = run / n as f32;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let root = a.lerp(b, t);
        let dry = root.y - water;
        if dry < 0.25 || !rng.chance(if dry < 8. { 0.94 } else { 0.73 }) {
            continue;
        }
        let place = Place {
            position: root,
            yaw_degrees: yaw.to_degrees(),
            pitch_degrees: pitch.to_degrees(),
            roll_degrees: roll.to_degrees(),
            ..Place::default()
        };
        let width = span / LENGTH;
        let size = rng.range([0.85, 1.55]);
        plant(
            TURF,
            rng.next_u64(),
            place.with_stretch(Vec3::new(width, size, size)),
        );
        let room = a
            .lerp(b, i as f32 / n as f32)
            .y
            .min(a.lerp(b, (i + 1) as f32 / n as f32).y)
            - water;
        if room > 1.8 && rng.chance(0.67) {
            let drop = rng.range([0.64, 1.85]).min((room - 0.3) / 5.2);
            plant(
                IVY,
                rng.next_u64(),
                place.with_stretch(Vec3::new(width, drop, 1.)),
            );
        }
        let count = rng.count([2, 5]);
        for j in 0..count {
            let p = root + along * span * rng.range([-0.43, 0.43]);
            if p.y < water + 0.18 {
                continue;
            }
            let (kind, scale) = if j == 0 && rng.chance(0.35) {
                ("sprig_shrub", rng.range([0.48, 0.86]))
            } else {
                ("fern", rng.range([1.2, 2.58]))
            };
            let at = Place {
                position: p - out * 0.06,
                yaw_degrees: rng.range([0., 360.]),
                scale,
                stretch: if kind == "sprig_shrub" {
                    Vec3::new(1.38, 0.53, 0.84)
                } else {
                    Vec3::ONE
                },
                ..Place::default()
            };
            plant(kind, rng.next_u64(), at);
        }
    }
}

#[test]
fn planted_runs_follow_the_sloping_lip_and_stop_at_water() {
    let a = Vec3::new(1., 9., 3.);
    let b = Vec3::new(15., 13., 7.);
    let foot = Vec3::new(7., 0., 5.);
    for edge in [[a, b], [b, a]] {
        let grow = |water| {
            let mut plants = vec![];
            colonise(edge, foot, water, |kind, key, at| {
                plants.push((kind, key, at.to_matrix()));
            });
            plants
        };
        let plants = grow(7.);
        assert_eq!(plants, grow(7.));
        assert!(grow(14.).is_empty());
        assert!(plants.iter().any(|(kind, _, _)| *kind == TURF));
        let axis = (edge[1] - edge[0]).normalize();
        for (kind, _, m) in plants {
            let root = m.transform_point3(Vec3::ZERO);
            assert!(root.y > 7.);
            assert!(axis.cross(root - a).length() < 0.07);
            if kind == IVY || kind == TURF {
                for end in [-0.5, 0.5] {
                    let p = m.transform_point3(Vec3::X * (end * LENGTH));
                    assert!(axis.cross(p - a).length() < 1e-4);
                    assert!((p - a).dot(p - b) < 0.001);
                }
            }
        }
    }
}
