//! Shelter the platforms from the two sloping fields. The streamed woodland
//! excludes crops. These two loose rows form the edge of the grove itself,
//! leaving the road and a gap in the skyline beyond the high crossing.
use super::{bower::rib, canopy::ray, Grove};
use engine::prelude::*;
use engine::settlement::{
    geom2::point_in_poly,
    town::{dist_to_line, dist_to_poly, TownPlan},
};
use solvane_areas::{continent::Continent, noise};
use std::f32::consts::TAU;

#[derive(Debug, PartialEq)]
struct Fir {
    at: Vec3,
    height: f32,
    spread: f32,
    phase: f32,
}

// Mutate only via Fringe::plan. Both silhouettes and solid trunks are
// prepared from these sites with the town, independent of tile order.
#[derive(Default)]
pub(super) struct Fringe(Vec<Fir>);

impl Fringe {
    pub(super) fn plan(grove: &Grove, town: &TownPlan, land: &Continent) -> Self {
        Self::sites(town.seed, |q| {
            let at = grove.at(q.x, q.z);
            let (x, z) = (at.x as f64, at.z as f64);
            // The track across the yellow field is a street of Oakhaven.
            // Check both kinds of road, even outside the palisade.
            !town
                .streets
                .iter()
                .any(|s| dist_to_line(&s.pts, x, z) < s.width * 0.5 + 1.6)
                && !land
                    .road_at(at.x, at.z)
                    .is_some_and(|r| r.distance < r.width_m * 0.5 + 1.6)
                && !town.wall.as_ref().is_some_and(|w| {
                    point_in_poly(&w.ring, x, z) || dist_to_poly(&w.ring, x, z) < 4.0
                })
                && !town
                    .buildings
                    .iter()
                    .any(|b| (b.cx - x).hypot(b.cz - z) < b.hu.hypot(b.hv) + 4.0)
        })
    }

    fn sites(seed: u32, clear: impl Fn(Vec3) -> bool) -> Self {
        let mut firs = vec![];
        // Look up either stair to see the outer row between lower young trees.
        // Bend the line away at the ends, keeping land visible down the valley.
        for side in [-1, 1] {
            for band in 0..2 {
                for i in 0..8 {
                    let mut random =
                        noise::Rng::new(noise::hash3(u64::from(seed) ^ 0xceda, side, i + 8 * band));
                    let row = band as f32;
                    let jitter = |v: f32| (v - 0.5) * 2.1;
                    let (x, z) = if i < 4 {
                        (9.5 + 5.25 * i as f32 + row * 2.7, -21.2 - row * 6.4)
                    } else {
                        (31.5 + row * 6.4, -15.8 + (i - 4) as f32 * 6.55 + row * 3.1)
                    };
                    let at = Vec3::new(
                        (x + jitter(random.f32())) * side as f32,
                        0.,
                        z + jitter(random.f32()),
                    );
                    if !clear(at) {
                        continue;
                    }
                    // Gaps in the overstorey don't line up with gaps below.
                    let tall = (i + band) % 3 == 1 || band == 1 && i % 3 == 2;
                    let height = if tall {
                        17.8 + random.f32() * 8.9
                    } else {
                        7.4 + random.f32() * 7.8
                    };
                    firs.push(Fir {
                        at,
                        height,
                        spread: (1.62 + height * 0.084) * (0.91 + 0.18 * random.f32()),
                        phase: random.f32() * TAU,
                    });
                }
            }
        }
        Self(firs)
    }

    pub(super) fn grow(
        &self,
        bark: &mut Mesh,
        needles: &mut Mesh,
        boxes: &mut Vec<(Place, Vec3)>,
        ground: &impl Fn(Vec3) -> f32,
    ) -> EngineResult<()> {
        for fir in &self.0 {
            let foot = fir.at + Vec3::Y * (ground(fir.at) - 0.36);
            let radius = 0.105 + fir.height * 0.013;
            let peak = foot + Vec3::Y * fir.height;
            let lean = ray(fir.phase) * fir.spread * 0.19;
            let shoulder = foot + Vec3::Y * (0.42 * fir.height);
            let leader = peak + lean;
            rib(
                bark,
                Mat4::IDENTITY,
                &[foot, foot + Vec3::Y * 1.3, shoulder, leader],
                radius * 1.31,
                0.045,
                rgb(103, 59, 39),
            )?;
            let mid = (foot + shoulder) * 0.5;
            boxes.push((
                Place::new(foot.x, mid.y, foot.z),
                Vec3::new(radius, mid.y - foot.y, radius),
            ));

            // A golden-angle spiral keeps the branches from aligning in rows.
            // Shade the inside blue-green and lift the sunlit tips to citron.
            let count = if fir.height > 17. { 44 } else { 32 };
            let skirt = if fir.height > 17. {
                0.25
            } else {
                2.35 / fir.height
            };
            for j in 0..count {
                let t = j as f32 / count as f32;
                let h = skirt + (1. - skirt) * t;
                let at = if h <= 0.42 {
                    foot.lerp(peak, h)
                } else {
                    shoulder.lerp(leader, (h - 0.42) / 0.58)
                };
                let angle = fir.phase + j as f32 * 2.4;
                let twist = (angle * 3.16).sin();
                let length = fir.spread * (0.91 + 0.11 * twist) * (1. - t * t * 0.93);
                let tint = rgb(30, 75, 64).lerp(rgb(120, 147, 72), 0.18 + 0.18 * twist + 0.26 * t);
                fan(needles, at, ray(angle), length, twist, tint)?;
            }
        }
        Ok(())
    }
}

