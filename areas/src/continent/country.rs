//! Between a region's kilometre-scale relief and its rocks and trees.
//! Survey on the unmodified ground, then bake into the existing base.
//! No list of features to traverse in a height, LOD or collision query.
mod profile;
use super::{densify, Buckets, Continent, Grid};
use crate::{
    noise::{hash3, smoothstep, Rng},
    world::{dist, P2},
};
use profile::Form;

struct Site {
    centre: P2,
    seed: u64,
    form: Form,
    axis: P2,
    radius: f32,
    breadth: f32,
    lift: f32,
    bend: f32,
    count: f32,
}

fn visit(g: Grid, [x, z]: P2, r: f32, mut f: impl FnMut(usize, P2)) {
    let a = g.nearest(x - r, z - r);
    let b = g.nearest(x + r, z + r);
    for j in a / g.nx..=b / g.nx {
        let dz = g.z0 + j as f32 * g.cell - z;
        for i in a % g.nx..=b % g.nx {
            let dx = g.x0 + i as f32 * g.cell - x;
            if dx * dx + dz * dz < r * r {
                f(j * g.nx + i, [dx, dz]);
            }
        }
    }
}

/// A temporary mask. Keep foundations, valley floors and the approaches
/// to modern routes intact, then ease the hills in over the next 90 m.
fn clearances(c: &Continent) -> Vec<u8> {
    let g = c.grid;
    let mut mask = vec![255u8; g.len()];
    let mut reserve = |p: P2, r: f32| {
        let r = r + 1.5 * g.cell;
        visit(g, p, r + 90., |k, [x, z]| {
            let t = smoothstep(r, r + 90., (x * x + z * z).sqrt());
            mask[k] = mask[k].min((255. * t) as u8);
        });
    };
    for district in &c.districts {
        // A district already owns the relief under its blocks. A second
        // ridge below a tunnel would lift the floor and its roof together.
        district.reserve_ground(&mut reserve);
    }
    for p in &c.map.places {
        let r = p.footprint_m.unwrap_or(35.);
        reserve(p.at, r + crate::places::settlement_farm_clearance(p));
    }
    for &(p, r) in &c.recipes.placed {
        reserve(p, r + 20.);
    }
    for road in &c.map.roads {
        for p in densify(&road.line, 28.) {
            reserve(p, road.width_m + 32.);
        }
    }
    for river in &c.map.rivers {
        for p in densify(&river.line, 36.) {
            reserve(p, river.width_m + river.valley_m.max(55.));
        }
    }
    for l in &c.map.lakes {
        let mut line = l.outline.clone();
        if let Some(p) = line.first() {
            line.push(*p);
        }
        for p in densify(&line, 48.) {
            reserve(p, 100.);
        }
    }
    mask
}

fn survey(c: &Continent, mask: &[u8], seed: u64) -> Vec<Site> {
    let g = c.grid;
    let mut sites: Vec<Site> = vec![];
    let mut index = Buckets::new(c.map.bounds, 512.);
    // Largest shapes claim space first. Independent, jittered candidates
    // fill some of the gaps. A quiet stretch between groups is deliberate.
    for (scale, pitch) in [(0, 490.), (1, 270.)] {
        let [x0, z0, x1, z1] = c.map.bounds;
        let mut candidates = vec![];
        for j in (z0 / pitch).floor() as i64..(z1 / pitch).ceil() as i64 {
            for i in (x0 / pitch).floor() as i64..(x1 / pitch).ceil() as i64 {
                candidates.push((hash3(seed ^ 0x3852 ^ scale, i, j), i, j));
            }
        }
        candidates.sort_unstable();
        for (lot, i, j) in candidates {
            let mut rng = Rng::new(lot);
            let p = [
                (i as f32 + rng.f32()) * pitch,
                (j as f32 + rng.f32()) * pitch,
            ];
            let [x, z] = p;
            if x < x0 || x > x1 || z < z0 || z > z1 {
                continue;
            }
            let k = g.nearest(x, z);
            if mask[k] < 180 || c.coast[k] < 48. || c.outside_patch(x, z) < 120. {
                continue;
            }
            let ri = c.region_index(x, z);
            let Some(Some(recipe)) = c.recipes.recipes.get(ri) else {
                continue;
            };
            let region = &c.map.regions[ri];
            let radius = pitch * rng.range([0.38, 0.82]);
            let near = || index.at(x, z).iter().map(|&(i, _)| &sites[i as usize]);
            if near().any(|s| dist(s.centre, p) < 0.77 * (radius + s.radius)) {
                continue;
            }
            let h = c.shape(x, z);
            if h < 2.
                || c.map
                    .lakes
                    .iter()
                    .any(|l| crate::world::inside(&l.outline, p))
            {
                continue;
            }
            let slope = [
                c.shape(x - 65., z) - c.shape(x + 65., z),
                c.shape(x, z - 65.) - c.shape(x, z + 65.),
            ];
            let bearing = if c.coast[k] < radius {
                let dc = |a, b| g.sample(&c.coast, a, b);
                (dc(x, z - 50.) - dc(x, z + 50.)).atan2(dc(x - 50., z) - dc(x + 50., z))
            } else if slope[0].hypot(slope[1]) > 3. {
                slope[1].atan2(slope[0])
            } else {
                rng.f32() * std::f32::consts::TAU
            };
            let angle = bearing + rng.range([-0.53, 0.53]);
            let forms = profile::habitat(region, recipe, c.coast[k] < radius);
            let mut form = forms[(rng.next_u64() as usize) % forms.len()];
            let repeats = |f: Form| {
                near()
                    .filter(|s| s.form == f && dist(p, s.centre) < 900.)
                    .count()
            };
            for _ in 0..4 {
                if repeats(form) == 0 {
                    break;
                }
                let other = forms[rng.next_u64() as usize % forms.len()];
                if repeats(other) < repeats(form) {
                    form = other;
                }
            }
            let strength = (region.relief_m * 0.68 + region.look.rocks * 13. + 10.).min(82.);
            let lift = (radius * 0.25).min(strength * rng.range([0.62, 1.3]) * (pitch / 490.));
            index.add(
                sites.len().try_into().expect("country index exhausted"),
                &[p, p],
                900.,
            );
            sites.push(Site {
                centre: p,
                seed: lot,
                form,
                axis: [angle.cos(), angle.sin()],
                radius,
                breadth: rng.range([0.55, 0.98]),
                lift,
                bend: rng.range([-0.4, 0.4]),
                count: rng.range([2.3, 4.7]),
            });
        }
    }
    sites
}

