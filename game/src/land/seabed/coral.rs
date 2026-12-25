//! What grows on the great reefs (`areas::continent::coral` raises them):
//! coral edge to edge on every terrace, many kinds at once, and nothing in
//! the lanes of sand between. Each kind gathers in thickets of its own, as
//! slow noise says, big shapes stand among the small ones, and boulders of
//! living rock hide the steps of the terraces. The pictures it follows are
//! in `calibration/seabed/concept/views`.

use super::floor::{lattice, CRAWLERS, HEAD};
use super::*;
use crate::land::strand::{self, SHELLS, SHINGLE};
use engine::solids::Solid;
use solvane_areas::noise::fbm2;

const TABLE: &str = "coral_tables";
const BOULDER: &str = "coral_boulders";
const PINNACLE: &str = "coral_pinnacles";
const STAGHORN: &str = "coral_staghorn";
const ANTLER: &str = "coral_antlers";
const BRAIN: &str = "coral_brains";
const SPONGES: &str = "coral_sponges";
const FAN: &str = "coral_fans";

/// Each kind with its models (`game/assets/props/reef/`) and how far off
/// their levels of detail are drawn, m. The last is the third one simplified.
const KINDS: [(&str, &[&str], [f32; 4]); 8] = [
    (TABLE, &["table_coral"], [7., 16., 30., 70.]),
    (BOULDER, &["boulder_a", "boulder_b"], [6., 14., 28., 60.]),
    (PINNACLE, &["pinnacle"], [10., 22., 45., 100.]),
    (STAGHORN, &["staghorn"], [4., 9., 18., 33.]),
    (ANTLER, &["antler"], [4., 9., 18., 33.]),
    (BRAIN, &["brain"], [4., 9., 18., 35.]),
    (SPONGES, &["sponges"], [4., 9., 18., 33.]),
    (FAN, &["soft_fan"], [4., 9., 18., 36.]),
];

/// The lattices of the big shapes and of the small ones, m.
const BIG: f32 = 4.6;
const SMALL: f32 = 1.4;
/// And of what clings to the steps and to the wall at the end.
const CLING: f32 = 0.85;
/// And of what lies in the lanes.
const STREWN: f32 = 1.2;
const SALT: u64 = 0xC0_7A1_5;

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    let props = crate::pockets::props_dir();
    let levels = |name: &str, until: [f32; 4]| {
        let mut out = vec![];
        for (level, until) in ["", "_lod1", "_lod2"].iter().zip(until) {
            let path = props.join(format!("reef/{name}{level}.glb"));
            let mut parts = crate::material_assets::scene(&path, &props)?.parts;
            match (parts.pop(), parts.is_empty()) {
                (Some(mesh), true) => out.push(LodLevel::new(mesh, until)),
                _ => return Err(EngineError::InvalidValue(format!("{}: one part expected", path.display()))),
            }
        }
        // Few faces, but never under half of the third level's: asked for
        // less, a ragged boulder comes back as a tent.
        let faces = out[2].mesh.face_count() as f32;
        let far = out[2].mesh.simplified((320. / faces).clamp(0.5, 1.));
        out.push(LodLevel::new(far, until[3]));
        Ok(out)
    };
    for (kind, names, until) in KINDS {
        let set = names.iter().map(|n| Ok((levels(n, until)?, Footing::None)));
        out.push((kind.into(), true, set.collect::<EngineResult<Vec<_>>>()?));
    }
    Ok(())
}

/// How many levels of a kind, nearest first, cast the sun's shadow: farther
/// off the water has swallowed it.
pub(super) fn shadowed(kind: &str) -> Option<usize> {
    KINDS.iter().any(|k| k.0 == kind).then_some(2)
}

/// Does the reef or its wall reach this near? The blocks and slabs that the
/// land lays on steep ground keep off.
pub(in crate::land) fn near(c: &Continent, x: f32, z: f32) -> bool {
    [[0., 0.], [5., 0.], [-5., 0.], [0., 5.], [0., -5.]].iter().any(|d| c.coral(x + d[0], z + d[1]).is_some())
}

