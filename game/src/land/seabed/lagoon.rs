//! What grows in a lagoon (`areas::continent::lagoon` lays its ground):
//! round heads of mixed corals on the bright sand, great branching ones on
//! their crowns, brains and sponges down their shoulders and small bright
//! tufts round their feet; meadows of sea grass between them. The picture it
//! follows is `calibration/seabed/concept/views/coral-gardens-lagoon.webp`.

use super::coral::{self, ANTLER, BRAIN, FAN, LAGOON_LUMP, LAGOON_TABLE, SPONGES, STAGHORN, TABLE};
use super::floor::{lattice, CRAWLERS, HEAD, MEADOW};
use super::*;
use crate::land::strand::{self, SHELLS, SHINGLE};
use solvane_areas::continent::lagoon::Isle;

/// The lattices of the sea grass and of what lies on the sand, m.
const GRASS_M: f32 = 0.95;
const SMALL_M: f32 = 1.9;
const SALT: u64 = 0x1A_60_0;

/// Is a spot the lagoon's own, so that the open floor's dressing keeps off?
pub(super) fn holds(c: &Continent, x: f32, z: f32) -> bool {
    c.shoal(x, z).is_some_and(|s| s.share > 0.3)
}

/// Does a lagoon come within `reach` of a spot?
pub(super) fn within(c: &Continent, x: f32, z: f32, reach: f32) -> bool {
    (0..8).any(|i| {
        let to = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * reach;
        c.shoal(x + to.x, z + to.y).is_some()
    })
}

/// What stands where on a head, from its crown to its foot: how far out it
/// begins (of the head's half-width), and what grows there, how large and
/// how deep its foot is set.
type Ring = (f32, &'static [(&'static str, [f32; 2], f32)]);
const RINGS: [Ring; 3] = [
    (
        0.,
        &[
            (ANTLER, [1.5, 2.4], 0.08),
            (STAGHORN, [1.2, 1.9], 0.08),
            (LAGOON_TABLE, [0.8, 1.3], 0.05),
            (ANTLER, [1., 1.6], 0.06),
            (BRAIN, [0.9, 1.5], 0.15),
        ],
    ),
    (
        0.42,
        &[
            (BRAIN, [0.8, 1.6], 0.18),
            (SPONGES, [0.7, 1.2], 0.08),
            (STAGHORN, [0.7, 1.3], 0.05),
            (HEAD, [1., 1.8], 0.05),
            (TABLE, [0.5, 0.95], 0.1),
            (PLATES, [0.7, 1.2], 0.05),
            (FAN, [0.6, 1.1], 0.05),
        ],
    ),
    (
        0.8,
        &[
            (ANTLER, [0.5, 1.], 0.04),
            (HEAD, [0.8, 1.6], 0.05),
            (STAGHORN, [0.45, 0.85], 0.04),
            (BRAIN, [0.45, 1.], 0.15),
            (SPONGES, [0.45, 0.85], 0.05),
            (TALUS, [0.4, 0.8], 0.04),
            (CRAWLERS, [0.9, 1.5], 0.),
        ],
    ),
];

/// How high a kind stands over its foot at scale 1, m: read from the models
/// in `game/assets/props/reef/`, the tallest of a kind.
fn tall(kind: &str) -> f32 {
    match kind {
        LAGOON_LUMP => 1.9,
        FAN => 1.55,
        SPONGES => 1.3,
        TABLE | LAGOON_TABLE => 1.15,
        ANTLER | STAGHORN | BRAIN => 1.,
        _ => 0.9,
    }
}

/// Under the still surface everything ends this deep at the highest, m: in
/// the trough of a wave no coral may stand out of the water.
const UNDER_M: f32 = 0.6;

