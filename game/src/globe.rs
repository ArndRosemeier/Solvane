//! The same engraved copper globe in the observatory and Cinderwick.
//! A square metre has the same scale along either axis of the flat chart.
//! Leave open water behind the known world, with the seam under a meridian.

use crate::embassies::{CITIES, HUB};
use engine::parallel::Job;
use engine::prelude::*;
use engine::{AlbedoMap, MaterialMaps};
use solvane_areas::noise::{hash3, noise2, unit};
use solvane_areas::world::{dist, inside, seg_dist, WorldMap, P2};
use std::f32::consts::{PI, TAU};
use std::path::Path;

pub(crate) const TITLE_RADIUS: f32 = 0.72;

pub(crate) fn for_title(root: &Path) -> EngineResult<Job<EngineResult<PreparedMesh>>> {
    let data = root.join("../data");
    Ok(Job::start("orrery chart", move || {
        let map = WorldMap::load(&data, "veridia")
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
        Ok(brass(&map, TITLE_RADIUS)?.prepare())
    })?)
}

/// Build on the town or title worker. Centre at the origin, north up, face +Z.
pub(crate) fn brass(map: &WorldMap, radius: f32) -> EngineResult<Mesh> {
    let chart = Chart::new(map);
    let mut mesh = chart.shell(radius)?;
    let hub = chart.pin(&mut mesh, map, HUB, radius)?;
    for city in CITIES {
        let end = chart.pin(&mut mesh, map, city, radius)?;
        let wire = route(hub, end, radius)?;
        mesh.append_translated(&wire, Vec3::ZERO)?;
    }
    chart.engrave(&mut mesh, map.seed)?;
    Ok(mesh)
}

const W: usize = 1024;
const H: usize = W / 2;

/// Mutate only via Chart::new. One projection for coasts, relief and pinholes.
struct Chart {
    first: Vec2,
    metres: f32,
    land: Vec<bool>,
    relief: Vec<f32>,
}

fn direction([u, v]: [f32; 2]) -> Vec3 {
    let (x, z) = ((u - 0.5) * TAU).sin_cos();
    let (y, r) = ((0.5 - v) * PI).sin_cos();
    Vec3::new(x * r, y, z * r)
}

impl Chart {
    fn new(map: &WorldMap) -> Self {
        let [west, north, east, south] = map.bounds;
        let centre = Vec2::new(west + east, north + south) * 0.5;
        let metres = (south - north).max(east - west) / (H as f32 * 0.91);
        let first = centre - Vec2::new((W - 1) as f32, (H - 1) as f32) * (metres * 0.5);
        let land = map.land_mask(first.to_array(), metres, [W, H]);
        let mut chart = Self {
            first,
            metres,
            land,
            relief: vec![0.; W * H],
        };
        chart.chase(map);
        chart
    }

    fn uv(&self, at: P2) -> [f32; 2] {
        let p = (Vec2::from_array(at) - self.first) / self.metres;
        [(p.x + 0.5) / W as f32, (p.y + 0.5) / H as f32]
    }

    /// Chase the mapped ridges in the copper and cut in the watercourses.
    /// Even a narrow stream needs one stroke of the engraver's burin.
    fn chase(&mut self, map: &WorldMap) {
        for ridge in &map.ridges {
            let width = ridge.half_width_m.max(self.metres);
            for edge in ridge.line.windows(2) {
                self.mark(edge, width, |p, old| {
                    let d = seg_dist(p, edge[0], edge[1]).0 / width;
                    old.max((1. - d).max(0.) * (ridge.height_m / 300.).clamp(0., 1.))
                });
            }
        }
        for river in &map.rivers {
            let width = (river.width_m * 0.5).max(0.7 * self.metres);
            for edge in river.line.windows(2) {
                self.mark(edge, width, |p, old| {
                    if seg_dist(p, edge[0], edge[1]).0 <= width {
                        -1.
                    } else {
                        old
                    }
                });
            }
        }
        for lake in &map.lakes {
            self.mark(&lake.outline, 0., |p, old| {
                if lake
                    .island
                    .as_ref()
                    .is_some_and(|i| dist(i.at, p) < i.radius_m)
                {
                    0.
                } else if inside(&lake.outline, p) {
                    -1.
                } else {
                    old
                }
            });
        }
    }

