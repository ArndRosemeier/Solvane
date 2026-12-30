//! What covers the sea floor between the reefs: meadows of sea grass with
//! bare lanes between them, single coral heads on half-buried stones, shells
//! and rubble, and now and then something a ship lost.
//!
//! The ground decides, not the reef sites: slow noise over the whole sea says
//! where a meadow or a field of coral heads lies, and every cell of the
//! lattice adds its own small things. The references and what they teach are
//! in `calibration/seabed`.
mod life;

use super::*;
use crate::shallows::quarter::{ruins, toll};
use crate::land::strand::{self, DRIFTWOOD, HULK, SHELLS, SHINGLE, TIMBER};
use solvane_areas::noise::fbm2;

pub(super) const MEADOW: &str = "bed_meadow";
pub(super) const HEAD: &str = "bed_heads";
pub(super) const WHIPS: &str = "bed_whips";
pub(super) const CRAWLERS: &str = "bed_crawlers";

/// The lattice of the small things, m.
const PATCH: f32 = 4.;
/// One old hull at most in each square of this side, m.
const WRECKS: f32 = 224.;
const SALT: u64 = 0xF1_00_12;
/// Sea grass keeps out of the breakers and stops where the light does.
const MEADOW_DEPTH: [f32; 2] = [1.7, 19.];

/// Sea grass and what crawls in it stay out of the sun's shadow maps, and the
/// great reefs' corals, the coral heads, the plates and the low kelp do from
/// some way off: under the dancing light nobody misses their shadows, and they
/// are many.
pub(in crate::land) fn spare_shadows(world: &mut World, name: &str, set: LodId) -> EngineResult<()> {
    let kept = if [MEADOW, CRAWLERS, GRASS].contains(&name) {
        0
    } else if [HEAD, PLATES, KELP].contains(&name) {
        1
    } else {
        coral::shadowed(name).or_else(|| forest::shadowed(name)).or_else(|| night::shadowed(name)).or_else(|| ship::shadowed(name)).unwrap_or(usize::MAX)
    };
    for level in world.lod_levels(set)?.into_iter().skip(kept) {
        world.set_casts_shadow(level, false)?;
    }
    Ok(())
}

/// Every model of the floor that only the floor uses. The shells, pebbles
/// and wood are those of the tide line.
pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    let set = |count: u64, make: &dyn Fn(u64) -> EngineResult<Vec<LodLevel>>, body: fn(&Mesh) -> Footing| {
        let one = |k| {
            let levels = make(k)?;
            let footing = body(&levels[0].mesh);
            Ok((levels, footing))
        };
        (0..count).map(one).collect::<EngineResult<Vec<_>>>()
    };
    let soft = |_: &Mesh| Footing::None;
    out.push((
        MEADOW.into(),
        true,
        set(3, &|k| {
            Ok(vec![
                LodLevel::new(skin::blades(life::meadow(k, 0)?, 0.5, 0.1)?, 9.),
                LodLevel::new(skin::blades(life::meadow(k, 1)?, 0.5, 0.1)?, 24.),
                LodLevel::new(skin::blades(life::meadow(k, 2)?, 0.5, 0.1)?, 46.),
            ])
        }, soft)?,
    ));
    for (kind, count, make, body) in [
        (HEAD, 5, life::head as fn(u64) -> EngineResult<Mesh>, (|mesh| body::grown(mesh, 5)) as fn(&Mesh) -> Footing),
        (WHIPS, 3, life::whips, soft),
    ] {
        out.push((
            kind.into(),
            true,
            set(count, &|k| {
                let mesh = skin::coral(make(k)?)?;
                let far = mesh.simplified(0.45);
                Ok(vec![LodLevel::new(mesh, 17.), LodLevel::new(far, 52.)])
            }, body)?,
        ));
    }
    out.push((
        CRAWLERS.into(),
        true,
        set(3, &|k| Ok(vec![LodLevel::new(life::crawlers(k)?, 24.)]), soft)?,
    ));
    Ok(())
}

/// How far from a dive's find the floor stays bare: what is to be found lies
/// open, and the domes, the wreck and the drowned street dress themselves.
fn bare_m(find: &solvane_rules::quests::dives::Find) -> f32 {
    match (find.kind.as_str(), find.id.as_str()) {
        ("bell", _) => 3.6,
        ("dome", _) => 4.1,
        (_, "coast/wreck") => 4.6,
        _ => 1.5,
    }
}

