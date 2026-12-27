//! Submerged habitat on the same streaming tiles as dry land. Locations
//! depend on the world grid, never on a camera, tile size or load order.
pub(crate) mod arch;
pub(crate) mod coral;
mod floor;
pub(super) use floor::spare_shadows;
mod formations;
pub(crate) mod forest;
pub(crate) mod lagoon;
mod garden;
pub(crate) mod night;
pub(crate) mod ship;
mod rock;
pub(crate) mod valley;
#[cfg(test)]
mod tests;

use super::{body, Footing, Land, ModelSets};
use crate::shallows::{kelp, quarter, reef, skin};
use engine::{glam::Vec2, prelude::*, stream::Tile};
use solvane_areas::{continent::Continent, noise::hash3, recipes::CLIFF};
use solvane_base::{flat, rng::Rng};
use std::collections::BTreeMap;

const TALUS: &str = "reef_talus";
const LEDGE: &str = "reef_ledge";
const GRASS: &str = "bed_grass";
const FANS: &str = "reef_fans";
const PLATES: &str = "reef_plates";
const KELP: &str = "reef_kelp";
const IVORY: &str = "reef_ivory";
const CELL: f32 = 32.;
const REACH: f32 = 11.;
const CHANNEL_DEPTH: f32 = 9.;
const SUNLIT_DEPTH: f32 = 18.;

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    for (kind, count, range, make) in [
        (GRASS, 3, 35., (|n| skin::blades(reef::grass(n)?, 0.45, 0.09)) as fn(u64) -> EngineResult<Mesh>),
        (TALUS, 3, 35., |n| {
            let mut stones = rock::talus(n)?;
            skin::rock(&mut stones)?;
            Ok(stones)
        }),
        (LEDGE, 4, 75., |n| {
            let mut block = rock::ledge(n)?;
            skin::rock(&mut block)?;
            Ok(block)
        }),
        (FANS, 4, 51., |n| skin::coral(reef::outcrop(n)?)),
        (IVORY, 1, 50., |_| skin::coral(kelp::fan()?)),
    ] {
        let mut variants = vec![];
        for seed in 1..=count {
            let mesh = make(seed)?;
            let footing = match kind {
                TALUS => body::made(&mesh, 0.4),
                LEDGE => body::grown(&mesh, 1),
                _ => Footing::None,
            };
            variants.push((vec![LodLevel::new(mesh, range)], footing));
        }
        out.push((kind.into(), true, variants));
    }
    // The two that stand in thickets have lighter shapes for farther off.
    let set = |make: &dyn Fn(u64) -> EngineResult<Vec<LodLevel>>, body: fn(&Mesh) -> Footing| {
        let one = |n| {
            let levels = make(n)?;
            let footing = body(&levels[1].mesh);
            Ok((levels, footing))
        };
        (1..=3).map(one).collect::<EngineResult<Vec<_>>>()
    };
    let plates = set(&|n| {
        let near = skin::coral(reef::plates(n)?)?;
        let (middle, far) = (near.simplified(0.4), near.simplified(0.16));
        Ok(vec![LodLevel::new(near, 11.), LodLevel::new(middle, 26.), LodLevel::new(far, 55.)])
    }, |mesh| body::grown(mesh, 3))?;
    out.push((PLATES.into(), true, plates));
    let tufts = set(&|n| {
        [(20, 11.), (8, 26.), (4, 56.)]
            .into_iter()
            .map(|(cuts, until)| Ok(LodLevel::new(skin::blades(kelp::tuft(n, cuts)?, 2.9, 0.42)?, until)))
            .collect()
    }, |_| Footing::None)?;
    out.push((KELP.into(), true, tufts));
    formations::prepare(out)?;
    arch::prepare(out)?;
    coral::prepare(out)?;
    forest::prepare(out)?;
    night::prepare(out)?;
    ship::prepare(out)?;
    floor::prepare(out)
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

/// Do a great reef or the rocks of a kelp forest stand this near? The blocks
/// and slabs that the land lays on steep ground keep off.
pub(super) fn own_rock_near(c: &Continent, x: f32, z: f32) -> bool {
    coral::near(c, x, z) || c.kelp(x, z).is_some() || c.vale(x, z).is_some() || c.trough(x, z).is_some() || c.shoal(x, z).is_some_and(|s| s.share > 0.1)
}

/// Respect the authored water columns, including the ascent at the bell,
/// the diver's first trip out from the beach, and the siphon route.
fn protected(c: &Continent, x: f32, z: f32, radius: f32) -> bool {
    let toll = quarter::bell_at(c).map(quarter::toll::middle);
    let gate = quarter::toll::REACH_M + radius;
    near_find(c, x, z, |_| 22. + radius) || toll.is_some_and(|t| flat::dist(t, [x, z]) < gate) || reserved(c, x, z, radius)
}

fn near_find(c: &Continent, x: f32, z: f32, room_m: impl Fn(&str) -> f32) -> bool {
    c.map.id == "veridia"
        && solvane_rules::quests::dives::finds()
            .iter()
            .any(|f| f.wet && flat::dist(f.at, [x, z]) < room_m(&f.kind))
}

/// What the land above keeps for itself (decks, dungeons, roads and places),
/// and the great reefs, the forests of kelp, the lagoons, the valleys
/// behind a gate and those of the whales, which grow their own.
fn reserved(c: &Continent, x: f32, z: f32, radius: f32) -> bool {
    c.under_deck(x, z)
        || coral::holds(c, x, z)
        || forest::holds(c, x, z)
        || lagoon::holds(c, x, z)
        || arch::holds(c, x, z)
        || valley::holds(c, x, z)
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
    let rate = if w.sea && w.depth() > SUNLIT_DEPTH {
        let n = solvane_areas::noise::fbm2(c.map.seed ^ 0x5EAF, w.bed.x / 144., w.bed.z / 144., 2);
        (0.25 + 0.62 * n).clamp(0.08, 0.70)
    } else {
        0.61
    };
    if w.depth() < 3. || !rng.chance(rate) {
        return None;
    }
    let channel = w.depth() >= CHANNEL_DEPTH && rng.chance(0.38);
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
    survey_water(c, seed, water(c, p.x, p.y)?, occupied)
}

