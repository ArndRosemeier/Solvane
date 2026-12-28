//! A ship reef (`solvane_areas::continent::valley`, `Life::Ship`): the wreck
//! of a sailing ship that corals have taken over, lying on its side with one
//! flank torn open, so that one can swim in at the gap and out over the deck.
//! Its mast hangs over it with weed on it, its guns and jars lie in the sand
//! beside two chests that still hold something (`chests`), and silver fish pour through the hull. It follows
//! `calibration/seabed/concept/views/ship-reef.webp`.
mod hull;

use super::coral::{self, ANTLER, BOULDER, BRAIN, FAN, SPONGES, STAGHORN, TABLE};
use super::floor::{lattice, CRAWLERS, HEAD, MEADOW, WHIPS};
use super::*;
use crate::dungeon::delves::treasure::{Cache, CacheLook, Fixed};
use crate::land::strand::finds::{blade, weed_cloth};
use crate::land::strand::{self, DRIFTWOOD, SHELLS, SHINGLE, TIMBER};
use solvane_areas::continent::valley::{Life, Trough, ValleySpec};
use solvane_areas::noise::fbm2;
use solvane_rules::Rules;
use std::f32::consts::TAU;

const HULL: &str = "ship_hull";
const RIGGING: &str = "ship_rigging";
const CHAIN: &str = "ship_chain";
const WEED: &str = "ship_weed";

/// What lay in its hold: files, and a kind for each of their parts.
const CANNON: [&str; 2] = ["ship_cannon", "ship_cannon_bed"];
const JARS: [&str; 4] = ["ship_jars", "ship_jars_b", "ship_jars_c", "ship_jars_d"];
const ANCHOR: [&str; 3] = ["ship_anchor", "ship_anchor_b", "ship_anchor_c"];
const GOODS: [(&str, &[&str]); 3] = [
    ("sovereign/prop_ship_cannon_fallen", &CANNON),
    ("marches/prop_marches_jars", &JARS),
    ("sovereign/prop_anchor_bower", &ANCHOR),
];

/// Its two chests, which one can open: a name, where in the ship's metres, and
/// how it is turned. One lies outside in the sand, one in the hold.
const CHESTS: [(&str, [f32; 2], f32); 2] = [("sand", [-5.9, 6.4], -24.), ("hold", [-0.4, -1.2], 80.)];
/// How deep they have sunk in, and how much room corals leave them, m.
const CHEST_SUNK_M: f32 = 0.05;
const CHEST_ROOM_M: f32 = 1.5;

/// The lattices of the rock, of the corals and of the grass, m.
const BIG: f32 = 3.2;
const SMALL: f32 = 1.05;
const BLADES: f32 = 0.95;
/// How closely the boxes that stop a swimmer follow the planking, m.
const HULL_CELL: f32 = 0.5;
/// The way in between the snapped ribs and down into the hold, in the ship's
/// own metres, and how much room it keeps for a swimmer to every side.
const WAY_IN: [Vec3; 2] = [Vec3::new(-1.75, 4.2, 5.), Vec3::new(-1.75, 3.3, -1.)];
const WAY_ROOM_M: f32 = 0.6;
const SALT: u64 = 0x51_19_F0;

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    let levels = |make: fn(usize) -> EngineResult<Mesh>, until: [f32; 3]| {
        (0..3).map(|k| Ok(LodLevel::new(make(k)?, until[k]))).collect::<EngineResult<Vec<_>>>()
    };
    // The gap stays open: the boxes follow the planks and the ropes.
    for (kind, make, cell) in [(HULL, hull::hull as fn(usize) -> EngineResult<Mesh>, HULL_CELL), (RIGGING, hull::rigging, 0.4)] {
        let levels = levels(make, [30., 56., 130.])?;
        let body = body::with_way(body::made(&levels[0].mesh, cell), WAY_IN, WAY_ROOM_M);
        out.push((kind.into(), true, vec![(levels, body)]));
    }
    let chain = vec![LodLevel::new(hull::chain(true)?, 16.), LodLevel::new(hull::chain(false)?, 45.)];
    let body = body::made(&chain[1].mesh, 0.3);
    out.push((CHAIN.into(), true, vec![(chain, body)]));
    let weed = (0..4)
        .map(|k| Ok((vec![LodLevel::new(weed(k, 8)?, 20.), LodLevel::new(weed(k, 3)?, 60.)], Footing::None)))
        .collect::<EngineResult<Vec<_>>>()?;
    out.push((WEED.into(), true, weed));
    let props = crate::pockets::props_dir();
    for (file, kinds) in GOODS {
        let path = props.join(format!("{file}.glb"));
        let parts = crate::material_assets::scene(&path, &props)?.parts;
        if parts.len() != kinds.len() {
            return Err(EngineError::InvalidValue(format!("{}: {} parts expected", path.display(), kinds.len())));
        }
        for (kind, mut mesh) in kinds.iter().zip(parts) {
            // They have lain here for long.
            mesh.set_growth(Growth { moss: 0.05, lichen: 0.1, stains: 0.35 })?;
            let far = mesh.simplified(0.25);
            let body = body::made(&mesh, 0.3);
            out.push(((*kind).into(), true, vec![(vec![LodLevel::new(mesh, 14.), LodLevel::new(far, 48.)], body)]));
        }
    }
    Ok(())
}

