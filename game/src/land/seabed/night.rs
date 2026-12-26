//! What grows on a night reef (`solvane_areas::continent::valley`, `Life::
//! Night`): dark broken walls on both sides of a lane of sand, low arches,
//! and among dim corals the clumps that glow: anemones, branching coral and
//! domes set with points of light. It follows `calibration/seabed/concept/
//! views/night-reef.webp`. By day the glow is hardly seen. The light it
//! throws, the jellies and the sparks in the water are
//! `crate::shallows::night`.
use super::coral::{ANTLER, BOULDER, BRAIN, FAN, PINNACLE, SPONGES, STAGHORN, TABLE};
use super::floor::{lattice, CRAWLERS, HEAD, MEADOW, WHIPS};
use super::*;
use crate::glow::NIGHT_REEF;
use crate::land::strand::{self, SHELLS, SHINGLE};
use crate::shallows::reef::turned;
use crate::towns::architecture::rib;
use solvane_areas::continent::valley::{Life, Trough, ValleySpec};
use solvane_areas::noise::fbm2;
use std::f32::consts::{PI, TAU};

const ANEMONE: &str = "glow_anemones";
const BUSH: &str = "glow_corals";
const STARS: &str = "glow_stars";

/// The lattices of the rock, of the corals and of the grass, m.
const BIG: f32 = 2.9;
const SMALL: f32 = 0.95;
const BLADES: f32 = 1.2;
const SALT: u64 = 0x4E16_47;
/// The open water of the jellies begins this far over the sand, clear of the
/// arches, and ends this far under the surface, m.
const OVER_M: f32 = 7.2;
const UNDER_M: f32 = 2.4;

/// The living lights of the reef: most are sea green, others leaf green and
/// violet.
const GLOWS: [(u8, u8, u8); 4] = [(0, 200, 240), (0, 230, 148), (136, 44, 255), (0, 214, 222)];

/// A clump that glows, and the light it throws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Clump {
    pub at: Vec3,
    /// Which of the [`GLOWS`].
    light: usize,
}

impl Clump {
    pub fn glow(&self) -> Color {
        glow(ANEMONE, self.light)
    }
}

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    let faded = |near: Mesh, until: [f32; 3]| {
        let (middle, far) = (near.simplified(0.4), near.simplified(0.16));
        vec![LodLevel::new(near, until[0]), LodLevel::new(middle, until[1]), LodLevel::new(far, until[2])]
    };
    let (mut soft, mut hard) = (vec![], vec![]);
    for k in 0..3 {
        soft.push((faded(anemone(k)?, [8., 20., 60.]), Footing::None));
        let near = stars(k)?;
        let body = body::grown(&near, 2);
        hard.push((faded(near, [8., 20., 50.]), body));
    }
    out.push((ANEMONE.into(), true, soft));
    out.push((STARS.into(), true, hard));
    let props = crate::pockets::props_dir();
    let mut levels = vec![];
    for (name, until) in [("antler_lod1", 9.), ("antler_lod2", 50.)] {
        let path = props.join(format!("reef/{name}.glb"));
        for mut mesh in crate::material_assets::scene(&path, &props)?.parts {
            let own = mesh.surface_material();
            mesh.set_surface_material(SurfaceMaterial { emission: 1.25, ..own }.on_glow_channel(NIGHT_REEF));
            levels.push(LodLevel::new(mesh, until));
        }
    }
    out.push((BUSH.into(), true, {
        let body = body::grown(&levels[1].mesh, 2);
        vec![(levels, body)]
    }));
    Ok(())
}

/// How many levels of a kind cast a shadow.
pub(super) fn shadowed(kind: &str) -> Option<usize> {
    [ANEMONE, BUSH, STARS].contains(&kind).then_some(1)
}

fn radial(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0., a.cos())
}

