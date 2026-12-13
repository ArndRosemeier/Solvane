//! Small, continuous dungeons. The survey fixes only the entrance, so a change
//! to the biome sampler cannot move a saved character to another cave. All
//! floors, passages, branches and chamber dimensions come from the recipe.
use super::*;
use crate::{continent::Continent, noise::Rng};
use std::collections::{BTreeMap, BTreeSet};

/// Mutate only via Warren::hollows. Shared by terrain, encounters and dressing.
#[derive(Clone, Debug)]
pub struct Hollow {
    pub theme: String,
    pub level: u32,
    pub yaw_deg: f32,
    pub town: String,
    pub(super) axis: [f32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    recipes: BTreeMap<String, Recipe>,
    sites: Vec<SiteSpec>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipe {
    rooms: [u32; 2],
    radius_m: [f32; 2],
    vault_m: [f32; 2],
    passage_m: [f32; 2],
    branch: f32,
    loop_chance: f32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteSpec {
    id: String,
    name: String,
    town: String,
    theme: String,
    level: u32,
    seed: u64,
    at: [f32; 2],
    yaw_deg: f32,
}
impl Book {
    fn read(path: &Path) -> Result<Self, WarrenError> {
        let bytes =
            std::fs::read(path).map_err(|e| WarrenError(format!("{}: {e}", path.display())))?;
        let book: Self = serde_json::from_slice(&bytes)
            .map_err(|e| WarrenError(format!("{}: {e}", path.display())))?;
        let mut ids = BTreeSet::new();
        for site in &book.sites {
            if !ids.insert(&site.id)
                || site.id.is_empty()
                || site.name.is_empty()
                || !(1..=60).contains(&site.level)
                || !book.recipes.contains_key(&site.theme)
            {
                return Err(WarrenError(format!("invalid hollow {:?}", site.id)));
            }
        }
        for (id, r) in &book.recipes {
            if r.rooms[0] < 2
                || r.rooms[1] > 6
                || r.rooms[0] > r.rooms[1]
                || ![
                    (r.radius_m, 7.5, 11.),
                    (r.vault_m, 5., 9.),
                    (r.passage_m, 5., 9.),
                ]
                .iter()
                .all(|(v, min, max)| *min <= v[0] && v[0] <= v[1] && v[1] <= *max)
                || ![r.branch, r.loop_chance]
                    .iter()
                    .all(|v| (0.0..=1.0).contains(v))
            {
                return Err(WarrenError(format!("unsafe hollow recipe {id}")));
            }
        }
        Ok(book)
    }
}

impl Warren {
    pub fn hollow(&self) -> Option<&Hollow> {
        self.hollow.as_ref()
    }

    /// The one generator used for both the site survey and the live world.
    pub fn hollows(path: &Path, land: &Continent) -> Result<Vec<Self>, WarrenError> {
        let book = Book::read(path)?;
        book.sites
            .iter()
            .map(|s| {
                let town = land
                    .map
                    .places
                    .iter()
                    .find(|p| p.id == s.town)
                    .ok_or_else(|| WarrenError(format!("{}: unknown town {}", s.id, s.town)))?;
                let [x, z] = s.at;
                let dist = (x - town.at[0]).hypot(z - town.at[1]);
                if dist < town.footprint_m.unwrap_or_default() + 90.
                    || dist > 750.
                    || land.outside_patch(x, z) < 60.
                {
                    return Err(WarrenError(format!("{}: outside starter hinterland", s.id)));
                }
                s.build(&book.recipes[&s.theme], land.height(x, z))
            })
            .collect()
    }

    /// Builds every hollow in `path` on flat ground at `ground` m, without
    /// loading a continent (fast tests and offline geometry checks).
    pub fn hollows_flat(path: &Path, ground: f32) -> Result<Vec<Self>, WarrenError> {
        let book = Book::read(path)?;
        book.sites
            .iter()
            .map(|s| s.build(&book.recipes[&s.theme], ground))
            .collect()
    }

    /// Keep outdoor camps and their wander paths off the cut and raised rock.
    pub fn hollow_exclusion(&self, x: f32, z: f32) -> bool {
        self.is_walk_in() && self.near_yard(x, z, 76.)
    }
    fn near_yard(&self, x: f32, z: f32, r: f32) -> bool {
        let [a, _, b] = self.file.site.yard.at;
        (x - a).powi(2) + (z - b).powi(2) < r * r
    }

    fn local(&self, axis: [f32; 2], x: f32, z: f32) -> (f32, f32) {
        let [a, _, b] = self.file.site.yard.at;
        let [s, c] = axis;
        ((x - a) * c - (z - b) * s, (x - a) * s + (z - b) * c)
    }

    // The path slopes down into a small cut. Carry a rocky brow above
    // the first few metres, then hand the roof back to the natural hill.
    pub(super) fn brow(&self, axis: [f32; 2], x: f32, z: f32, ground: f32) -> f32 {
        if !self.near_yard(x, z, 64.) {
            return ground;
        }
        let (u, v) = self.local(axis, x, z);
        let y = self.file.site.yard.at[1];
        let lateral = u.abs();
        let crag = fbm2(self.file.seed ^ 0xad, x * 0.095, z * 0.095, 3);
        let lip = v + crag * 1.25 + (lateral - 3.).max(0.) * 0.55;
        let bank = smoothstep(5., 12.5, lip).max(smoothstep(5., 14., lateral));
        let apron = (1. - smoothstep(5., 16., lateral))
            * smoothstep(-25., -18., v)
            * (1. - smoothstep(5., 12., v));
        let ramp = y + (-v - 4.).clamp(0., 20.) * 0.25;
        let cut = ground + (ramp - ground) * apron * (1. - bank);
        let radius = ((v - 19.) * 0.72).hypot(lateral);
        let weight = (1. - smoothstep(12., 29., radius + crag * 3.)) * smoothstep(-9., 4., v);
        let ridge = y + 16.8 + crag * 1.6 - (v - 13.).max(0.) * 0.26;
        cut + (ridge - cut).max(0.) * bank * weight
    }
    pub(super) fn apron(&self, axis: [f32; 2], x: f32, z: f32) -> f32 {
        if !self.near_yard(x, z, 32.) {
            return 0.;
        }
        let (u, v) = self.local(axis, x, z);
        1. - smoothstep(4., 8., u.hypot(v - v.clamp(-22., 6.)))
    }
}

impl SiteSpec {
    fn build(&self, r: &Recipe, ground: f32) -> Result<Warren, WarrenError> {
        let mut rng = Rng::new(self.seed);
        let (s, c) = self.yaw_deg.to_radians().sin_cos();
        let y = ground - 5.;
        // The 35 m ramp ends before the widest possible chamber wall.
        const GALLERY_DROP_M: f32 = 12.5;
        let world = |u: f32, d: f32, v: f32| {
            [
                self.at[0] + u * c + v * s,
                y - d,
                self.at[1] + v * c - u * s,
            ]
        };
        let yard = world(0., 0., 0.);
        let count = rng.count(r.rooms) as usize;
        // Grow a connected lattice from its open frontier. Separate cells
        // leave rock between unrelated rooms, even at maximum radius and jitter.
        let mut cells = vec![(0i32, 0i32)];
        let mut edges = Vec::new();
        while cells.len() < count {
            let mut options = vec![];
            for (i, &(x, z)) in cells.iter().enumerate() {
                for next in [(x - 1, z), (x + 1, z), (x, z + 1), (x, z - 1)] {
                    if next.1 >= 0 && next.0.abs() <= 2 && next.1 <= 3 && !cells.contains(&next) {
                        options.push((i, next));
                    }
                }
            }
            if !rng.chance(r.branch) && options.last().is_some_and(|p| p.0 + 1 == cells.len()) {
                options.retain(|p| p.0 + 1 == cells.len());
            }
            let (parent, cell) = options[rng.count([0, options.len() as u32 - 1]) as usize];
            edges.push((parent, cells.len()));
            cells.push(cell);
        }
        for (i, &(x, z)) in cells.iter().enumerate() {
            for (j, &(a, b)) in cells.iter().enumerate().skip(i + 1) {
                if (a - x).abs() + (b - z).abs() == 1
                    && !edges.contains(&(i, j))
                    && rng.chance(r.loop_chance)
                {
                    edges.push((i, j));
                }
            }
        }
        // Breadth first numbering puts the keeper in a furthest chamber,
        // even when a shortcut connects two branches.
        let mut order = vec![0];
        for i in 0..count {
            let here = order[i];
            for &(a, b) in &edges {
                let next = if a == here {
                    b
                } else if b == here {
                    a
                } else {
                    continue;
                };
                if !order.contains(&next) {
                    order.push(next)
                }
            }
        }
        let mut centers = vec![yard; count];
        let mut pieces = vec![];
        for (i, &cell) in order.iter().enumerate() {
            let (x, z) = cells[cell];
            let u = x as f32 * 31. + if i == 0 { 0. } else { rng.range([-3., 3.]) };
            // Finish the descent before the entrance reaches the first dome.
            // Overlapping a slope with a flat room cuts a one-way drop at its lip.
            // Keep the gallery level through every junction, including loops.
            let v = 58. + z as f32 * 31. + rng.range([-2., 2.]);
            let at = world(u, GALLERY_DROP_M, v);
            centers[cell] = at;
            pieces.push(PieceDef {
                id: format!("room_{i}"),
                kind: PieceKind::Chamber {
                    at,
                    size: [
                        rng.range(r.radius_m),
                        rng.range(r.vault_m),
                        rng.range(r.radius_m),
                    ],
                    yaw_deg: self.yaw_deg + rng.range([-32., 32.]),
                    pillars: Some(Vec::new()),
                },
            });
        }
        pieces.push(PieceDef {
            id: "mouth".into(),
            kind: PieceKind::Tunnel {
                points: vec![
                    world(0., 0., 3.),
                    world(0., 0., 8.),
                    world(0., GALLERY_DROP_M, 43.),
                    centers[0],
                ],
                width_m: 8.5,
                height_m: 6.,
                daylight: true,
            },
        });
        for (i, (a, b)) in edges.into_iter().enumerate() {
            let (p, q) = (centers[a], centers[b]);
            let t = rng.range([0.38, 0.62]);
            let mid = [
                p[0] + (q[0] - p[0]) * t + rng.range([-3., 3.]),
                p[1] + (q[1] - p[1]) * t,
                p[2] + (q[2] - p[2]) * t + rng.range([-3., 3.]),
            ];
            pieces.push(PieceDef {
                id: format!("link_{i}"),
                kind: PieceKind::Tunnel {
                    points: vec![p, mid, q],
                    width_m: rng.range(r.passage_m),
                    height_m: rng.range([5.4, 6.6]),
                    daylight: false,
                },
            });
        }
        let mut w = Warren::new(WarrenFile {
            id: self.id.clone(),
            name: self.name.clone(),
            place: self.town.clone(),
            seed: self.seed,
            site: Site {
                yard: Yard {
                    at: yard,
                    radius_m: 5.,
                    wall_steep: 2.5,
                },
                gorge: Gorge {
                    from: world(0., -5., -24.),
                    to: yard,
                    width_m: [7., 9.],
                    wall_steep: 2.5,
                },
            },
            pieces,
            note: String::new(),
            wings: vec![],
            gates: vec![],
            bridges: vec![],
            pools: vec![],
        })?;
        w.hollow = Some(Hollow {
            theme: self.theme.clone(),
            level: self.level,
            town: self.town.clone(),
            yaw_deg: self.yaw_deg,
            axis: [s, c],
        });
        Ok(w)
    }
}

/// Offline survey for new sites. A designer commits the resulting anchors,
/// never a runtime retry order that could relocate an occupied dungeon.
pub fn survey(
    path: &Path,
    land: &Continent,
    avoid: &[crate::places::KeepOut],
) -> Result<Vec<Warren>, WarrenError> {
    let book = Book::read(path)?;
    let mut placed: Vec<Warren> = Vec::new();
    for mut site in book.sites {
        let town = land
            .map
            .places
            .iter()
            .find(|p| p.id == site.town)
            .ok_or_else(|| WarrenError(site.town.clone()))?;
        let mut rng = Rng::new(site.seed ^ 0xb125);
        let mut best = None;
        let mut score = f32::MAX;
        for _ in 0..1800 {
            let angle = rng.range([0., std::f32::consts::TAU]);
            let (s, c) = angle.sin_cos();
            let step = if site.level <= 3 {
                rng.range([town.footprint_m.unwrap_or(200.) + 135., 475.])
            } else {
                rng.range([495., 640.])
            };
            let x = (town.at[0] + s * step).round();
            let z = (town.at[1] + c * step).round();
            if land.outside_patch(x, z) < 130.
                || land.coast_distance(x, z) < 130.
                || land.map.regions[land.region_index(x, z)].id != town.region
                || land
                    .map
                    .places
                    .iter()
                    .any(|p| (x - p.at[0]).hypot(z - p.at[1]) < p.footprint_m.unwrap_or(20.) + 120.)
                || placed.iter().any(|w| w.near_yard(x, z, 280.))
                || avoid
                    .iter()
                    .any(|p| (x - p.at[0]).hypot(z - p.at[1]) < p.radius_m + 145.)
                || land
                    .road_at(x, z)
                    .is_some_and(|r| r.distance < 60. + r.width_m * 0.5)
                || land
                    .river_at(x, z)
                    .is_some_and(|r| r.distance < 100. + r.width_m * 0.5)
                || land.water_level(x, z).is_some()
            {
                continue;
            }
            let ground = land.height(x, z);
            if ground < 2. || land.slope(x, z) > 0.26 {
                continue;
            }
            site.at = [x, z];
            site.yaw_deg = (angle.to_degrees() + rng.range([-58., 58.])).round();
            let w = site.build(&book.recipes[&site.theme], ground)?;
            let g = w.file.site.gorge.from;
            let approach = (land.height(g[0], g[2]) - ground).abs();
            if approach > 1.3 || land.slope(g[0], g[2]) > 0.28 {
                continue;
            }
            let height = |x, z| w.shape_height(x, z, land.height(x, z));
            if !w.problems(height).is_empty() {
                continue;
            }
            let (lo, hi) = w.bounds();
            let dry = (lo[0] as i32 - 5..=hi[0] as i32 + 5).step_by(9).all(|a| {
                (lo[2] as i32 - 5..=hi[2] as i32 + 5).step_by(9).all(|b| {
                    let (a, b) = (a as f32, b as f32);
                    land.outside_patch(a, b) > 12.
                        && land.water_level(a, b).is_none()
                        && land.coast_distance(a, b) > 25.
                })
            });
            if !dry {
                continue;
            }
            let near_road = land.road_at(x, z).map_or(250., |r| r.distance.min(250.));
            let (s, c) = site.yaw_deg.to_radians().sin_cos();
            let rise = land.height(x + s * 30., z + c * 30.) - ground;
            let rank = approach + near_road * 0.02 + (rise - 5.).abs() * 0.22;
            if rank < score {
                score = rank;
                best = Some(w);
                if rank < 2.85 {
                    break;
                }
            }
        }
        let w = best.ok_or_else(|| WarrenError(format!("no safe site for {}", site.id)))?;
        placed.push(w);
    }
    Ok(placed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_starter_has_distinct_seeded_connected_hollows() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/world/veridia");
        let book = Book::read(&dir.join("hollows.json")).unwrap();
        let rings: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("starter_rings.json")).unwrap())
                .unwrap();
        for town in rings["towns"].as_object().unwrap().keys() {
            let sites: Vec<_> = book.sites.iter().filter(|s| &s.town == town).collect();
            assert!(sites.len() >= 2, "{town}");
            assert_ne!(sites[0].theme, sites[1].theme);
            assert!(sites.iter().any(|s| s.level <= 3) && sites.iter().any(|s| s.level >= 5));
        }
        let mut distinct = BTreeSet::new();
        for mut site in book.sites {
            let recipe = &book.recipes[&site.theme];
            for i in 0..8 {
                site.seed += i;
                let w = site.build(recipe, 55.).unwrap();
                let repeat = site.build(recipe, 55.).unwrap();
                assert_eq!(w.bounds(), repeat.bounds());
                let mut rooms = vec![];
                let mut links = vec![];
                for p in &w.file().pieces {
                    match &p.kind {
                        PieceKind::Chamber { at, .. } => rooms.push(*at),
                        PieceKind::Tunnel {
                            points,
                            daylight: false,
                            ..
                        } => {
                            let room = |p| rooms.iter().position(|q| *q == p).unwrap();
                            links.push((room(points[0]), room(*points.last().unwrap())));
                        }
                        PieceKind::Tunnel {
                            points,
                            daylight: true,
                            ..
                        } => assert_eq!(points.last(), rooms.first()),
                        _ => panic!(),
                    }
                }
                assert!((2..=6).contains(&rooms.len()));
                for next in 1..rooms.len() {
                    assert!(links
                        .iter()
                        .any(|&(a, b)| a.min(b) < next && a.max(b) == next));
                }
                if i == 0 {
                    distinct.insert(links);
                }
            }
        }
        assert!(distinct.len() >= 4, "{distinct:?}");
    }
}