/// Weed that hangs from a spar: a tuft of blades of different lengths.
fn weed(k: u64, cuts: usize) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x3EED5 + k);
    let mut m = Mesh::new();
    for i in 0..11 {
        let a = i as f32 * 2.4 + rng.f32();
        let from = Vec3::new(a.sin() * 0.16, rng.range([-0.02, 0.1]), rng.range([-0.45, 0.45]));
        let long = rng.range([0.45, 1.75]);
        let drift = Vec3::new(rng.range([-0.12, 0.12]), 0., rng.range([-0.12, 0.12]));
        let phase = rng.range([0., TAU]);
        let path: Vec<Vec3> = (0..=cuts)
            .map(|j| {
                let t = j as f32 / cuts as f32;
                from + drift * t * long + Vec3::new((t * 5. + phase).sin() * 0.07 * t, -long * t, (t * 4. + phase).cos() * 0.06 * t)
            })
            .collect();
        let dye = rgb(150, 126, 52).lerp(rgb(84, 104, 44), rng.f32());
        let across = Vec3::new((a * 1.7).sin(), 0., (a * 1.7).cos());
        blade(&mut m, &path, rng.range([0.035, 0.085]), across, dye)?;
    }
    weed_cloth(&mut m)?;
    m.sway_in_current(|p| 0.16 * (-p.y / 1.7).clamp(0., 1.).powf(1.3));
    Ok(m)
}

/// How many levels of a kind cast a shadow.
pub(super) fn shadowed(kind: &str) -> Option<usize> {
    match kind {
        HULL | RIGGING => Some(3),
        CHAIN | WEED => Some(1),
        _ => GOODS.iter().any(|g| g.1.contains(&kind)).then_some(1),
    }
}

fn ships(c: &Continent) -> impl Iterator<Item = (usize, &ValleySpec)> {
    c.map.valleys().iter().enumerate().filter(|(_, v)| v.life == Life::Ship)
}

/// Where a ship lies, to bring its own points into the world.
struct Berth {
    at: Vec3,
    yaw_deg: f32,
}

impl Berth {
    fn of(c: &Continent, v: &ValleySpec) -> Option<Self> {
        let ship = v.ship?;
        let [x, z] = v.frame().to_world(ship.at);
        Some(Self { at: Vec3::new(x, c.map.frame.sea_level_m - v.deep_m, z), yaw_deg: v.yaw_deg + 90. + ship.turn_deg })
    }

    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw_deg.to_radians())
    }

    fn world(&self, p: Vec3) -> Vec3 {
        self.at + self.turn() * p
    }

    fn own(&self, p: Vec3) -> Vec3 {
        self.turn().inverse() * (p - self.at)
    }

    fn place(&self) -> Place {
        Place::new(self.at.x, self.at.y, self.at.z).with_yaw_deg(self.yaw_deg)
    }
}

