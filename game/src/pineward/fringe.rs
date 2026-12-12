//! An irregular shelter belt at the lip of the fields. The wild scatter
//! avoids cultivated ground. These sites belong to the village, like the
//! support trees. All still use the streamed pine models and their trunks.
use super::Grove;
use engine::prelude::*;
use engine::settlement::town::{dist_to_line, TownPlan};
use solvane_areas::noise;

#[derive(Debug, PartialEq)]
struct Pine {
    at: Vec3,
    width: f32,
    height: f32,
    key: u64,
}

// Mutate only via Fringe::plan. Plan once, so a field track can displace an
// entire tree to the neighbouring tile without duplicating it or leaving a hole.
#[derive(Default)]
pub(super) struct Fringe(Vec<Pine>);

impl Fringe {
    pub(super) fn plan(grove: &Grove, town: &TownPlan) -> Self {
        Self::sites(town.seed, |q| {
            let at = grove.at(q.x, q.z);
            let (x, z) = (at.x as f64, at.z as f64);
            // The track across the yellow field is a street of Oakhaven.
            // The common tile placement checks world roads and walls.
            !town
                .streets
                .iter()
                .any(|s| dist_to_line(&s.pts, x, z) < s.width * 0.5 + 1.6)
                && !town
                    .buildings
                    .iter()
                    .any(|b| (b.cx - x).hypot(b.cz - z) < b.hu.hypot(b.hv) + 6.0)
        })
    }

    fn sites(seed: u32, clear: impl Fn(Vec3) -> bool) -> Self {
        // Clumps, not a row. The conical pine (1) bears branches almost to
        // the ground. On the lower slope, taller umbrella pines (0, 2)
        // bring the canopy up to bridge level behind the track. Shorter
        // trees at the ends leave the far crag visible from the high walk.
        // (across, along, model, crown stretch, height stretch)
        let groups = [
            (10.4, -23.8, 1, 1.87, 1.55),
            (14.2, -28.3, 0, 1.41, 1.62),
            (9.5, -35.8, 1, 1.67, 1.93),
            (17.7, -37.4, 2, 1.44, 1.33),
            (18.2, -22.6, 1, 1.75, 1.22),
            (24.7, -24.4, 1, 1.91, 1.76),
            (29.3, -29.3, 2, 1.39, 1.33),
            (33.0, -17.5, 1, 1.84, 1.53),
            (39.0, -16.2, 0, 1.33, 1.08),
            (32.8, -9.6, 1, 1.85, 0.84),
            (37.1, -2.5, 1, 1.64, 1.42),
            (33.4, 2.1, 2, 1.18, 1.19),
            (32.4, 7.3, 1, 1.74, 0.95),
        ];
        let mut pines: Vec<Pine> = vec![];
        for side in [-1, 1] {
            for (i, (x, z, model, wide, high)) in groups.into_iter().enumerate() {
                let key = noise::hash3(u64::from(seed) ^ 0xceda, side, i as i64);
                let mut random = noise::Rng::new(key);
                let x = x + random.range([-0.8, 0.8]);
                let z = z + random.range([-0.9, 0.9]);
                let width = wide * random.range([0.94, 1.07]);
                let height = high * random.range([0.91, 1.11]);
                let radius = width * if model == 1 { 3.4 } else { 6. };
                let outward = if i < 7 {
                    -Vec3::Z
                } else {
                    Vec3::X * side as f32
                };
                let centre = Vec3::new(x * side as f32, 0., z);
                let Some(at) = [centre, centre + outward * 4.4, centre + outward * 8.6]
                    .into_iter()
                    .find(|p| {
                        p.x.abs() - radius > 2.7
                            && p.length() < 50.
                            && pines
                                .iter()
                                .all(|tree| tree.at.distance_squared(*p) > 12.25)
                            && clear(*p)
                    })
                else {
                    continue;
                };
                // Models::by_kind indexes three registered pine variants.
                pines.push(Pine {
                    at,
                    width,
                    height,
                    key: key / 4 * 3 + model,
                });
            }
        }
        Self(pines)
    }
}

impl Grove {
    pub(crate) fn field_edge(&self, mut tree: impl FnMut(Vec3, f32, f32, u64)) {
        for p in &self.fringe.0 {
            tree(p.at, p.width, p.height, p.key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pines_frame_the_upper_walk_and_leave_the_lane_open() {
        for seed in [1, 32, 8955, u32::MAX] {
            let sites = Fringe::sites(seed, |_| true);
            assert!((22..=26).contains(&sites.0.len()));
            for p in &sites.0 {
                let radius = p.width * if p.key % 3 == 1 { 3.4 } else { 6. };
                assert!(p.at.length() < 50. && p.at.x.abs() - radius > 2.7);
                assert!(p.at.z + radius < -14.6 || p.at.x.abs() - radius > 25.);
            }
            for side in [-1., 1.] {
                let near = |p: &&Pine| p.at.x * side > 0. && p.at.z < -20.;
                assert!(sites
                    .0
                    .iter()
                    .filter(near)
                    .any(|p| p.key % 3 == 1 && p.height > 1.5));
                assert!(sites
                    .0
                    .iter()
                    .filter(near)
                    .any(|p| p.key % 3 != 1 && p.at.z < -27.));
            }
        }
    }

    #[test]
    fn a_track_moves_trees_outward_without_rerolling_the_other_bank() {
        let sites = Fringe::sites(233, |_| true);
        let edge = Fringe::sites(233, |p| p.x < 0. || p.z < -25.);
        assert!(edge.0.iter().all(|p| p.at.x < 0. || p.at.z < -25.));
        assert_eq!(
            edge.0.iter().filter(|p| p.at.x < 0.).collect::<Vec<_>>(),
            sites.0.iter().filter(|p| p.at.x < 0.).collect::<Vec<_>>()
        );
        assert!(edge
            .0
            .iter()
            .any(|p| sites.0.iter().any(|q| q.key == p.key && p.at != q.at)));
        assert!(Fringe::sites(233, |_| false).0.is_empty());
    }
}
