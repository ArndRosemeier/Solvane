//! What the sea leaves on a sandy shore: a line of weed where the last high
//! water stood, with shells, pebbles and sticks caught in it, and an older,
//! thinner line higher up, where the storms carried driftwood.
//!
//! The lines are contours of the beach itself, so they bend round every horn
//! and hollow of the sand and never leave it. The references and what they
//! teach are in `calibration/strand`.
mod finds;

use super::{Footing, ModelSets};
use engine::{
    glam::{EulerRot, Mat3},
    prelude::*,
};
use solvane_areas::{
    continent::Continent,
    noise::{fbm2, hash3, Rng},
};

const WEED: &str = "strand_weed";
const SHELLS: &str = "strand_shells";
const SHINGLE: &str = "strand_shingle";
const STICKS: &str = "strand_sticks";
const DRIFTWOOD: &str = "strand_driftwood";
const TIMBER: &str = "strand_timber";
const HULK: &str = "strand_hulk";

/// The lattice the lines are traced on, m.
const CELL: f32 = 4.;
/// How far inland the sand can reach, and how far out dry sand can lie, m.
const INLAND: [f32; 2] = [-22., 60.];
/// Nothing heavy washes up against a hull.
const HULK_ROOM_M: f32 = 6.;
const SALT: u64 = 0x57_4A1D;

/// Old hulls on Salvage Beach: metres from the place on the map, and which
/// way the keel lies.
const HULKS: [([f32; 2], f32); 2] = [([43., -62.], 79.), ([14., 52.], 41.)];

/// Every find as made. One steps over all of them but a hulk (`hulk_solids`).
pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    for (kind, count) in [
        (WEED, 4),
        (SHELLS, 4),
        (SHINGLE, 3),
        (STICKS, 3),
        (DRIFTWOOD, 4),
        (TIMBER, 3),
        (HULK, 1),
    ] {
        let variants = (0..count)
            .map(|k| variant(kind, k))
            .collect::<EngineResult<Vec<_>>>()?;
        out.push((kind.into(), true, variants));
    }
    Ok(())
}

fn variant(kind: &str, k: u64) -> EngineResult<(Vec<LodLevel>, Footing)> {
    let near = |mesh: Mesh, range: f32| (vec![LodLevel::new(mesh, range)], Footing::None);
    Ok(match kind {
        WEED => (
            vec![
                LodLevel::new(finds::weed(k, true)?, 34.),
                LodLevel::new(finds::weed(k, false)?, 190.),
            ],
            Footing::None,
        ),
        SHELLS => near(finds::shells(k)?, 27.),
        SHINGLE => near(finds::shingle(k)?, 38.),
        STICKS => near(finds::sticks(k)?, 48.),
        DRIFTWOOD => {
            let mesh = finds::driftwood(k)?;
            let far = mesh.simplified(0.3);
            (
                vec![LodLevel::new(mesh, 45.), LodLevel::new(far, 210.)],
                Footing::None,
            )
        }
        TIMBER => near(finds::timber(k)?, 90.),
        _ => {
            let mesh = finds::hulk(k)?;
            let far = mesh.simplified(0.35);
            (
                vec![LodLevel::new(mesh, 80.), LodLevel::new(far, 420.)],
                Footing::None,
            )
        }
    })
}

/// Where the high water of a line stood at (x, z), m over the sea. The swash
/// of the biggest waves ends just under the lower one.
fn stood(seed: u64, line: usize, x: f32, z: f32) -> f32 {
    let wander = fbm2(seed ^ (SALT + line as u64), x / 9., z / 9., 2);
    [0.84, 1.13][line] + [0.07, 0.09][line] * wander
}

/// The piece of a contour through one cell: `f` is the height over the line
/// at its corners, going round. (Saddles give their first crossing.)
fn crossing(corners: [Vec2; 4], f: [f32; 4]) -> Option<[Vec2; 2]> {
    let mut cuts = (0..4).filter_map(|i| {
        let j = (i + 1) % 4;
        ((f[i] < 0.) != (f[j] < 0.)).then(|| corners[i].lerp(corners[j], f[i] / (f[i] - f[j])))
    });
    Some([cuts.next()?, cuts.next()?]).filter(|[a, b]| a.distance(*b) > 0.4)
}