/// Grow one head: corals side by side from the crown outwards.
fn head(c: &Continent, isle: &Isle, put: &mut dyn FnMut(&'static str, Place)) {
    let mut rng = Rng::new(isle.seed ^ SALT);
    // Lumps of living rock carry them and give the head its broken outline,
    // near and from far off.
    for n in 0..rng.count([5, 7]) + isle.wide_m as u32 {
        let to = Vec2::from_angle(n as f32 * 2.4 + rng.range([-0.5, 0.5])) * isle.wide_m * rng.range([0.1, 0.85]);
        let p = Vec2::from(isle.at) + to;
        let size = rng.range([0.8, 1.35]) * (0.62 + 0.09 * isle.wide_m);
        let ground = c.drawn_height(p.x, p.y);
        let size = size.min((c.map.frame.sea_level_m - UNDER_M - ground) / (tall(LAGOON_LUMP) - 0.42));
        let at = Place::new(p.x, ground - 0.42 * size, p.y);
        put(LAGOON_LUMP, at.with_yaw_deg(rng.range([-180., 180.])).with_scale(size));
    }
    // Two or three corals to each square metre.
    let count = (2.6 * std::f32::consts::PI * isle.wide_m * isle.wide_m) as usize;
    // Each head has a few kinds of its own.
    let own: u64 = rng.next_u64();
    for n in 0..count {
        let out = 1.16 * ((n as f32 + rng.f32()) / count as f32).sqrt();
        let to = Vec2::from_angle(n as f32 * 2.399_963 + rng.range([-0.25, 0.25])) * out * isle.wide_m;
        let p = Vec2::from(isle.at) + to;
        let Some(ring) = RINGS.iter().rposition(|r| r.0 <= out) else { continue };
        let kinds = RINGS[ring].1;
        let pick = if rng.chance(0.45) { own.rotate_left(9 * ring as u32) } else { rng.next_u64() };
        let (kind, size, sunk) = kinds[(pick % kinds.len() as u64) as usize];
        // A great head carries greater corals, as far as the water lets them.
        let ground = c.drawn_height(p.x, p.y);
        let room = c.map.frame.sea_level_m - UNDER_M - ground;
        let size = (rng.range(size) * (0.72 + 0.07 * isle.wide_m)).min(room / tall(kind));
        let lean = if ring == 0 { 6. } else { 13. };
        let foot = ground - sunk * size;
        put(
            kind,
            Place::new(p.x, foot, p.y)
                .with_yaw_deg(rng.range([-180., 180.]))
                .with_pitch_deg(rng.range([-lean, lean]))
                .with_roll_deg(rng.range([-lean, lean]))
                .with_scale(size),
        );
    }
}

/// The meadows between the heads: thick in the middle, ragged at the edge.
fn meadow(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let s = c.shoal(p.x, p.y).filter(|s| s.grass > 0.05 && s.isle < 0.05)?;
    (rng.f32() < 1.4 * s.grass)
        .then(|| (MEADOW, strand::rest(c, p, rng.range([-28., 28.]), rng.range([0.75, 1.1 + 0.4 * s.grass]), 0.03)))
}

/// A few things on the sand, most of them by the heads.
fn small(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let s = c.shoal(p.x, p.y).filter(|s| s.share > 0.4 && s.isle < 0.05)?;
    let near = 1. - solvane_base::ease::smoothstep(0.5, 3.5, s.to_isle);
    let (kind, size, sunk) = match rng.f32() {
        v if v < 0.05 + 0.2 * near => (SHINGLE, [0.7, 1.5], 0.),
        v if v < 0.07 + 0.38 * near => (HEAD, [0.6, 1.2], 0.05),
        v if v < 0.09 + 0.52 * near => (TALUS, [0.3, 0.8], 0.03),
        v if v < 0.13 + 0.6 * near => (SHELLS, [0.8, 1.4], 0.),
        v if v < 0.16 + 0.68 * near => (CRAWLERS, [0.8, 1.5], 0.),
        v if v < 0.17 + 0.8 * near => (ANTLER, [0.4, 0.9], 0.04),
        _ => return None,
    };
    Some((kind, strand::rest(c, p, rng.range([-180., 180.]), rng.range(size), sunk)))
}

/// Plant the lagoon between `min` and `max`, on the world's own lattices.
pub(super) fn grow(c: &Continent, min: Vec2, max: Vec2, put: &mut dyn FnMut(&'static str, u64, Place)) {
    if c.map.lagoons().is_empty() {
        return;
    }
    for isle in c.coral_heads(min.into(), max.into()) {
        let mut dye = Rng::new(isle.seed ^ 0xD1E);
        head(c, &isle, &mut |kind, place| {
            let tint = coral::tint(kind, &mut dye);
            put(kind, dye.next_u64(), place.with_tint(tint));
        });
    }
    for (side, salt) in [(GRASS_M, 1u64), (SMALL_M, 2)] {
        let (a, b) = lattice(min, max, side);
        for i in a.x - 1..=b.x {
            for j in a.y - 1..=b.y {
                let mut rng = Rng::new(hash3(c.map.seed ^ SALT ^ (salt << 40), i, j));
                let p = Vec2::new(i as f32 + rng.range([0.05, 0.95]), j as f32 + rng.range([0.05, 0.95])) * side;
                if p.x < min.x || p.x >= max.x || p.y < min.y || p.y >= max.y {
                    continue;
                }
                let some = if side == GRASS_M { meadow(c, p, &mut rng) } else { small(c, p, &mut rng) };
                // Clear of the breakers and of the dry sand.
                let Some((kind, place)) = some.filter(|_| water(c, p.x, p.y).is_some_and(|w| w.depth() > 1.5)) else {
                    continue;
                };
                let tint = coral::tint(kind, &mut rng);
                put(kind, rng.next_u64(), place.with_tint(tint));
            }
        }
    }
}

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) {
    grow(c, tile.min(), tile.max(), &mut |kind, key, at| {
        let Some(model) = land.models.by_kind(kind, key) else { return };
        tile.place(model, at);
        if let Some(solid) = coral::solid(kind, &at) {
            tile.add_solid(solid);
        }
    });
}

/// Where small bright fish circle over the heads: round a corner of the
/// lattice the shoals live on, over the greatest head near it.
pub(crate) fn fish_over_heads(c: &Continent, i: i64, j: i64) -> Option<(u64, Vec3)> {
    let corner = Vec2::new(i as f32, j as f32) * CELL;
    let half = Vec2::splat(CELL * 0.5);
    let isle = c
        .coral_heads((corner - half).into(), (corner + half).into())
        .into_iter()
        .max_by(|a, b| a.wide_m.total_cmp(&b.wide_m))?;
    let [x, z] = isle.at;
    let w = water(c, x, z)?;
    Some((isle.seed, Vec3::new(x, (w.bed.y + 1.1).min(w.level - 0.7), z)))
}

/// The meadow of a turtle: it goes round `at`, `reach_m` away from it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pasture {
    pub seed: u64,
    pub at: Vec3,
    pub reach_m: f32,
    pub size: f32,
}

