//! What the thing on the summit has shed. The skins of this year hang in the
//! great hall, longer than a barge; the priests keep every one before them in a
//! gallery behind its wall, down to the first, as long as a hand. Beside them
//! the scale-house, where Kaelor's metal was weighed, and what is left of the
//! black fang the temple was built for.
use super::super::hewn::{axes, block, SAWN, SPLIT};
use super::super::room::Room;
use super::super::works::{cord, jar, Onto, Stream, Works};
use super::super::{finish, Art};
use super::*;
use solvane_areas::noise::fbm2;

/// How far up the smallest skins of the gallery hang.
const AT_EYES_M: f32 = 1.55;
/// Where the torches of the gallery stand on the wall of the skins (`Warren::light_spots`).
const GALLERY_LAMPS: [f32; 2] = [32.5, 10.5];
/// Each skin of the gallery against the one before it.
const SMALLER: f32 = 0.72;

/// A cast skin that hangs from its lip at `hook`: an empty sack, wide where
/// the hood was, that winds down to the tail. `flat` is how deep it is
/// against its width, `wall` the way it is flat.
fn skin(m: &mut Mesh, hook: Vec3, long: f32, [wide, flat]: [f32; 2], wall: Vec3, seed: u64) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[hook, hook - Y * long], wide);
    // Fine enough to fray; the small ones need less of it.
    let (across, down) = if long > 1.8 { (34, 52) } else { (16, 24) };
    let side = wall.cross(Y);
    let lean = (seed % 7) as f32 - 3.;
    let spot = |i: usize, j: usize, inside: f32| {
        let (u, v) = (i as f32 / across as f32 * TAU, j as f32 / down as f32);
        // Gathered at the hook, a hood, a waist and the long tail.
        let r = wide * (0.1 + 0.9 * (v * 3.4).min(1.).powf(0.7)) * (1. - 0.84 * ((v - 0.24) / 0.76).max(0.).powf(0.85));
        let fold = 1. + 0.2 * (u * 5. + v * 3.).sin() * (0.35 + v) + 0.5 * fbm2(seed, u * 1.3, v * 6., 2);
        let r = (r * fold - inside).max(0.004);
        let bow = side * (wide * 0.16 * lean * (v * 2.6).sin() * v) + wall * (wide * 0.3 * v * v);
        hook - Y * long * v + bow + side * u.cos() * r + wall * u.sin() * r * flat
    };
    // It hangs in strips at the end, and long rips run up into it.
    let torn = |u: f32, v: f32| {
        let along = fbm2(seed ^ 5, u * 2.6, v * 3.2, 3);
        let end = 0.8 + 0.3 * fbm2(seed ^ 7, u * 3.4, 0.5, 2);
        v > end || v > 0.16 && along > 0.27 - 0.1 * v
    };
    // Triangle by triangle, leaning to and fro: the edges come out frayed.
    let mut left: Vec<[[usize; 2]; 3]> = vec![];
    for (i, j) in (0..down).flat_map(|j| (0..across).map(move |i| (i, j))) {
        let [a, b, c, d] = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]];
        let halves = if (i + j) % 2 == 0 {
            [([a, b, c], [0.67, 0.33]), ([a, c, d], [0.33, 0.67])]
        } else {
            [([a, b, d], [0.33, 0.33]), ([b, c, d], [0.67, 0.67])]
        };
        let whole = |[dx, dy]: [f32; 2]| !torn((i as f32 + dx) / across as f32 * TAU, (j as f32 + dy) / down as f32);
        left.extend(halves.into_iter().filter(|h| whole(h.1)).map(|h| h.0));
    }
    // What a rip has cut off from the hook has long fallen down.
    let mut holds: Vec<bool> = (0..across * (down + 1)).map(|n| n < across).collect();
    let at = |[i, j]: [usize; 2]| j * across + i % across;
    loop {
        let before = holds.iter().filter(|h| **h).count();
        for t in left.iter().chain(left.iter().rev()) {
            if t.iter().any(|p| holds[at(*p)]) {
                t.iter().for_each(|p| holds[at(*p)] = true);
            }
        }
        if holds.iter().filter(|h| **h).count() == before {
            break;
        }
    }
    left.retain(|t| holds[at(t[0])]);
    for back in [false, true] {
        let mut ids = vec![];
        for j in 0..=down {
            for i in 0..=across {
                let id = m.add_point(spot(i, j, if back { 0.012 } else { 0. }))?;
                let v = j as f32 / down as f32;
                // Dry and pale at the top; the damp has been at the tail.
                let damp = (v * 0.55 + fbm2(seed ^ 9, i as f32 / across as f32 * 9., v * 5., 3) * 0.8).clamp(0., 1.);
                m.set_point_color(id, rgb(238, 226, 188).lerp(rgb(132, 146, 98), damp))?;
                ids.push(id);
            }
        }
        for t in &left {
            let [p, q, r] = t.map(|[i, j]| ids[j * (across + 1) + i]);
            if back {
                m.add_triangle(p, q, r)?;
            } else {
                m.add_triangle(r, q, p)?;
            }
        }
    }
    Ok(())
}