/// What keeps a piece of the floor bare: the finds and the reefs of rock.
/// Asked once for a tile.
struct Bare {
    rounds: Vec<([f32; 2], f32)>,
    /// The bell of the drowned street. Its street, houses and square dress
    /// themselves.
    bell: Option<[f32; 2]>,
}

impl Bare {
    fn over(c: &Continent, min: Vec2, max: Vec2, free: &dyn Fn(f32, f32) -> bool) -> Self {
        let mut out = Self { rounds: vec![], bell: None };
        let (a, b) = lattice(min - REACH, max + REACH, CELL);
        for i in a.x..b.x {
            for j in a.y..b.y {
                let (seed, p) = anchor(c.map.seed, i, j);
                let form = survey(c, seed, p, &|x, z| !free(x, z)).and_then(|s| s.form);
                if let Some(form) = form {
                    let foot = if form == Form::Channel { 9.4 } else { 3.6 };
                    out.rounds.push((p.to_array(), foot));
                }
            }
        }
        if c.map.id != "veridia" {
            return out;
        }
        for f in solvane_rules::quests::dives::finds().iter().filter(|f| f.wet) {
            let [x, z] = f.at;
            if x < min.x - 36. || x > max.x + 24. || z < min.y - 24. || z > max.y + 24. {
                continue;
            }
            out.rounds.push((f.at, bare_m(f)));
            if f.kind == "bell" {
                out.bell = Some(f.at);
                out.rounds.push((toll::middle(f.at), toll::REACH_M));
            }
        }
        out
    }

    fn at(&self, x: f32, z: f32, radius: f32) -> bool {
        self.rounds.iter().any(|(at, r)| flat::dist(*at, [x, z]) < r + radius)
            || self.bell.is_some_and(|[bx, bz]| {
                let (dx, dz) = (x - bx, z - bz);
                (dx + 0.5).abs() < 12.5 + radius && dz > -20. - radius && dz < 8. + radius
            })
    }
}

/// What the floor is like at a place: how much grass and how many coral
/// heads it bears, 0 to 1. Both leave bare sand between them.
fn mood(seed: u64, x: f32, z: f32) -> [f32; 2] {
    let wide = |salt: u64, m: f32| fbm2(seed ^ SALT ^ salt, x / m, z / m, 2);
    let meadow = wide(1, 34.);
    let edge = 0.35 * fbm2(seed ^ SALT, x / 6.5, z / 6.5, 2);
    let heads = wide(2, 27.) - 0.35 * meadow;
    [
        solvane_base::ease::smoothstep(-0.12, 0.34, meadow + edge),
        solvane_base::ease::smoothstep(-0.05, 0.5, heads + edge),
    ]
}

/// The land's own name for a growth of the drowned street.
fn growing(kind: ruins::Growing) -> &'static str {
    use ruins::Growing::*;
    match kind {
        Grass => GRASS,
        Fan => FANS,
        Plates => PLATES,
        Kelp => KELP,
        Head => HEAD,
        Meadow => MEADOW,
        Shells => SHELLS,
        Rubble => SHINGLE,
    }
}

/// The cells of a lattice of `m` metres between two corners.
pub(super) fn lattice(min: Vec2, max: Vec2, m: f32) -> (engine::glam::I64Vec2, engine::glam::I64Vec2) {
    ((min / m).floor().as_i64vec2(), (max / m).ceil().as_i64vec2())
}

/// One spot in every cell of the world's own lattice of `side` metres that lies
/// between `min` and `max`, with dice of its own: whoever asks for a piece of
/// it gets the same spots. `within` is the part of a cell its spot may fall in
/// (0 to 1), `salt` tells the lattices of one place apart.
pub(super) fn strew(
    [min, max]: [Vec2; 2],
    (side, salt): (f32, u64),
    within: [f32; 2],
    seed: u64,
    mut lay: impl FnMut(Vec2, &mut Rng),
) {
    let (a, b) = lattice(min, max, side);
    for i in a.x - 1..=b.x {
        for j in a.y - 1..=b.y {
            let mut rng = Rng::new(hash3(seed ^ (salt << 40), i, j));
            let p = Vec2::new(i as f32 + rng.range(within), j as f32 + rng.range(within)) * side;
            if p.x >= min.x && p.x < max.x && p.y >= min.y && p.y < max.y {
                lay(p, &mut rng);
            }
        }
    }
}