    /// Visit just a feature's bounding rectangle on the chart.
    fn mark(&mut self, line: &[P2], margin: f32, ink: impl Fn(P2, f32) -> f32) {
        let scale = Vec2::new(W as f32, H as f32);
        let mut low = scale;
        let mut high = Vec2::ZERO;
        let pad = Vec2::splat(margin / self.metres);
        for &p in line {
            let xy = Vec2::from_array(self.uv(p)) * scale;
            low = low.min(xy - pad);
            high = high.max(xy + pad);
        }
        for y in low.y as usize..(high.y.ceil() as usize).min(H) {
            for x in low.x as usize..(high.x.ceil() as usize).min(W) {
                let k = y * W + x;
                if self.land[k] {
                    let p = self.first + Vec2::new(x as f32, y as f32) * self.metres;
                    self.relief[k] = ink(p.to_array(), self.relief[k]);
                }
            }
        }
    }

    fn shell(&self, radius: f32) -> EngineResult<Mesh> {
        let mut mesh = Mesh::new();
        mesh.set_surface_material(SurfaceMaterial {
            roughness: 0.38,
            metallic: 0.57,
            emission: 0.07,
            ..Default::default()
        });
        let (cols, rows) = (128, 64);
        let mut ids = Vec::with_capacity((cols + 1) * (rows + 1));
        for j in 0..=rows {
            for i in 0..=cols {
                let uv = [i as f32 / cols as f32, j as f32 / rows as f32];
                let n = direction(uv);
                let k = (j * H / rows).min(H - 1) * W + (i * W / cols) % W;
                let rise = if self.land[k] {
                    0.012 + self.relief[k].max(0.) * 0.009
                } else {
                    0.
                };
                let id = mesh.add_point(n * radius * (1. + rise))?;
                mesh.set_point_normal(id, n)?;
                mesh.set_point_color(id, Color::WHITE)?;
                mesh.set_point_uv(id, uv)?;
                ids.push(id);
            }
        }
        let at = |i: usize, j: usize| ids[j * (cols + 1) + i];
        for j in 0..rows {
            for i in 0..cols {
                let (a, b, c, d) = (at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j));
                if j == 0 {
                    mesh.add_triangle(a, b, c)?;
                } else if j + 1 == rows {
                    mesh.add_triangle(a, b, d)?;
                } else {
                    mesh.add_quad(a, b, c, d)?;
                }
            }
        }
        Ok(mesh)
    }

    fn pin(&self, mesh: &mut Mesh, map: &WorldMap, city: &str, r: f32) -> EngineResult<Vec3> {
        let town = map.places.iter().find(|p| p.id == city).ok_or_else(|| {
            EngineError::InvalidValue(format!("missing globe destination {city}"))
        })?;
        let n = direction(self.uv(town.at));
        let size = if city == HUB { 0.029 } else { 0.018 };
        let mut collar = Shape::cylinder(
            n * r * 1.012,
            n,
            size * r * 1.28,
            0.032 * r,
            12,
            rgb(208, 125, 43),
        )?;
        collar.set_surface_material(gold(0.18));
        mesh.append_translated(&collar, Vec3::ZERO)?;
        let mut light = Shape::ball(n * r * PIN, size * r, rgb(255, 215, 95))?;
        light.set_surface_material(gold(3.2));
        mesh.append_translated(&light, Vec3::ZERO)?;
        Ok(n)
    }

    /// The hammered metal rises at the land and rolls down to a bright bevel.
    /// The same height field gives the engraved grid its tangent-space normals.
    fn engrave(&self, mesh: &mut Mesh, seed: u64) -> EngineResult<()> {
        let mut albedo = Vec::with_capacity(W * H * 4);
        let mut heights = Vec::with_capacity(W * H);
        for y in 0..H {
            for x in 0..W {
                let k = y * W + x;
                let grain = unit(hash3(seed, x as i64, y as i64)) - 0.5;
                let stain = noise2(seed, x as f32 / 17.0, y as f32 / 17.0)
                    + 0.6 * noise2(seed, x as f32 / 4.0, y as f32 / 4.0);
                let (base, height) = if self.land[k] {
                    let rim = x == 0
                        || y == 0
                        || x + 1 == W
                        || y + 1 == H
                        || [k - 1, k + 1, k - W, k + W].iter().any(|&p| !self.land[p]);
                    if self.relief[k] < 0. {
                        ([37., 99., 111.], 0.91)
                    } else if rim {
                        ([255., 202., 111.], 0.95)
                    } else if self.relief[k] > 0. {
                        let lift = self.relief[k];
                        (
                            [204. + 51. * lift, 122. + 92. * lift, 65. + 75. * lift],
                            1.75 + 2.5 * lift + 0.9 * stain,
                        )
                    } else {
                        ([201., 117., 63.], 1.75 + 0.65 * stain)
                    }
                } else if let Some(lit) = compass(x, y) {
                    if lit {
                        ([235., 181., 77.], 0.44)
                    } else {
                        ([99., 56., 26.], 0.24)
                    }
                } else if x % 64 == 0 || y % 64 == 0 {
                    ([197., 148., 72.], 0.32)
                } else if x % 64 == 1 || y % 64 == 1 {
                    ([24., 45., 39.], -0.22)
                } else {
                    ([45., 126., 124.], 0.22 * stain)
                };
                let wear = 1.0 + stain * 0.68 + grain * 0.34;
                albedo.extend(base.map(|channel| (channel * wear) as u8));
                albedo.push(255);
                heights.push(height + 0.29 * grain);
            }
        }
        let mut normals = Vec::with_capacity(W * H * 4);
        for y in 0..H {
            for x in 0..W {
                let k = y * W + x;
                // Unwrapped hardware (the wires, collars and gems) samples
                // the white centre of the polar cap at the default UV (0,0).
                if y < 2 || y >= H - 2 {
                    albedo[4 * k..4 * k + 4].copy_from_slice(&[255; 4]);
                    normals.extend([128, 128, 255, 255]);
                    continue;
                }
                let dx = heights[y * W + (x + 1) % W] - heights[y * W + (x + W - 1) % W];
                let dy = heights[k + W] - heights[k - W];
                let normal = Vec3::new(-dx, -dy, 1.6).normalize();
                normals.extend(normal.to_array().map(|n| (127.5 + 127.5 * n) as u8));
                normals.push(255);
            }
        }
        mesh.set_albedo_rgba(W as u32, H as u32, albedo)?;
        mesh.set_material_maps(MaterialMaps {
            normal: Some(AlbedoMap {
                width: W as u32,
                height: H as u32,
                rgba: normals.into(),
            }),
            ..Default::default()
        })
    }
}