fn shed(k: &mut Works, room: &Room, mut m: Mesh) -> EngineResult<()> {
    m.smooth_normals(60.);
    finish::shed_skin()?.apply_scaled(&mut m, 2.2)?;
    k.show(m, vec![room.place()]);
    Ok(())
}

/// Bronze that somebody polishes.
fn polished(k: &mut Works, room: &Room, mut m: Mesh) -> EngineResult<()> {
    finish::bronze()?.apply_triplanar(&mut m)?;
    m.set_surface_material(SurfaceMaterial { metallic: 0.66, roughness: 0.46, ..Default::default() });
    k.show(m, vec![room.place()]);
    Ok(())
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    hall(&mut k)?;
    gallery(&mut k)?;
    weigh_house(&mut k)?;
    first_shrine(&mut k)?;
    Ok(k.art)
}

/// Five skins on chains from the roof, high enough to walk under, and one
/// that the water caught under its spout.
fn hall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("shed_scales")?;
    let mut m = Casting::default();
    let mut skins = Mesh::new();
    for (i, (x, z)) in [(-19., -5.), (-17.5, 8.), (5.6, -9.), (18.5, 7.5), (19.5, -6.)].into_iter().enumerate() {
        let from = Vec3::new(x, 3., z);
        let roof = room.wall(from, Y, 30.).ok_or_else(|| bad("the hall has no roof to hang a skin from"))?;
        let hook = roof - Y * (0.8 + 0.5 * (i % 3) as f32);
        for s in BOTH {
            cord(&mut m.bronze, roof + X * s * 0.5 + Y * 0.4, hook + X * s * 0.12, [0.05, 0.035], iron())?;
        }
        hoop(&mut m.bronze, hook - Y * 0.1, X, Z, 0.3, 0.07, iron())?;
        let long = hook.y - 2.9;
        let faces = Place::new(0., 0., 0.).with_yaw_deg(40. * i as f32).to_matrix().transform_vector3(Z);
        skin(&mut skins, hook, long, [long * 0.17, 0.62], faces, 31 + i as u64)?;
    }
    // The spout: a slab between two cheeks, out of the north wall.
    let at = room.wall(Vec3::new(5.6, 7.4, -8.), -Z, 40.).ok_or_else(|| bad("the hall needs a wall to pour from"))?;
    let c = at + Z * 0.25;
    block(&mut m.stone, c, axes(0.), Vec3::new(1.1, 0.24, 1.3), jade(), SAWN, &mut k.rng)?;
    for s in BOTH {
        block(&mut m.stone, c + X * s * 0.92 + Y * 0.42, axes(s * 2.), Vec3::new(0.2, 0.3, 1.2), jade(), SAWN, &mut k.rng)?;
    }
    let lip = c + Z * 1.26 + Y * 0.28;
    k.pour(&room, Stream { lip, dir: Z, width: 1.3, speed: 0.9, fed: true, onto: Onto::Pool("scales_pool") })?;
    skin(&mut skins, c + X * 1.5 + Z * 1.0 - Y * 0.1, 6., [0.95, 0.5], Z, 47)?;
    cord(&mut m.bronze, c + X * 0.9 + Z * 0.9, c + X * 1.5 + Z * 1.0 - Y * 0.08, [0., 0.05], iron())?;
    k.lay(m, vec![room.place()])?;
    shed(k, &room, skins)
}

