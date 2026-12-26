//! The forests of giant kelp (`areas::continent::kelp` lays their ground):
//! pillars of kelp from the rock to the surface, closest along the aisle in
//! the middle, where the light falls in; boulders at their feet, low weed,
//! urchins and broken stone. The picture it follows is
//! `calibration/seabed/concept/views/kelp-cathedral.webp`.

mod giant;

use super::coral::{self, BOULDER, SPONGES};
use super::floor::{lattice, CRAWLERS, HEAD};
use super::*;
use crate::land::strand::{self, SHELLS, SHINGLE};

/// Giant kelp for shallow, middling and deep water, by the metres it fills.
const GIANTS: [(&str, f32); 3] = [("kelp_giant_low", 8.5), ("kelp_giant", 11.), ("kelp_giant_tall", 14.)];
/// How far off its levels of detail are drawn, m.
const SEEN: [f32; 3] = [9., 24., 64.];
const VARIANTS: u64 = 3;

/// The lattices of the pillars, of the rocks and of the small things, m.
const PILLAR: f32 = 3.1;
const ROCKS: f32 = 3.6;
const SMALL: f32 = 1.5;
const SALT: u64 = 0x6E_1B_7;

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    for (n, (kind, height)) in GIANTS.into_iter().enumerate() {
        let set = (0..VARIANTS).map(|k| Ok((giant::levels(k + 7 * n as u64, height, SEEN)?, Footing::None)));
        out.push((kind.into(), true, set.collect::<EngineResult<Vec<_>>>()?));
    }
    Ok(())
}

/// How many levels of a kind, nearest first, cast the sun's shadow.
pub(super) fn shadowed(kind: &str) -> Option<usize> {
    GIANTS.iter().any(|g| g.0 == kind).then_some(2)
}

/// Is a spot the forest's own, so that the open floor's dressing keeps off?
pub(super) fn holds(c: &Continent, x: f32, z: f32) -> bool {
    c.kelp(x, z).is_some_and(|k| k.share > 0.3)
}

/// Does a forest come within `reach` of a spot?
pub(super) fn within(c: &Continent, x: f32, z: f32, reach: f32) -> bool {
    (0..8).any(|i| {
        let to = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * reach;
        c.kelp(x + to.x, z + to.y).is_some()
    })
}

/// A pillar of kelp at `p`: stretched so that its crown floats just under
/// the surface.
fn pillar(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let k = c.kelp(p.x, p.y).filter(|k| k.aisle < 0.12)?;
    // Two rows stand by the aisle like columns; behind them it thins to
    // groves with room between.
    let grove = solvane_areas::noise::fbm2(c.map.seed ^ SALT, p.x / 11., p.y / 11., 2);
    let close = if k.off < 9. { 0.92 } else { 0.55 + 1.1 * grove };
    if rng.f32() > close * k.share {
        return None;
    }
    let w = water(c, p.x, p.y)?;
    let foot = c.drawn_height(p.x, p.y);
    let deep = w.level - foot;
    if !(6. ..17.).contains(&deep) {
        return None;
    }
    let (kind, own) = GIANTS.into_iter().min_by(|a, b| (a.1 - deep).abs().total_cmp(&(b.1 - deep).abs()))?;
    let wide = rng.range([0.85, 1.25]);
    // All of them float down the same current.
    let place = Place::new(p.x, foot, p.y).with_yaw_deg(rng.range([-32., 32.]));
    Some((kind, Place { stretch: Vec3::new(wide, deep / own, wide), ..place }))
}

/// The rock of the outcrops wears crusts of its own: violet, rust and olive.
const CRUSTS: [(u8, u8, u8); 4] = [(206, 158, 206), (222, 168, 140), (178, 184, 146), (214, 206, 198)];
/// What grows on a block of it, and how large.
const ON_ROCK: [(&str, f32); 6] = [(HEAD, 1.), (HEAD, 0.7), (CRAWLERS, 1.3), (PLATES, 0.7), (KELP, 0.45), (SPONGES, 0.6)];