/// Lay the finds of the land between `min` and `max`: each one goes to
/// `put` with its kind, its number and its place. `free` says where nothing
/// else stands. Cells lie on one lattice for the whole world, so whoever
/// asks for a piece of it gets the same finds.
pub fn lay(
    c: &Continent,
    min: Vec2,
    max: Vec2,
    free: &dyn Fn(f32, f32) -> bool,
    put: &mut dyn FnMut(&'static str, u64, Place),
) {
    let a = (min / CELL).floor().as_i64vec2();
    let b = (max / CELL).ceil().as_i64vec2();
    let strand = Strand {
        c,
        free,
        sea: c.map.frame.sea_level_m,
    };
    let inside = |p: Vec3| p.x >= min.x && p.x < max.x && p.z >= min.y && p.z < max.y;
    let mut put = |kind, key, at: Place| {
        if inside(at.position) {
            put(kind, key, at);
        }
    };
    // (A find may lie a little outside its cell: look one cell further.)
    for i in a.x - 1..=b.x {
        for j in a.y - 1..=b.y {
            strand.cell(i, j, &mut put);
        }
    }
    strand.hulks(&mut put);
}

struct Strand<'a> {
    c: &'a Continent,
    free: &'a dyn Fn(f32, f32) -> bool,
    sea: f32,
}