// One folded, serrated branch, visible from both the road and the walkway.
// A shared spine and vertex colours let each fork taper without alpha cards.
fn fan(m: &mut Mesh, at: Vec3, dir: Vec3, len: f32, twist: f32, tint: Color) -> EngineResult<()> {
    let side = dir.cross(Vec3::Y);
    let rim: [(f32, f32); 11] = [
        (0.18, -0.36),
        (0.5, -0.54),
        (0.45, -0.27),
        (0.84, -0.33),
        (0.71, -0.10),
        (1., 0.),
        (0.68, 0.14),
        (0.79, 0.31),
        (0.41, 0.25),
        (0.47, 0.51),
        (0.19, 0.32),
    ];
    for sign in [1., -1.] {
        let dark = rgb(17, 48, 42);
        let root = m.add_point(at)?;
        m.set_point_normal(root, Vec3::Y * sign)?;
        m.set_point_color(root, dark.lerp(tint, 0.28))?;
        let mut last = None;
        for (u, v) in rim {
            let drop = u * (0.45 + 0.15 * twist) + v.abs() * 0.43 + twist * v * 0.24;
            let id = m.add_point(at + (dir * u + side * v - Vec3::Y * drop) * len)?;
            let n = Vec3::Y + dir * (0.46 + 0.17 * twist) + side * v;
            m.set_point_normal(id, n * sign)?;
            let sun = if sign > 0. { rgb(165, 176, 77) } else { dark };
            m.set_point_color(id, tint.lerp(sun, if sign > 0. { 0.18 * u } else { 0.27 }))?;
            if let Some(prev) = last {
                if sign > 0. {
                    m.add_triangle(root, id, prev)?;
                } else {
                    m.add_triangle(root, prev, id)?;
                }
            }
            last = Some(id);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn firs_stay_outside_the_crossings_and_survive_a_gap_in_the_row() {
        for seed in [1, 32, 8955] {
            let sites = Fringe::sites(seed, |_| true);
            assert_eq!(sites.0.len(), 32);
            for f in &sites.0 {
                assert!(f.at.length() < 42.);
                let spread = f.spread * 1.25;
                assert!(f.at.x.abs() - spread > 3.);
                assert!(f.at.z < -19. || f.at.x.abs() > 28.);
                for p in super::super::PERCHES {
                    let free = (f.at.x - p.x).abs().max((f.at.z - p.z).abs()) - spread;
                    assert!(free > super::super::walks::RADIUS);
                }
            }
            // Filtering a track on one side must not re-roll the other bank.
            let west = Fringe::sites(seed, |p| p.x < 0.);
            assert_eq!(west.0, sites.0[..16]);
        }
    }

    #[test]
    fn each_field_edge_fir_gets_one_grounded_trunk_on_a_small_mesh_budget() {
        let sites = Fringe::sites(233, |_| true);
        let mut wood = Mesh::new();
        let mut needles = Mesh::new();
        let mut solids = vec![];
        let slope = |p: Vec3| p.x * 0.2 + 0.07 * p.z;
        sites
            .grow(&mut wood, &mut needles, &mut solids, &slope)
            .unwrap();
        assert_eq!(solids.len(), sites.0.len());
        for (f, (p, h)) in sites.0.iter().zip(solids) {
            assert_eq!((p.position.x, p.position.z), (f.at.x, f.at.z));
            assert!(p.position.y - h.y < slope(f.at) && p.position.y + h.y > slope(f.at) + 2.);
        }
        assert!(needles.face_count() <= 26_000 && wood.face_count() <= 1024);
    }
}