/// Does the reef come within `reach` of a spot? A formation of rock stands
/// up to eight metres round its middle.
pub(super) fn within(c: &Continent, x: f32, z: f32, reach: f32) -> bool {
    (0..8).any(|i| {
        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        c.coral(x + sin * reach, z + cos * reach).is_some()
    })
}

/// Is a spot the reef's own, so that the open floor's dressing keeps off?
pub(super) fn holds(c: &Continent, x: f32, z: f32) -> bool {
    c.coral(x, z).is_some_and(|r| r.share > 0.15)
}

struct Growth<'a> {
    c: &'a Continent,
    seed: u64,
}

impl Growth<'_> {
    /// Rock a coral `radius` wide can stand on, clear of the lanes.
    fn stands(&self, p: Vec2, radius: f32) -> bool {
        self.stands_by(p, radius, 0.45)
    }

    /// The same, with as much of a lane as `sand` allowed.
    fn stands_by(&self, p: Vec2, radius: f32, sand: f32) -> bool {
        let clear = |d: Vec2| {
            self.c.coral(p.x + d.x, p.y + d.y).is_some_and(|r| r.share > 0.2 && r.lane < sand)
        };
        clear(Vec2::ZERO) && [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].iter().all(|d| clear(*d * radius))
    }

    /// How far the rock falls within a stride of here, m.
    fn step(&self, p: Vec2) -> f32 {
        let h = |x: f32, z: f32| self.c.height(p.x + x, p.y + z);
        let all = [h(1.1, 0.), h(-1.1, 0.), h(0., 1.1), h(0., -1.1)];
        all.iter().fold(f32::MIN, |a, b| a.max(*b)) - all.iter().fold(f32::MAX, |a, b| a.min(*b))
    }

    /// How much a kind likes it here: its thickets, -1 to 1.
    fn likes(&self, salt: u64, wide: f32, p: Vec2) -> f32 {
        fbm2(self.seed ^ SALT ^ salt, p.x / wide, p.y / wide, 2) * 1.8
    }

    fn big(&self, p: Vec2, rng: &mut Rng) -> Option<(&'static str, f32, f32)> {
        let out = self.c.coral(p.x, p.y)?.out;
        if rng.chance(0.075) && self.stands(p, 2.) {
            return Some((PINNACLE, rng.range([0.5, 1.]), 0.35));
        }
        // Steps and the wall at the end wear boulders, the flats tables.
        if self.step(p) > 0.75 || out > 0.86 || rng.chance(0.22) {
            return self.stands(p, 1.1).then(|| (BOULDER, rng.range([0.75, 1.6]), 0.3));
        }
        let tables = 0.42 + 0.7 * self.likes(3, 13., p);
        (rng.f32() < tables && self.stands(p, 0.7)).then(|| (TABLE, rng.range([0.8, 2.1]), 0.06))
    }

    fn small(&self, p: Vec2, rng: &mut Rng) -> Option<(&'static str, f32, f32)> {
        if !self.stands(p, 0.35) {
            return None;
        }
        // The kind that likes the spot best, with a stranger here and there.
        let of = [
            (STAGHORN, 0.2, 9., [0.55, 1.25], 0.05),
            (ANTLER, 0.34, 8., [0.6, 1.4], 0.05),
            (HEAD, 0.22, 7., [0.8, 1.6], 0.05),
            (FAN, 0.12, 6., [0.5, 1.1], 0.05),
            (BRAIN, 0.1, 6., [0.6, 1.4], 0.12),
            (SPONGES, 0.0, 7., [0.45, 1.], 0.05),
            (TABLE, 0.12, 6., [0.4, 0.7], 0.05),
        ];
        let score = |i: usize| of[i].1 + self.likes(20 + i as u64, of[i].2, p);
        let mut best = (0..of.len()).max_by(|a, b| score(*a).total_cmp(&score(*b)))?;
        if rng.chance(0.2) {
            best = (rng.next_u64() % of.len() as u64) as usize;
        }
        let (kind, _, _, size, sunk) = of[best];
        Some((kind, rng.range(size), sunk))
    }

    /// A coral on its foot, leaning a little.
    fn stood(&self, p: Vec2, (kind, size, sunk): (&'static str, f32, f32), rng: &mut Rng) -> (&'static str, Place) {
        let foot = self.c.drawn_height(p.x, p.y) - sunk * size;
        let lean = if kind == PINNACLE { 3. } else { 9. };
        let place = Place::new(p.x, foot, p.y)
            .with_yaw_deg(rng.range([-180., 180.]))
            .with_pitch_deg(rng.range([-lean, lean]))
            .with_roll_deg(rng.range([-lean, lean]))
            .with_scale(size);
        (kind, place)
    }

    /// What gathers in the lanes: broken coral and shells where the rock
    /// ends, a starfish or an urchin, and hardly anything in the middle.
    fn strewn(&self, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
        let r = self.c.coral(p.x, p.y).filter(|r| r.share > 0.3 && r.lane > 0.25)?;
        let edge = 1. - solvane_base::ease::smoothstep(0.75, 1., r.lane);
        if rng.f32() > 0.09 + 0.75 * edge {
            return None;
        }
        let (kind, size, sunk) = match rng.f32() {
            v if v < 0.46 => (SHINGLE, [0.8, 1.6], 0.),
            v if v < 0.6 => (TALUS, [0.3, 0.7], 0.03),
            v if v < 0.76 => (SHELLS, [0.8, 1.5], 0.),
            v if v < 0.88 => (CRAWLERS, [0.8, 1.4], 0.),
            _ if edge > 0.5 => (HEAD, [0.5, 1.], 0.05),
            _ => return None,
        };
        Some((kind, strand::rest(self.c, p, rng.range([-180., 180.]), rng.range(size), sunk)))
    }

    fn clings(&self, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
        if self.step(p) < 1. || !self.stands_by(p, 0., 0.7) {
            return None;
        }
        let (kind, size) = CLINGING[(rng.next_u64() % CLINGING.len() as u64) as usize];
        let size = size * rng.range([0.6, 1.3]);
        if kind == TABLE {
            return Some(self.stood(p, (kind, size, 0.25), rng));
        }
        Some((kind, strand::rest(self.c, p, rng.range([-180., 180.]), size, 0.08)))
    }
}

