//! What grows in a wide valley of the sea (`solvane_areas::continent::
//! valley`): coral on its ridge, sea grass on its slope, small reefs in its
//! sand. It follows `calibration/seabed/concept/views/whale-valley.webp`. The
//! whales that pass over it are `crate::shallows::whales`.
use super::coral::{self, ANTLER, BOULDER, BRAIN, FAN, PINNACLE, SPONGES, STAGHORN, TABLE};
use super::floor::{lattice, CRAWLERS, HEAD, MEADOW, WHIPS};
use super::*;
use crate::land::strand::{self, SHELLS, SHINGLE};
use solvane_areas::continent::valley::{Life, Trough, ValleySpec};
use solvane_areas::noise::fbm2;

/// The lattices of the big things, of the corals and of the grass, m.
const BIG: f32 = 3.8;
const SMALL: f32 = 1.35;
const BLADES: f32 = 0.95;
const SALT: u64 = 0x7A_11_01;

/// Is a spot the valley's own, so that the open floor's dressing keeps off?
pub(super) fn holds(c: &Continent, x: f32, z: f32) -> bool {
    c.trough(x, z).is_some_and(|v| v.share > 0.3)
}

/// Does a valley come within `reach` of a spot?
pub(super) fn within(c: &Continent, x: f32, z: f32, reach: f32) -> bool {
    (0..8).any(|i| {
        let to = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * reach;
        c.trough(x + to.x, z + to.y).is_some()
    })
}

/// The valley of the whales at a spot.
fn whales(c: &Continent, p: Vec2) -> Option<Trough> {
    c.trough(p.x, p.y).filter(|v| v.life == Life::Whales)
}

/// The valleys that whales pass over.
fn wide(c: &Continent) -> impl Iterator<Item = &ValleySpec> {
    c.map.valleys().iter().filter(|v| v.life == Life::Whales)
}

/// Boulders, broken blocks and tables: thick on the ridge and the small
/// reefs, a few on the slope, none in the sand.
fn big(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let v = whales(c, p).filter(|v| v.share > 0.3 && v.sand < 0.1)?;
    let rock = v.ridge.max(if v.isle > 0.15 { 1. } else { 0. });
    if rng.f32() > (0.72 * rock).max(0.16 * v.slope) {
        return None;
    }
    let mut yaw = rng.range([-180., 180.]);
    let y = c.drawn_height(p.x, p.y);
    let on_ridge = v.ridge > 0.15 && v.isle < 0.15;
    if rng.chance(if on_ridge { 0.62 } else { 0.3 }) {
        // On the ridge they are its beds, broken off along the valley, and
        // stand out over the sand.
        let (half, up) = if on_ridge {
            yaw = v.yaw_deg + 90. + rng.range([-24., 24.]);
            (Vec3::new(rng.range([1.5, 3.3]), rng.range([0.4, 0.8]), rng.range([1., 2.1])), 0.75)
        } else {
            (Vec3::new(rng.range([0.8, 1.9]), rng.range([0.35, 0.75]), rng.range([0.6, 1.4])), 0.25)
        };
        let place = Place {
            position: Vec3::new(p.x, y + up * half.y, p.y),
            yaw_degrees: yaw,
            pitch_degrees: rng.range([-7., 7.]),
            stretch: half / rock::LEDGE_SIZE,
            ..Place::default()
        };
        return Some((LEDGE, place));
    }
    let (kind, size, sunk) = match rng.f32() {
        r if r < 0.66 => (BOULDER, [0.7, 1.9], 0.35),
        r if r < 0.8 => (PINNACLE, [0.4, 0.8], 0.3),
        _ => (TABLE, [0.8, 1.6], 0.06),
    };
    let size = rng.range(size);
    Some((kind, Place::new(p.x, y - sunk * size, p.y).with_yaw_deg(yaw).with_scale(size)))
}

