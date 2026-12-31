//! The Ash-Censer Reliquary: a crypt whose wardens kept the dead of an abbey
//! in smoke, and then themselves. Shelves of sleepers in linen, twelve coats
//! on their pegs, the kitchen where the ash is burnt, a table laid for
//! nobody, and the twelve seats behind the painted sky. The censers that
//! smoke are creatures (`censer`), so that somebody can knock them over.
use super::super::weather;
use super::bellkeeper::candles;
use super::forms::{boss, dimmed};
use super::hewn::{axes, block, SAWN, SPLIT};
use super::room::Room;
use super::works::{arch, decking, drift, jar, roof_over, Foot, Loose, Works};
use super::*;
use solvane_areas::dungeon::Fitting;
use solvane_areas::noise::Rng;

fn grey() -> [Color; 2] {
    [rgb(116, 120, 132), rgb(98, 101, 112)]
}
fn oak() -> Color {
    rgb(126, 100, 78)
}
fn waxed() -> Color {
    rgb(84, 74, 64)
}
fn bronze() -> Color {
    rgb(168, 130, 76)
}
fn linen() -> Color {
    rgb(214, 204, 180)
}

/// What lies or stands about in the encounters file (`nests`), so that no set
/// piece grows through it: x, z and the room it needs, m.
const KEPT_FREE: [([f32; 2], f32); 17] = [
    ([3266.5, 2020.4], 1.2),
    ([3300., 2031.5], 1.2),
    ([3322.5, 2040.6], 1.2),
    ([3316.5, 2009.], 1.2),
    ([3355.5, 2047.], 1.2),
    ([3317.5, 2085.5], 1.2),
    ([3330.5, 2085.5], 1.2),
    ([3317.5, 2096.], 1.2),
    ([3330.5, 2096.], 1.2),
    ([3259.6, 2027.6], 1.5),
    ([3295., 2040.8], 1.5),
    ([3315.5, 2031.4], 1.5),
    ([3327., 2032.], 1.5),
    ([3306.4, 2006.6], 1.5),
    ([3349., 2050.], 1.5),
    ([3314.6, 2082.], 1.5),
    ([3333.4, 2082.], 1.5),
];
/// The rail of the twelve coats, along the north wall of their hall (x from, x to).
const PEGS: [f32; 2] = [3307.6, 3314.2];
/// The long table: its middle and half its length.
const TABLE: ([f32; 2], f32) = ([3356.2, 2036.2], 3.3);

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    mouth(&mut k)?;
    for (id, spring, every) in [("porch", 3.6, 4.4), ("coat_hall", 3.75, 4.9), ("warden_cells", 3.1, 4.2), ("refectory", 3.1, 4.4), ("room_6", 4.2, 5.4)] {
        ribs(&mut k, id, spring, every)?;
    }
    for (id, half, deep) in [("porch", 0.45, 0.12), ("coat_hall", 0.42, 0.15), ("ash_kitchen", 0.55, 0.2), ("refectory", 0.5, 0.1)] {
        ash(&mut k, id, half, deep)?;
    }
    shelves(&mut k, "porch")?;
    shelves(&mut k, "coat_hall")?;
    coats(&mut k)?;
    kitchen(&mut k)?;
    cells(&mut k)?;
    long_table(&mut k)?;
    linen_store(&mut k)?;
    sweep(&mut k)?;
    reliquaries(&mut k)?;
    founders(&mut k)?;
    for (id, n) in [("porch", 3), ("coat_hall", 5), ("warden_cells", 4), ("refectory", 4), ("room_6", 6), ("quench", 3)] {
        lights(&mut k, id, n)?;
    }
    Ok(k.art)
}

/// A point of the world on the floor of a room, in the room's own metres.
fn inside(room: &Room, [x, z]: [f32; 2]) -> Vec3 {
    room.place().to_matrix().inverse().transform_point3(Vec3::new(x, room.mid.y, z)).with_y(0.)
}

/// Is a spot of a room, `wide` across, clear of the dead, the censers, the finds and the notes?
fn clear(k: &Works, room: &Room, p: Vec3, wide: f32) -> bool {
    let at = room.place().to_matrix().transform_point3(p);
    let finds = k.w.file().fittings.iter().filter_map(|f| match f {
        Fitting::Cache { at, .. } | Fitting::Mark { at, .. } => Some(([at[0], at[2]], 1.4)),
        _ => None,
    });
    KEPT_FREE.into_iter().chain(finds).all(|(q, r)| flat::dist(at, q) > r + wide)
}

/// Spots at the walls where something `wide` across can stand, at least `apart` from each other.
fn spots(k: &Works, room: &Room, looks: usize, [inset, berth, wide, apart]: [f32; 4]) -> Vec<Foot> {
    let mut out: Vec<Foot> = vec![];
    for f in k.feet_in(room, looks, inset, berth) {
        if clear(k, room, f.at, wide) && out.iter().all(|o| o.at.distance(f.at) > apart) {
            out.push(f);
        }
    }
    out
}

/// A stone with eight corners of its own: the four of one end, then the four of the other.
fn wedge(m: &mut Mesh, c: [Vec3; 8], tint: Color) -> EngineResult<()> {
    let mid = c.iter().sum::<Vec3>() / 8.;
    for face in [[0, 1, 2, 3], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]] {
        let mut q = face.map(|i| c[i]);
        let out = (q[2] - q[0]).cross(q[3] - q[1]);
        if out.dot((q[0] + q[2]) * 0.5 - mid) < 0. {
            q.reverse();
        }
        let ids = q.map(|p| m.add_point(p));
        let [a, b, c, d] = ids;
        let ids = [a?, b?, c?, d?];
        for id in ids {
            m.set_point_color(id, tint)?;
        }
        m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
    }
    Ok(())
}

