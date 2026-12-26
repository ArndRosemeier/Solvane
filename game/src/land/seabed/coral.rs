//! What grows on the great reefs (`areas::continent::coral` raises them):
//! coral edge to edge on every terrace, many kinds at once, and nothing in
//! the lanes of sand between. Each kind gathers in thickets of its own, as
//! slow noise says, big shapes stand among the small ones, and boulders of
//! living rock hide the steps of the terraces. The pictures it follows are
//! in `calibration/seabed/concept/views`.

use super::floor::{lattice, CRAWLERS, HEAD, WHIPS};
use super::*;
use crate::land::strand::{self, SHELLS, SHINGLE};
use engine::solids::Solid;
use solvane_areas::noise::fbm2;

pub(super) const TABLE: &str = "coral_tables";
pub(super) const BOULDER: &str = "coral_boulders";
pub(super) const PINNACLE: &str = "coral_pinnacles";
pub(super) const STAGHORN: &str = "coral_staghorn";
pub(super) const ANTLER: &str = "coral_antlers";
pub(super) const BRAIN: &str = "coral_brains";
pub(super) const SPONGES: &str = "coral_sponges";
pub(super) const FAN: &str = "coral_fans";
pub(super) const LAGOON_LUMP: &str = "lagoon_lumps";
pub(super) const LAGOON_TABLE: &str = "lagoon_tables";

/// Each kind with its models (`game/assets/props/reef/`) and how far off
/// their levels of detail are drawn, m. The last is the third one simplified.
const KINDS: [(&str, &[&str], [f32; 4]); 10] = [
    (TABLE, &["table_coral"], [7., 16., 30., 70.]),
    (BOULDER, &["boulder_a", "boulder_b"], [6., 14., 28., 60.]),
    (PINNACLE, &["pinnacle"], [10., 22., 45., 100.]),
    (STAGHORN, &["staghorn"], [4., 9., 18., 33.]),
    (ANTLER, &["antler"], [4., 9., 18., 33.]),
    (BRAIN, &["brain"], [4., 9., 18., 35.]),
    (SPONGES, &["sponges"], [4., 9., 18., 33.]),
    (FAN, &["fan_crimson", "fan_violet", "fan_gold"], [4., 9., 18., 36.]),
    // In the clear water of a lagoon one sees the heads from far off.
    (LAGOON_LUMP, &["boulder_a", "boulder_b"], [6., 14., 28., 170.]),
    (LAGOON_TABLE, &["table_coral"], [7., 16., 30., 130.]),
];