/// The ship reef at a spot, and where the spot lies in the ship's own metres.
fn reef(c: &Continent, p: Vec2) -> Option<(Trough, Vec3)> {
    let here = c.trough(p.x, p.y).filter(|v| v.life == Life::Ship)?;
    let near = |v: &&ValleySpec| flat::dist(v.at, p) < v.ahead_m + v.half_m;
    let berth = ships(c).map(|(_, v)| v).find(near).and_then(|v| Berth::of(c, v))?;
    let own = berth.own(Vec3::new(p.x, berth.at.y, p.y));
    Some((here, own))
}

/// What the sea has not taken from the ship yet.
pub(crate) fn chests(c: &Continent, rules: &Rules) -> Result<Vec<Cache>, String> {
    let mut all = vec![];
    for (_, v) in ships(c) {
        let Some(berth) = Berth::of(c, v) else { continue };
        for (name, [x, z], turn) in CHESTS {
            let at = berth.world(Vec3::new(x, 0., z));
            let chest = Fixed {
                id: &format!("{}_chest_{name}", v.id),
                at: [at.x, c.drawn_height(at.x, at.z) - CHEST_SUNK_M, at.z],
                yaw_deg: berth.yaw_deg + turn,
                level: 8,
                look: CacheLook::Kept(solvane_areas::dungeon::ChestLook::SeaChest),
                salt: SALT,
            };
            all.push(chest.fill(c, rules)?);
        }
    }
    Ok(all)
}

/// Where one of its chests stands, or whoever opens it.
fn by_a_chest(own: Vec3) -> bool {
    CHESTS.iter().any(|(_, at, _)| flat::dist(own, *at) < CHEST_ROOM_M)
}

/// Inside the hull or right at its foot.
fn aboard(own: Vec3) -> bool {
    own.x.abs() < hull::HALF + 1.5 && (-6.2..3.4).contains(&own.z)
}

/// Boulders and tables on the banks and the small reefs.
fn big(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let (v, own) = reef(c, p).filter(|(v, _)| v.share > 0.3 && v.sand < 0.1)?;
    if aboard(own) || by_a_chest(own) || rng.f32() > 0.6 * v.ridge.max(f32::from(v.isle > 0.2)) {
        return None;
    }
    let (kind, size, sunk) = match rng.f32() {
        r if r < 0.55 => (BOULDER, [0.6, 1.3], 0.4),
        r if r < 0.8 => (TABLE, [0.7, 1.3], 0.06),
        _ => (PLATES, [0.7, 1.1], 0.06),
    };
    let size = rng.range(size);
    let y = c.drawn_height(p.x, p.y) - sunk * size;
    Some((kind, Place::new(p.x, y, p.y).with_yaw_deg(rng.range([-180., 180.])).with_scale(size)))
}

