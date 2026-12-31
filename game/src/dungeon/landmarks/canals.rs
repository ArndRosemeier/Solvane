//! The Buried City of the Underways (docs/dungeons/underways_buried_city.md): three canal halls
//! with the fronts of drowned houses, kerbs, water gates and lamps on the bridges, and the court.
//! The kerbs follow the edges as they were carved; one table says what stands where.
use super::drowned::{Front, Glow};
use super::forms::{beam, dimmed, hoop, turned};
use super::hewn::{block, SAWN, SPLIT};
use super::room::Room;
use super::works::{arch, Works};
use super::*;
use solvane_areas::noise::Rng;

/// Along the map: x and z from the hall's middle, m; heights over its streets.
struct Hall {
    id: &'static str,
    /// Where the edges of the streets and of the quay are looked for: from there towards the
    /// canal (its sign along x), and how high the ground lies.
    edges: &'static [(f32, f32, f32)],
    /// Half as wide as the bridge, and where its two ends are.
    bridge: (f32, [f32; 2]),
    /// The canal: its middle, half as wide, and the hall's ends, where the water gates are.
    canal: (f32, f32, f32),
    water: f32,
    /// Fronts: the wall (sign along x), z, half as wide, storeys over the first, lit.
    fronts: &'static [(f32, f32, f32, usize, bool)],
}

const HALLS: [Hall; 3] = [
    Hall {
        id: "ferry_toll",
        edges: &[(-9.8, 1., 0.), (12., -1., 0.), (-6., 1., -4.5)],
        bridge: (2.5, [-9.4, 9.4]),
        canal: (2.25, 5.75, 20.3),
        water: -5.3,
        fronts: &[(-1., -13., 4.6, 1, true), (-1., 13.4, 4.4, 1, false), (1., -12.6, 4.6, 1, true), (1., 12., 4.2, 1, true)],
    },
    Hall {
        id: "grand_bridge",
        edges: &[(-12., 1., 0.), (11., -1., 0.), (6., -1., -5.)],
        bridge: (3., [-10.4, 8.4]),
        canal: (-3.25, 5.75, 26.3),
        water: -5.8,
        fronts: &[
            (-1., -14.4, 4.4, 2, true), (-1., 14.4, 4.4, 2, true), (1., -13.6, 4.4, 2, true), (1., 13.6, 4.4, 2, false),
            (-1., -21.9, 2.7, 2, false), (-1., 21.9, 2.7, 2, true), (1., -21.1, 2.7, 2, false), (1., 21.1, 2.7, 2, true),
        ],
    },
    Hall {
        id: "toll_bridge",
        edges: &[(-12., 1., 0.), (10., -1., 0.), (-8., 1., -4.)],
        bridge: (2.5, [-10.4, 8.4]),
        canal: (1.25, 5.75, 22.3),
        water: -4.8,
        fronts: &[(-1., 13.6, 4.4, 1, true), (1., -13.4, 4.4, 1, false), (1., 13., 4.4, 1, true)],
    },
];
/// How far high water rises over low water: the weed on the quay walls says so (m).
const TIDE_M: f32 = 1.45;

fn marble() -> Color {
    rgb(226, 220, 204)
}
fn cream() -> Color {
    rgb(206, 194, 168)
}
fn weed() -> Color {
    rgb(74, 96, 62)
}
fn oak() -> Color {
    rgb(120, 104, 84)
}
/// The lamps of the dead: cold in the windows, warm on the bridges, where one pays.
fn cold() -> Glow {
    Glow { flame: rgb(170, 236, 226), pane: rgb(120, 206, 200), lantern: rgb(150, 224, 214), window: rgb(130, 210, 204) }
}
fn warm() -> Glow {
    Glow { flame: rgb(255, 214, 140), pane: rgb(255, 196, 110), lantern: rgb(255, 186, 104), window: rgb(255, 180, 96) }
}

pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    // The city is of pale stone, not of the brick of the works.
    let works = std::mem::replace(&mut k.stone, ("limestone", 2.2));
    city(k)?;
    k.stone = works;
    Ok(())
}