/// Every skin before this year's on its hook, the largest by the door, each
/// with its number scratched into the wall, and the table at the end.
fn gallery(k: &mut Works) -> EngineResult<()> {
    let room = k.room("first_skin")?;
    let mut m = Casting::default();
    let mut skins = Mesh::new();
    let mut long = 3.5f32;
    let mut x = 35.5f32;
    for i in 0..10 {
        // Never over a lamp of this wall.
        let clear = long * 0.24 + 0.7;
        if let Some(lamp) = GALLERY_LAMPS.into_iter().find(|l| (l - x).abs() < clear) {
            x = lamp - clear;
        }
        let y = (long + 0.62).max(AT_EYES_M);
        let from = Vec3::new(x, y, 0.);
        let wall = room.wall(from, Z, 9.).ok_or_else(|| bad(format!("no wall for skin {i} of the gallery")))?;
        let peg = 0.05 + long * 0.012;
        let hook = wall - Z * (0.12 + long * 0.13);
        beam(&mut m.bronze, wall + Z * 0.3 + Y * 0.05, hook + Y * 0.02, peg, gold())?;
        beam(&mut m.bronze, hook + Y * 0.02 - Z * peg * 0.5, hook - Z * peg * 0.5 + Y * peg * 2.2, peg, gold())?;
        skin(&mut skins, hook, long, [long * 0.2, 0.5], -Z, 60 + i)?;
        if long > 0.9 {
            m.stops.push((hook - Y * long * 0.5, Vec3::new(long * 0.17, long * 0.5, 0.25)));
        }
        let mark = x - long * 0.24 - 0.42;
        tally(&mut m.enamel, &room, [mark, 1.5], i as usize + 1)?;
        x -= (long * 0.5 + 1.5).max(2.1);
        long *= SMALLER;
    }
    // The table: the last of them lies on it, by a lamp that burns green.
    let t = Vec3::new(-3.4, 0., 3.1);
    for s in BOTH {
        block(&mut m.stone, t + X * s * 0.95 + Y * 0.36, axes(s * 3.), Vec3::new(0.24, 0.4, 0.42), lava(), SAWN, &mut k.rng)?;
    }
    block(&mut m.stone, t + Y * 0.84, axes(1.), Vec3::new(1.45, 0.1, 0.62), jade(), SAWN, &mut k.rng)?;
    m.stops.push((t + Y * 0.47, Vec3::new(1.45, 0.47, 0.62)));
    let top = t + Y * 0.93;
    turned(&mut m.bronze, top + X * 0.95, [(0., 0.13, 0.), (0.03, 0.12, 0.), (0.07, 0.04, 0.), (0.17, 0.045, 0.), (0.24, 0.12, 0.), (0.27, 0.125, 0.)], 14, gold())?;
    turned(&mut m.light, top + X * 0.95 + Y * 0.26, [(0., 0.1, 0.), (0.05, 0.07, 0.), (0.16, 0.03, 0.), (0.24, 0.004, 0.)], 8, rgb(120, 255, 150))?;
    m.lamps.push((top + X * 0.95 + Y * 0.55 - Z * 0.3, rgb(120, 255, 150), 9., 13.));
    for (i, dx) in [-1., -0.55, -0.1].into_iter().enumerate() {
        // Knife, comb and brush lie in a row.
        let a = top + X * dx + Y * 0.015 - Z * 0.3;
        beam(&mut m.bronze, a, a + Z * (0.24 + 0.05 * i as f32), 0.028, gold())?;
    }
    let p = room.place();
    skin_on_table(&mut skins, top + X * 0.32 + Y * 0.012)?;
    k.lay(m, vec![p])?;
    shed(k, &room, skins)
}

/// The first of all, laid out flat: as long as a hand.
fn skin_on_table(m: &mut Mesh, at: Vec3) -> EngineResult<()> {
    let path: [(Vec3, f32); 6] = std::array::from_fn(|i| {
        let t = i as f32 / 5.;
        (at + X * (0.2 * t - 0.1) + Z * 0.025 * (t * 7.).sin() + Y * 0.008, 0.02 * (1. - 0.8 * t))
    });
    forms::root(m, path, 0.4, rgb(240, 230, 196))
}

/// Strokes in fives, scratched into the wall at `[x, y]` and to the left.
fn tally(m: &mut Mesh, room: &Room, [x, y]: [f32; 2], n: usize) -> EngineResult<()> {
    let on_wall = |x: f32, y: f32| room.wall(Vec3::new(x, y, 0.), Z, 9.).map(|p| p - Z * 0.012);
    let chalk = rgb(214, 206, 176);
    for five in 0..n.div_ceil(5) {
        let from = x - five as f32 * 0.62;
        let strokes = (n - five * 5).min(5);
        for s in 0..strokes.min(4) {
            let at = from - s as f32 * 0.1;
            if let (Some(a), Some(b)) = (on_wall(at, y), on_wall(at - 0.02, y + 0.34)) {
                beam(m, a, b, 0.022, chalk)?;
            }
        }
        if strokes == 5 {
            if let (Some(a), Some(b)) = (on_wall(from + 0.08, y + 0.04), on_wall(from - 0.4, y + 0.3)) {
                beam(m, a - Z * 0.02, b - Z * 0.02, 0.022, chalk)?;
            }
        }
    }
    Ok(())
}