/// The lattices of the big shapes and of the small ones, m.
const BIG: f32 = 4.6;
const SMALL: f32 = 1.4;
/// And of what clings to the steps and to the wall at the end.
const CLING: f32 = 0.85;
/// And of what lies in the lanes.
const STREWN: f32 = 1.2;
/// On a drop-off: the shelves that stand out of its wall, and what grows on
/// the wall itself. A square metre of the map is three of the wall there.
const SHELF: f32 = 3.4;
const WALL: f32 = 0.54;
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
        let here = self.c.coral(p.x, p.y)?;
        if here.drop_m > 0. {
            return (self.stands(p, 0.5) && rng.chance(0.6)).then(|| (BOULDER, rng.range([0.7, 1.3]), 0.55));
        }
        let out = here.out;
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
        if !self.stands(p, 0.35) || self.on_wall(p) {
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
        if self.step(p) < 1. || !self.stands_by(p, 0., 0.7) || self.on_wall(p) {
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

/// On the wall of a drop-off.
impl Growth<'_> {
    fn on_wall(&self, p: Vec2) -> bool {
        self.c.coral(p.x, p.y).is_some_and(|r| r.drop_m > 0.4)
    }

    /// The way out over the deep, away from the rock.
    fn outward(&self, p: Vec2) -> Vec2 {
        let h = |x: f32, z: f32| self.c.height(p.x + x, p.y + z);
        Vec2::new(h(-1.6, 0.) - h(1.6, 0.), h(0., -1.6) - h(0., 1.6)).normalize_or_zero()
    }

    /// A shelf of broken rock that stands out of the wall over a dark
    /// hollow, with corals on it and whips and fans hanging from its lip.
    fn shelf(&self, p: Vec2, rng: &mut Rng, put: &mut dyn FnMut(&'static str, Place)) {
        let out = self.outward(p);
        if !self.on_wall(p) || self.step(p) < 2.2 || out == Vec2::ZERO || !rng.chance(0.62) {
            return;
        }
        let half = Vec3::new(rng.range([1.3, 2.8]), rng.range([0.42, 0.85]), rng.range([1.2, 2.4]));
        let y = self.c.height(p.x, p.y);
        let yaw = flat::yaw_to([0., 0.], [out.x, out.y]) + rng.range([-14., 14.]);
        let turn = Quat::from_rotation_y(yaw.to_radians());
        let middle = Vec3::new(p.x, y, p.y) + Vec3::new(out.x, 0., out.y) * half.z * rng.range([0.25, 0.6]);
        let slab = Place {
            position: middle,
            yaw_degrees: yaw,
            pitch_degrees: rng.range([-7., 5.]),
            stretch: half / rock::LEDGE_SIZE,
            ..Place::default()
        };
        put(LEDGE, slab);
        // Broken off from it and never quite in line: a block to each side.
        for side in [-1., 1.] {
            let part = Vec3::new(rng.range([0.45, 0.8]), rng.range([0.5, 0.95]), rng.range([0.5, 0.85]));
            let to = Vec3::new(side * half.x * (0.7 + 0.6 * part.x), rng.range([-0.35, 0.3]), -half.z * rng.range([0.1, 0.4]));
            let block = Place {
                position: middle + turn * to,
                yaw_degrees: yaw + rng.range([-24., 24.]),
                pitch_degrees: rng.range([-9., 9.]),
                stretch: half * part / rock::LEDGE_SIZE,
                ..slab
            };
            put(LEDGE, block);
        }
        // The hollow under it: rock set back in the shelf's own shade.
        let tall = rng.range([0.7, 1.5]);
        let shade = Place {
            position: middle - Vec3::Y * (half.y + tall * 0.7) - turn * Vec3::Z * half.z * 0.72,
            stretch: Vec3::new(half.x * 0.86, tall, half.z * 0.8) / rock::LEDGE_SIZE,
            ..slab
        };
        put(LEDGE, shade.with_tint(rgb(58, 70, 80)));
        let at = |x: f32, z: f32, up: f32| middle + turn * Vec3::new(x * half.x, up * half.y, z * half.z);
        for _ in 0..rng.count([5, 9]) {
            let (kind, size) = ON_SHELF[(rng.next_u64() % ON_SHELF.len() as u64) as usize];
            let spot = at(rng.range([-0.8, 0.8]), rng.range([-0.2, 0.85]), 0.82);
            put(kind, posed(spot, rng.range([-180., 180.]), rng.range([-8., 8.]), size * rng.range([0.7, 1.2])));
        }
        for _ in 0..rng.count([4, 8]) {
            let (kind, size) = UNDER_SHELF[(rng.next_u64() % UNDER_SHELF.len() as u64) as usize];
            let spot = at(rng.range([-0.85, 0.85]), rng.range([0.35, 0.9]), -0.8);
            put(kind, posed(spot, rng.range([-180., 180.]), 180. + rng.range([-10., 10.]), size * rng.range([0.7, 1.3])));
        }
    }

    /// Grown out from the wall and up to the light, its flat side to the
    /// open water.
    fn leaning(&self, p: Vec2, size: f32, rng: &mut Rng) -> Place {
        let out = self.outward(p);
        let face = Vec2::from_angle(rng.range([-0.7, 0.7])).rotate(out);
        Place::new(p.x, self.c.drawn_height(p.x, p.y) - 0.1 * size, p.y)
            .with_yaw_deg(flat::yaw_to([0., 0.], [face.x, face.y]))
            .with_pitch_deg(rng.range([24., 48.]))
            .with_scale(size)
    }

    /// Fans that stand out into the current, sponges and whips: all over the
    /// wall, thinner in its dark lower half.
    fn on_the_wall(&self, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
        let here = self.c.coral(p.x, p.y).filter(|r| r.drop_m > 0.2 && r.share > 0.3)?;
        let light = 1. - 0.035 * here.drop_m;
        if rng.f32() > 0.85 * light + 0.25 * self.likes(31, 6., p) {
            return None;
        }
        let (kind, size) = ON_WALL[(rng.next_u64() % ON_WALL.len() as u64) as usize];
        let size = size * rng.range([0.6, 1.25]);
        if kind == FAN || kind == FANS {
            return Some((kind, self.leaning(p, size, rng)));
        }
        if kind == WHIPS || self.step(p) < 1. {
            return Some(self.stood(p, (kind, size, 0.05), rng));
        }
        Some((kind, strand::rest(self.c, p, rng.range([-180., 180.]), size, 0.06)))
    }
}

fn posed(at: Vec3, yaw: f32, pitch: f32, size: f32) -> Place {
    Place::new(at.x, at.y, at.z).with_yaw_deg(yaw).with_pitch_deg(pitch).with_scale(size)
}

const ON_SHELF: [(&str, f32); 7] =
    [(TABLE, 0.7), (STAGHORN, 0.9), (FAN, 1.2), (ANTLER, 1.), (SPONGES, 0.8), (HEAD, 1.3), (WHIPS, 1.8)];
const UNDER_SHELF: [(&str, f32); 4] = [(WHIPS, 2.4), (WHIPS, 1.7), (FAN, 0.9), (SPONGES, 0.6)];
const ON_WALL: [(&str, f32); 11] = [
    (STAGHORN, 0.9),
    (STAGHORN, 0.6),
    (FAN, 1.7),
    (ANTLER, 1.3),
    (FANS, 1.5),
    (SPONGES, 1.),
    (WHIPS, 2.6),
    (HEAD, 1.5),
    (PLATES, 1.2),
    (BRAIN, 0.9),
    (ANTLER, 0.9),
];

/// What clings to steep rock: shelves of table coral stand level out of it,
/// everything else grows away from the face.
const CLINGING: [(&str, f32); 7] =
    [(TABLE, 0.75), (FAN, 0.95), (SPONGES, 0.75), (PLATES, 1.), (BRAIN, 0.9), (HEAD, 1.2), (BOULDER, 0.75)];

/// Lighter and darker, warmer and paler: no two thickets quite alike.
/// The dyes of the pale branching corals: the pictures show pink, lilac,
/// lime and gold side by side.
const DYES: [(u8, u8, u8); 4] = [(255, 138, 176), (186, 150, 255), (196, 246, 120), (255, 208, 104)];

pub(super) fn tint(kind: &str, rng: &mut Rng) -> Color {
    let plain = shade(rng);
    if matches!(kind, STAGHORN | ANTLER) && rng.chance(0.6) {
        let (r, g, b) = DYES[(rng.next_u64() % DYES.len() as u64) as usize];
        return rgb(r, g, b).lerp(plain, 0.15);
    }
    plain
}

fn shade(rng: &mut Rng) -> Color {
    let light = rng.range([0.8, 1.]);
    let warm = rng.range([-0.09, 0.09]);
    let of = |v: f32| (255. * (light + v).clamp(0., 1.)) as u8;
    rgb(of(warm), of(-warm.abs() * 0.5), of(-warm))
}

/// Grow the reef between `min` and `max`, on the world's own lattice.
pub(super) fn grow(c: &Continent, min: Vec2, max: Vec2, put: &mut dyn FnMut(&'static str, u64, Place)) {
    let g = Growth { c, seed: c.map.seed };
    for (side, salt) in [(BIG, 1u64), (SMALL, 2), (CLING, 3), (STREWN, 4), (SHELF, 5), (WALL, 6)] {
        let (a, b) = lattice(min, max, side);
        for i in a.x - 1..=b.x {
            for j in a.y - 1..=b.y {
                let mut rng = Rng::new(hash3(g.seed ^ SALT ^ (salt << 40), i, j));
                let p = Vec2::new(i as f32 + rng.range([0.1, 0.9]), j as f32 + rng.range([0.1, 0.9])) * side;
                if p.x < min.x || p.x >= max.x || p.y < min.y || p.y >= max.y || c.coral(p.x, p.y).is_none() {
                    continue;
                }
                if side == SHELF {
                    let mut tints = Rng::new(rng.next_u64());
                    g.shelf(p, &mut rng, &mut |kind, place| {
                        let own = if place.tint == Color::WHITE { tint(kind, &mut tints) } else { place.tint };
                        put(kind, tints.next_u64(), place.with_tint(own));
                    });
                    continue;
                }
                let place = if side == CLING {
                    g.clings(p, &mut rng)
                } else if side == WALL {
                    g.on_the_wall(p, &mut rng)
                } else if side == STREWN {
                    g.strewn(p, &mut rng)
                } else {
                    let some = if side == BIG { g.big(p, &mut rng) } else { g.small(p, &mut rng) };
                    some.map(|some| g.stood(p, some, &mut rng))
                };
                let Some((kind, place)) = place else { continue };
                let place = place.with_tint(tint(kind, &mut rng));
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

/// A place in the open water beside a drop-off, below its rim and clear of
/// its wall, and the way out from the wall there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Deep {
    pub seed: u64,
    pub at: Vec3,
    pub out: Vec2,
}

/// The one at a corner of the lattice the shoals live on, if there is one.
pub(crate) fn over_the_deep(c: &Continent, i: i64, j: i64) -> Option<Deep> {
    const DEEP: f32 = 22.;
    let p = Vec2::new(i as f32, j as f32) * CELL;
    let water = water(c, p.x, p.y).filter(|w| w.sea && w.level - w.bed.y > DEEP)?;
    if c.coral(p.x, p.y).is_some() || within(c, p.x, p.y, 9.) {
        return None;
    }
    let wall = |k: i32| {
        let to = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
        [16., 30.].iter().filter(|m| c.coral(p.x + to.x * **m, p.y + to.y * **m).is_some()).count() as f32 * to
    };
    let out = -(0..8).map(wall).sum::<Vec2>().try_normalize()?;
    let seed = hash3(c.map.seed ^ SALT ^ 9, i, j);
    // As near as leaves the shoal its room.
    let p = (0..24).map(|m| p - out * m as f32).take_while(|p| !within(c, p.x, p.y, 10.)).last()?;
    let y = water.level - Rng::new(seed).range([8., 12.]);
    Some(Deep { seed, at: Vec3::new(p.x, y, p.y), out })
}

/// What stops a swimmer: the living rock, not the branches on it.
pub(super) fn solid(kind: &str, at: &Place) -> Option<Solid> {
    let (wide, high) = match kind {
        PINNACLE => (1.15, 4.1),
        BOULDER | LAGOON_LUMP => (0.95, 1.3),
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
        if kind == LEDGE {
            tile.add_solid(rock::ledge_solid(&at));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    #[ignore = "slow: builds the continent"]
    fn the_deep_beside_a_reef_has_shoals_and_rays_clear_of_its_wall() {
        let data = solvane_base::repo::data();
        let c = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
        let mut deeps = vec![];
        for i in -82..=-73 {
            deeps.extend((106..=127).filter_map(|j| over_the_deep(&c, i, j)));
        }
        println!("{} places over the deep: {:?}", deeps.len(), deeps.iter().map(|d| d.at).collect::<Vec<_>>());
        assert!(deeps.iter().filter(|d| d.seed % 3 != 0).count() >= 3, "too few shoals");
        assert!(deeps.iter().any(|d| d.seed % 2 == 0), "no ray");
        for d in &deeps {
            let clear = |x: f32, z: f32, y: f32| assert!(c.height(x, z) < y, "rock at {x}, {z}");
            for k in 0..24 {
                let round = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 24.);
                clear(d.at.x + 6. * round.x, d.at.z + 3.4 * round.y, d.at.y - 2.2);
                // (`shallows::rays`: 11 m farther out, 9.5 m round, its wings 1.8 m.)
                let ray = Vec2::new(d.at.x, d.at.z) + d.out * 11. + round * 11.3;
                clear(ray.x, ray.y, d.at.y + 1.6);
            }
        }
    }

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