fn city(k: &mut Works) -> EngineResult<()> {
    for hall in &HALLS {
        let room = k.room(hall.id)?;
        let mut rng = Rng::new(solvane_base::rng::name_hash(k.w.file().seed, hall.id));
        let mut m = Casting::default();
        for &edge in hall.edges {
            kerb(&mut m, &room, hall, edge, &mut rng)?;
        }
        for &(wall, z, half, high, lit) in hall.fronts {
            let from = Vec3::new(wall * 3., 1.8, z);
            let from = from + X * wall * (room.size.x - 5.);
            let near = BOTH.iter().filter_map(|s| room.wall(from + Z * *s * half * 0.8, X * wall, 12.)).map(|p| p.x * wall).reduce(f32::min);
            let near = near.ok_or_else(|| bad(format!("{}: no wall for a front at {z}", hall.id)))?;
            let foot = Vec3::new(wall * (near - 0.5), -0.1, z);
            let f = Front { foot, side: Y.cross(-X * wall), up: Y, out: -X * wall, half, storeys: [4.1, 3.3] };
            ground_floor(&mut m, &f, &mut rng)?;
            for i in 0..high {
                upper_floor(&mut m, &f, i, lit, &mut rng)?;
            }
            cornice(&mut m, &f, high, &mut rng)?;
        }
        for s in BOTH {
            water_gate(&mut m, &room, hall, s, &mut rng)?;
        }
        bridge_lamps(&mut m, &room, hall, &mut rng)?;
        tide_marks(&mut m, &room, hall, &mut rng)?;
        k.lay(m, vec![room.place()])?;
    }
    court(k)
}

/// Kerb stones along an edge, and bollards on it. Where the bridge or a ramp comes in there is
/// no edge, and no stone.
fn kerb(m: &mut Casting, room: &Room, hall: &Hall, (from, to, y): (f32, f32, f32), rng: &mut Rng) -> EngineResult<()> {
    const LONG_M: f32 = 1.3;
    let n = ((room.size.z * 2. + 3.) / LONG_M) as usize;
    for i in 0..n {
        let z = (i as f32 + 0.5 - n as f32 / 2.) * LONG_M;
        if y == 0. && z.abs() < hall.bridge.0 + 1.1 {
            continue;
        }
        let edge = |z: f32| {
            let p = |x: f32| Vec3::new(from + to * x, y, z);
            room.floor(p(0.3))?;
            (2..30).map(|j| j as f32 * 0.15).find(|x| room.air(p(*x) - Y * 0.5) > 0.).filter(|x| room.air(p(x + 0.9) - Y * 0.9) > 0.).map(|x| from + to * x)
        };
        let (Some(a), Some(b)) = (edge(z - LONG_M * 0.4), edge(z + LONG_M * 0.4)) else { continue };
        if (a - b).abs() > 0.7 {
            continue;
        }
        let run = Vec3::new(b - a, 0., LONG_M * 0.8).normalize();
        // (Deep enough to stand on the edge where the carving has worn it down.)
        let c = Vec3::new((a + b) * 0.5 - to * 0.12, y - 0.08, z);
        let half = Vec3::new(0.36, 0.3, LONG_M * 0.485);
        let tint = if y < 0. { marble().lerp(weed(), rng.range([0.35, 0.7])) } else { marble().lerp(cream(), rng.f32()) };
        block(&mut m.stone, c, [Y.cross(run), Y, run], half, tint, SPLIT, rng)?;
        m.stops.push((c, half));
        if i % 5 == 2 {
            bollard(m, c - X * to * 0.75 + Y * 0.06, rng)?;
        }
    }
    Ok(())
}

/// A stone post one ties a boat to, and the ring in it.
fn bollard(m: &mut Casting, foot: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let tint = dimmed(marble(), rng.range([0.7, 0.95]));
    turned(&mut m.stone, foot, [(-0.1, 0.27, 0.), (0.12, 0.25, 0.), (0.5, 0.17, 0.), (0.62, 0.25, 0.), (0.78, 0.22, 0.), (0.84, 0.01, 0.)], 10, tint)?;
    m.stops.push((foot + Y * 0.37, Vec3::new(0.23, 0.45, 0.23)));
    hoop(&mut m.bronze, foot + Y * 0.42, X, Y, 0.2, 0.035, iron())
}