/// Broken blocks in steps on the outcrops, overgrown, the largest beside
/// the aisle, with a boulder here and there.
fn rocks(c: &Continent, p: Vec2, rng: &mut Rng, put: &mut dyn FnMut(&'static str, Place)) {
    let Some(k) = c.kelp(p.x, p.y).filter(|k| k.share > 0.35 && k.aisle < 0.35) else { return };
    let near = 1. - solvane_base::ease::smoothstep(6., 13., k.off);
    if !rng.chance(0.35 + 0.5 * near) {
        return;
    }
    let great = rng.range([0.8, 1.3]) + 0.7 * near * rng.f32();
    let yaw = rng.range([-180., 180.]);
    let (r, g, b) = CRUSTS[(rng.next_u64() % CRUSTS.len() as u64) as usize];
    let crust = rgb(r, g, b);
    if rng.chance(0.22) {
        let at = Place::new(p.x, c.drawn_height(p.x, p.y) - 0.5 * great, p.y).with_yaw_deg(yaw).with_scale(great * 0.8);
        put(BOULDER, at.with_tint(crust));
        return;
    }
    // A bed, a smaller one set back on it, and blocks fallen off in front.
    let turn = Quat::from_rotation_y(yaw.to_radians());
    let half = Vec3::new(rng.range([0.9, 1.5]), rng.range([0.38, 0.62]), rng.range([0.7, 1.15])) * great;
    let floor = Vec3::new(p.x, c.drawn_height(p.x, p.y), p.y);
    let bed = floor + Vec3::Y * 0.25 * half.y;
    let step = Vec3::new(rng.range([0.5, 0.75]), rng.range([0.7, 1.1]), rng.range([0.5, 0.75])) * half;
    let back = turn * Vec3::new(rng.range([-0.3, 0.3]) * half.x, 0., -0.25 * half.z);
    let mut blocks = vec![(bed, half), (bed + back + Vec3::Y * (0.75 * half.y + 0.75 * step.y), step)];
    for _ in 0..rng.count([1, 3]) {
        let part = half * Vec3::new(rng.range([0.3, 0.55]), rng.range([0.4, 0.8]), rng.range([0.35, 0.6]));
        let to = turn * Vec3::new(rng.range([-1.2, 1.2]) * half.x, 0., rng.range([1., 1.5]) * half.z);
        let q = Vec2::new(p.x + to.x, p.y + to.z);
        if c.kelp(q.x, q.y).is_some_and(|k| k.aisle < 0.6) {
            blocks.push((Vec3::new(q.x, c.drawn_height(q.x, q.y) + 0.15 * part.y, q.y), part));
        }
    }
    for (middle, half) in blocks {
        let own = yaw + rng.range([-16., 16.]);
        let block = Place { position: middle, yaw_degrees: own, pitch_degrees: rng.range([-8., 8.]), ..Place::default() };
        put(LEDGE, Place { stretch: half / rock::LEDGE_SIZE, ..block.with_tint(crust.lerp(Color::WHITE, 0.4 * rng.f32())) });
        let turn = Quat::from_rotation_y(own.to_radians());
        for _ in 0..rng.count([2, 5]) {
            let (kind, size) = ON_ROCK[(rng.next_u64() % ON_ROCK.len() as u64) as usize];
            let to = turn * Vec3::new(rng.range([-0.7, 0.7]) * half.x, 0.8 * half.y, rng.range([-0.7, 0.7]) * half.z);
            let at = middle + to;
            let turned = if kind == KELP { rng.range([-40., 40.]) } else { rng.range([-180., 180.]) };
            put(kind, Place::new(at.x, at.y, at.z).with_yaw_deg(turned).with_scale(size * rng.range([0.6, 1.2])));
        }
    }
}

/// What lies and grows at their feet.
fn small(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let k = c.kelp(p.x, p.y).filter(|k| k.share > 0.2)?;
    let (kind, size, sunk) = if k.aisle > 0.5 {
        // The aisle stays sand, with a shell here and there.
        match rng.f32() {
            v if v < 0.07 => (SHELLS, [0.8, 1.5], 0.),
            v if v < 0.1 => (CRAWLERS, [0.8, 1.3], 0.),
            v if v < 0.1 + 0.3 * (1. - k.aisle) => (SHINGLE, [0.8, 1.6], 0.),
            _ => return None,
        }
    } else {
        match rng.f32() {
            v if v < 0.16 => (KELP, [0.3, 0.75], 0.05),
            v if v < 0.3 => (CRAWLERS, [1., 1.9], 0.),
            v if v < 0.42 => (HEAD, [0.6, 1.4], 0.05),
            v if v < 0.52 => (TALUS, [0.4, 0.9], 0.03),
            v if v < 0.62 => (SHINGLE, [0.8, 1.6], 0.),
            v if v < 0.72 => (GRASS, [0.8, 1.6], 0.03),
            v if v < 0.76 => (SHELLS, [0.8, 1.4], 0.),
            _ => return None,
        }
    };
    let turn = if [KELP, GRASS].contains(&kind) { 40. } else { 180. };
    Some((kind, strand::rest(c, p, rng.range([-turn, turn]), rng.range(size), sunk)))
}

/// Plant the forest between `min` and `max`, on the world's own lattice.
pub(super) fn grow(c: &Continent, min: Vec2, max: Vec2, put: &mut dyn FnMut(&'static str, u64, Place)) {
    if c.map.kelp().is_empty() {
        return;
    }
    let holds = |p: Vec2| p.x >= min.x && p.x < max.x && p.y >= min.y && p.y < max.y;
    for (side, salt) in [(PILLAR, 1u64), (ROCKS, 2), (SMALL, 3)] {
        let (a, b) = lattice(min, max, side);
        for i in a.x - 1..=b.x {
            for j in a.y - 1..=b.y {
                let mut rng = Rng::new(hash3(c.map.seed ^ SALT ^ (salt << 40), i, j));
                let p = Vec2::new(i as f32 + rng.range([0.08, 0.92]), j as f32 + rng.range([0.08, 0.92])) * side;
                if !holds(p) || c.kelp(p.x, p.y).is_none() {
                    continue;
                }
                let mut dye = Rng::new(rng.next_u64());
                let mut lay = |kind, place: Place| {
                    let own = if place.tint == Color::WHITE { coral::tint(kind, &mut dye) } else { place.tint };
                    put(kind, dye.next_u64(), place.with_tint(own));
                };
                match side {
                    ROCKS => rocks(c, p, &mut rng, &mut lay),
                    PILLAR => {
                        if let Some((kind, place)) = pillar(c, p, &mut rng) {
                            lay(kind, place);
                        }
                    }
                    _ => {
                        if let Some((kind, place)) = small(c, p, &mut rng) {
                            lay(kind, place);
                        }
                    }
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
    });
}

/// Where files of fish wind between the pillars, one round a corner of the
/// lattice the shoals live on: high enough over the rock, under the crowns.
pub(crate) fn streams_of_fish(c: &Continent, i: i64, j: i64) -> Option<(u64, Vec3)> {
    let seed = hash3(c.map.seed ^ SALT ^ 9, i, j);
    let mut rng = Rng::new(seed);
    let p = Vec2::new(i as f32 + rng.range([-0.3, 0.3]), j as f32 + rng.range([-0.3, 0.3])) * CELL;
    c.kelp(p.x, p.y).filter(|k| k.share > 0.6)?;
    let w = water(c, p.x, p.y)?;
    let y = w.bed.y + rng.range([3.6, 5.]).max(0.42 * w.depth());
    Some((seed, Vec3::new(p.x, y, p.y)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "slow: builds the continent"]
    fn a_kelp_forest_reaches_the_surface_and_leaves_its_aisle_open() {
        let data = solvane_base::repo::data();
        let c = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
        for f in c.map.kelp() {
            let (mut min, mut max) = (Vec2::MAX, Vec2::MIN);
            for p in &f.line {
                (min, max) = (min.min(Vec2::from(*p) - f.half_m - 20.), max.max(Vec2::from(*p) + f.half_m + 20.));
            }
            let (mut giants, mut others) = (0, 0);
            grow(&c, min, max, &mut |kind, _, at| {
                let p = at.position;
                let Some(own) = GIANTS.iter().find(|g| g.0 == kind).map(|g| g.1) else {
                    others += 1;
                    return;
                };
                giants += 1;
                let top = p.y + own * at.stretch.y;
                let level = c.water_level(p.x, p.z).unwrap();
                assert!((top - level).abs() < 0.05, "{kind} ends at {top} under a sea at {level}, at {p}");
                assert!((0.68..1.3).contains(&at.stretch.y), "{kind} is stretched by {}", at.stretch.y);
                assert!(c.kelp(p.x, p.z).unwrap().aisle < 0.15, "{kind} in the aisle at {p}");
            });
            println!("{}: {giants} giants, {others} other things", f.id);
            assert!(giants > 600 && others > 1000);
        }
    }
}