/// Corals of many kinds on the rock, a few between the grass, shells and
/// pebbles on the sand.
fn small(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let v = whales(c, p).filter(|v| v.share > 0.2)?;
    let grove = fbm2(c.map.seed ^ SALT, p.x / 7., p.y / 7., 2);
    let (kind, size, sunk) = if v.isle > 0.04 || v.ridge > 0.12 {
        match rng.f32() + 0.4 * grove {
            r if r < 0.06 => (STAGHORN, [0.4, 0.9], 0.05),
            r if r < 0.3 => (ANTLER, [0.5, 1.3], 0.05),
            r if r < 0.38 => (HEAD, [0.7, 1.6], 0.05),
            r if r < 0.5 => (BRAIN, [0.5, 1.1], 0.12),
            r if r < 0.62 => (FAN, [0.7, 1.4], 0.05),
            r if r < 0.7 => (SPONGES, [0.5, 1.], 0.05),
            r if r < 0.73 => (WHIPS, [0.8, 1.4], 0.05),
            r if r < 0.78 => (TALUS, [0.4, 0.9], 0.03),
            _ => return None,
        }
    } else if v.sand > 0.5 {
        match rng.f32() {
            r if r < 0.02 => (SHELLS, [0.8, 1.6], 0.),
            r if r < 0.03 => (CRAWLERS, [0.8, 1.4], 0.),
            r if r < 0.036 => (SHINGLE, [0.7, 1.4], 0.),
            _ => return None,
        }
    } else {
        match rng.f32() {
            r if r < 0.02 => (HEAD, [0.6, 1.3], 0.05),
            r if r < 0.08 => (ANTLER, [0.5, 1.], 0.05),
            r if r < 0.1 => (FAN, [0.6, 1.1], 0.05),
            r if r < 0.12 => (SHINGLE, [0.7, 1.4], 0.),
            _ => return None,
        }
    };
    Some((kind, strand::rest(c, p, rng.range([-180., 180.]), rng.range(size), sunk)))
}

/// Sea grass: a meadow on the slope, thin tongues at the edge of the sand,
/// tufts among the ridge's corals.
fn blades(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let v = whales(c, p).filter(|v| v.share > 0.2 && v.sand < 0.7)?;
    let drift = fbm2(c.map.seed ^ SALT ^ 9, p.x / 8., p.y / 8., 2);
    let thick = if v.off < 0. {
        0.2 + 1.3 * v.slope.sqrt() + 0.7 * drift
    } else {
        0.34 + 0.9 * drift - 0.1 * v.ridge
    };
    if rng.f32() > thick {
        return None;
    }
    let (kind, size) = if rng.chance(0.35) { (GRASS, [1.4, 2.6]) } else { (MEADOW, [1.3, 2.2]) };
    Some((kind, strand::rest(c, p, rng.range([-40., 40.]), rng.range(size), 0.03)))
}

/// The branching corals of a valley are pale, ochre, rose and mauve.
fn colour(kind: &str, rng: &mut Rng) -> Color {
    const DYES: [(u8, u8, u8); 6] =
        [(244, 226, 188), (250, 208, 120), (246, 158, 186), (214, 160, 236), (238, 238, 214), (252, 176, 130)];
    if !matches!(kind, STAGHORN | ANTLER) {
        return coral::tint(kind, rng);
    }
    let (r, g, b) = DYES[(rng.next_u64() % DYES.len() as u64) as usize];
    rgb(r, g, b)
}