pub(super) fn bake(c: &mut Continent) {
    if c.recipes.recipes.iter().all(Option::is_none) {
        return;
    }
    let mask = clearances(c);
    let sites = survey(c, &mask, c.map.seed);
    if std::env::var_os("SOLVANE_LAND_SURVEY").is_some() {
        for s in &sites {
            let [x, z] = s.centre;
            let region = &c.map.regions[c.region_index(x, z)];
            eprintln!(
                "terrain {} {} {:?} {x:.0} {z:.0} radius={:.0} lift={:.0} axis={:.2},{:.2}",
                c.map.region_continent(region),
                region.id,
                s.form,
                s.radius,
                s.lift,
                s.axis[0],
                s.axis[1]
            );
        }
    }
    for s in &sites {
        visit(c.grid, s.centre, s.radius, |k, p| {
            if mask[k] == 0 || c.coast[k] < 18. {
                return;
            }
            let weight = mask[k] as f32 / 255. * smoothstep(18., 65., c.coast[k]);
            let delta = s.profile(p) * s.lift * weight;
            // Do not open a new below-sea-level basin in low country.
            c.base[k] += delta.max(-0.45 * c.base[k].max(0.));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        recipes::{Landform, LandformSample, RegionRecipes},
        world::WorldMap,
        Area,
    };
    use std::{collections::HashSet, sync::Arc};
    struct Flat;
    impl Landform for Flat {
        fn sample(&self, _: f32, _: f32, _: &dyn Fn(f32, f32) -> f32) -> LandformSample {
            LandformSample::default()
        }
    }

    #[test]
    #[ignore = "slow: survey all landmasses on multiple seeds"]
    fn country_is_varied_across_landmasses_and_preserves_routes() {
        let data = solvane_base::repo::data();
        let map = WorldMap::load(&data, "veridia").unwrap();
        let recipes = RegionRecipes::load(&data, "veridia", &map, |_| Arc::new(Flat)).unwrap();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let mut c = Continent::new(map, Some(patch), 8.);
        c.recipes = recipes;
        let mask = clearances(&c);
        let mut last = None;
        for seed in c.map.seed..c.map.seed + 4 {
            let sites = survey(&c, &mask, seed);
            let mut types = HashSet::new();
            let mut regions = HashSet::new();
            let mut lands = std::collections::BTreeMap::<_, HashSet<_>>::new();
            for s in &sites {
                let r = c.region_index(s.centre[0], s.centre[1]);
                types.insert(s.form);
                regions.insert(r);
                lands
                    .entry(c.map.region_continent(&c.map.regions[r]))
                    .or_default()
                    .insert(s.form);
                for i in -10..=10 {
                    let t = s.radius * i as f32 / 10.;
                    assert!(s.profile([t, 0.]).is_finite());
                    assert!(s.profile([0., t]).is_finite());
                }
                assert_eq!(s.profile([s.radius, 0.]), 0.);
            }
            println!(
                "seed {seed}: {} groups in {} regions, {} forms, {:?}",
                sites.len(),
                regions.len(),
                types.len(),
                lands.iter().map(|(k, v)| (k, v.len())).collect::<Vec<_>>()
            );
            assert!(types.len() >= 10 && lands.len() >= 4 && lands.values().all(|v| v.len() >= 3));
            assert_ne!(last, Some(sites[0].centre));
            last = Some(sites[0].centre);
        }
        let base = c.base.clone();
        bake(&mut c);
        assert!(base.iter().zip(&c.base).any(|(b, h)| (b - h).abs() > 20.));
        for (k, &w) in mask.iter().enumerate() {
            if w == 0 {
                assert_eq!(base[k], c.base[k]);
            }
        }
        let original = c.base.clone();
        c.base = base;
        bake(&mut c);
        assert_eq!(c.base, original);
    }
}