/// A pan of the balance on its three chains.
fn pan(m: &mut Mesh, from: Vec3, down: f32) -> EngineResult<Vec3> {
    let c = from - Y * down;
    turned(m, c - Y * 0.09, [(0., 0.12, 0.), (0.02, 0.42, 0.), (0.1, 0.66, 0.), (0.15, 0.7, 0.), (0.12, 0.62, 0.), (0.05, 0.3, 0.), (0.045, 0.01, 0.)], 22, gold())?;
    for i in 0..3 {
        let a = TAU * i as f32 / 3.;
        let rim = c + (X * a.cos() + Z * a.sin()) * 0.67 + Y * 0.05;
        cord(m, from, rim, [0., 0.018], gold())?;
    }
    Ok(c)
}

/// The great balance: one pan full of weights, the other empty and up. The
/// light that comes off the empty one has not been explained.
fn weigh_house(k: &mut Works) -> EngineResult<()> {
    let room = k.room("weigh_house")?;
    let mut m = Casting::default();
    let mut bright = Mesh::new();
    let foot = Vec3::new(-0.6, 0., 3.3);
    block(&mut m.stone, foot + Y * 0.12, axes(0.), Vec3::new(0.95, 0.2, 0.6), lava(), SAWN, &mut k.rng)?;
    block(&mut m.stone, foot + Y * 0.42, axes(0.), Vec3::new(0.62, 0.14, 0.42), jade(), SAWN, &mut k.rng)?;
    turned(&mut bright, foot + Y * 0.5, [(0., 0.26, 0.), (0.12, 0.2, 0.), (0.2, 0.1, 0.), (1.2, 0.075, 0.), (1.28, 0.13, 0.), (1.36, 0.075, 0.), (2.5, 0.065, 0.), (2.62, 0.14, 0.), (2.78, 0.02, 0.)], 14, gold())?;
    m.stops.push((foot + Y * 1.5, Vec3::new(0.3, 1.5, 0.3)));
    m.stops.push((foot + Y * 0.28, Vec3::new(0.95, 0.28, 0.6)));
    let head = foot + Y * 3.02;
    let tilt = 0.22;
    let ends = BOTH.map(|s| head + X * s * 1.75 + Y * s * tilt);
    // The beam is two snakes that hold each other's tails.
    for s in BOTH {
        let path: [(Vec3, f32); 9] = std::array::from_fn(|i| {
            let t = i as f32 / 8.;
            let twist = t * TAU * 1.5 + if s > 0. { 0. } else { PI };
            (ends[0].lerp(ends[1], t) + (Y * twist.sin() + Z * twist.cos()) * 0.055, 0.05 + 0.02 * (t * PI).sin())
        });
        forms::root(&mut bright, path, 0.2, gold())?;
    }
    let low = pan(&mut bright, ends[0], 1.95)?;
    let high = pan(&mut bright, ends[1], 1.95)?;
    for (c, half) in [(low, 0.7), (high, 0.7)] {
        m.stops.push((c + Y * 0.02, Vec3::new(half, 0.12, half)));
    }
    for (i, (x, z)) in [(-0.2, 0.1), (0.18, 0.16), (0.02, -0.22), (0.3, -0.12), (-0.28, -0.16)].into_iter().enumerate() {
        let s = 0.8 + 0.25 * ((i * 3) % 4) as f32;
        turned(&mut m.bronze, low + X * x + Z * z - Y * 0.045, [(0., 0.085 * s, 0.), (0.14 * s, 0.1 * s, 0.), (0.16 * s, 0.06 * s, 0.), (0.19 * s, 0.03 * s, 0.), (0.23 * s, 0.045 * s, 0.), (0.25 * s, 0.01, 0.)], 12, iron())?;
    }
    m.lamps.push((high + Y * 0.5, cold(), 5., 6.));
    m.lamps.push((foot + Y * 3.6 - Z * 2.4, warm(), 9., 10.));
    // Bundles of cut scales wait to be weighed, strapped, against the walls.
    for f in k.feet_in(&room, 10, 0.9, 3.2) {
        if f.at.distance(foot) < 3.2 || f.at.distance(Vec3::new(4.6, 0., 3.)) < 2. || f.at.distance(Vec3::new(4., 0., -3.)) < 2. {
            continue;
        }
        let yaw = flat::yaw_of(f.out);
        let tall = 3 + (k.rng.next_u64() % 4) as usize;
        // On a sill, let into a floor that sinks a hand's breadth along the wall.
        block(&mut m.stone, f.at - Y * 0.18, axes(yaw), Vec3::new(0.68, 0.22, 0.5), lava(), SAWN, &mut k.rng)?;
        for row in 0..tall {
            let lie = yaw + k.rng.range([-7., 7.]);
            let c = f.at + Y * (0.12 + 0.19 * row as f32);
            block(&mut m.enamel, c, axes(lie), Vec3::new(0.6, 0.09, 0.42), jade().lerp(bone(), 0.4 * k.rng.f32()), SPLIT, &mut k.rng)?;
        }
        let h = 0.19 * tall as f32;
        m.stops.push((f.at + Y * h * 0.5, Vec3::new(0.6, h * 0.5, 0.6)));
    }
    k.lay(m, vec![room.place()])?;
    polished(k, &room, bright)
}