/// Is there `any` of something in one of eight directions, `reach` metres from
/// a spot?
pub(super) fn round_about(x: f32, z: f32, reach: f32, any: impl Fn(f32, f32) -> bool) -> bool {
    (0..8).any(|i| {
        let to = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * reach;
        any(x + to.x, z + to.y)
    })
}

/// Stands what a place grows on its tile, each with its body.
pub(super) fn stand_on<'a>(land: &'a Land, tile: &'a mut Tile) -> impl FnMut(&'static str, u64, Place) + 'a {
    move |kind, key, at| {
        if let Some(model) = land.models.by_kind(kind, key) {
            land.stand(tile, model, at);
        }
    }
}

/// Strew the floor between `min` and `max`. `free` says where nothing else
/// stands. Everything hangs on the world's own lattice: whoever asks for a
/// piece of it gets the same floor.
pub(super) fn lay(
    c: &Continent,
    min: Vec2,
    max: Vec2,
    free: &dyn Fn(f32, f32) -> bool,
    put: &mut dyn FnMut(&'static str, u64, Place),
) {
    // No sea anywhere near: most of the land's tiles end here.
    let mid = (min + max) * 0.5;
    if c.coast_distance(mid.x, mid.y) > (max - min).length() * 0.5 + 40. && !fresh(c, min, max) {
        return;
    }
    let bare = Bare::over(c, min, max, free);
    let floor = Floor { c, free, bare };
    let mut put = |kind, key, at: Place| {
        let p = at.position;
        if p.x >= min.x && p.x < max.x && p.z >= min.y && p.z < max.y {
            put(kind, key, at);
        }
    };
    // (A thing may lie a little outside its cell: look one cell further.)
    let (a, b) = lattice(min, max, PATCH);
    for i in a.x - 1..=b.x {
        for j in a.y - 1..=b.y {
            floor.cell(i, j, &mut put);
        }
    }
    if let Some(bed) = floor.bare.bell {
        let street = ruins::growth(&|x, z| c.height(x, z), Vec3::new(bed[0], c.height(bed[0], bed[1]), bed[1]));
        let [x, z] = toll::at(bed);
        let gate = toll::growth(&|x, z| c.drawn_height(x, z), Vec3::new(x, c.drawn_height(x, z), z));
        for (kind, key, at) in street.into_iter().chain(gate) {
            if let Some(w) = water(c, at.position.x, at.position.z) {
                if at.position.y + at.scale < w.level - 0.4 {
                    put(growing(kind), key, at);
                }
            }
        }
    }
    let (a, b) = lattice(min, max, WRECKS);
    for i in a.x..b.x {
        for j in a.y..b.y {
            floor.hull(i, j, &mut put);
        }
    }
}

/// Is there a lake in the tile? Nine looks are enough for one worth planting.
fn fresh(c: &Continent, min: Vec2, max: Vec2) -> bool {
    (0..9).any(|k| {
        let t = Vec2::new((k % 3) as f32, (k / 3) as f32) * 0.4 + 0.1;
        let p = min + (max - min) * t;
        water(c, p.x, p.y).is_some()
    })
}

struct Floor<'a> {
    c: &'a Continent,
    free: &'a dyn Fn(f32, f32) -> bool,
    bare: Bare,
}