/// The turtle that lives round a corner of the shoals' lattice, if one does:
/// it wants grass under it and a round clear of the heads.
pub(crate) fn pasture(c: &Continent, i: i64, j: i64) -> Option<Pasture> {
    let seed = hash3(c.map.seed ^ SALT ^ 7, i, j);
    let mut rng = Rng::new(seed);
    if !rng.chance(0.6) {
        return None;
    }
    let (reach_m, size) = (rng.range([3.6, 5.6]), rng.range([0.8, 1.15]));
    (0..12).find_map(|_| {
        let p = Vec2::new(i as f32 + rng.range([-0.45, 0.45]), j as f32 + rng.range([-0.45, 0.45])) * CELL;
        c.shoal(p.x, p.y).filter(|s| s.share > 0.9 && s.grass > 0.3)?;
        let mut floor = f32::MIN;
        for k in 0..12 {
            // (The round is an oval that swells.)
            let q = p + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 12.) * Vec2::new(1.25, 1.) * reach_m;
            let s = c.shoal(q.x, q.y).filter(|s| s.to_isle > 1. && s.share > 0.6)?;
            debug_assert!(s.isle < 0.5);
            floor = floor.max(c.drawn_height(q.x, q.y));
        }
        let w = water(c, p.x, p.y).filter(|w| w.level - floor > 1.9)?;
        Some(Pasture { seed, at: Vec3::new(p.x, floor.min(w.level - 1.9), p.y), reach_m, size })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The heads are grown over from crown to foot, meadows lie between
    /// them, and everything stays under the water.
    #[test]
    #[ignore = "slow: builds the continent"]
    fn a_lagoons_heads_are_overgrown_and_nothing_breaks_its_surface() {
        let data = solvane_base::repo::data();
        let c = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
        for l in c.map.lagoons() {
            let (mut min, mut max) = (Vec2::MAX, Vec2::MIN);
            for p in &l.line {
                (min, max) = (min.min(Vec2::from(*p) - l.half_m - 20.), max.max(Vec2::from(*p) + l.half_m + 20.));
            }
            let heads = c.coral_heads(min.into(), max.into());
            let (mut corals, mut grass, mut others) = (0, 0, 0);
            grow(&c, min, max, &mut |kind, _, at| {
                let p = at.position;
                let level = c.water_level(p.x, p.z).unwrap();
                let top = p.y + tall(kind) * at.scale;
                assert!(top < level - 0.4, "{kind} at {p} reaches {top} in a sea at {level}");
                match kind {
                    MEADOW => grass += 1,
                    ANTLER | STAGHORN | BRAIN | TABLE | LAGOON_TABLE | SPONGES => corals += 1,
                    _ => others += 1,
                }
            });
            println!("{}: {} heads, {corals} corals, {grass} tufts of grass, {others} other things", l.id, heads.len());
            assert!(heads.len() > 60 && corals > 40 * heads.len() / 2 && grass > 2000 && others > 1000);
        }
    }
}