/// Plant the valley between `min` and `max`, on the world's own lattices.
fn grow(c: &Continent, min: Vec2, max: Vec2, put: &mut dyn FnMut(&'static str, u64, Place)) {
    if c.map.valleys().is_empty() {
        return;
    }
    type Kind = fn(&Continent, Vec2, &mut Rng) -> Option<(&'static str, Place)>;
    for (side, salt, kind) in [(BIG, 1u64, big as Kind), (SMALL, 2, small), (BLADES, 3, blades)] {
        let (a, b) = lattice(min, max, side);
        for i in a.x - 1..=b.x {
            for j in a.y - 1..=b.y {
                let mut rng = Rng::new(hash3(c.map.seed ^ SALT ^ (salt << 40), i, j));
                let p = Vec2::new(i as f32 + rng.range([0.05, 0.95]), j as f32 + rng.range([0.05, 0.95])) * side;
                if p.x < min.x || p.x >= max.x || p.y < min.y || p.y >= max.y {
                    continue;
                }
                if let Some((kind, place)) = kind(c, p, &mut rng) {
                    let tint = colour(kind, &mut rng);
                    put(kind, rng.next_u64(), place.with_tint(tint));
                }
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
        if kind == LEDGE {
            tile.add_solid(rock::ledge_solid(&at));
        }
    });
}

/// The small reefs whose fish live round a corner of the shoals' lattice.
pub(crate) fn fish_over_isles(c: &Continent, i: i64, j: i64) -> Vec<(u64, Vec3)> {
    let mut out = vec![];
    for (n, v) in c.map.valleys().iter().enumerate() {
        for (k, s) in v.isles.iter().enumerate() {
            let [x, z] = v.frame().to_world(s.at);
            if nearby(Vec3::new(x, 0., z)) == [i, j] {
                let up = c.map.frame.sea_level_m - v.deep_m + s.height_m + 1.;
                out.push((hash3(c.map.seed ^ SALT, n as i64, k as i64), Vec3::new(x, up, z)));
            }
        }
    }
    out
}

/// The shoals of silver fish in the open water of a valley, over its ridge and
/// its slope and well under the whales, near a corner of the shoals' lattice.
pub(crate) fn silver_shoals(c: &Continent, i: i64, j: i64) -> impl Iterator<Item = (u64, Vec3)> + '_ {
    const UP_M: f32 = 6.8;
    wide(c).enumerate().flat_map(move |(n, v)| {
        let spots = [[13., 34.], [-15., 58.], [10., 92.]];
        spots.into_iter().enumerate().filter_map(move |(k, at)| {
            let [x, z] = v.frame().to_world(at);
            let y = c.map.frame.sea_level_m - v.deep_m + UP_M;
            (nearby(Vec3::new(x, 0., z)) == [i, j])
                .then(|| (hash3(c.map.seed ^ SALT ^ 5, n as i64, k as i64), Vec3::new(x, y, z)))
        })
    })
}

/// The long round of the whales over a valley: up one side of its sand and
/// down the other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Round {
    /// The middle of it at the sea's surface.
    pub middle: Vec3,
    pub yaw_deg: f32,
    /// Half of its straight, and how wide it turns, m.
    pub half_m: f32,
    pub turn_m: f32,
}

/// The rounds of the whales that could be seen from `focus`.
pub(crate) fn rounds(c: &Continent, focus: Vec3) -> Vec<Round> {
    const TURN_M: f32 = 15.;
    wide(c)
        .map(|v| {
            let [x, z] = v.frame().to_world([0., 0.5 * (v.ahead_m - v.back_m)]);
            let half_m = 0.5 * (v.ahead_m + v.back_m) - TURN_M - 24.;
            Round { middle: Vec3::new(x, c.map.frame.sea_level_m, z), yaw_deg: v.yaw_deg, half_m, turn_m: TURN_M }
        })
        .filter(|r| engine::flat::dist(r.middle, focus) < r.half_m + 130.)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Coral crowds the ridge and grass the slope, the sand between them
    /// stays open, and nothing reaches up to the whales.
    #[test]
    #[ignore = "slow: builds the continent"]
    fn a_whale_valley_is_grown_on_both_sides_and_open_between() {
        let data = solvane_base::repo::data();
        let c = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
        let sea = c.map.frame.sea_level_m;
        for v in wide(&c) {
            let reach = v.half_m + v.ahead_m.max(v.back_m);
            let at = Vec2::from(v.at);
            let (mut coral, mut grass) = (0, 0);
            grow(&c, at - reach, at + reach, &mut |kind, _, place| {
                let t = c.trough(place.position.x, place.position.z).unwrap();
                let low = [SHELLS, CRAWLERS, SHINGLE, GRASS, MEADOW].contains(&kind);
                // (The foot of a small reef lies in the sand too.)
                assert!(low || t.isle > 0. || t.sand < 0.6, "{kind} in the open sand at {}", place.position);
                let high = if kind == PINNACLE { 3.2 } else { 1.6 } * place.scale;
                assert!(place.position.y + high < sea - 7., "{kind} stands in the whales' way at {}", place.position);
                coral += usize::from(!low && t.off > 0.);
                grass += usize::from([GRASS, MEADOW].contains(&kind) && t.off < 0.);
            });
            println!("{}: {coral} corals on the ridge, {grass} tufts on the slope", v.id);
            assert!(coral > 700 && grass > 1500, "{coral} corals, {grass} tufts");
        }
    }
}