impl Strand<'_> {
    fn cell(&self, i: i64, j: i64, put: &mut dyn FnMut(&'static str, u64, Place)) {
        let c = self.c;
        let corner = Vec2::new(i as f32, j as f32) * CELL;
        let mid = corner + CELL * 0.5;
        if !(INLAND[0]..INLAND[1]).contains(&c.coast_distance(mid.x, mid.y))
            || !self.washes_pale(mid)
        {
            return;
        }
        let corners = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|d| corner + d * CELL);
        let heights = corners.map(|p| c.height(p.x, p.y) - self.sea);
        let seed = c.map.seed;
        for line in 0..2 {
            let over =
                std::array::from_fn(|k| heights[k] - stood(seed, line, corners[k].x, corners[k].y));
            if let Some(run) = crossing(corners, over) {
                let mut rng = Rng::new(hash3(seed ^ SALT.rotate_left(line as u32 * 9), i, j));
                self.dress(line, run, &mut rng, put);
            }
        }
    }

    /// Pale sand and gravel gather finds. Fen silt, ash and cinders have
    /// their own shores.
    fn washes_pale(&self, p: Vec2) -> bool {
        let recipe = self
            .c
            .recipes
            .recipes
            .get(self.c.scatter_region(p.x, p.y))
            .and_then(|r| r.as_ref());
        recipe.is_none_or(|r| r.ground.beach.as_ref().is_none_or(|b| b.set == "gravel"))
    }

    /// One piece of a line, from `a` to `b`.
    fn dress(
        &self,
        line: usize,
        [a, b]: [Vec2; 2],
        rng: &mut Rng,
        put: &mut dyn FnMut(&'static str, u64, Place),
    ) {
        let seed = self.c.map.seed ^ SALT;
        let run = b - a;
        let long = run.length();
        let along = run / long;
        let across = along.perp();
        let heading = (-along.y).atan2(along.x).to_degrees();
        // How thick the weed lies hereabouts: heaps, thin stretches, gaps.
        let heaped = |p: Vec2| {
            let far = fbm2(seed ^ line as u64, p.x / 21., p.y / 21., 2);
            let near = fbm2(seed ^ 0x9 ^ line as u64, p.x / 5., p.y / 5., 2);
            [0.46, 0.14][line] + 1.2 * far + 0.9 * near
        };
        // One find up to `off` metres beside the line and turned up to `turn`
        // degrees out of it.
        let mut lay = |rng: &mut Rng, kind, p: Vec2, off: f32, turn: f32, size: [f32; 2]| {
            let p = p + across * rng.range([-off, off]);
            let yaw = heading + rng.range([-turn, turn]);
            let size = rng.range(size);
            let sunk = if kind == DRIFTWOOD { 0.07 } else { 0. };
            if [DRIFTWOOD, TIMBER].contains(&kind)
                && self.hulls().any(|(at, _)| at.distance(p) < HULK_ROOM_M)
            {
                return;
            }
            if let Some(at) = self.on_sand(p, yaw, size, sunk) {
                put(kind, rng.next_u64(), at);
            }
        };
        let steps = (long / 0.8).round().max(1.) as u32;
        for k in 0..steps {
            let p = a + along * long * (k as f32 + rng.range([0.2, 0.8])) / steps as f32;
            let much = heaped(p);
            if rng.f32() < much {
                let full = 0.45 * much.clamp(0., 1.);
                lay(rng, WEED, p, 0.42, 38., [0.45 + full, 0.95 + full]);
            }
            // The backwash leaves some of it lower down.
            if line == 0 && rng.chance(0.13) {
                lay(rng, WEED, p, 2.6, 90., [0.35, 0.6]);
            }
            if rng.chance([0.5, 0.26][line]) {
                lay(rng, SHELLS, p, 1.5, 180., [0.8, 1.2]);
            }
            if rng.f32() < 1.5 * fbm2(seed ^ 0x51, p.x / 15., p.y / 15., 2) {
                lay(rng, SHINGLE, p, 1.7, 180., [0.85, 1.3]);
            }
            if rng.f32() < 0.06 + 0.12 * much {
                lay(rng, STICKS, p, 0.8, 50., [0.75, 1.25]);
            }
            // Heavy wood comes in on the storms.
            if rng.chance([0.006, 0.034][line]) {
                lay(rng, DRIFTWOOD, p, 1.1, 42., [0.75, 1.3]);
            } else if rng.chance([0.008, 0.02][line]) {
                lay(rng, TIMBER, p, 1., 70., [0.85, 1.15]);
            }
        }
    }

    /// Flat on the sand at `p`, or nothing where there is none to lie on.
    fn on_sand(&self, p: Vec2, yaw: f32, size: f32, sunk: f32) -> Option<Place> {
        let c = self.c;
        let h = c.height(p.x, p.y);
        if h < self.sea + 0.42 || c.beach(p.x, p.y, h, 0.) < 0.5 || !(self.free)(p.x, p.y) {
            return None;
        }
        if c.road_at(p.x, p.y)
            .is_some_and(|r| r.distance < r.width_m * 0.5 + 0.6)
        {
            return None;
        }
        let d = 0.6;
        let fall = |v: Vec2| {
            (c.drawn_height(p.x + v.x, p.y + v.y) - c.drawn_height(p.x - v.x, p.y - v.y)) / (2. * d)
        };
        let up = Vec3::new(-fall(Vec2::X * d), 1., -fall(Vec2::Y * d)).normalize();
        let ahead = Quat::from_rotation_y(yaw.to_radians()) * Vec3::X;
        let side = ahead.cross(up).normalize();
        let (yaw, pitch, roll) =
            Quat::from_mat3(&Mat3::from_cols(up.cross(side), up, side)).to_euler(EulerRot::YXZ);
        Some(Place {
            position: Vec3::new(p.x, c.drawn_height(p.x, p.y), p.y) - up * sunk * size,
            yaw_degrees: yaw.to_degrees(),
            pitch_degrees: pitch.to_degrees(),
            roll_degrees: roll.to_degrees(),
            scale: size,
            ..Place::default()
        })
    }

    fn hulls(&self) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        let beach = self.c.map.places.iter().find(|p| p.id == "salvage_beach");
        beach
            .into_iter()
            .flat_map(|b| HULKS.map(|(off, yaw)| (Vec2::from(b.at) + Vec2::from(off), yaw)))
    }

    fn hulks(&self, put: &mut dyn FnMut(&'static str, u64, Place)) {
        for (p, yaw) in self.hulls() {
            if let Some(at) = self.on_sand(p, yaw, 1., 0.) {
                put(HULK, 0, at);
            }
        }
    }
}

/// A hull's sides stop a walker, the way between its ribs stays open.
fn hulk_solids(at: &Place) -> [Solid; 2] {
    [-1., 1.].map(|side| {
        let mid = at
            .to_matrix()
            .transform_point3(Vec3::new(0., 0.45, side * finds::BEAM * 0.86));
        Solid::cuboid(mid, Vec3::new(finds::KEEL * 0.4, 0.6, 0.16), at.yaw_degrees)
    })
}

/// The finds of one tile of the streamed land.
pub(super) fn stream(
    land: &super::Land,
    c: &Continent,
    tile: &mut engine::stream::Tile,
    free: &dyn Fn(f32, f32) -> bool,
) {
    let (min, max) = (tile.min(), tile.max());
    lay(c, min, max, free, &mut |kind, key, at| {
        let Some(model) = land.models.by_kind(kind, key) else {
            return;
        };
        tile.place(model, at);
        if kind == HULK {
            for solid in hulk_solids(&at) {
                tile.add_solid(solid);
            }
        }
    });
}