/// Corals edge to edge on the banks and in a skirt round the hull, broken
/// timber, shells and pebbles on the sand.
fn small(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let (v, own) = reef(c, p).filter(|(v, own)| v.share > 0.2 && !by_a_chest(*own))?;
    let grove = fbm2(c.map.seed ^ SALT, p.x / 6., p.y / 6., 2);
    // Thick at the foot of the hull but for the way in, and in groups on the sand.
    let skirt = own.x.abs() < hull::HALF + 0.5
        && ((-7.4..-5.6).contains(&own.z) || (2.7..5.2).contains(&own.z))
        && !(-4.5..0.5).contains(&own.x);
    let group = own.z > 4. && own.z < 14. && fbm2(c.map.seed ^ SALT ^ 5, p.x / 3.1, p.y / 3.1, 2) > 0.26;
    let (kind, size, sunk) = if skirt || (!aboard(own) && (group || v.isle > 0.04 || v.ridge > 0.08)) {
        match rng.f32() + 0.3 * grove {
            r if r < 0.11 => (ANTLER, [0.5, 1.3], 0.05),
            r if r < 0.18 => (STAGHORN, [0.5, 1.], 0.05),
            r if r < 0.32 => (FAN, [0.7, 1.7], 0.05),
            r if r < 0.38 => (HEAD, [0.7, 1.6], 0.05),
            r if r < 0.44 => (BRAIN, [0.5, 1.], 0.12),
            r if r < 0.51 => (SPONGES, [0.5, 1.1], 0.05),
            r if r < 0.55 => (FANS, [0.5, 0.9], 0.05),
            r if r < 0.58 => (WHIPS, [0.8, 1.4], 0.05),
            r if r < 0.66 => (TALUS, [0.4, 0.9], 0.03),
            _ => return None,
        }
    } else if own.x.abs() < 17. && own.z.abs() < 12. {
        // What broke off the ship lies round it.
        match rng.f32() {
            r if r < 0.045 => (TIMBER, [0.8, 1.5], 0.02),
            r if r < 0.055 => (DRIFTWOOD, [0.7, 1.1], 0.05),
            r if r < 0.08 => (SHINGLE, [0.7, 1.4], 0.),
            r if r < 0.105 => (CRAWLERS, [0.8, 1.4], 0.),
            r if r < 0.12 => (SHELLS, [0.8, 1.6], 0.),
            r if r < 0.15 => (HEAD, [0.5, 1.], 0.05),
            _ => return None,
        }
    } else {
        match rng.f32() {
            r if r < 0.02 => (SHELLS, [0.8, 1.6], 0.),
            r if r < 0.035 => (CRAWLERS, [0.8, 1.4], 0.),
            r if r < 0.045 => (SHINGLE, [0.7, 1.4], 0.),
            r if r < 0.07 => (ANTLER, [0.5, 1.], 0.05),
            _ => return None,
        }
    };
    Some((kind, strand::rest(c, p, rng.range([-180., 180.]), rng.range(size), sunk)))
}

/// Grass in drifts at the foot of the banks.
fn blades(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let (v, own) = reef(c, p).filter(|(v, _)| v.share > 0.2 && v.ridge < 0.6)?;
    let drift = fbm2(c.map.seed ^ SALT ^ 9, p.x / 6., p.y / 6., 2);
    if aboard(own) || rng.f32() > 0.1 + 0.9 * drift + 0.6 * (1. - v.sand) {
        return None;
    }
    let (kind, size) = if rng.chance(0.4) { (GRASS, [1.1, 2.1]) } else { (MEADOW, [1.1, 1.9]) };
    Some((kind, strand::rest(c, p, rng.range([-40., 40.]), rng.range(size), 0.03)))
}

/// Corals of a wreck: crimson, violet, ochre and pale.
fn colour(kind: &str, rng: &mut Rng) -> Color {
    const DYES: [(u8, u8, u8); 7] =
        [(250, 206, 112), (246, 150, 84), (232, 96, 150), (196, 120, 226), (244, 226, 188), (120, 214, 190), (238, 122, 112)];
    if !matches!(kind, STAGHORN | ANTLER) {
        return coral::tint(kind, rng);
    }
    let (r, g, b) = DYES[(rng.next_u64() % DYES.len() as u64) as usize];
    rgb(r, g, b)
}