/// The stump of the black fang on its steps, its splinters round it, and the
/// jars of those who still believe it was a tooth.
fn first_shrine(k: &mut Works) -> EngineResult<()> {
    let room = k.room("old_shrine")?;
    let mut m = Casting::default();
    let mut glass = Mesh::new();
    let foot = Vec3::new(-0.4, 0., 3.7);
    for (i, half) in [1.75, 1.3, 0.9].into_iter().enumerate() {
        block(&mut m.stone, foot + Y * (0.08 + 0.26 * i as f32), axes(i as f32 * 2. - 2.), Vec3::new(half, 0.15, half * 0.72), [lava(), jade(), lava()][i], SPLIT, &mut k.rng)?;
        m.stops.push((foot + Y * (0.08 + 0.26 * i as f32), Vec3::new(half, 0.15, half * 0.72)));
    }
    // Five flat sides, a lean, and the slanting break three metres up.
    let base = foot + Y * 0.6;
    let ring = |r: f32, y: f32, slant: f32| -> [Vec3; 5] {
        std::array::from_fn(|i| {
            let a = TAU * i as f32 / 5. + 0.3;
            base + X * (a.cos() * r + 0.1 * y) + Z * a.sin() * r * 0.72 + Y * (y + slant * a.cos())
        })
    };
    let rings = [ring(0.62, -0.1, 0.), ring(0.56, 1., 0.), ring(0.44, 2.05, 0.5)];
    for pair in rings.windows(2) {
        for i in 0..5 {
            let j = (i + 1) % 5;
            facet(&mut glass, [pair[0][i], pair[1][i], pair[1][j], pair[0][j]])?;
        }
    }
    let top = rings[2];
    for i in 1..4 {
        facet(&mut glass, [top[0], top[i + 1], top[i], top[0]])?;
    }
    m.stops.push((base + X * 0.1 + Y * 1.2, Vec3::new(0.55, 1.25, 0.42)));
    for i in 0..9 {
        let a = TAU * i as f32 / 9. + k.rng.f32();
        let far = k.rng.range([1.5, 2.6]);
        let p = foot + X * a.cos() * far * 1.15 + Z * a.sin() * far * 0.7;
        let Some(p) = room.floor(p.with_y(0.)) else { continue };
        let s = k.rng.range([0.1, 0.26]);
        block(&mut glass, p + Y * s * 0.3, axes(a.to_degrees() * 3.), Vec3::new(s, s * 0.4, s * 0.55), rgb(38, 44, 52), SPLIT, &mut k.rng)?;
    }
    for (x, z, h) in [(-1.5, -1.25, 0.42), (-1.05, -1.5, 0.3), (1.35, -1.3, 0.38), (1.75, -0.8, 0.26), (0.7, -1.55, 0.22)] {
        jar(&mut m.enamel, foot + X * x + Z * z, h, h < 0.3, rgb(168, 112, 74))?;
    }
    m.lamps.push((base + Y * 1.2 - Z * 1.6, rgb(130, 255, 160), 6., 9.));
    m.lamps.push((foot + X * 2.6 + Y * 2. - Z * 1.5, warm(), 5., 8.));
    k.lay(m, vec![room.place()])?;
    finish::midnight_glass()?.apply_triplanar(&mut glass)?;
    glass.set_surface_material(SurfaceMaterial { metallic: 0.1, roughness: 0.12, ..Default::default() });
    k.show(glass, vec![room.place()]);
    Ok(())
}

fn facet(m: &mut Mesh, q: [Vec3; 4]) -> EngineResult<()> {
    let ids = q.map(|p| m.add_point(p));
    let [a, b, c, d] = ids;
    let ids = [a?, b?, c?, d?];
    for id in ids {
        m.set_point_color(id, rgb(38, 44, 52))?;
    }
    if q[0] == q[3] {
        m.add_triangle(ids[0], ids[1], ids[2])
    } else {
        m.add_quad(ids[0], ids[1], ids[2], ids[3])
    }
    .map(|_| ())
}