/// A two-tone compass rose opposite the chart, crossing the wrap at the equator.
fn compass(x: usize, y: usize) -> Option<bool> {
    let (a, b) = (x.min(W - x), y.abs_diff(H / 2));
    if a > 101 || b > 101 {
        return None;
    }
    let (a, b) = (a as f32, b as f32);
    let r = a.hypot(b);
    let side = (x > W / 2) ^ (y > H / 2);
    if (r - 98.).abs() < 1.2 || (r - 89.).abs() < 0.8 {
        return Some(true);
    }
    if r > 89. && r < 98. && (b.atan2(a) * 32.).sin().abs() < 0.3 {
        return Some(false);
    }
    if r < 7. {
        return Some(r < 5.);
    }
    if a.max(b) + 6. * a.min(b) < 97. {
        return Some((a > b) ^ side);
    }
    if a + b + 6. * (a - b).abs() < 94. {
        return Some((a < b) ^ side);
    }
    None
}

const PIN: f32 = 1.034;

fn gold(emission: f32) -> SurfaceMaterial {
    SurfaceMaterial {
        roughness: 0.25,
        metallic: 0.71,
        emission,
        ..Default::default()
    }
}

/// Sweep a fine round wire along the great circle, springing out of each gem.
fn route(start: Vec3, end: Vec3, r: f32) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    mesh.set_surface_material(gold(0.57));
    let side = start
        .cross(end)
        .try_normalize()
        .ok_or_else(|| EngineError::InvalidValue("ambiguous globe route".into()))?;
    let angle = start.angle_between(end);
    let steps = (angle * 18.0).ceil().max(8.) as usize;
    let mut rings = Vec::new();
    const SIDES: usize = 5;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let n = Quat::from_axis_angle(side, angle * t) * start;
        let at = n * (PIN + 0.07 * angle.min(1.) * (PI * t).sin());
        for j in 0..SIDES {
            let (s, c) = (TAU * j as f32 / SIDES as f32).sin_cos();
            let out = n * c + side * s;
            let id = mesh.add_point((at + out * 0.0031) * r)?;
            mesh.set_point_normal(id, out)?;
            mesh.set_point_color(id, rgb(255, 180, 57))?;
            rings.push(id);
        }
        if i > 0 {
            for j in 0..SIDES {
                let a = (i - 1) * SIDES + j;
                let b = (i - 1) * SIDES + (j + 1) % SIDES;
                mesh.add_quad(rings[a], rings[a + SIDES], rings[b + SIDES], rings[b])?;
            }
        }
    }
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn veridia() -> WorldMap {
        WorldMap::load(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../data"),
            "veridia",
        )
        .unwrap()
    }

    #[test]
    fn both_globes_follow_the_coast_and_the_same_city_pins() {
        let map = veridia();
        let chart = Chart::new(&map);
        // A city cannot silently move without its pin or onto the reverse.
        let mut cities = vec![];
        for city in std::iter::once(HUB).chain(CITIES) {
            let at = map.places.iter().find(|p| p.id == city).unwrap().at;
            let uv = chart.uv(at);
            let dir = direction(uv);
            assert!(dir.z > 0. && dir.is_normalized());
            assert!(!cities.contains(&dir));
            cities.push(dir);
            let [u, v] = uv;
            let (x, y) = ((u * W as f32) as usize, (v * H as f32) as usize);
            assert!(
                (y - 1..=y + 1).any(|j| (x - 1..=x + 1).any(|i| chart.land[j * W + i])),
                "{city}"
            );
        }
        for end in &cities[1..] {
            let wire = route(cities[0], *end, 1.).unwrap().build();
            assert!(wire
                .positions
                .iter()
                .all(|v| (1.021..1.12).contains(&v.length())));
            assert!(wire
                .positions
                .iter()
                .any(|v| v.distance(*end * PIN) < 0.004));
        }
        // Compare the raster to the point query on a sparse cross-section.
        for x in (0..W).step_by(43) {
            for y in (0..H).step_by(47) {
                let p = chart.first + Vec2::new(x as f32, y as f32) * chart.metres;
                assert_eq!(chart.land[y * W + x], map.on_land(p.to_array()));
            }
        }
        let title = include_str!("title.rs");
        assert!(title.contains("crate::globe::for_title("));
        assert!(title.contains("self.globe.is_some() && world.materials_ready()"));
        assert!(!title.contains("globe.webp") && !title.contains("land_mask("));
        let code = include_str!("globe.rs")
            .split("mod tests {")
            .next()
            .unwrap();
        assert!(code.contains("map.land_mask(") && code.contains("brass(&map, TITLE_RADIUS)"));
        assert!(!code.contains("map.islands") && !code.contains("map.coast"));
    }

    #[test]
    #[ignore = "slow: build and engrave the full orrery mesh"]
    fn the_brass_globe_lifts_routes_clear_of_the_world() {
        let map = veridia();
        let mesh = brass(&map, TITLE_RADIUS).unwrap();
        assert!(mesh.albedo().is_some());
        assert!(mesh.material_maps().unwrap().normal.is_some());
        let built = mesh.build();
        // Clear of the inner edge of the title meridian in every pose.
        assert!(built.positions.iter().all(|v| v.length() < 0.86 - 0.035));
        assert!(built.triangle_count() < 32000);
    }
}