/// A crown of arms on a short foot, pale so that a copy's tint gives it its
/// colour. The arms glow, and most at their tips.
fn anemone(k: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0xA4E + k * 17);
    let mut m = Mesh::new();
    let foot = rgb(120, 104, 112);
    turned(&mut m, 9, &[(0.16, -0.08, foot), (0.13, 0.08, foot), (0.2, 0.2, rgb(168, 160, 160)), (0.05, 0.17, foot)], |p, _| p)?;
    let (mut arms, mut tips) = (Mesh::new(), Mesh::new());
    for (ring, count) in [15, 12, 8].into_iter().enumerate() {
        let steep = ring as f32 / 2.;
        for i in 0..count {
            let d = radial((i as f32 + 0.5 * steep + rng.range([-0.2, 0.2])) * TAU / count as f32);
            let out = rng.range([0.34, 0.44]) * (1. - 0.55 * steep);
            let high = rng.range([0.3, 0.42]) + 0.12 * steep;
            let at = |t: f32| {
                let droop = 0.16 * (1. - steep) * t * t * t;
                d * (0.15 - 0.07 * steep + out * t) + Vec3::Y * (0.17 + high * (t * (1.9 - 0.9 * t)) - droop)
            };
            let elbow = at(0.62);
            rib(&mut arms, [(at(0.), 0.022), (at(0.32), 0.02), (elbow, 0.017)], rgb(150, 150, 158))?;
            rib(&mut tips, [(elbow, 0.0168), (at(0.84), 0.018), (at(1.), 0.012)], rgb(255, 255, 255))?;
        }
    }
    for (mut part, emission) in [(arms, 0.7), (tips, 1.9)] {
        part.set_surface_material(SurfaceMaterial { emission, roughness: 0.6, ..SurfaceMaterial::DEFAULT }.on_glow_channel(NIGHT_REEF));
        m.append_translated(&part, Vec3::ZERO)?;
    }
    m.sway_in_current(|p| 0.05 * (p.y / 0.55).clamp(0., 1.).powf(1.4));
    Ok(m)
}

/// A low dome of dark coral set with small polyps that shine like stars.
fn stars(k: u64) -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x57A6 + k * 13);
    let mut m = Mesh::new();
    let dark = rgb(92, 78, 104);
    let phase = rng.range([0., TAU]);
    let bulge = |a: f32| 1. + 0.13 * (a * 3. + phase).cos() + 0.07 * (a * 7. - phase).sin();
    let round = |t: f32| (0.42 * (t * PI * 0.5).cos(), 0.27 * (t * PI * 0.5).sin());
    let rings = [0.12, 0.38, 0.66, 0.92].map(|t| (round(t).0, round(t).1, dark.lerp(rgb(140, 118, 150), t)));
    let profile = [&[(0.4, -0.08, dark)][..], &rings].concat();
    turned(&mut m, 13, &profile, |p, a| Vec3::new(p.x * bulge(a), p.y, p.z * bulge(a)))?;
    let mut lights = Mesh::new();
    for _ in 0..64 {
        let (a, t) = (rng.range([0., TAU]), rng.f32().powf(1.3) * 0.95);
        let (r, y) = round(t);
        let at = radial(a) * r * bulge(PI * 0.5 - a) * 1.01 + Vec3::Y * y;
        let size = rng.range([0.011, 0.024]);
        let white = rgb(255, 255, 255);
        turned(&mut lights, 4, &[(size * 0.4, -size, white), (size, 0.2 * size, white), (size * 0.3, size, white)], |p, _| at + p)?;
    }
    lights.set_surface_material(SurfaceMaterial { emission: 5., ..SurfaceMaterial::DEFAULT }.on_glow_channel(NIGHT_REEF));
    m.append_translated(&lights, Vec3::ZERO)?;
    Ok(m)
}

/// The tint that lets a kind shine in one of the lights: the branching
/// coral's own skin is rose, and would turn violet to pink.
fn glow(kind: &str, light: usize) -> Color {
    let (r, g, b) = GLOWS[light];
    if kind == BUSH { rgb(r / 2, g, b) } else { rgb(r, g, b) }
}

fn nights(c: &Continent) -> impl Iterator<Item = (usize, &ValleySpec)> {
    c.map.valleys().iter().enumerate().filter(|(_, v)| v.life == Life::Night)
}

/// The night reef at a spot.
fn reef(c: &Continent, p: Vec2) -> Option<Trough> {
    c.trough(p.x, p.y).filter(|v| v.life == Life::Night)
}