/// Heavy courses round a door that was walled up when the water came.
fn ground_floor(m: &mut Casting, f: &Front, rng: &mut Rng) -> EngineResult<()> {
    const DOOR: [f32; 2] = [1.25, 2.3];
    let low = f.storeys[0];
    const ROWS: usize = 6;
    let tall = low / ROWS as f32;
    for i in 0..ROWS {
        let y = tall * (i as f32 + 0.5);
        // The door's arch cuts the upper courses short.
        let over = ((y - DOOR[1]) / DOOR[0]).clamp(0., 1.);
        let from = DOOR[0] * (1. - over * over).sqrt() + 0.42;
        let from = if y > DOOR[1] + DOOR[0] + 0.3 { 0. } else { from };
        let damp = if i == 0 { 0.55 } else { 0.15 / (i as f32) };
        for s in BOTH {
            let n = if i % 2 == 0 { 2 } else { 3 };
            let long = (f.half - from) / n as f32;
            for j in 0..n {
                let x = s * (from + long * (j as f32 + 0.5));
                let tint = marble().lerp(cream(), rng.f32()).lerp(weed(), damp);
                block(&mut m.stone, f.at(x, y, -0.4), f.axes(), Vec3::new(long * 0.5 - 0.009, tall * 0.5 - 0.009, 0.4 + rng.range([0., 0.06])), tint, SPLIT, rng)?;
            }
        }
    }
    m.stops.push((f.at(0., low * 0.5, -0.45), (f.side * f.half + f.out * 0.5).abs() + Y * low * 0.5));
    arch(&mut m.stone, f.at(0., DOOR[1], -0.2), f.side, [DOOR[0] + 0.2, DOOR[0] + 0.2], [0.42, 0.72], [marble(), cream()], rng)?;
    for s in BOTH {
        block(&mut m.stone, f.at(s * (DOOR[0] + 0.2), DOOR[1] * 0.5, -0.2), f.axes(), Vec3::new(0.21, DOOR[1] * 0.5, 0.36), cream(), SPLIT, rng)?;
    }
    // Rubble and whatever else was to hand.
    for i in 0..8 {
        let y = 0.24 + i as f32 * 0.44;
        let wide = DOOR[0] * (1. - ((y - DOOR[1]) / DOOR[0]).clamp(0., 0.95).powi(2)).sqrt();
        let split = rng.range([-0.4, 0.4]) * wide;
        for [a, b] in [[-wide, split], [split, wide]] {
            let tint = dimmed(cream(), rng.range([0.5, 0.8]));
            block(&mut m.stone, f.at((a + b) * 0.5, y, -0.55 + rng.range([0., 0.12])), f.axes(), Vec3::new((b - a) * 0.5, 0.235, 0.25), tint, SPLIT, rng)?;
        }
    }
    Ok(())
}

/// Three tall windows between pilasters, and a balcony before the middle one.
fn upper_floor(m: &mut Casting, f: &Front, storey: usize, lit: bool, rng: &mut Rng) -> EngineResult<()> {
    let [low, high] = f.storeys;
    let base = low + high * storey as f32;
    let shade = marble().lerp(cream(), rng.f32());
    block(&mut m.stone, f.at(0., base + high * 0.5, -0.55), f.axes(), Vec3::new(f.half, high * 0.5, 0.45), shade, SAWN, rng)?;
    block(&mut m.stone, f.at(0., base + 0.08, -0.35), f.axes(), Vec3::new(f.half + 0.12, 0.13, 0.46), cream(), SPLIT, rng)?;
    let step = f.half * 0.62;
    for i in -1..=1 {
        let x = i as f32 * step;
        let glow = (lit && rng.f32() < 0.55).then(cold);
        m.window(f, Vec3::new(x, base + high * 0.5, -0.1), [0.46, 0.85], glow, rng)?;
        arch(&mut m.stone, f.at(x, base + high * 0.5 + 0.9, -0.02), f.side, [0.62, 0.42], [0.2, 0.3], [cream(), marble()], rng)?;
    }
    for x in [-1.5, -0.5, 0.5, 1.5] {
        let foot = f.at(x * step, base + 0.2, 0.02);
        turned(&mut m.stone, foot, [(0., 0.2, 0.), (0.16, 0.2, 0.), (0.2, 0.14, 0.), (high - 0.62, 0.12, 0.), (high - 0.5, 0.21, 0.), (high - 0.3, 0.22, 0.)], 8, cream())?;
    }
    if storey == 0 {
        let c = f.at(0., base + 0.02, 0.42);
        block(&mut m.stone, c, f.axes(), Vec3::new(1.15, 0.1, 0.5), marble(), SPLIT, rng)?;
        for j in 0..7 {
            // One or two have gone.
            if rng.f32() > 0.15 {
                let x = (j as f32 / 6. - 0.5) * 2.;
                turned(&mut m.stone, f.at(x, base + 0.12, 0.82), [(0., 0.07, 0.), (0.2, 0.1, 0.), (0.42, 0.045, 0.), (0.62, 0.07, 0.)], 7, cream())?;
            }
        }
        block(&mut m.stone, f.at(0., base + 0.79, 0.82), f.axes(), Vec3::new(1.15, 0.06, 0.11), marble(), SPLIT, rng)?;
    }
    Ok(())
}

