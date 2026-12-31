//! Draw once from the same deterministic stream for navigation and
//! rendering. Even tilt consumes randomness before the next barricade.
use super::{PlannedPocket, Rng, SIGNPOST_DRESS, TAU};
use solvane_areas::pockets::Dress;
pub(super) struct Pose<'a> {
    pub rule: &'a Dress,
    pub index: usize,
    pub pt: [f32; 2],
    pub yaw: f32,
    pub scale: f32,
    pub tilt: Option<[f32; 2]>,
}

pub(super) fn placements(p: &PlannedPocket) -> impl Iterator<Item = Pose<'_>> {
    let mut rng = Rng::new(p.spec.seed ^ 0xD8E5_5000);
    p.spec
        .dress
        .iter()
        .filter(|d| d.what != SIGNPOST_DRESS)
        .flat_map(|d| (0..d.count).map(move |i| (d, i)))
        .map(move |(d, i)| {
            let (lx, lz, dir) = match d.ring {
                Some([r0, r1]) => {
                    let a = match d.arc_deg {
                        Some([a0, a1]) => {
                            let t = if d.count > 1 {
                                (i as f32 + rng.range([0.2, 0.8])) / d.count as f32
                            } else {
                                0.5
                            };
                            (a0 + (a1 - a0) * t).to_radians()
                        }
                        None => (i as f32 + rng.range([0.15, 0.85])) * TAU / d.count as f32,
                    };
                    let rad = rng.range([r0, r1]);
                    // Local forward is +z: angle 0 points forward.
                    (d.at[0] + a.sin() * rad, d.at[1] + a.cos() * rad, Some(a))
                }
                None => (d.at[0], d.at[1], None),
            };
            let pt = p.world_xz(lx, lz);
            let s = rng.range(d.scale);
            let face = match (d.face.as_deref(), dir) {
                (Some("in"), Some(a)) => a.to_degrees() + 180.0,
                (Some("out"), Some(a)) => a.to_degrees(),
                _ => 0.0,
            };
            let yaw = match d.yaw_deg {
                Some(y) => p.spec.yaw_deg + face + y,
                None if d.face.is_some() => p.spec.yaw_deg + face + rng.range([-20.0, 20.0]),
                None => rng.range([0.0, 360.0]),
            };
            let tilt = (d.tilt_deg > 0.)
                .then(|| std::array::from_fn(|_| rng.range([-d.tilt_deg, d.tilt_deg])))
                .or(d.lean_deg);
            Pose {
                rule: d,
                index: i as usize,
                pt,
                yaw,
                scale: s,
                tilt,
            }
        })
}

/// Whether the land at `pt` is a wall. A loose stone falls off it: strewn over
/// a cliff they were black dots on its face.
pub(super) fn on_a_wall(height: &dyn Fn(f32, f32) -> f32, pt: [f32; 2]) -> bool {
    let [x, z] = pt;
    let dx = height(x + 0.5, z) - height(x - 0.5, z);
    let dz = height(x, z + 0.5) - height(x, z - 0.5);
    dx.hypot(dz) > 1.1
}

#[test]
fn a_loose_stone_lies_on_a_slope_but_not_on_a_wall() {
    assert!(!on_a_wall(&|x, z| 0.5 * x - 0.5 * z, [3.0, 4.0]));
    assert!(on_a_wall(&|x, _| 2.0 * x, [3.0, 4.0]));
}

#[test]
fn quarantine_palisades_block_the_wings_but_leave_the_road_open() {
    use super::{block, PocketPlan, WalkMap};
    let file: solvane_areas::pockets::PocketsFile =
        serde_json::from_str(include_str!("../../../data/world/veridia/pockets.json")).unwrap();
    let spec = file
        .pockets
        .into_iter()
        .find(|p| p.id == "iron_quarantine_wall")
        .unwrap();
    let mut walk = WalkMap::land(&[], spec.at, 42., |_, _| 0.);
    let plan = PocketPlan {
        pockets: vec![PlannedPocket {
            spec,
            center_y: 0.,
            bbox: [0.; 4],
            rock: String::new(),
        }],
        ..PocketPlan::default()
    };
    block(&mut walk, &plan);
    let p = &plan.pockets[0];
    for x in [-12.3, -6.9, 5.1, 13.2] {
        let [a, b] = p.world_xz(x, 3.);
        assert!(walk.blocked(a, b));
    }
    for i in -12..=12 {
        let z = i as f32;
        for offset in [-1.6, 0., 1.6] {
            let [a, b] = p.world_xz(-0.31 * z.abs() + offset, z);
            assert!(!walk.blocked(a, b), "blocked lane {z} {offset}");
        }
    }
}