type Put<'a> = &'a mut dyn FnMut(&'static str, u64, Place);

/// What clings to the wreck: corals wherever its wood looks up, thickest at
/// the rail and along the broken edges; weed that hangs from what is high.
fn overgrow(berth: &Berth, seed: u64, inside: &dyn Fn(Vec3) -> bool, put: Put) {
    let mut rng = Rng::new(seed);
    let kinds = [ANTLER, ANTLER, ANTLER, FAN, FAN, FAN, SPONGES, HEAD, STAGHORN, STAGHORN, FANS, BRAIN, PLATES];
    let coral = |at: Vec3, up: Vec3, size: f32, rng: &mut Rng, put: Put| {
        let kind = kinds[(rng.next_u64() % kinds.len() as u64) as usize];
        let turn = berth.turn() * Quat::from_rotation_arc(Vec3::Y, up.lerp(Vec3::Y, 0.35).normalize());
        let (p, spin, key, tint) = (berth.world(at), rng.range([0., TAU]), rng.next_u64(), colour(kind, rng));
        if inside(p) {
            let place = Place::new(p.x, p.y, p.z).with_rotation(turn * Quat::from_rotation_y(spin)).with_scale(size).with_tint(tint);
            put(kind, key, place);
        }
    };
    let hang = |at: Vec3, size: f32, rng: &mut Rng, put: Put| {
        let (p, spin, key) = (berth.world(at), rng.range([-180., 180.]), rng.next_u64());
        if inside(p) {
            put(WEED, key, Place::new(p.x, p.y, p.z).with_yaw_deg(spin).with_scale(size));
        }
    };
    for i in 0..hull::STUBS {
        let [a, b] = hull::stub(i);
        for _ in 0..4 {
            let at = a.lerp(b, rng.range([0.3, 0.85])) + Vec3::Y * 0.2;
            coral(at, Vec3::Y, rng.range([0.4, 0.95]), &mut rng, put);
        }
        hang(a.lerp(b, 0.6), rng.range([0.7, 1.3]), &mut rng, put);
    }
    // They stand side by side, never one inside the other.
    let mut taken: Vec<(Vec3, f32)> = vec![];
    for _ in 0..1500 {
        let (x, s) = (rng.range([-hull::HALF + 0.4, hull::HALF - 0.3]), rng.range([0.12, 1.]));
        let side = if rng.chance(0.8) { 1. } else { -1. };
        let (at, out) = (hull::skin(x, s, side), hull::out(x, s, side));
        let whole = hull::planked(x, s, side);
        let bow = side > 0. && x < -5.;
        let edge = whole < if bow { 0.34 } else { 0.25 } || s > 0.94;
        let clump = fbm2(seed ^ 3, x / 2.3, s * 4., 2);
        if whole < 0.02 || out.y < -0.05 || at.y < 0.2 || rng.f32() > if edge { 0.6 } else { 0.1 + f32::from(bow) * 0.2 + 0.9 * clump } {
            continue;
        }
        let size = if edge { rng.range([0.5, 1.25]) } else { rng.range([0.35, 0.85]) };
        if taken.iter().all(|(p, s)| p.distance(at) > 0.5 * (s + size)) {
            taken.push((at, size));
            coral(at + out * 0.02, out, size, &mut rng, put);
        }
        if rng.chance(if edge { 0.34 } else { 0.16 }) {
            hang(at + out * 0.08, rng.range([0.6, 1.1]), &mut rng, put);
        }
    }
    let spars: [(fn(f32) -> Vec3, usize, f32); 2] = [(hull::mast, 42, 0.3), (hull::yard, 26, 0.17)];
    for (spar, count, r) in spars {
        for i in 0..count {
            let at = spar((i as f32 + rng.f32()) / count as f32);
            if rng.chance(0.62) {
                hang(at - Vec3::Y * r * 0.4, rng.range([0.6, 1.25]), &mut rng, put);
            }
            if rng.chance(0.5) {
                coral(at + Vec3::Y * r * 0.8, Vec3::Y, rng.range([0.3, 0.65]), &mut rng, put);
            }
        }
    }
}

/// The ship, what lay in it, and what grew on it.
fn wreck(c: &Continent, n: usize, v: &ValleySpec, inside: &dyn Fn(Vec3) -> bool, put: Put) {
    let Some(berth) = Berth::of(c, v) else { return };
    if inside(berth.at) {
        for kind in [HULL, RIGGING, CHAIN] {
            put(kind, 0, berth.place());
        }
    }
    let goods: [(&[&'static str], [f32; 2], f32, f32, [f32; 3]); 10] = [
        // Which, where in the ship's metres, how deep in the sand, how large,
        // and how it lies.
        (&CANNON, [3.4, 7.2], 0.06, 1.15, [74., 0., 4.]),
        (&CANNON, [9.8, 6.4], 0.1, 1.1, [118., 3., -5.]),
        (&CANNON, [-9.4, 6.9], 0.16, 1.1, [32., -4., 7.]),
        (&CANNON, [-3.2, -0.6], 0.02, 1., [15., 5., 9.]),
        (&JARS, [-1.3, 6.1], 0.08, 1.1, [20., 0., 5.]),
        (&JARS, [0.9, 5.1], 0.18, 0.95, [140., 11., -8.]),
        (&JARS, [-4.6, 4.8], 0.12, 1., [-70., -6., 4.]),
        (&JARS, [-1.6, 0.6], 0.05, 0.9, [55., 0., -9.]),
        (&ANCHOR, [6.4, 8.1], 0.1, 0.85, [35., 82., 0.]),
        (&JARS, [6.9, 5.2], 0.2, 0.9, [210., 4., 14.]),
    ];
    for (kinds, [x, z], sunk, size, [yaw, pitch, roll]) in goods {
        let at = berth.world(Vec3::new(x, 0., z));
        if !inside(at) {
            continue;
        }
        let y = c.drawn_height(at.x, at.z) - sunk;
        let place = Place::new(at.x, y, at.z)
            .with_yaw_deg(berth.yaw_deg + yaw)
            .with_pitch_deg(pitch)
            .with_roll_deg(roll)
            .with_scale(size);
        // Jars of fired clay, glazed here and there.
        let clay = [rgb(236, 150, 96), rgb(222, 176, 120), rgb(120, 176, 170), rgb(210, 120, 84)];
        for (k, kind) in kinds.iter().enumerate() {
            let jar = JARS.contains(kind);
            put(kind, 0, if jar { place.with_tint(clay[k % clay.len()]) } else { place });
        }
    }
    overgrow(&berth, hash3(c.map.seed ^ SALT, n as i64, 7), inside, put);
}

/// Plant the ship reefs between `min` and `max`, on the world's lattices.
fn grow(c: &Continent, min: Vec2, max: Vec2, put: Put) {
    let near = |v: &ValleySpec| flat::dist(v.at, (min + max) * 0.5) < v.half_m + v.ahead_m + min.distance(max);
    if !ships(c).any(|(_, v)| near(v)) {
        return;
    }
    let inside = |p: Vec3| p.x >= min.x && p.x < max.x && p.z >= min.y && p.z < max.y;
    type Kind = fn(&Continent, Vec2, &mut Rng) -> Option<(&'static str, Place)>;
    for (side, salt, kind) in [(BIG, 1u64, big as Kind), (SMALL, 2, small), (BLADES, 3, blades)] {
        let (a, b) = lattice(min, max, side);
        for i in a.x - 1..=b.x {
            for j in a.y - 1..=b.y {
                let mut rng = Rng::new(hash3(c.map.seed ^ SALT ^ (salt << 40), i, j));
                let p = Vec2::new(i as f32 + rng.range([0.05, 0.95]), j as f32 + rng.range([0.05, 0.95])) * side;
                if !inside(Vec3::new(p.x, 0., p.y)) {
                    continue;
                }
                if let Some((kind, place)) = kind(c, p, &mut rng) {
                    let tint = colour(kind, &mut rng);
                    put(kind, rng.next_u64(), place.with_tint(tint));
                }
            }
        }
    }
    for (n, v) in ships(c) {
        wreck(c, n, v, &inside, put);
    }
}

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) {
    grow(c, tile.min(), tile.max(), &mut |kind, key, at| {
        if let Some(model) = land.models.by_kind(kind, key) {
            land.stand(tile, model, at);
        }
    });
}

/// The silver fish that pour through the hull near a corner of the shoals'
/// lattice: a seed, the middle of their way, and which way it runs.
pub(crate) fn stream_through(c: &Continent, i: i64, j: i64) -> Option<(u64, Vec3, f32)> {
    ships(c).find_map(|(n, v)| {
        let berth = Berth::of(c, v)?;
        if nearby(berth.at) != [i, j] {
            return None;
        }
        // In at the gap, over the far rail, and out into the blue.
        Some((hash3(c.map.seed ^ SALT, n as i64, 3), berth.world(Vec3::new(1.2, 4.3, 3.4)), berth.yaw_deg + 64.))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wreck is closed wood that faces outward, and its far levels are
    /// light.
    #[test]
    #[ignore = "slow: builds the whole wreck at three levels"]
    fn every_plank_of_the_wreck_faces_out() {
        for level in 0..3 {
            for mesh in [hull::hull(level).unwrap(), hull::rigging(level).unwrap()] {
                println!("level {level}: {} faces", mesh.face_count());
                assert!(mesh.face_count() < [40000, 16000, 6000][level], "level {level}: {} faces", mesh.face_count());
                assert!(engine::inside_out::find(&mesh.build()).is_empty(), "a face of level {level} looks in");
            }
        }
    }

    /// Its gap is wide enough to swim in, and its stern still holds.
    #[test]
    fn the_wreck_is_open_amidships() {
        let open = |x: f32| (0..20).filter(|k| hull::planked(x, *k as f32 / 20., 1.) < 0.).count();
        assert!([-4., -2.6, -1.].iter().all(|x| open(*x) > 7), "the gap has closed");
        assert!([4.5, 10.].iter().all(|x| open(*x) < 7), "the stern has fallen apart");
    }

    /// The reef is thickly grown, all of it stays well under the surface, and
    /// a swimmer comes in at the gap.
    #[test]
    #[ignore = "slow: builds the continent"]
    fn a_ship_reef_is_overgrown_and_one_can_swim_in() {
        let data = solvane_base::repo::data();
        let c = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
        let sea = c.map.frame.sea_level_m;
        let mut seen = 0;
        for (_, v) in ships(&c) {
            seen += 1;
            let (at, reach) = (Vec2::from(v.at), v.half_m + v.ahead_m);
            let berth = Berth::of(&c, v).unwrap();
            let (mut corals, mut hanging) = (0, 0);
            let whole = body::made(&hull::hull(0).unwrap(), HULL_CELL);
            let count = |f: &Footing| if let Footing::Body(b) = f { b.len() } else { panic!("no hull") };
            let all = count(&whole);
            let hull = body::with_way(whole, WAY_IN, WAY_ROOM_M);
            assert!(all - count(&hull) < 40, "the way in takes {} of {all} boxes", all - count(&hull));
            let Footing::Body(planks) = hull else { panic!("no hull") };
            let at_berth = berth.place();
            let solids: Vec<_> = body::solids(&planks, &at_berth).collect();
            grow(&c, at - reach, at + reach, &mut |kind, _, place| {
                corals += usize::from([ANTLER, FAN, BRAIN, SPONGES, STAGHORN, HEAD, FANS].contains(&kind));
                hanging += usize::from(kind == WEED);
                assert!(place.position.y + 1.7 * place.scale < sea - 1., "{kind} breaks the surface at {}", place.position);
            });
            println!("{}: {corals} corals, {hanging} tufts of weed, {} solids", v.id, solids.len());
            assert!(corals > 900 && hanging > 40, "{corals} corals, {hanging} tufts");
            for k in 0..=12 {
                let p = berth.world(WAY_IN[0].lerp(WAY_IN[1], k as f32 / 12.));
                let hit = solids.iter().find(|s| match **s {
                    Solid::Box { center, half, yaw_deg } => {
                        let own = Quat::from_rotation_y(-yaw_deg.to_radians()) * (p - center);
                        (own.abs() - half).max_element() < 0.4
                    }
                    _ => false,
                });
                assert!(hit.is_none(), "{hit:?} stands in the way in at {p}");
            }
        }
        assert!(seen > 0);
    }
}