/// Voussoirs between two lines of points, `inner` and `outer`, `half` to both sides of them:
/// close joints, and every other stone a little proud.
fn voussoirs(m: &mut Mesh, inner: &[Vec3], outer: &[Vec3], half: Vec3) -> EngineResult<()> {
    for i in 0..inner.len() - 1 {
        let gap = |a: Vec3, b: Vec3| [a.lerp(b, 0.012), b.lerp(a, 0.012)];
        let ([a, b], [d, c]) = (gap(inner[i], inner[i + 1]), gap(outer[i], outer[i + 1]));
        let w = half * if i % 2 == 0 { 1. } else { 0.93 };
        wedge(m, [a - w, b - w, c - w, d - w, a + w, b + w, c + w, d + w], dimmed(grey()[i % 2], 1.05))?;
    }
    Ok(())
}

/// Ribs across a vault, every `every` metres, from corbels `spring` m up.
fn ribs(k: &mut Works, id: &str, spring: f32, every: f32) -> EngineResult<()> {
    const SPOKES: usize = 23;
    let room = k.room(id)?;
    let mut m = Casting::default();
    let n = ((room.size.z * 2. - 2.4) / every).round().max(1.);
    for i in 0..=n as usize {
        let z = (i as f32 / n - 0.5) * (room.size.z * 2. - 2.4);
        let mid = Vec3::new(0., spring, z);
        // A rib is fair: it goes past the rock's bumps and never through them.
        let far: Vec<Option<f32>> = (0..SPOKES)
            .map(|j| {
                let a = PI * j as f32 / (SPOKES - 1) as f32;
                let d = X * a.cos() + Y * a.sin();
                [-0.4, 0., 0.4].iter().map(|by| room.wall(mid + Z * *by, d, 26.).map(|p| p.distance(mid + Z * *by))).try_fold(f32::MAX, |l, r| r.map(|r| l.min(r)))
            })
            .collect();
        if far.iter().any(Option::is_none) || BOTH.iter().any(|s| room.on_a_way(Vec3::new(s * (room.size.x + 1.), 0., z), 3.6)) {
            continue;
        }
        let near = |j: usize| (j.saturating_sub(1)..(j + 2).min(SPOKES)).filter_map(|j| far[j]);
        let least: Vec<f32> = (0..SPOKES).map(|j| near(j).fold(f32::MAX, f32::min)).collect();
        let line = |by: f32| -> Vec<Vec3> {
            (0..SPOKES)
                .map(|j| {
                    let a = PI * j as f32 / (SPOKES - 1) as f32;
                    let round = j.saturating_sub(2)..(j + 3).min(SPOKES);
                    let r = least[round.clone()].iter().sum::<f32>() / round.len() as f32;
                    mid + (X * a.cos() + Y * a.sin()) * (r + by)
                })
                .collect()
        };
        let (inner, outer) = (line(-0.36), line(0.3));
        voussoirs(&mut m.stone, &inner, &outer, Z * 0.24)?;
        for (at, back) in [(inner[0], outer[0]), (inner[SPOKES - 1], outer[SPOKES - 1])] {
            let run = (at - back).with_y(0.).normalize();
            for (down, out, half) in [(0.1, 0.1, 0.12), (0.34, -0.02, 0.13), (0.58, -0.16, 0.12)] {
                let [front, rear] = [at + run * out - Y * down, back - Y * down];
                let (w, h) = (Z * (0.32 - down * 0.14), Y * half);
                wedge(&mut m.stone, [front - w - h, rear - w - h, rear - w + h, front - w + h, front + w - h, rear + w - h, rear + w + h, front + w + h], grey()[0])?;
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// Ash against the walls of a room that somebody sweeps: the middle is bare, `half` of its width.
fn ash(k: &mut Works, id: &str, half: f32, deep: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    // Up and down the room, close enough together that nothing stays between two strokes of the broom.
    let n = (2. * half * room.size.x / 1.2).ceil();
    let line: Vec<[f32; 2]> = (0..=n as usize)
        .flat_map(|i| {
            let (x, end) = ((i as f32 / n * 2. - 1.) * half, if i % 2 == 0 { 1.3 } else { -1.3 });
            [[x, -end], [x, end]]
        })
        .collect();
    let loose = Loose { stone: ("concord_face", 2.6), tints: [rgb(166, 174, 194), rgb(112, 118, 134)], deep: [deep, -0.1, deep * 2.2], waves: deep * 1.4, line: &line };
    loose.over(k, &room).map(|_| ())
}

/// A long bronze beak with two round eyes, looking along `out`, `size` m long.
fn beak(m: &mut Mesh, at: Vec3, out: Vec3, size: f32) -> EngineResult<()> {
    let side = out.cross(Y).normalize();
    boss(m, at, size * 0.36, dimmed(bronze(), 0.9))?;
    let path = [
        (at + out * size * 0.2, size * 0.24),
        (at + out * size * 0.55 - Y * size * 0.07, size * 0.15),
        (at + out * size * 0.85 - Y * size * 0.2, size * 0.075),
        (at + out * size * 1.05 - Y * size * 0.36, size * 0.012),
    ];
    root(m, path, 0.08, bronze())?;
    for s in BOTH {
        let eye = at + out * size * 0.27 + side * s * size * 0.2 + Y * size * 0.12;
        hoop(m, eye, side, Y, size * 0.1, size * 0.045, dimmed(bronze(), 1.25))?;
        boss(m, eye - out * size * 0.02, size * 0.085, rgb(30, 34, 30))?;
    }
    Ok(())
}

/// Cut piers, an arch, and the mask of the order over the keystone.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths()).map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())).collect();
    let mut m = Casting::default();
    for side in BOTH {
        let mut pier = Mesh::new();
        for i in 0..4 {
            let c = Vec3::new(side * 3.7, 0.36 + 0.74 * i as f32, 3.2);
            block(&mut pier, c, axes(0.), Vec3::new(0.58, 0.365, 0.6), grey()[i % 2], SPLIT, &mut k.rng)?;
        }
        m.solid(&pier);
        m.stone.append_translated(&pier, Vec3::ZERO)?;
    }
    let line = |by: f32| -> Vec<Vec3> {
        let spot = |i: usize| (PI * i as f32 / 15.).sin_cos();
        (0..=15).map(spot).map(|(s, c)| Vec3::new(-c * (3.2 + by), 2.9 + s * (2.5 + by), 3.2)).collect()
    };
    voussoirs(&mut m.stone, &line(0.), &line(1.05), Z * 0.56)?;
    // The sign of the house, for whoever comes: a beak over the door.
    turned(&mut m.stone, Vec3::new(0., 5.3, 2.62), [(0., 0.5, 0.), (0.25, 0.62, 0.), (1.3, 0.62, 0.), (1.5, 0.4, 0.), (1.52, 0.01, 0.)], 16, grey()[0])?;
    beak(&mut m.bronze, Vec3::new(0., 6.15, 2.1), -(Y * 0.55 + Z).normalize(), 1.4)?;
    k.lay(m, places)
}

/// Three tiers of the kept dead along the long walls of a room.
fn shelves(k: &mut Works, id: &str) -> EngineResult<()> {
    const BAY: f32 = 2.7;
    let room = k.room(id)?;
    let mut m = Casting::default();
    let bays = (room.size.z * 2. / BAY) as usize;
    for side in BOTH {
        for i in 0..bays {
            let z = (i as f32 + 0.5) * BAY - bays as f32 * BAY * 0.5;
            let Some(wall) = room.wall(Vec3::new(0., 1.4, z), X * side, room.size.x * 1.4) else { continue };
            let foot = Vec3::new(wall.x + side * 0.12, 0., z);
            let front = foot - X * side * 1.1;
            let world = room.place().to_matrix().transform_point3(front);
            // The coats hang there.
            let pegs = id == "coat_hall" && world.z > 2040. && world.x > PEGS[0] - 2.4 && world.x < PEGS[1] + 3.2;
            let way = BOTH.iter().any(|e| room.on_a_way(front + Z * *e * 1.3, 3.1));
            if pegs || way || !clear(k, &room, front, 1.1) {
                continue;
            }
            m.shelf_bay(foot, side, BAY, grey(), &mut k.rng)?;
            // An arch before every bed.
            for y in [0.42, 1.42, 2.42] {
                let spot = |i: usize| {
                    let (s, c) = (PI * i as f32 / 9.).sin_cos();
                    foot - X * side * 0.86 + Z * -c * 1.03 + Y * (y + 0.24 + 0.4 * s)
                };
                let inner: Vec<Vec3> = (0..=9).map(spot).collect();
                let outer: Vec<Vec3> = inner.iter().map(|p| p.with_y(y + 0.865)).collect();
                voussoirs(&mut m.stone, &inner, &outer, X * 0.1)?;
            }
        }
    }
    weather::canvas().apply_triplanar(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// A waxed coat on a peg at `at`, its back to the wall: `out` looks into the room.
fn coat(m: &mut Mesh, at: Vec3, out: Vec3, tint: Color, rng: &mut Rng) -> EngineResult<()> {
    const ROUND: usize = 18;
    let side = out.cross(Y).normalize();
    // How far under the peg, half across, half deep.
    let cut = [(0.02, 0.05, 0.04), (0.1, 0.13, 0.07), (0.17, 0.25, 0.09), (0.5, 0.21, 0.1), (0.85, 0.23, 0.12), (1.2, 0.29, 0.15), (1.52, 0.33, 0.17)];
    let turn = rng.range([0., TAU]);
    let mut under: Vec<PointId> = vec![];
    for (n, (down, wide, deep)) in cut.into_iter().enumerate() {
        let ring = (0..ROUND)
            .map(|i| {
                let a = TAU * i as f32 / ROUND as f32;
                let fold = 1. + 0.17 * (n as f32 / 6.) * (a * 6. + turn).sin();
                let p = at - Y * (down + 0.03 * (a * 3. + turn).sin()) + side * a.cos() * wide * fold + out * (0.17 + a.sin() * deep * fold);
                let id = m.add_point(p)?;
                m.set_point_color(id, dimmed(tint, 0.85 + 0.3 * (a * 6. + turn).sin().max(0.)))?;
                Ok(id)
            })
            .collect::<EngineResult<Vec<_>>>()?;
        if n == 0 {
            for i in 1..ROUND - 1 {
                m.add_triangle(ring[0], ring[i], ring[i + 1])?;
            }
        } else {
            for i in 0..ROUND {
                let j = (i + 1) % ROUND;
                m.add_quad(under[j], under[i], ring[i], ring[j])?;
            }
        }
        under = ring;
    }
    for i in 1..ROUND - 1 {
        m.add_triangle(under[0], under[i + 1], under[i])?;
    }
    for s in BOTH {
        let top = at - Y * 0.2 + side * s * 0.23 + out * 0.17;
        let path = [
            (top, 0.075),
            (top + side * s * 0.06 - Y * 0.3 + out * 0.02, 0.07),
            (top + side * s * 0.08 - Y * 0.62 + out * 0.05, 0.075),
            (top + side * s * 0.075 - Y * 0.74 + out * 0.055, 0.08),
        ];
        root(m, path, 0.3, dimmed(tint, 0.9))?;
    }
    Ok(())
}

/// A hat with a wide brim.
fn hat(m: &mut Mesh, at: Vec3, tint: Color) -> EngineResult<()> {
    let profile = [(-0.02, 0.05, 0.), (-0.03, 0.25, 0.), (0., 0.26, 0.), (0.025, 0.13, 0.), (0.13, 0.115, 0.), (0.17, 0.08, 0.), (0.18, 0.005, 0.)];
    turned(m, at, profile, 20, tint)
}

/// Twelve pegs, twelve coats, twelve hats, and a thirteenth peg that is bare.
fn coats(k: &mut Works) -> EngineResult<()> {
    let room = k.room("coat_hall")?;
    let mut m = Casting::default();
    let [a, b] = PEGS.map(|x| inside(&room, [x, 2042.]));
    let into = |p: Vec3| {
        let out = (inside(&room, [3310., 2036.]) - inside(&room, [3310., 2042.])).normalize();
        room.wall(p + Y * 1.6, -out, 6.).map(|hit| (hit.with_y(0.), out)).ok_or_else(|| bad("no wall for the coats"))
    };
    let ends = [into(a)?, into(b)?];
    let out = ends[0].1;
    // One straight rail, clear of the rougher end of the wall.
    let depth = ends.iter().map(|e| e.0.dot(out)).fold(f32::MIN, f32::max) + 0.1;
    let on = |p: Vec3| p - out * p.dot(out) + out * depth;
    let (a, b) = (on(a), on(b));
    let along = (b - a).normalize();
    for y in [2.05, 2.62] {
        beam(&mut m.enamel, a - along * 0.3 + Y * y, b + along * 0.3 + Y * y, 0.17, oak())?;
    }
    for i in 0..5 {
        let p = a.lerp(b, i as f32 / 4.);
        beam(&mut m.enamel, p - Y * 0.1 - out * 0.12, p + Y * 2.95 - out * 0.12, 0.16, dimmed(oak(), 0.8))?;
    }
    let step = a.distance(b) / 12.;
    for i in 0..=12 {
        let p = a + along * step * i as f32;
        beam(&mut m.bronze, p + Y * 2.05, p + Y * 2.12 + out * 0.24, 0.045, bronze())?;
        if i == 0 {
            continue;
        }
        let tint = dimmed(waxed(), k.rng.range([0.75, 1.2]));
        coat(&mut m.cloth, p + Y * 2.08 + out * 0.06, out, tint, &mut k.rng)?;
        beam(&mut m.bronze, p + Y * 2.62, p + Y * 2.66 + out * 0.3, 0.04, bronze())?;
        hat(&mut m.cloth, p + Y * 2.7 + out * 0.24, dimmed(tint, 0.8))?;
        if i % 3 != 1 {
            beak(&mut m.bronze, p + Y * 2.12 + out * 0.26, out, 0.24)?;
        }
    }
    m.stops.push(((a + b) * 0.5 + out * 0.12 + Y * 1.45, (along * a.distance(b) * 0.5).abs() + Vec3::new(0.2, 1.45, 0.2)));
    weather::canvas().apply_triplanar(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// Where the ash is burnt: a round kiln under a hood that goes up into the rock.
fn kitchen(k: &mut Works) -> EngineResult<()> {
    let room = k.room("ash_kitchen")?;
    let mut m = Casting::default();
    let at = Vec3::new(0., 0., -room.size.z * 0.62);
    for ring in 0..3 {
        let (r, n) = (2.05 - 0.12 * ring as f32, 15);
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5 * (ring % 2) as f32) / n as f32;
            let d = Vec3::new(a.sin(), 0., a.cos());
            // The mouth one feeds it by.
            if ring > 0 && d.z > 0.93 {
                continue;
            }
            let half = Vec3::new(PI * r / n as f32 - 0.012, 0.29, 0.36);
            // No two neighbours end level: they lie in each other at the back.
            let y = 0.24 + 0.57 * ring as f32 + 0.009 * (i % 3) as f32;
            block(&mut m.stone, at + d * (r - 0.36) + Y * y, [d.cross(Y), Y, -d], half, dimmed(grey()[i % 2], 0.8), SPLIT, &mut k.rng)?;
        }
    }
    m.beds.push((at + Y * 1.25, 1.25));
    turned(&mut m.stone, at, [(-0.05, 1.42, 0.), (0.9, 1.42, 0.), (1.02, 1.3, 0.), (1.12, 0.7, 0.), (1.16, 0.01, 0.)], 18, rgb(120, 114, 110))?;
    m.stops.push((at + Y * 0.9, Vec3::new(1.95, 0.9, 1.4)));
    m.stops.push((at + Y * 0.9, Vec3::new(1.4, 0.9, 1.95)));
    // The hood on four posts, and its throat up to the roof.
    let top = roof_over(&room, at.x, at.z) + 0.6;
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.;
        let p = at + Vec3::new(a.sin(), 0., a.cos()) * 2.75;
        for j in 0..5 {
            block(&mut m.stone, p + Y * (0.3 + 0.7 * j as f32), axes(9. * j as f32), Vec3::new(0.27, 0.35, 0.27), grey()[(i + j) % 2], SAWN, &mut k.rng)?;
        }
        m.stops.push((p + Y * 1.75, Vec3::new(0.28, 1.75, 0.28)));
    }
    // One skin, up the outside and down the inside: it is open below.
    let hood = [
        (top, 0.9, 0.),
        (6.4, 0.95, 0.),
        (5.6, 1.25, 0.),
        (4.6, 2.08, 0.),
        (3.9, 3., 0.),
        (3.55, 3.05, 0.),
        (3.6, 3.2, 0.),
        (3.9, 3.15, 0.),
        (4.6, 2.2, 0.),
        (5.6, 1.35, 0.),
        (6.4, 1.05, 0.),
        (top, 1., 0.),
    ];
    turned(&mut m.bronze, at, hood, 28, dimmed(bronze(), 0.55))?;
    m.lamps.push((at + Y * 2.4, rgb(255, 176, 96), 26., 15.));
    // What was raked out of it lies on both sides.
    for (i, x) in [-3.9, 3.7].into_iter().enumerate() {
        drift(&mut m.cloth, at + Vec3::new(x, 0., 0.9), [1.3, 1.7], 0.6, 71 + i as u64, [rgb(196, 190, 184), rgb(126, 122, 120)])?;
    }
    weather::canvas().apply_triplanar(&mut m.cloth)?;
    k.lay(m, vec![room.place()])?;
    let feet: Vec<Foot> = spots(k, &room, 31, [1.0, 3., 0.9, 3.4]).into_iter().filter(|f| f.at.distance(at) > 5.8).collect();
    for (i, f) in feet.into_iter().enumerate() {
        let mut m = Casting::default();
        match i % 3 {
            0 => quern(&mut m, &mut k.rng)?,
            1 => jars(&mut m, &mut k.rng)?,
            _ => sieves(&mut m, &mut k.rng)?,
        }
        k.lay(m, vec![f.place(&room)])?;
    }
    Ok(())
}

/// Two round stones and a handle: the bones go in at the top.
fn quern(m: &mut Casting, rng: &mut Rng) -> EngineResult<()> {
    for i in 0..3 {
        let a = TAU * i as f32 / 3.;
        let c = Vec3::new(a.sin() * 0.45, 0.17, a.cos() * 0.45);
        block(&mut m.stone, c, axes(a.to_degrees()), Vec3::new(0.24, 0.24, 0.2), dimmed(grey()[1], 0.8), SPLIT, rng)?;
    }
    turned(&mut m.stone, Y * 0.36, [(0., 0.66, 0.), (0.05, 0.78, 0.), (0.2, 0.8, 0.), (0.24, 0.7, 0.), (0.2, 0.62, 0.), (0.2, 0.01, 0.)], 24, grey()[0])?;
    turned(&mut m.stone, Y * 0.54, [(0., 0.56, 0.), (0.2, 0.57, 0.), (0.25, 0.5, 0.), (0.21, 0.16, 0.), (0.12, 0.12, 0.), (0.12, 0.005, 0.)], 24, dimmed(grey()[0], 1.12))?;
    beam(&mut m.enamel, Vec3::new(0.38, 0.72, 0.), Vec3::new(0.4, 1.12, 0.02), 0.06, oak())?;
    m.stops.push((Y * 0.45, Vec3::new(0.72, 0.45, 0.72)));
    for i in 0..9 {
        // Long bones, waiting their turn.
        let p = Vec3::new(rng.range([-0.9, 0.9]), 0.005 + 0.015 * (i % 3) as f32, rng.range([0.95, 1.35]));
        let d = Vec3::new(rng.range([-1., 1.]), 0., rng.range([-0.5, 0.5])).normalize() * 0.22;
        root(&mut m.stone, [(p - d, 0.05), (p - d * 0.7, 0.028), (p + d * 0.7, 0.026), (p + d, 0.048)], 0.1, rgb(226, 214, 190))?;
    }
    Ok(())
}

/// Two beams under a floor of planks at `y`, from `-run` to `run`, `apart` on both sides of the middle.
fn bearers(m: &mut Mesh, run: Vec3, y: f32, apart: f32) -> EngineResult<()> {
    let side = run.cross(Y).normalize() * apart;
    for s in BOTH {
        beam(m, side * s - run + Y * (y - 0.085), side * s + run + Y * (y - 0.085), 0.11, dimmed(oak(), 0.8))?;
    }
    Ok(())
}

/// A bench of sealed jars.
fn jars(m: &mut Casting, rng: &mut Rng) -> EngineResult<()> {
    for x in [-1.05, 1.05] {
        block(&mut m.stone, Vec3::new(x, 0.3, 0.), axes(0.), Vec3::new(0.16, 0.34, 0.3), grey()[1], SPLIT, rng)?;
    }
    bearers(&mut m.enamel, X * 1.3, 0.68, 0.2)?;
    decking(&mut m.enamel, Vec3::new(-1.35, 0.68, 0.), Vec3::new(1.35, 0.68, 0.), 0.7, 0., oak(), rng)?;
    for i in 0..6 {
        let x = -1.1 + 0.44 * i as f32;
        let h = rng.range([0.34, 0.58]);
        jar(&mut m.stone, Vec3::new(x, 0.69, rng.range([-0.1, 0.1])), h, i == 4, dimmed(rgb(150, 142, 128), rng.range([0.7, 1.1])))?;
    }
    m.stops.push((Y * 0.55, Vec3::new(1.35, 0.55, 0.36)));
    Ok(())
}

/// Sieves on a rack, coarse to fine, and juniper hung up to dry.
fn sieves(m: &mut Casting, rng: &mut Rng) -> EngineResult<()> {
    for x in BOTH {
        beam(&mut m.enamel, Vec3::new(x * 1.1, -0.1, 0.), Vec3::new(x * 1.1, 2.45, -0.05), 0.12, oak())?;
    }
    for y in [1.05, 2.35] {
        beam(&mut m.enamel, Vec3::new(-1.25, y, 0.), Vec3::new(1.25, y, 0.), 0.1, dimmed(oak(), 1.1))?;
    }
    for i in 0..3 {
        let c = Vec3::new(-0.72 + 0.72 * i as f32, 0.72, 0.07);
        hoop(&mut m.enamel, c, X, Y, 0.3, 0.07, dimmed(oak(), 1.25))?;
        for j in 0..5 {
            let t = -0.2 + 0.1 * j as f32;
            let r = (0.09f32 - t * t).max(0.).sqrt();
            beam(&mut m.bronze, c + Vec3::new(t, -r, 0.), c + Vec3::new(t, r, 0.), 0.012, iron())?;
            beam(&mut m.bronze, c + Vec3::new(-r, t, 0.008), c + Vec3::new(r, t, 0.008), 0.012, iron())?;
        }
    }
    for i in 0..5 {
        let p = Vec3::new(-0.9 + 0.45 * i as f32, 2.3, 0.02);
        for _ in 0..9 {
            let d = Vec3::new(rng.range([-0.16, 0.16]), -rng.range([0.45, 0.8]), rng.range([-0.03, 0.2]));
            root(&mut m.enamel, [(p, 0.022), (p + d * 0.5, 0.03), (p + d, 0.012)], 0.3, dimmed(rgb(96, 112, 78), rng.range([0.7, 1.15])))?;
        }
    }
    m.stops.push((Y * 1.2, Vec3::new(1.25, 1.2, 0.2)));
    Ok(())
}

/// The wardens' cots. The blankets are folded, all twelve ways alike.
fn cells(k: &mut Works) -> EngineResult<()> {
    let room = k.room("warden_cells")?;
    let feet = spots(k, &room, 41, [1.25, 2.8, 0.9, 2.4]);
    let mut m = Casting::default();
    for x in BOTH {
        beam(&mut m.enamel, Vec3::new(x * 0.45, 0.4, -0.95), Vec3::new(x * 0.45, 0.4, 0.98), 0.13, oak())?;
        for z in [-0.92, 0.94] {
            beam(&mut m.enamel, Vec3::new(x * 0.45, -0.05, z), Vec3::new(x * 0.45, if z < 0. { 1.05 } else { 0.55 }, z), 0.12, dimmed(oak(), 0.85))?;
        }
    }
    decking(&mut m.enamel, Vec3::new(0., 0.45, -0.92), Vec3::new(0., 0.45, 0.94), 0.86, 0., dimmed(oak(), 1.15), &mut k.rng)?;
    for (i, half) in [Vec3::new(0.34, 0.05, 0.24), Vec3::new(0.33, 0.045, 0.235), Vec3::new(0.32, 0.04, 0.23)].into_iter().enumerate() {
        let c = Vec3::new(0.01 * i as f32, 0.55 + 0.092 * i as f32, 0.55);
        block(&mut m.cloth, c, axes(1.5 * i as f32), half, dimmed(linen(), 0.6 + 0.08 * i as f32), SAWN, &mut k.rng)?;
    }
    boss(&mut m.cloth, Vec3::new(0., 0.55, -0.62), 0.14, dimmed(linen(), 0.75))?;
    m.stops.push((Y * 0.3, Vec3::new(0.5, 0.3, 1.)));
    weather::canvas().apply_triplanar(&mut m.cloth)?;
    let places = feet.into_iter().take(8).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}

/// The table of the twelve: laid every evening, and nobody eats.
fn long_table(k: &mut Works) -> EngineResult<()> {
    let room = k.room("refectory")?;
    let (at, half) = TABLE;
    let mid = inside(&room, at);
    let mut m = Casting::default();
    let mut under = Mesh::new();
    bearers(&mut under, Z * (half - 0.05), 0.82, 0.3)?;
    m.enamel.append_translated(&under, mid)?;
    // A runner of the abbey's own linen, end to end.
    add_turned_box(&mut m.cloth, mid + Y * 0.888, axes(0.), Vec3::new(0.44, 0.02, half - 0.12), dimmed(linen(), 0.8))?;
    decking(&mut m.enamel, mid + Vec3::new(0., 0.82, -half), mid + Vec3::new(0., 0.82, half), 1.05, 0., oak(), &mut k.rng)?;
    for z in [-half * 0.8, 0., half * 0.8] {
        for x in BOTH {
            beam(&mut m.enamel, mid + Vec3::new(x * 0.4, -0.05, z), mid + Vec3::new(x * 0.34, 0.78, z), 0.14, dimmed(oak(), 0.8))?;
        }
        beam(&mut m.enamel, mid + Vec3::new(-0.42, 0.7, z), mid + Vec3::new(0.42, 0.7, z), 0.12, dimmed(oak(), 0.8))?;
    }
    m.stops.push((mid + Y * 0.45, Vec3::new(0.55, 0.45, half)));
    for i in 0..6 {
        let z = -half + half * 2. * (i as f32 + 0.5) / 6.;
        for x in BOTH {
            let bowl = mid + Vec3::new(x * 0.3, 0.9, z);
            turned(&mut m.stone, bowl, [(0., 0.05, 0.), (0.02, 0.1, 0.), (0.08, 0.14, 0.), (0.075, 0.12, 0.), (0.04, 0.02, 0.)], 14, dimmed(rgb(176, 162, 140), k.rng.range([0.8, 1.1])))?;
            let spoon = bowl + Vec3::new(0., 0.01, 0.2);
            beam(&mut m.bronze, spoon - X * 0.1, spoon + X * 0.08, 0.014, bronze())?;
            let stool = mid + Vec3::new(x * 0.95, 0., z);
            m.enamel.append_translated(&Mesh::cylinder(stool + Y * 0.46, Y, 0.21, 0.07, 14, dimmed(oak(), 1.1))?, Vec3::ZERO)?;
            for j in 0..3 {
                let a = TAU * j as f32 / 3. + i as f32;
                let d = Vec3::new(a.cos(), 0., a.sin());
                beam(&mut m.enamel, stool + d * 0.19 - Y * 0.03, stool + d * 0.11 + Y * 0.44, 0.055, dimmed(oak(), 0.8))?;
            }
        }
        if i % 2 == 0 {
            candles(&mut m, mid + Vec3::new(0., 0.88, z + 0.45), 3, k)?;
        }
    }
    for x in BOTH {
        m.stops.push((mid + Vec3::new(x * 0.95, 0.24, 0.), Vec3::new(0.2, 0.24, half)));
    }
    m.lamps.push((mid + Y * 2.1, rgb(255, 214, 150), 9., 9.));
    weather::canvas().apply_triplanar(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// Forty ells a year: rolls of linen, on planks out of the wet.
fn linen_store(k: &mut Works) -> EngineResult<()> {
    let room = k.room("linen_room")?;
    let feet = spots(k, &room, 23, [0.6, 2.8, 1., 2.7]);
    for f in feet.into_iter().take(4) {
        let mut m = Casting::default();
        for x in BOTH {
            beam(&mut m.enamel, Vec3::new(x * 1.05, -0.1, 0.), Vec3::new(x * 1.05, 2.3, 0.), 0.13, oak())?;
        }
        for y in [0.35, 1.05, 1.75] {
            bearers(&mut m.enamel, X * 1.1, y, 0.24)?;
            decking(&mut m.enamel, Vec3::new(-1.15, y, 0.), Vec3::new(1.15, y, 0.), 0.72, 0., dimmed(oak(), 1.1), &mut k.rng)?;
            let mut x = -0.84;
            while x < 0.86 {
                let r = k.rng.range([0.1, 0.16]);
                if k.rng.f32() > 0.16 {
                    let c = Vec3::new(x + r, y + 0.02 + r, 0.);
                    let tint = dimmed(linen(), k.rng.range([0.72, 1.05]));
                    m.cloth.append_translated(&Mesh::cylinder(c, Z, r, 0.62, 14, tint)?, Vec3::ZERO)?;
                }
                x += r * 2. + 0.02;
            }
        }
        m.stops.push((Y * 1.15, Vec3::new(1.15, 1.15, 0.36)));
        weather::canvas().apply_triplanar(&mut m.cloth)?;
        k.lay(m, vec![f.place(&room)])?;
    }
    candle_stand(k, &room, inside(&room, [3385.4, 2068.9]))
}

/// The hole the sweep slept in: brooms, a heap of sacks, one candle.
fn sweep(k: &mut Works) -> EngineResult<()> {
    let room = k.room("sweeps_hole")?;
    let feet = spots(k, &room, 21, [0.5, 2.4, 0.5, 1.9]);
    for (i, f) in feet.into_iter().take(4).enumerate() {
        let mut m = Casting::default();
        if i == 1 {
            drift(&mut m.cloth, Z * 0.7, [0.7, 1.], 0.32, 9, [rgb(134, 116, 92), rgb(92, 80, 66)])?;
            weather::canvas().apply_triplanar(&mut m.cloth)?;
        } else {
            for j in 0..3 {
                let x = -0.4 + 0.4 * j as f32;
                let (foot, top) = (Vec3::new(x, 0.42, 0.36), Vec3::new(x * 0.8, 1.9 + 0.1 * j as f32, -0.28));
                beam(&mut m.enamel, foot, top, 0.045, dimmed(oak(), 1.2))?;
                let d = (foot - top).normalize();
                for _ in 0..12 {
                    let s = Vec3::new(k.rng.range([-0.14, 0.14]), 0., k.rng.range([-0.08, 0.1]));
                    root(&mut m.enamel, [(foot - d * 0.06, 0.02), (foot + d * 0.2 + s * 0.6, 0.016), ((foot + d * 0.44 + s).max(Vec3::new(-9., 0., -9.)), 0.008)], 0.3, rgb(84, 70, 54))?;
                }
            }
        }
        k.lay(m, vec![f.place(&room)])?;
    }
    let at = room.place().to_matrix().transform_point3(Vec3::new(0., 1.9, 0.));
    k.light(Lamp::point(at, rgb(255, 206, 140), 5., 6.));
    Ok(())
}

/// Little houses of silver and glass, each with somebody's bones in it.
fn reliquaries(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_6")?;
    let feet = spots(k, &room, 43, [0.85, 3.6, 1.1, 4.4]);
    let mut m = Casting::default();
    for (y, half) in [(0.2, Vec3::new(1., 0.24, 0.6)), (0.6, Vec3::new(0.86, 0.17, 0.48))] {
        block(&mut m.stone, Y * y, axes(0.), half, grey()[1], SAWN, &mut k.rng)?;
    }
    block(&mut m.stone, Y * 1.62 - Z * 0.14, axes(0.), Vec3::new(0.72, 0.86, 0.26), dimmed(grey()[0], 0.7), SAWN, &mut k.rng)?;
    for x in [-0.74, -0.25, 0.25, 0.74] {
        beam(&mut m.bronze, Vec3::new(x, 0.76, 0.3), Vec3::new(x, 2.5, 0.3), 0.075, gold())?;
        boss(&mut m.bronze, Vec3::new(x, 2.56, 0.3), 0.075, gold())?;
    }
    for x in [-0.5, 0., 0.5] {
        arch(&mut m.bronze, Vec3::new(x, 1.95, 0.28), X, [0.2, 0.32], [0.07, 0.06], [gold(), dimmed(gold(), 0.8)], &mut k.rng)?;
        // Whose it is: a skull behind each arch.
        boss(&mut m.stone, Vec3::new(x, 1.42, 0.2), 0.15, rgb(228, 214, 186))?;
        for s in BOTH {
            boss(&mut m.stone, Vec3::new(x + s * 0.055, 1.44, 0.33), 0.034, rgb(34, 28, 26))?;
        }
    }
    beam(&mut m.bronze, Vec3::new(-0.82, 0.82, 0.32), Vec3::new(0.82, 0.82, 0.32), 0.09, gold())?;
    beam(&mut m.bronze, Vec3::new(-0.82, 2.46, 0.3), Vec3::new(0.82, 2.46, 0.3), 0.08, gold())?;
    // Its roof: two gables, the eaves between them and a sheet of bronze on each side.
    for x in BOTH {
        let (eave, tip) = (Vec3::new(x * 0.9, 2.45, 0.), Vec3::new(0., 3.35, 0.));
        for z in [0.24, -0.32] {
            beam(&mut m.bronze, eave + Z * z, tip + Z * z, 0.13, dimmed(gold(), if z > 0. { 0.8 } else { 0.7 }))?;
        }
        beam(&mut m.bronze, Vec3::new(x * 0.76, 2.45, 0.3), Vec3::new(x * 0.76, 2.45, -0.36), 0.12, dimmed(gold(), 0.75))?;
        let run = (tip - eave).normalize();
        let sheet = [run, Z.cross(run), Z];
        add_turned_box(&mut m.bronze, (eave + tip) * 0.5 - Z * 0.04, sheet, Vec3::new(0.6, 0.02, 0.27), dimmed(bronze(), 0.8))?;
    }
    boss(&mut m.bronze, Vec3::new(0., 3.44, 0.24), 0.1, gold())?;
    m.stops.push((Y * 1.3, Vec3::new(1., 1.3, 0.6)));
    let places = feet.into_iter().take(8).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}

/// Twelve high seats in a ring, and the beaks of those who sat there.
fn founders(k: &mut Works) -> EngineResult<()> {
    let room = k.room("founders_room")?;
    let mut m = Casting::default();
    for i in 0..12 {
        // The way in stays open: it comes from -z.
        let a = PI + (28. + 304. * (i as f32 + 0.5) / 12.).to_radians();
        let d = Vec3::new(a.sin(), 0., a.cos());
        let (at, side) = (d * 6., d.cross(Y));
        let turn = [side, Y, -d];
        block(&mut m.stone, at + Y * 0.22, turn, Vec3::new(0.46, 0.26, 0.42), grey()[i % 2], SAWN, &mut k.rng)?;
        block(&mut m.stone, at + d * 0.36 + Y * 1.15, turn, Vec3::new(0.46, 0.72, 0.1), grey()[(i + 1) % 2], SAWN, &mut k.rng)?;
        for s in BOTH {
            block(&mut m.stone, at + side * s * 0.41 + Y * 0.62, turn, Vec3::new(0.08, 0.16, 0.34), grey()[i % 2], SAWN, &mut k.rng)?;
        }
        beak(&mut m.bronze, at + Y * 0.62 - d * 0.02, -d, 0.42)?;
        hat(&mut m.cloth, at + d * 0.3 + Y * 1.92, dimmed(waxed(), 0.8))?;
        m.turned.push((Place::new(at.x, 0.9, at.z).with_yaw_deg(flat::yaw_of(-d)), Vec3::new(0.48, 0.95, 0.46)));
        if i % 2 == 0 {
            candles(&mut m, at + side * 0.72 + Y * 0.0, 4, k)?;
        }
    }
    m.lamps.push((Vec3::new(0., 3.2, 0.), rgb(255, 210, 146), 16., 12.));
    weather::canvas().apply_triplanar(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// A stone foot with candles on it.
fn candle_stand(k: &mut Works, room: &Room, at: Vec3) -> EngineResult<()> {
    let mut m = Casting::default();
    let mut place = room.place();
    place.position = place.to_matrix().transform_point3(at);
    let mut y = -0.06;
    for half in [Vec3::new(0.3, 0.12, 0.3), Vec3::new(0.17, 0.42, 0.17), Vec3::new(0.28, 0.07, 0.28)] {
        y += half.y;
        block(&mut m.stone, Y * y, axes(8.), half, grey()[0], SAWN, &mut k.rng)?;
        y += half.y;
    }
    candles(&mut m, Y * (y - 0.01), 5, k)?;
    m.stops.push((Y * 0.55, Vec3::new(0.28, 0.55, 0.28)));
    m.lamps.push((Y * (y + 0.75), rgb(255, 206, 140), 6., 8.));
    k.lay(m, vec![place])
}

fn lights(k: &mut Works, id: &str, n: usize) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = spots(k, &room, 37, [if id.ends_with("hall") || id == "porch" { 1.7 } else { 0.7 }, 2.9, 0.4, room.size.z * 0.62]);
    for f in feet.into_iter().take(n) {
        candle_stand(k, &room, f.at)?;
    }
    Ok(())
}