/// The clumps that throw light: on every knoll, and down the foot of both
/// walls by turns.
fn clumps(c: &Continent, n: usize, v: &ValleySpec) -> Vec<Clump> {
    let mut rng = Rng::new(hash3(c.map.seed ^ SALT, n as i64, 77));
    let along = ((v.ahead_m + v.back_m - 26.) / 4.6) as usize;
    let walls = (0..along).map(|i| {
        let side = if i % 2 == 0 { 1. } else { -1. };
        [side * (v.sand_m + rng.range([1.2, 5.2])), 13. - v.back_m + 4.6 * i as f32]
    });
    let knolls = v.isles.iter().map(|s| s.at);
    let spots: Vec<_> = walls.chain(knolls).collect();
    let made = spots.into_iter().enumerate().map(|(i, at)| {
        let [x, z] = v.frame().to_world(at);
        Clump { at: Vec3::new(x, c.drawn_height(x, z), z), light: (i + i / 4) % 4 }
    });
    made.collect()
}

/// The clumps within `reach` of a swimmer, for the lamps.
pub(crate) fn clumps_near(c: &Continent, focus: Vec3, reach: f32) -> Vec<Clump> {
    let near = nights(c).filter(|(_, v)| flat::dist(v.at, focus) < reach + v.ahead_m + v.half_m);
    let all = near.flat_map(|(n, v)| clumps(c, n, v));
    all.filter(|k| flat::dist(k.at, focus) < reach).collect()
}

/// The open water over the lanes near a swimmer: its middle, its half extents
/// along the world's axes, and a seed.
pub(crate) fn lanes_near(c: &Continent, focus: Vec3, reach: f32) -> Vec<(Vec3, Vec3, u64)> {
    let sea = c.map.frame.sea_level_m;
    let mut out = vec![];
    for (n, v) in nights(c) {
        let turn = Vec2::from_angle(v.yaw_deg.to_radians()).abs();
        for (k, ahead) in [12., 38., 64.].into_iter().enumerate() {
            let [x, z] = v.frame().to_world([0., ahead]);
            let mid = Vec3::new(x, sea - 0.5 * (UNDER_M + v.deep_m - OVER_M), z);
            let (across, along) = (v.sand_m + 4., 14.);
            let half = Vec3::new(across * turn.x + along * turn.y, 0.5 * (v.deep_m - OVER_M - UNDER_M), across * turn.y + along * turn.x);
            if flat::dist(mid, focus) < reach {
                out.push((mid, half, hash3(c.map.seed ^ SALT ^ 3, n as i64, k as i64)));
            }
        }
    }
    out
}

/// The walls: long dark blocks broken off along the lane that lean out over
/// the sand, boulders between them and a few tables.
fn big(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let v = reef(c, p).filter(|v| v.share > 0.3 && v.sand < 0.1)?;
    let on_wall = v.ridge > 0.12 && v.isle < 0.15;
    if rng.f32() > if on_wall { 0.8 } else { 0.35 * f32::from(v.isle > 0.2) } {
        return None;
    }
    let y = c.drawn_height(p.x, p.y);
    if on_wall && rng.chance(0.6) {
        let half = Vec3::new(rng.range([1., 2.3]), rng.range([0.4, 0.85]), rng.range([0.9, 1.8]));
        let place = Place {
            position: Vec3::new(p.x, y + 0.7 * half.y, p.y),
            yaw_degrees: v.yaw_deg + 90. + rng.range([-28., 28.]),
            pitch_degrees: rng.range([-9., 9.]),
            stretch: half / rock::LEDGE_SIZE,
            ..Place::default()
        };
        return Some((LEDGE, place));
    }
    let (kind, size, sunk) = match rng.f32() {
        r if r < 0.25 => (BOULDER, [0.5, 0.9], 0.5),
        r if r < 0.6 => (PINNACLE, [0.35, 0.62], 0.3),
        _ => (TABLE, [0.7, 1.3], 0.06),
    };
    let size = rng.range(size);
    Some((kind, Place::new(p.x, y - sunk * size, p.y).with_yaw_deg(rng.range([-180., 180.])).with_scale(size)))
}