/// Single finds, for a scene that lays them itself: heaps of weed, shells,
/// pebbles, broken planks and an old hull (its keel along x).
pub(crate) fn weed(k: u64) -> EngineResult<Mesh> {
    finds::weed(k, true)
}
pub(crate) fn shells(k: u64) -> EngineResult<Mesh> {
    finds::shells(k)
}
pub(crate) fn shingle(k: u64) -> EngineResult<Mesh> {
    finds::shingle(k)
}
pub(crate) fn timber(k: u64) -> EngineResult<Mesh> {
    finds::timber(k)
}
pub(crate) fn hulk() -> EngineResult<Mesh> {
    finds::hulk(0)
}
/// A blade of weed along `path`, `side` across it, and the surface for a
/// mesh of them.
pub(crate) use finds::{blade, weed_cloth};

/// The finds by themselves, for their calibration scene.
pub fn spawn(world: &mut World, c: &Continent, min: Vec2, max: Vec2) -> EngineResult<usize> {
    let mut sets = vec![];
    prepare(&mut sets)?;
    let mut count = 0;
    for (kind, _, variants) in sets {
        let n = variants.len() as u64;
        let mut places = vec![vec![]; variants.len()];
        lay(c, min, max, &|_, _| true, &mut |k, key, at| {
            if k == kind {
                places[(key % n) as usize].push(at);
            }
        });
        for ((levels, _), at) in variants.into_iter().zip(places) {
            count += at.len();
            world.spawn_lod_at(levels, &at)?;
        }
    }
    Ok(count)
}

#[test]
fn a_line_crosses_its_cell_where_the_sand_is_as_high_as_the_water_stood() {
    let corners = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|p| p * CELL);
    // Rising toward +x: the line runs straight along z.
    let [a, b] = crossing(corners, [-1., 3., 3., -1.]).unwrap();
    assert!(
        (a.x - 1.).abs() < 1e-5 && (b.x - 1.).abs() < 1e-5,
        "{a} {b}"
    );
    assert!((a.y - b.y).abs() > 3.9);
    assert!(crossing(corners, [1.; 4]).is_none());
    assert!(crossing(corners, [-1.; 4]).is_none());
}

/// The finds lie on dry sand, more of them low than high, and a piece of
/// the shore is the same whoever asks for it.
#[test]
#[ignore = "slow: shapes the whole continent"]
fn the_tide_lines_of_salvage_beach_lie_on_its_sand() {
    let c = super::game_continent(&solvane_base::repo::data(), super::game_area().unwrap(), 8.)
        .unwrap();
    let beach = Vec2::from(
        c.map
            .places
            .iter()
            .find(|p| p.id == "salvage_beach")
            .unwrap()
            .at,
    );
    let gather = |min: Vec2, max: Vec2| {
        let mut finds = vec![];
        lay(&c, min, max, &|_, _| true, &mut |kind, key, at| {
            finds.push((kind, key, at.position))
        });
        finds
    };
    let all = gather(beach - 96., beach + 96.);
    let count = |k: &str| all.iter().filter(|f| f.0 == k).count();
    assert!(count(WEED) > 120, "{} heaps of weed", count(WEED));
    assert!(count(SHELLS) > 40 && count(DRIFTWOOD) > 1);
    assert_eq!(count(HULK), HULKS.len(), "both hulls lie on dry sand");
    for (kind, _, p) in &all {
        assert!(
            p.y > 0.3 && c.beach(p.x, p.z, c.height(p.x, p.z), 0.) >= 0.5,
            "{kind} at {p}"
        );
    }
    // The same shore in four pieces.
    let quarters = [
        Vec2::new(-96., -96.),
        Vec2::new(0., -96.),
        Vec2::new(-96., 0.),
        Vec2::ZERO,
    ];
    let mut pieces: Vec<_> = quarters
        .iter()
        .flat_map(|q| gather(beach + *q, beach + *q + 96.))
        .collect();
    let order = |a: &(&str, u64, Vec3), b: &(&str, u64, Vec3)| {
        a.2.x
            .total_cmp(&b.2.x)
            .then(a.2.z.total_cmp(&b.2.z))
            .then(a.1.cmp(&b.1))
    };
    let mut whole = all.clone();
    whole.sort_by(order);
    pieces.sort_by(order);
    assert_eq!(whole, pieces);
}