fn cornice(m: &mut Casting, f: &Front, storeys: usize, rng: &mut Rng) -> EngineResult<()> {
    let y = f.storeys[0] + f.storeys[1] * storeys as f32;
    let n = (f.half * 2. / 0.55) as usize;
    for i in 0..n {
        let x = ((i as f32 + 0.5) / n as f32 * 2. - 1.) * f.half;
        block(&mut m.stone, f.at(x, y + 0.02, 0.06), f.axes(), Vec3::new(0.13, 0.14, 0.24), cream(), SAWN, rng)?;
    }
    let long = f.half / 2.;
    for i in 0..4 {
        let x = (i as f32 - 1.5) * long;
        block(&mut m.stone, f.at(x, y + 0.29, -0.12), f.axes(), Vec3::new(long * 0.5 + 0.03, 0.15, 0.62), marble().lerp(cream(), rng.f32()), SPLIT, rng)?;
    }
    Ok(())
}

/// Where the canal leaves the hall: an arch and iron bars down to its bed.
fn water_gate(m: &mut Casting, room: &Room, hall: &Hall, s: f32, rng: &mut Rng) -> EngineResult<()> {
    let (x, half, end) = hall.canal;
    let at = Vec3::new(x, 0.2, s * end);
    let rise = 3.;
    arch(&mut m.stone, at, X, [half + 0.1, rise], [0.8, 0.9], [marble(), cream()], rng)?;
    let bed = -(room.size.y.max(8.)).min(12.);
    let n = (half * 2. / 0.42) as i32;
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32 * 2. - 1.;
        let top = at.y + rise * (1. - u * u).sqrt() - 0.1;
        let tint = iron().lerp(rgb(110, 84, 60), rng.f32());
        beam(&mut m.bronze, Vec3::new(x + u * half, bed, at.z), Vec3::new(x + u * half, top, at.z), 0.07, tint)?;
    }
    for y in [0.4, hall.water + 2.3, hall.water - 1.6] {
        beam(&mut m.bronze, Vec3::new(x - half, y, at.z - s * 0.05), Vec3::new(x + half, y, at.z - s * 0.05), 0.12, iron())?;
    }
    m.stops.push((Vec3::new(x, (bed + rise) * 0.5, at.z), Vec3::new(half, (rise - bed) * 0.5, 0.12)));
    Ok(())
}

/// A lamp on a post at each corner of the bridge.
fn bridge_lamps(m: &mut Casting, room: &Room, hall: &Hall, rng: &mut Rng) -> EngineResult<()> {
    let (half, ends) = hall.bridge;
    for (i, x) in ends.into_iter().enumerate() {
        let back = if i == 0 { -1. } else { 1. };
        for s in BOTH {
            let p = Vec3::new(x + back * 0.7, 0., s * (half + 0.75));
            let foot = room.floor(p).ok_or_else(|| bad(format!("{}: no floor for the lamp at {p}", hall.id)))?;
            block(&mut m.stone, foot + Y * 0.3, [X, Y, Z], Vec3::new(0.34, 0.42, 0.34), marble(), SPLIT, rng)?;
            m.stops.push((foot + Y * 1.4, Vec3::new(0.3, 1.5, 0.3)));
            turned(&mut m.bronze, foot + Y * 0.7, [(0., 0.13, 0.), (0.2, 0.07, 0.), (1.7, 0.05, 0.), (1.8, 0.1, 0.), (1.86, 0.03, 0.)], 8, iron())?;
            // One of the four has gone out.
            if (i, s) != (1, -1.) {
                let hook = foot + Y * 2.72;
                beam(&mut m.bronze, foot + Y * 2.5, hook, 0.05, iron())?;
                m.lantern(foot + Y * 2.86 - Y * 0.02, warm())?;
            }
        }
    }
    Ok(())
}