/// Dim corals of violet and wine red on the rock and, in groves, those that
/// glow; shells and pebbles on the sand.
fn small(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let v = reef(c, p).filter(|v| v.share > 0.2)?;
    let (kind, size, sunk) = if v.isle > 0.04 || v.ridge > 0.06 {
        let grove = fbm2(c.map.seed ^ SALT, p.x / 5., p.y / 5., 2);
        match rng.f32() - 0.5 * grove {
            r if r < 0.07 => (BUSH, [0.4, 0.9], 0.05),
            r if r < 0.12 => (STARS, [0.7, 1.5], 0.04),
            r if r < 0.17 => (ANEMONE, [0.5, 0.9], 0.02),
            r if r < 0.29 => (ANTLER, [0.5, 1.2], 0.05),
            r if r < 0.36 => (STAGHORN, [0.4, 0.8], 0.05),
            r if r < 0.44 => (FAN, [0.7, 1.5], 0.05),
            r if r < 0.5 => (BRAIN, [0.5, 1.2], 0.12),
            r if r < 0.62 => (SPONGES, [0.5, 1.1], 0.05),
            r if r < 0.66 => (WHIPS, [0.8, 1.4], 0.05),
            r if r < 0.76 => (TALUS, [0.4, 0.9], 0.03),
            _ => return None,
        }
    } else {
        match rng.f32() {
            r if r < 0.03 => (SHINGLE, [0.7, 1.5], 0.),
            r if r < 0.05 => (SHELLS, [0.8, 1.6], 0.),
            r if r < 0.06 => (CRAWLERS, [0.8, 1.4], 0.),
            r if r < 0.08 && v.sand < 0.6 => (HEAD, [0.6, 1.2], 0.05),
            _ => return None,
        }
    };
    Some((kind, strand::rest(c, p, rng.range([-180., 180.]), rng.range(size), sunk)))
}

/// Short grass at the edges of the sand.
fn blades(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    reef(c, p).filter(|v| v.share > 0.2 && v.sand < 0.75 && v.ridge < 0.5)?;
    let drift = fbm2(c.map.seed ^ SALT ^ 9, p.x / 6., p.y / 6., 2);
    if rng.f32() > 0.42 + drift {
        return None;
    }
    let (kind, size) = if rng.chance(0.3) { (GRASS, [0.9, 1.6]) } else { (MEADOW, [0.9, 1.5]) };
    Some((kind, strand::rest(c, p, rng.range([-40., 40.]), rng.range(size), 0.03)))
}

/// The colour of one that is no clump's: glowing ones by the groves' own
/// fields, the others dim, violet and wine red, and the rock slate blue.
fn colour(c: &Continent, kind: &str, p: Vec3, rng: &mut Rng) -> Color {
    let pick = |all: &[(u8, u8, u8)], rng: &mut Rng| {
        let (r, g, b) = all[(rng.next_u64() % all.len() as u64) as usize];
        rgb(r, g, b)
    };
    match kind {
        ANEMONE | BUSH | STARS => {
            let field = fbm2(c.map.seed ^ SALT ^ 21, p.x / 13., p.z / 13., 2);
            glow(kind, ((field * 5. + 2.).clamp(0., 3.9)) as usize)
        }
        LEDGE | BOULDER | PINNACLE | TALUS => pick(&[(206, 214, 238), (182, 196, 224), (220, 216, 236)], rng),
        ANTLER | STAGHORN | FAN => pick(&[(188, 92, 232), (232, 96, 168), (150, 104, 240), (240, 150, 150)], rng),
        _ => pick(&[(206, 170, 232), (170, 196, 226), (232, 176, 196)], rng),
    }
}

