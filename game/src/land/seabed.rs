//! Submerged habitat on the same streaming tiles as dry land. Locations
//! depend on the world grid, never on a camera, tile size or load order.
mod rock;
#[cfg(test)]
mod tests;

use super::{Footing, Land, ModelSets};
use crate::shallows::{kelp, reef};
use engine::{glam::Vec2, prelude::*, stream::Tile};
use solvane_areas::{continent::Continent, noise::hash3, recipes::CLIFF};
use solvane_base::{flat, rng::Rng};
use std::collections::BTreeMap;

const GRASS: &str = "bed_grass";
const FANS: &str = "reef_fans";
const PLATES: &str = "reef_plates";
const KELP: &str = "reef_kelp";
const IVORY: &str = "reef_ivory";
const CELL: f32 = 32.;
const REACH: f32 = 11.;

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    for (kind, count, range, make) in [
        (GRASS, 3, 35., reef::grass as fn(u64) -> EngineResult<Mesh>),
        (FANS, 3, 51., reef::outcrop),
        (PLATES, 2, 55., reef::plates),
        (KELP, 2, 56., kelp::model),
        (IVORY, 1, 50., |_| kelp::fan()),
    ] {
        let mut variants = vec![];
        for seed in 1..=count {
            variants.push((vec![LodLevel::new(make(seed)?, range)], Footing::None));
        }
        out.push((kind.into(), true, variants));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Water {
    pub bed: Vec3,
    pub level: f32,
    pub sea: bool,
}

impl Water {
    fn depth(self) -> f32 {
        self.level - self.bed.y
    }
}

/// Respect the authored water columns, including the ascent at the bell,
/// the diver's first trip out from the beach, and the siphon route.
fn protected(c: &Continent, x: f32, z: f32, radius: f32) -> bool {
    if c.map.id == "veridia"
        && solvane_rules::quests::dives::finds()
            .iter()
            .any(|f| f.wet && flat::dist(f.at, [x, z]) < 22. + radius)
    {
        return true;
    }
    c.under_deck(x, z)
        || c.dungeon_at(x, z).is_some()
        || c.flood_level(x, z).is_some()
        || c.road_at(x, z)
            .is_some_and(|r| r.distance < radius + r.width_m * 0.5)
        || c.map.places.iter().any(|p| {
            let buffer = if p.id == "salvage_beach" {
                120.
            } else {
                p.footprint_m.unwrap_or(0.)
            };
            flat::dist(p.at, [x, z]) < buffer + radius
        })
}

pub(crate) fn water(c: &Continent, x: f32, z: f32) -> Option<Water> {
    let [west, north, east, south] = c.map.bounds;
    if x < west || z < north || x >= east || z >= south {
        return None;
    }
    let level = c
        .water_level(x, z)
        .or_else(|| c.pockets.as_ref()?.water_level(x, z))?;
    let y = c.height(x, z);
    if level - y < 0.8 {
        return None;
    }
    Some(Water {
        bed: Vec3::new(x, y, z),
        level,
        sea: level == c.map.frame.sea_level_m && c.coast_distance(x, z) < 0.,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Channel,
    Table(f32),
}

#[derive(Clone, Copy, Debug)]
struct Site {
    water: Water,
    seed: u64,
    form: Option<Form>,
    yaw: f32,
}

fn anchor(seed: u64, i: i64, j: i64) -> (u64, Vec2) {
    let seed = hash3(seed ^ 0xC0_AA_15, i, j);
    let mut rng = Rng::new(seed);
    let p = Vec2::new(
        i as f32 + rng.range([0.36, 0.64]),
        j as f32 + rng.range([0.36, 0.64]),
    );
    (rng.next_u64(), p * CELL)
}

/// Check the whole footing, both mouths and the water above the roof.
/// A steep or narrow patch can still support plants.
fn formation(
    c: &Continent,
    w: Water,
    rng: &mut Rng,
    occupied: &impl Fn(f32, f32) -> bool,
) -> Option<Form> {
    // Group the offshore rocks in banks with quieter stretches between.
    let rate = if w.sea && w.depth() > 18. {
        let n = solvane_areas::noise::fbm2(c.map.seed ^ 0x5EAF, w.bed.x / 144., w.bed.z / 144., 2);
        (0.25 + 0.62 * n).clamp(0.08, 0.70)
    } else {
        0.61
    };
    if w.depth() < 3. || !rng.chance(rate) {
        return None;
    }
    let channel = w.depth() >= 9. && rng.chance(0.38);
    let reach = if channel { REACH } else { 5. };
    if protected(c, w.bed.x, w.bed.z, reach) {
        return None;
    }
    let mut shallow = w.depth();
    for i in -2..=2 {
        for j in -2..=2 {
            let x = w.bed.x + i as f32 * reach * 0.5;
            let z = w.bed.z + j as f32 * reach * 0.5;
            let other = water(c, x, z)?;
            if (other.level - w.level).abs() > 0.2
                || (other.bed.y - w.bed.y).abs() > 1.23
                || c.under_deck(x, z)
                || c.dungeon_at(x, z).is_some()
                || occupied(x, z)
            {
                return None;
            }
            shallow = shallow.min(other.depth());
        }
    }
    if channel && shallow >= 7.8 {
        Some(Form::Channel)
    } else if shallow >= 3. {
        Some(Form::Table(rng.range([1.3, 3.8]).min(shallow - 1.6)))
    } else {
        None
    }
}

fn survey(c: &Continent, seed: u64, p: Vec2, occupied: &impl Fn(f32, f32) -> bool) -> Option<Site> {
    let w = water(c, p.x, p.y)?;
    if protected(c, p.x, p.y, 2.) || occupied(p.x, p.y) {
        return None;
    }
    let mut rng = Rng::new(seed);
    let form = formation(c, w, &mut rng, occupied);
    Some(Site {
        water: w,
        seed,
        form,
        yaw: rng.range([0., 360.]),
    })
}

impl Site {
    // A lower bed on each shoulder steps down to the sand. Its summit
    // anchors the same growth whether a tile is entered from sea or shore.
    fn shoulders(self) -> impl Iterator<Item = (Place, f32)> {
        let mut rng = Rng::new(self.seed ^ 0xAB11);
        let turn = Place::default().with_yaw_deg(self.yaw).to_matrix();
        // A large buttress and a smaller toe frame each side of both
        // mouths. Overlap the body, but keep the centre open to a swimmer.
        (0..8).map(move |i| {
            let toe = i >= 4;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let end = if i % 4 < 2 { -1. } else { 1. };
            let (x, z, scale, h) = if toe {
                (4., 7.1, 0.54, rng.range([1.13, 1.71]))
            } else {
                (5.55, rng.range([4.3, 5.6]), 0.89, rng.range([2.31, 4.24]))
            };
            let at = self.water.bed + turn.transform_vector3(Vec3::new(side * x, 0., end * z));
            let place = Place {
                position: at,
                yaw_degrees: self.yaw + rng.range([-32., 32.]),
                stretch: Vec3::new(scale, 1., scale),
                ..Place::default()
            };
            (place, h)
        })
    }

    fn draw(self, mesh: &mut Mesh, origin: Vec3) -> EngineResult<()> {
        let mut rng = Rng::new(self.seed);
        let at = Place {
            position: self.water.bed - origin,
            yaw_degrees: self.yaw,
            ..Place::default()
        };
        match self.form {
            Some(Form::Channel) => {
                rock::channel(mesh, at, &mut rng, self.water.sea)?;
                for (mut shoulder, h) in self.shoulders() {
                    shoulder.position -= origin;
                    rock::shelf(mesh, shoulder, &mut rng, h)?;
                }
                Ok(())
            }
            Some(Form::Table(h)) => rock::shelf(mesh, at, &mut rng, h),
            None => Ok(()),
        }
    }

    fn plant(self, c: &Continent, mut put: impl FnMut(&'static str, u64, Place)) {
        let mut rng = Rng::new(self.seed ^ 0xDA77);
        let bed = self.water.bed;
        let deep = self.water.depth() > 18.;
        // The reef crest provides a second bed. Keep growth away from the
        // holes and the upward escape paths at both ends.
        if self.water.sea {
            if self.form == Some(Form::Channel) {
                for (i, (s, h)) in self.shoulders().enumerate() {
                    let p = s.position + Vec3::Y * (h - 0.09);
                    put(
                        if deep {
                            IVORY
                        } else if i % 3 == 0 {
                            KELP
                        } else if i % 2 == 0 {
                            FANS
                        } else {
                            PLATES
                        },
                        rng.next_u64(),
                        Place::new(p.x, p.y, p.z)
                            .with_scale(1.25)
                            .with_yaw_deg(s.yaw_degrees),
                    );
                }
            }
            let top = match self.form {
                Some(Form::Channel) => Some(6.21),
                Some(Form::Table(h)) => Some(h - 0.05),
                None => None,
            };
            if let Some(h) = top {
                let kind = if deep { IVORY } else { PLATES };
                put(
                    kind,
                    self.seed,
                    Place::new(bed.x, bed.y + h, bed.z)
                        .with_yaw_deg(self.yaw)
                        .with_scale(((self.water.depth() - h - 0.38) / 1.6).min(1.24)),
                );
            }
        }
        // Separate patches of growth and open sand. Prefer ghost fans
        // below the kelp zone. Rivers and lakes carry only rooted weed.
        let min = match self.form {
            Some(Form::Channel) => 10.4,
            Some(Form::Table(_)) => 5.3,
            None => 0.,
        };
        let clusters = if deep { 3 } else { 6 };
        for _ in 0..clusters {
            let (s, k) = rng.range([0., std::f32::consts::TAU]).sin_cos();
            let radius = rng.range([min, 13.]);
            let (x, z) = (bed.x + s * radius, bed.z + k * radius);
            let kind = if !self.water.sea || rng.chance(if deep { 0.1 } else { 0.48 }) {
                GRASS
            } else if deep {
                IVORY
            } else if rng.chance(0.35) {
                KELP
            } else if rng.chance(0.6) {
                FANS
            } else {
                PLATES
            };
            let (count, height) = match kind {
                GRASS => (8, 0.62),
                KELP => (3, 3.),
                IVORY => (1, 1.52),
                PLATES => (2, 1.3),
                _ => (2, 0.9),
            };
            for _ in 0..count {
                let (x, z) = (x + rng.range([-1., 1.]), z + rng.range([-1., 1.]));
                let Some(w) = water(c, x, z) else { continue };
                if w.sea != self.water.sea || flat::dist(bed, w.bed) < min || c.under_deck(x, z) {
                    continue;
                }
                let scale = rng.range([0.64, 1.35]).min((w.depth() - 0.35) / height);
                if scale < 0.44 {
                    continue;
                }
                let yaw = if kind == GRASS || kind == KELP {
                    rng.range([-30., 30.])
                } else {
                    rng.range([0., 360.])
                };
                put(
                    kind,
                    rng.next_u64(),
                    Place::new(x, w.bed.y, z)
                        .with_yaw_deg(yaw)
                        .with_scale(scale),
                );
            }
        }
    }
}

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) -> EngineResult<()> {
    let occupied =
        |x, z| land.building_clear(x, z) || land.pocket_clear(x, z) || land.habitat_clear(x, z);
    let mut groups = BTreeMap::new();
    let origin = Vec3::new(tile.centre().x, 0., tile.centre().y);
    let a = (tile.min() / CELL).floor().as_i64vec2();
    let b = (tile.max() / CELL).ceil().as_i64vec2();
    for i in a.x..b.x {
        for j in a.y..b.y {
            let (seed, p) = anchor(c.map.seed, i, j);
            if !tile.contains(p.x, p.y) {
                continue;
            }
            let Some(site) = survey(c, seed, p, &occupied) else {
                continue;
            };
            if site.form.is_some() {
                let layer = land
                    .roles
                    .get(c.scatter_region(p.x, p.y))
                    .copied()
                    .flatten()
                    .map(|r| r[CLIFF]);
                site.draw(groups.entry(layer).or_insert_with(Mesh::new), origin)?;
            }
            site.plant(c, |name, seed, place| {
                if let Some(model) = land.models.by_kind(name, seed) {
                    tile.place(model, place);
                }
            });
        }
    }
    for (layer, mut mesh) in groups {
        if let Some(texture) = layer.and_then(|id| land.rock_layers.get(id)) {
            texture.apply_triplanar(&mut mesh)?;
        }
        mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(271.));
        mesh.set_growth(Growth {
            moss: 0.23,
            lichen: 0.37,
            stains: 0.46,
        })?;
        tile.spawn_solid(mesh, Place::new(origin.x, 0., origin.z));
    }
    Ok(())
}

/// Schools occupy the corners between the four possible reef footprints.
/// Check the full swim and flight envelope, including the two shallow
/// ends of the ellipse, before choosing a common height for the group.
pub(crate) fn nursery(c: &Continent, i: i64, j: i64) -> Option<(u64, Water)> {
    let x = i as f32 * CELL;
    let z = j as f32 * CELL;
    let seed = hash3(c.map.seed ^ 0x501EA, i, j);
    let mut w = water(c, x, z)?;
    let level = w.level;
    if (w.sea && seed % 3 == 0) || protected(c, x, z, 4.) {
        return None;
    }
    for dx in [-3., 0., 3.] {
        for dz in [-3., 0., 3.] {
            let probe = water(c, x + dx, z + dz)?;
            w.bed.y = w.bed.y.max(probe.bed.y);
            w.level = w.level.min(probe.level);
            if (probe.level - level).abs() > 0.35 || probe.sea != w.sea {
                return None;
            }
        }
    }
    (w.depth() > 1.7).then_some((seed, w))
}

pub(crate) fn nearby(focus: Vec3) -> [i64; 2] {
    [
        (focus.x / CELL).round() as i64,
        (focus.z / CELL).round() as i64,
    ]
}