impl Floor<'_> {
    /// The water over a spot where something `radius` wide may lie.
    fn open(&self, p: Vec2, radius: f32) -> Option<Water> {
        let c = self.c;
        let w = water(c, p.x, p.y)?;
        let taken = self.bare.at(p.x, p.y, radius)
            || !(self.free)(p.x, p.y)
            || c.under_deck(p.x, p.y)
            || c.dungeon_at(p.x, p.y).is_some()
            || c.flood_level(p.x, p.y).is_some()
            || c.road_at(p.x, p.y).is_some_and(|r| r.distance < radius + r.width_m * 0.5);
        (!taken).then_some(w)
    }

    fn cell(&self, i: i64, j: i64, put: &mut dyn FnMut(&'static str, u64, Place)) {
        let c = self.c;
        let seed = c.map.seed;
        let corner = Vec2::new(i as f32, j as f32) * PATCH;
        let mid = corner + PATCH * 0.5;
        let Some(here) = self.open(mid, 0.) else { return };
        let mut rng = Rng::new(hash3(seed ^ SALT, i, j));
        let depth = here.depth();
        let [grass, heads] = mood(seed, mid.x, mid.y);
        let lit = depth > MEADOW_DEPTH[0] && depth < MEADOW_DEPTH[1];
        let mut lay = |rng: &mut Rng, kind: &'static str, radius: f32, size: [f32; 2], sunk: f32| {
            let p = corner + Vec2::new(rng.f32(), rng.f32()) * PATCH;
            let (size, key) = (rng.range(size), rng.next_u64());
            // Blades stream with the current: a patch of them turns little.
            let turn = if kind == MEADOW { 24. } else { 180. };
            let yaw = rng.range([-turn, turn]);
            let Some(w) = self.open(p, radius * size) else { return };
            if w.sea != here.sea || w.depth() < 0.5 + size {
                return;
            }
            put(kind, key, strand::rest(c, p, yaw, size, sunk));
        };
        if lit {
            // Lakes grow it too, thinner.
            let much = grass * if here.sea { 4.4 } else { 2.2 };
            for _ in 0..(much + rng.f32()) as u32 {
                lay(&mut rng, MEADOW, 0.9, [0.75, 1.3], 0.03);
            }
        }
        if !here.sea {
            if rng.chance(0.012) {
                lay(&mut rng, DRIFTWOOD, 1.6, [0.7, 1.2], 0.09);
            }
            return;
        }
        // Coral wants light and rubble gathers round it. Below, whips and
        // pens stand on the open mud.
        if depth > 1.9 {
            let kind = if depth < SUNLIT_DEPTH { HEAD } else { WHIPS };
            for _ in 0..(0.12 + 1.5 * heads + rng.f32()) as u32 {
                lay(&mut rng, kind, 0.6, [0.6, 1.45], 0.04);
            }
        }
        // Slabs of dead reef lie among the heads and give the sand an edge.
        if depth > 1.4 && rng.f32() < 0.05 + 0.3 * heads {
            lay(&mut rng, TALUS, 1.1, [0.5, 1.05], 0.02);
        }
        if rng.f32() < 0.2 + 0.5 * heads {
            lay(&mut rng, SHINGLE, 0.8, [0.9, 1.9], 0.);
        }
        if rng.f32() < 0.42 - 0.25 * grass {
            lay(&mut rng, SHELLS, 0.7, [0.9, 1.7], 0.);
        }
        if rng.f32() < 0.17 {
            lay(&mut rng, CRAWLERS, 0.6, [0.8, 1.3], 0.);
        }
        if rng.chance(0.007) {
            lay(&mut rng, TIMBER, 1.2, [0.9, 1.4], 0.05);
        } else if rng.chance(0.006) {
            lay(&mut rng, DRIFTWOOD, 1.6, [0.75, 1.3], 0.12);
        }
    }

    /// An old hull, half taken by the sand, in every third square or so.
    fn hull(&self, i: i64, j: i64, put: &mut dyn FnMut(&'static str, u64, Place)) {
        let mut rng = Rng::new(hash3(self.c.map.seed ^ SALT ^ 0x511B, i, j));
        if !rng.chance(0.4) {
            return;
        }
        let p = Vec2::new(i as f32 + rng.range([0.1, 0.9]), j as f32 + rng.range([0.1, 0.9])) * WRECKS;
        let yaw = rng.range([0., 360.]);
        let Some(w) = self.open(p, 5.).filter(|w| w.sea && (3.4..26.).contains(&w.depth())) else {
            return;
        };
        // Level sand under the whole keel.
        let frame = flat::Frame::new([p.x, p.y], yaw);
        let level = [[3.6, 0.], [-3.6, 0.], [0., 3.6], [0., -3.6]].iter().all(|at| {
            let [x, z] = frame.to_world(*at);
            self.open(Vec2::new(x, z), 1.).is_some_and(|o| (o.bed.y - w.bed.y).abs() < 0.8)
        });
        if level {
            put(HULK, 0, strand::rest(self.c, p, yaw, 1., 0.12));
        }
    }
}

/// The floor of one tile of the streamed land.
pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile, free: &dyn Fn(f32, f32) -> bool) {
    lay(c, tile.min(), tile.max(), free, &mut |kind, key, at| {
        let Some(model) = land.models.by_kind(kind, key) else { return };
        land.stand(tile, model, at);
    });
}