/// The blocks of an arch, each with the half extents of the box that stops a
/// swimmer. They are broken stones leant together, no two alike.
fn arch(c: &Continent, v: &ValleySpec, n: usize) -> Vec<(Place, Vec3)> {
    let bow = v.arches[n];
    let mut rng = Rng::new(hash3(c.map.seed ^ SALT ^ 0xB0, v.at[0] as i64, n as i64));
    let frame = flat::Frame::new(v.frame().to_world(bow.at), v.yaw_deg + bow.turn_deg);
    let turn = Quat::from_rotation_y((v.yaw_deg + bow.turn_deg).to_radians());
    let floor = c.map.frame.sea_level_m - v.deep_m;
    let mut out = vec![];
    for (thick, deep, share) in [(0.62, 0., 1.), (0.55, -0.95, 0.85), (0.6, 0.9, 0.85), (1.75, 0.1, 0.62)] {
        let (a, b) = (0.5 * bow.span_m + thick, bow.high_m + thick);
        let count = (PI * (a + b) * 0.5 / 1.15).ceil() as usize;
        for i in 0..=count {
            if !rng.chance(share) {
                continue;
            }
            let u = PI * (i as f32 + rng.range([-0.16, 0.16])) / count as f32;
            let half = Vec3::new(rng.range([0.75, 1.05]), rng.range([0.45, 0.68]), rng.range([0.6, 0.95]));
            let across = a * u.cos();
            let [x, z] = frame.to_world([across, deep + rng.range([-0.18, 0.18])]);
            let lean = Quat::from_rotation_z(u - 0.5 * PI + rng.range([-0.17, 0.17])) * Quat::from_rotation_x(rng.range([-0.13, 0.13]));
            let place = Place::new(x, floor + b * u.sin(), z)
                .with_rotation(turn * lean)
                .with_stretch(half / rock::LEDGE_SIZE);
            let [s, k] = [u.sin().abs(), u.cos().abs()];
            let solid = Vec3::new(half.x * s + half.y * k, half.x * k + half.y * s, half.z) * 0.72;
            out.push((place, solid));
        }
    }
    out
}