/// Weed and mussels on the walls behind the quay, up to where high water stands.
fn tide_marks(m: &mut Casting, room: &Room, hall: &Hall, rng: &mut Rng) -> EngineResult<()> {
    let Some(&(from, to, y)) = hall.edges.iter().find(|e| e.2 < 0.) else { return Ok(()) };
    let top = hall.water + TIDE_M;
    let n = (room.size.z * 2. / 0.32) as usize;
    for i in 0..n {
        let z = (i as f32 + rng.f32() - n as f32 / 2.) * 0.32;
        let Some(p) = room.wall(Vec3::new(from, y + 0.5, z), -X * to, 6.) else { continue };
        if (p.x - from).abs() > 4.5 {
            continue;
        }
        let long = rng.range([0.12, 0.45]);
        let c = Vec3::new(p.x + to * 0.03, top - long * rng.range([0.9, 1.2]), z);
        let tint = weed().lerp(rgb(40, 46, 44), rng.f32());
        block(&mut m.cloth, c, [X, Y, Z], Vec3::new(0.05, long, rng.range([0.05, 0.16])), tint, SPLIT, rng)?;
    }
    Ok(())
}

/// The law court: Justice Flint's bench across the east end, high as a wall, and the public's
/// benches before it. What is behind the bench nobody sees from the floor.
fn court(k: &mut Works) -> EngineResult<()> {
    let room = k.room("law_court")?;
    let mut rng = Rng::new(k.w.file().seed ^ 77);
    let mut m = Casting::default();
    let bench = 7.4;
    let half = 3.4;
    for i in 0..5 {
        let z = (i as f32 - 2.) * half * 0.4;
        let c = Vec3::new(bench, 0.85, z);
        block(&mut m.stone, c, [X, Y, Z], Vec3::new(0.42, 0.95, half * 0.2 - 0.01), marble().lerp(cream(), rng.f32()), SPLIT, &mut rng)?;
    }
    block(&mut m.enamel, Vec3::new(bench - 0.08, 1.88, 0.), [X, Y, Z], Vec3::new(0.62, 0.07, half + 0.12), oak(), SAWN, &mut rng)?;
    m.stops.push((Vec3::new(bench, 0.95, 0.), Vec3::new(0.55, 1., half)));
    // A lamp at either end, and the scales between them as tall as the judge, one pan lower than the other.
    for s in BOTH {
        m.lantern(Vec3::new(bench, 2.16, s * (half - 0.35)), cold())?;
    }
    let top = Vec3::new(bench, 1.95, 0.);
    let up = Y * 2.5;
    beam(&mut m.bronze, top, top + up, 0.15, gold())?;
    let tip = Vec3::new(0., 0.24, 1.75);
    beam(&mut m.bronze, top + up - tip - Y * 0.08, top + up + tip - Y * 0.08, 0.12, gold())?;
    for s in BOTH {
        let end = top + up + tip * s - Y * 0.08;
        let pan = end - Y * 1.2;
        for a in [0.48, -0.48] {
            beam(&mut m.bronze, end, pan + Z * a, 0.035, gold())?;
        }
        turned(&mut m.bronze, pan, [(-0.14, 0.13, 0.), (-0.08, 0.4, 0.), (0., 0.58, 0.), (0.02, 0.55, 0.), (-0.05, 0.16, 0.)], 16, gold())?;
    }
    for (x, z) in [(-6.6, -5.4), (-6.6, 5.4), (-4.4, 5.6), (3.6, -6.4), (3.6, 6.4)] {
        if room.on_a_way(Vec3::new(x, 0., z), 2.4) {
            continue;
        }
        let along = if x < 0. { Z } else { X };
        block(&mut m.enamel, Vec3::new(x, 0.46, z), [Y.cross(along), Y, along], Vec3::new(0.24, 0.05, 1.3), dimmed(oak(), rng.range([0.7, 1.])), SAWN, &mut rng)?;
        for s in BOTH {
            block(&mut m.enamel, Vec3::new(x, 0.18, z) + along * s, [X, Y, Z], Vec3::new(0.12, 0.24, 0.12), dimmed(oak(), 0.7), SAWN, &mut rng)?;
        }
        m.stops.push((Vec3::new(x, 0.25, z), Vec3::splat(0.24) + along.abs() * 1.06));
    }
    k.lay(m, vec![room.place()])
}