/// What clings to steep rock: shelves of table coral stand level out of it,
/// everything else grows away from the face.
const CLINGING: [(&str, f32); 7] =
    [(TABLE, 0.75), (FAN, 0.95), (SPONGES, 0.75), (PLATES, 1.), (BRAIN, 0.9), (HEAD, 1.2), (BOULDER, 0.75)];

/// Lighter and darker, warmer and paler: no two thickets quite alike.
fn tint(rng: &mut Rng) -> Color {
    let light = rng.range([0.8, 1.]);
    let warm = rng.range([-0.09, 0.09]);
    let of = |v: f32| (255. * (light + v).clamp(0., 1.)) as u8;
    rgb(of(warm), of(-warm.abs() * 0.5), of(-warm))
}

/// Grow the reef between `min` and `max`, on the world's own lattice.
pub(super) fn grow(c: &Continent, min: Vec2, max: Vec2, put: &mut dyn FnMut(&'static str, u64, Place)) {
    let g = Growth { c, seed: c.map.seed };
    for (side, salt) in [(BIG, 1u64), (SMALL, 2), (CLING, 3), (STREWN, 4)] {
        let (a, b) = lattice(min, max, side);
        for i in a.x - 1..=b.x {
            for j in a.y - 1..=b.y {
                let mut rng = Rng::new(hash3(g.seed ^ SALT ^ (salt << 40), i, j));
                let p = Vec2::new(i as f32 + rng.range([0.1, 0.9]), j as f32 + rng.range([0.1, 0.9])) * side;
                if p.x < min.x || p.x >= max.x || p.y < min.y || p.y >= max.y || c.coral(p.x, p.y).is_none() {
                    continue;
                }
                let place = if side == CLING {
                    g.clings(p, &mut rng)
                } else if side == STREWN {
                    g.strewn(p, &mut rng)
                } else {
                    let some = if side == BIG { g.big(p, &mut rng) } else { g.small(p, &mut rng) };
                    some.map(|some| g.stood(p, some, &mut rng))
                };
                let Some((kind, place)) = place else { continue };
                let place = place.with_tint(tint(&mut rng));
                put(kind, rng.next_u64(), place);
            }
        }
    }
}

/// Where streams of fish wind over a reef, up to four round a corner of the
/// lattice the shoals live on: the middle of each round, clear of the
/// corals under `reach` (m along x and z).
pub(crate) fn streams_of_fish(c: &Continent, i: i64, j: i64, reach: [f32; 2]) -> Vec<(u64, Vec3)> {
    let corner = Vec2::new(i as f32, j as f32) * CELL;
    [[-1., -1.], [1., -1.], [-1., 1.], [1., 1.]]
        .into_iter()
        .enumerate()
        .filter_map(|(k, [a, b])| {
            let seed = hash3(c.map.seed ^ SALT ^ (k as u64 + 1), i, j);
            let mut rng = Rng::new(seed);
            let off = Vec2::new(a, b) * Vec2::new(rng.range([5., 11.]), rng.range([5., 11.]));
            let p = corner + off;
            c.coral(p.x, p.y)?;
            let level = water(c, p.x, p.y)?.level;
            let mut top = f32::MIN;
            for k in 0..16 {
                let (s, co) = (k as f32 * std::f32::consts::TAU / 16.).sin_cos();
                for share in [0.8, 1.2] {
                    top = top.max(c.drawn_height(p.x + co * share * reach[0], p.y + s * share * reach[1]));
                }
            }
            let y = top + 1.2;
            (y < level - 0.7).then_some((seed, Vec3::new(p.x, y, p.y)))
        })
        .collect()
}

/// What stops a swimmer: the living rock, not the branches on it.
fn solid(kind: &str, at: &Place) -> Option<Solid> {
    let (wide, high) = match kind {
        PINNACLE => (1.15, 4.1),
        BOULDER => (0.95, 1.3),
        _ => return None,
    };
    Some(Solid::post(at.position, wide * at.scale, high * at.scale))
}

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) {
    grow(c, tile.min(), tile.max(), &mut |kind, key, at| {
        let Some(model) = land.models.by_kind(kind, key) else { return };
        tile.place(model, at);
        if let Some(solid) = solid(kind, &at) {
            tile.add_solid(solid);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    #[ignore = "slow: builds the continent"]
    fn a_great_reef_is_grown_edge_to_edge_and_its_lanes_stay_open() {
        let data = solvane_base::repo::data();
        let c = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
        let (min, max) = (Vec2::new(-2440., 3680.), Vec2::new(-2380., 3740.));
        let mut all = vec![];
        grow(&c, min, max, &mut |kind, _, at| all.push((kind, at)));
        let (mut rock, mut covered) = (0, 0);
        for i in 0..60 {
            for j in 0..60 {
                let p = min + Vec2::new(i as f32, j as f32);
                let r = c.coral(p.x, p.y).unwrap();
                if r.lane < 0.1 && r.share > 0.9 {
                    rock += 1;
                    let near = |at: &Place| flat::dist(at.position, [p.x, p.y]) < 1.6;
                    covered += usize::from(all.iter().any(|(_, at)| near(at)));
                }
            }
        }
        println!("{} corals, {covered} of {rock} m2 covered", all.len());
        assert!(covered * 10 > rock * 9);
        // (Shells and broken bits lie in the lanes on purpose.)
        for (kind, at) in all.iter().filter(|(kind, _)| KINDS.iter().any(|k| k.0 == *kind)) {
            let p = at.position;
            // What clings to a lane's wall may reach a little over its sand.
            assert!(c.coral(p.x, p.z).unwrap().lane < 0.7, "{kind} in a lane at {p}");
            assert!(p.y + at.scale < -0.6, "{kind} breaks the surface at {p}");
        }
    }
}