type Put<'a> = &'a mut dyn FnMut(&'static str, u64, Place, Option<Solid>);

/// The arches with what grows on their backs, and the clumps.
fn pieces(c: &Continent, inside: &dyn Fn(Vec3) -> bool, put: Put) {
    for (n, v) in nights(c) {
        for k in 0..v.arches.len() {
            let yaw = v.yaw_deg + v.arches[k].turn_deg;
            let mut rng = Rng::new(hash3(c.map.seed ^ SALT ^ 0xB1, n as i64, k as i64));
            for (place, half) in arch(c, v, k) {
                let tint = colour(c, LEDGE, place.position, &mut rng);
                let key = rng.next_u64();
                let kind = [BUSH, STARS, ANTLER, FAN, SPONGES, ANEMONE][(rng.next_u64() % 6) as usize];
                let size = rng.range([0.5, 0.95]);
                let grows = rng.chance(0.4);
                let back = place.position + Vec3::Y * half.y * 1.12;
                if !inside(place.position) {
                    continue;
                }
                put(LEDGE, key, place.with_tint(tint), Some(Solid::cuboid(place.position, half, yaw)));
                if grows {
                    let up = Place::new(back.x, back.y, back.z).with_yaw_deg(size * 900.).with_scale(size);
                    put(kind, key, up.with_tint(colour(c, kind, back, &mut rng)), None);
                }
            }
        }
        for (k, clump) in clumps(c, n, v).into_iter().enumerate() {
            let mut rng = Rng::new(hash3(c.map.seed ^ SALT ^ 0xC1, n as i64, k as i64));
            for i in 0..9 {
                let away = radial(i as f32 * 2.4 + rng.f32()) * 0.42 * (i as f32).sqrt() * rng.range([0.8, 1.2]);
                let p = Vec2::new(clump.at.x + away.x, clump.at.z + away.z);
                let (kind, size, sunk) = match (i, (rng.next_u64() % 3) as usize) {
                    (0, _) | (4, 0) => (ANEMONE, [0.9, 1.5], 0.02),
                    (_, 0) => (STARS, [0.7, 1.3], 0.04),
                    (_, 1) => (BUSH, [0.45, 0.95], 0.05),
                    _ => (ANEMONE, [0.45, 0.85], 0.02),
                };
                let (yaw, size, key) = (rng.range([-180., 180.]), rng.range(size), rng.next_u64());
                if inside(Vec3::new(p.x, 0., p.y)) {
                    put(kind, key, strand::rest(c, p, yaw, size, sunk).with_tint(glow(kind, clump.light)), None);
                }
            }
        }
    }
}

/// What grows on the top of a block of the walls.
fn on_a_block(c: &Continent, block: &Place, rng: &mut Rng, inside: &dyn Fn(Vec3) -> bool, put: Put) {
    let half = block.stretch * rock::LEDGE_SIZE;
    let turn = Quat::from_rotation_y(block.yaw_degrees.to_radians()) * Quat::from_rotation_x(block.pitch_degrees.to_radians());
    for _ in 0..(2.2 * half.x) as usize {
        let kind = [BUSH, STARS, ANEMONE, ANTLER, ANTLER, FAN, STAGHORN, SPONGES, BRAIN][(rng.next_u64() % 9) as usize];
        let on = Vec3::new(rng.range([-0.75, 0.75]), 0.86, rng.range([-0.7, 0.7]));
        let (at, size) = (block.position + turn * (on * half), rng.range([0.4, 0.95]));
        let place = Place::new(at.x, at.y, at.z).with_yaw_deg(rng.range([-180., 180.])).with_scale(size);
        let (key, tint) = (rng.next_u64(), colour(c, kind, at, rng));
        if inside(at) {
            put(kind, key, place.with_tint(tint), None);
        }
    }
}

/// Plant the night reefs between `min` and `max`, on the world's lattices.
fn grow(c: &Continent, min: Vec2, max: Vec2, put: Put) {
    let near = |v: &ValleySpec| {
        let reach = v.half_m + v.ahead_m;
        flat::dist(v.at, (min + max) * 0.5) < reach + min.distance(max)
    };
    if !nights(c).any(|(_, v)| near(v)) {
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
                    let tint = colour(c, kind, place.position, &mut rng);
                    put(kind, rng.next_u64(), place.with_tint(tint), None);
                    if kind == LEDGE {
                        on_a_block(c, &place, &mut rng, &inside, put);
                    }
                }
            }
        }
    }
    pieces(c, &inside, put);
}

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) {
    grow(c, tile.min(), tile.max(), &mut |kind, key, at, solid| {
        let Some(model) = land.models.by_kind(kind, key) else { return };
        // An arch's stones lean: their boxes are worked out with them.
        match solid {
            Some(solid) => {
                tile.place(model, at);
                tile.add_solid(solid);
            }
            None => land.stand(tile, model, at),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The glowing ones are closed, face outward and cost little.
    #[test]
    fn what_glows_is_light_and_faces_out() {
        for k in 0..2 {
            for mesh in [anemone(k).unwrap(), stars(k).unwrap()] {
                assert!(mesh.face_count() < 2200, "{} faces", mesh.face_count());
                let built = mesh.build();
                assert!(engine::inside_out::find(&built).is_empty(), "a face looks in");
            }
        }
    }

    /// Both walls are grown, clumps glow all along the lane, a swimmer comes
    /// through under every arch, and nothing breaks the surface.
    #[test]
    #[ignore = "slow: builds the continent"]
    fn a_night_reef_glows_along_an_open_lane() {
        let data = solvane_base::repo::data();
        let c = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
        let sea = c.map.frame.sea_level_m;
        let mut seen = 0;
        for (n, v) in nights(&c) {
            seen += 1;
            let reach = v.half_m + v.ahead_m.max(v.back_m);
            let at = Vec2::from(v.at);
            let (mut glowing, mut dim, mut solids) = (0, 0, vec![]);
            grow(&c, at - reach, at + reach, &mut |kind, _, place, solid| {
                glowing += usize::from([ANEMONE, BUSH, STARS].contains(&kind));
                dim += usize::from([ANTLER, FAN, BRAIN, SPONGES, STAGHORN].contains(&kind));
                let high = if kind == PINNACLE { 4.1 } else { 1.6 } * place.scale;
                assert!(place.position.y + high < sea - 1.2, "{kind} breaks the surface at {}", place.position);
                if solid.is_some() || [LEDGE, BUSH, STARS, ANTLER, BRAIN, STAGHORN, PINNACLE].contains(&kind) {
                    solids.push(place.position);
                }
            });
            println!("{}: {glowing} glow, {dim} do not, {} clumps", v.id, clumps(&c, n, v).len());
            assert!(glowing > 250 && dim > 500, "{glowing} glow, {dim} do not");
            for bow in &v.arches {
                let [x, z] = v.frame().to_world(bow.at);
                for up in [1.6, 2.4] {
                    let p = Vec3::new(x, sea - v.deep_m + up, z);
                    let near = solids.iter().map(|s| s.distance(p)).fold(f32::MAX, f32::min);
                    assert!(near > 1.25, "rock {near} m from the middle of the arch at {:?}", bow.at);
                }
            }
        }
        assert!(seen > 0);
    }
}