fn survey_water(
    c: &Continent,
    seed: u64,
    w: Water,
    occupied: &impl Fn(f32, f32) -> bool,
) -> Option<Site> {
    let p = w.bed;
    let own = coral::within(c, p.x, p.z, 11.)
        || forest::within(c, p.x, p.z, 11.)
        || lagoon::within(c, p.x, p.z, 11.)
        || arch::within(c, p.x, p.z, 11.)
        || valley::within(c, p.x, p.z, 11.);
    if own || protected(c, p.x, p.z, 2.) || occupied(p.x, p.z) {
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
}

impl Site {
    /// The skin of a formation in a lake, around `origin`. It stays smooth:
    /// only the sea breaks its rock into blocks.
    fn draw(self, form: Form, mesh: &mut Mesh, origin: Vec3) -> EngineResult<()> {
        let mut rng = Rng::new(self.seed);
        let blocks = &mut vec![];
        let at = Place { position: self.water.bed - origin, yaw_degrees: self.yaw, ..Place::default() };
        match form {
            Form::Channel => {
                rock::channel(mesh, blocks, at, &mut rng, false)?;
                for (mut shoulder, h) in self.shoulders() {
                    shoulder.position -= origin;
                    rock::shelf(mesh, blocks, shoulder, &mut rng, h)?;
                }
                Ok(())
            }
            Form::Table(h) => rock::shelf(mesh, blocks, at, &mut rng, h),
        }
    }
}

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) -> EngineResult<()> {
    let occupied =
        |x, z| land.building_clear(x, z) || land.pocket_clear(x, z) || land.habitat_clear(x, z);
    // The sea's rock is shared models, a lake's a skin of its own per tile.
    let mut rocks = vec![];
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
            if site.water.sea {
                let (laid, blocks) = site.lay()?;
                for r in &laid {
                    if let Some(model) = land.models.by_kind(r.kind, r.variant) {
                        tile.place(model, r.place);
                    }
                }
                rocks.extend(laid);
                for (k, block) in blocks.into_iter().enumerate() {
                    if let Some(model) = land.models.by_kind(LEDGE, seed.wrapping_add(k as u64)) {
                        land.stand(tile, model, block);
                    }
                }
            } else if let Some(form) = site.form {
                let layer = land
                    .roles
                    .get(c.scatter_region(p.x, p.y))
                    .copied()
                    .flatten()
                    .map(|r| r[CLIFF]);
                site.draw(form, groups.entry(layer).or_insert_with(Mesh::new), origin)?;
            }
            site.plant(c, |name, seed, place| {
                if let Some(model) = land.models.by_kind(name, seed) {
                    land.stand(tile, model, place);
                }
            });
        }
    }
    for (layer, mut mesh) in groups {
        // A lake's rock keeps the region's own.
        match layer {
            Some(id) => {
                if let Some(texture) = land.rock_layers.get(id) {
                    texture.apply_triplanar(&mut mesh)?;
                }
            }
            None => skin::rock(&mut mesh)?,
        }
        formations::finish(&mut mesh)?;
        tile.spawn_solid(mesh, Place::new(origin.x, 0., origin.z));
    }
    let at = Place::new(origin.x, 0., origin.z);
    if let Some(body) = formations::body(&rocks, at)? {
        tile.add_solid_mesh(body, at);
    }
    let own = |x, z| coral::holds(c, x, z) || forest::holds(c, x, z) || lagoon::holds(c, x, z) || arch::holds(c, x, z) || valley::holds(c, x, z);
    floor::stream(land, c, tile, &|x, z| !occupied(x, z) && !own(x, z));
    coral::stream(land, c, tile);
    forest::stream(land, c, tile);
    lagoon::stream(land, c, tile);
    arch::stream(land, c, tile);
    valley::stream(land, c, tile);
    night::stream(land, c, tile);
    ship::stream(land, c, tile);
    super::sea_stacks::stream(land, c, tile);
    Ok(())
}

/// A pair of buttonfish can forage in each entrance. Use the same
/// surveyed shelf as the terrain, even when the swimmer approaches from
/// outside the loaded tiles. This runs on the nearby shoals worker.
pub(crate) fn feeding_spots(c: &Continent, i: i64, j: i64) -> Option<[Vec3; 2]> {
    let (seed, p) = anchor(c.map.seed, i, j);
    // Avoid a full footing survey for shoals in lakes, surf and deep sea.
    let w = water(c, p.x, p.y)?;
    if !w.sea || !(CHANNEL_DEPTH..=SUNLIT_DEPTH).contains(&w.depth()) {
        return None;
    }
    let site = survey_water(c, seed, w, &|_, _| false)?;
    if site.form != Some(Form::Channel) {
        return None;
    }
    let bed = site.water.bed;
    let frame = flat::Frame::new(bed, site.yaw);
    Some([-1., 1.].map(|sign| {
        let [x, z] = frame.to_world([0., sign * 8.15]);
        Vec3::new(x, bed.y + 2.37, z)
    }))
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
    // Fish may pass over a find. The drowned street has a school of its own.
    let find = near_find(c, x, z, |kind| if kind == "bell" { 24. } else { 5. });
    if (w.sea && seed % 5 == 0) || find || reserved(c, x, z, 4.) {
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
