//! The Blind Mint: a furnace of fire brick built round a vent that breathes,
//! the great screw press beside it, and the benches, moulds and heaps of false
//! coin of people who work by the colour of hot metal and by nothing else.
use super::forms::{dimmed, lathe};
use super::hewn::{block, stone_of, SPLIT};
use super::room::Room;
use super::works::{decking, drift, drift_top, roof_over, rope, Works, DRIFT_RINGS, DRIFT_ROUND};
use super::*;
use engine::glam::FloatExt;
use solvane_areas::noise::Rng;

/// The vent in the hall, from the hall's middle (`mint_furnace` in
/// data/wonders.json burns there), and the way the furnace's mouth looks.
const VENT: Vec3 = Vec3::new(3., 0., -4.4);
const MOUTH_DEG: f32 = -52.;
/// The furnace: its inside, how thick its wall is and how wide its mouth, deg.
const HEARTH_M: f32 = 1.95;
const WALL_M: f32 = 0.62;
const GAP_DEG: f32 = 104.;
/// The press, from the hall's middle, and how far it is turned.
const PRESS: Vec3 = Vec3::new(5.1, 0., 4.9);
const PRESS_DEG: f32 = 24.;

fn oak() -> Color {
    rgb(122, 98, 76)
}
fn brass() -> Color {
    rgb(255, 226, 168)
}
fn soot() -> Color {
    rgb(118, 106, 98)
}
/// Metal that will burn whoever picks it up.
fn cherry() -> Color {
    rgb(214, 58, 14)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    furnace(&mut k)?;
    press(&mut k)?;
    hall(&mut k)?;
    cooling(&mut k)?;
    beds(&mut k)?;
    store(&mut k)?;
    counting(&mut k)?;
    good_coin(&mut k)?;
    engraver(&mut k)?;
    Ok(k.art)
}

/// Hand a casting over with what of it is brass (`lens`) in the picture of old brass.
fn lay(k: &mut Works, mut m: Casting, places: Vec<Place>) -> EngineResult<()> {
    let mut brass = std::mem::take(&mut m.lens);
    if brass.face_count() > 0 {
        stone_of("aged_brass", 0.7, &mut brass)?;
        brass.set_surface_material(SurfaceMaterial { metallic: 0.4, roughness: 0.38, ..Default::default() });
        k.show(brass, places.clone());
    }
    k.lay(m, places)
}

/// The two level ways of a thing turned by `deg`: along it and out of its front.
fn turn(deg: f32) -> [Vec3; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [Vec3::new(c, 0., -s), Vec3::new(s, 0., c)]
}

/// One coin lying at `p`, `tip` out of true.
fn coin(m: &mut Mesh, p: Vec3, r: f32, rng: &mut Rng) -> EngineResult<()> {
    let up = Vec3::new(rng.range([-0.3, 0.3]), 1., rng.range([-0.3, 0.3])).normalize();
    let tint = dimmed(brass(), rng.range([0.7, 1.05]));
    lathe(m, p, [up, up.any_orthonormal_vector()], &[(0., r, 0.), (0.012, r, 0.), (0.012, 0.004, 0.)], 9, |_| tint)
}

/// Coins that rolled out over `half` metres of floor round `at`.
fn strewn(m: &mut Casting, room: &Room, at: Vec3, half: [f32; 2], n: usize, rng: &mut Rng) -> EngineResult<()> {
    for _ in 0..n {
        let p = at + Vec3::new(rng.range([-half[0], half[0]]), 0.6, rng.range([-half[1], half[1]]));
        if let Some(p) = room.floor(p) {
            coin(&mut m.lens, p + Y * 0.012, rng.range([0.035, 0.05]), rng)?;
        }
    }
    Ok(())
}

/// A heap of coins at `at`, `r` across the middle: its body in `gold`, the
/// coins one can tell apart in `m`.
fn heap(m: &mut Casting, gold: &mut Mesh, at: Vec3, r: f32, h: f32, rng: &mut Rng) -> EngineResult<()> {
    let seed = rng.next_u64();
    drift(gold, at, [r, r * 0.86], h, seed, [rgb(255, 236, 190), rgb(226, 196, 140)])?;
    for _ in 0..(r * r * 150.) as usize {
        let ring = 1 + (rng.f32().sqrt() * (DRIFT_RINGS - 1) as f32) as usize;
        let i = (rng.f32() * DRIFT_ROUND as f32) as usize;
        let [a, b] = [i, i + 1].map(|i| drift_top(at, [r, r * 0.86], h, seed, [ring, i]));
        coin(&mut m.lens, a.lerp(b, rng.f32()) + Y * 0.004, 0.045, rng)?;
    }
    Ok(())
}

/// Hand the heaps of a room over in the picture of a floor of coin.
fn heaped(k: &mut Works, mut gold: Mesh, place: Place) -> EngineResult<()> {
    stone_of("gold_litter", 1.5, &mut gold)?;
    gold.set_surface_material(SurfaceMaterial { metallic: 0.25, roughness: 0.42, ..Default::default() });
    k.show(gold, vec![place]);
    Ok(())
}

/// A pile of blanks, one on the other and none quite true.
fn stack(m: &mut Mesh, foot: Vec3, n: usize, r: f32, rng: &mut Rng) -> EngineResult<()> {
    for i in 0..n {
        let p = foot + Vec3::new(rng.range([-0.006, 0.006]), 0.02 * i as f32, rng.range([-0.006, 0.006]));
        turned(m, p, [(0., r, 0.), (0.018, r, 0.), (0.018, 0.004, 0.)], 12, dimmed(brass(), rng.range([0.62, 0.95])))?;
    }
    Ok(())
}

/// A bench of planks on trestles: its middle, how long and wide, how it is turned.
fn bench(m: &mut Casting, at: Vec3, [long, wide]: [f32; 2], deg: f32, rng: &mut Rng) -> EngineResult<f32> {
    let [u, v] = turn(deg);
    let top = 0.94;
    for a in BOTH {
        let foot = at + u * a * (long * 0.5 - 0.3);
        for b in BOTH {
            beam(&mut m.enamel, foot + v * b * wide * 0.48 - Y * 0.1, foot + v * b * wide * 0.3 + Y * (top - 0.05), 0.11, dimmed(oak(), 0.85))?;
        }
        beam(&mut m.enamel, foot - v * wide * 0.4 + Y * 0.3, foot + v * wide * 0.4 + Y * 0.34, 0.09, dimmed(oak(), 0.7))?;
    }
    for b in BOTH {
        let rail = v * b * wide * 0.29 + Y * (top - 0.075);
        beam(&mut m.enamel, at + rail - u * long * 0.49, at + rail + u * long * 0.49, 0.09, dimmed(oak(), 0.75))?;
    }
    decking(&mut m.enamel, at - u * long * 0.5 + Y * top, at + u * long * 0.5 + Y * top, wide, 0., oak(), rng)?;
    m.turned.push((Place::new(at.x, at.y + top * 0.5, at.z).with_yaw_deg(deg), Vec3::new(long * 0.5, top * 0.5, wide * 0.5)));
    Ok(top + 0.026)
}

/// An iron tray with rows of blanks in it. The `hot` ones still glow.
fn tray(m: &mut Casting, at: Vec3, deg: f32, hot: f32, rng: &mut Rng) -> EngineResult<()> {
    let [u, v] = turn(deg);
    let half = [0.52, 0.32];
    add_turned_box(&mut m.bronze, at + Y * 0.012, [u, Y, v], Vec3::new(half[0], 0.012, half[1]), soot())?;
    for s in BOTH {
        let (a, b) = (v * s * half[1] + Y * 0.035, u * s * half[0] + Y * 0.038);
        beam(&mut m.bronze, at + a - u * half[0], at + a + u * half[0], 0.045, soot())?;
        beam(&mut m.bronze, at + b - v * half[1], at + b + v * half[1], 0.042, soot())?;
        beam(&mut m.bronze, at + b + u * s * 0.03, at + b + u * s * 0.3, 0.04, dimmed(soot(), 0.8))?;
    }
    for i in 0..6 {
        for j in 0..4 {
            let p = at + u * (-0.4 + 0.16 * i as f32) + v * (-0.21 + 0.14 * j as f32) + Y * 0.026;
            let glows = rng.f32() < hot;
            let (to, tint) = if glows { (&mut m.light, dimmed(cherry(), rng.range([0.3, 0.75]))) } else { (&mut m.lens, dimmed(brass(), 0.8)) };
            turned(to, p, [(0., 0.055, 0.), (0.02, 0.055, 0.), (0.02, 0.004, 0.)], 10, tint)?;
        }
    }
    Ok(())
}

/// A strip of brass wound up like a ribbon, standing on its edge.
fn coil(m: &mut Casting, at: Vec3, deg: f32, r: f32) -> EngineResult<()> {
    let [u, v] = turn(deg);
    // On two chocks, so that it does not roll.
    for s in BOTH {
        let foot = at + u * s * r * 0.5;
        beam(&mut m.enamel, foot - Y * 0.25, foot + Y * (r * 0.134 + 0.02), 0.13, oak())?;
    }
    // Each turn lies on the one outside it.
    for k in [1., 0.78, 0.57, 0.4] {
        let turn = r * k;
        let c = at + Y * (turn + 0.034 * (1. - k) * 4.);
        lathe(&mut m.lens, c - v * 0.09, [v, u], &[(0., turn, 0.), (0.18, turn, 0.), (0.18, turn - 0.03, 0.), (0., turn - 0.03, 0.), (0., turn, 0.)], 22, |s| dimmed(brass(), 0.66 + 0.08 * (s % 3) as f32))?;
    }
    m.stops.push((at + Y * r, Vec3::new(r * 0.8, r, r * 0.8)));
    Ok(())
}

/// The horseshoe of fire brick round the vent, open to the west door: courses
/// that were laid in the dark, iron bands, a hood of sheet over the back.
fn furnace(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut brick = Mesh::new();
    let mut m = Casting::default();
    let from = MOUTH_DEG + GAP_DEG * 0.5;
    let sweep = 360. - GAP_DEG;
    let (courses, round) = (9, 22);
    for c in 0..courses {
        let y = -0.12 + 0.19 * c as f32;
        // The wall steps down towards the mouth.
        for i in 0..round {
            let t = (i as f32 + 0.5 + 0.5 * (c % 2) as f32) / round as f32;
            let end = t.min(1. - t);
            if t > 1. || c as f32 > 3.4 + end * 26. {
                continue;
            }
            let a = (from + sweep * t).to_radians();
            let out = Vec3::new(a.sin(), 0., a.cos());
            let along = out.cross(Y);
            let long = (HEARTH_M + WALL_M) * sweep.to_radians() / round as f32 * 0.5;
            let r = HEARTH_M + WALL_M * 0.5 + k.rng.range([-0.035, 0.035]);
            let tint = dimmed(rgb(255, 232, 214), k.rng.range([0.7, 1.]) * if c > 5 { 0.8 } else { 1. });
            add_turned_box(&mut brick, VENT + out * r + Y * (y + 0.095 + 0.004 * (i % 2) as f32), [along, Y, along.cross(Y)], Vec3::new(long - 0.012, 0.088, WALL_M * 0.5), tint)?;
        }
    }
    stone_of("thornwall_brick", 1.7, &mut brick)?;
    k.show(brick, vec![room.place()]);
    let around = |t: f32, r: f32| {
        let a = (from + sweep * t).to_radians();
        VENT + Vec3::new(a.sin(), 0., a.cos()) * r
    };
    let n = 12;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| i as f32 / n as f32);
        for (y, w) in [(0.42, 0.075), (1.02, 0.07)] {
            let r = HEARTH_M + WALL_M + 0.05;
            beam(&mut m.bronze, around(a, r) + Y * y, around(b, r) + Y * y, w, soot())?;
        }
        let c = around((a + b) * 0.5, HEARTH_M + WALL_M * 0.5);
        let deg = from + sweep * (a + b) * 0.5;
        m.turned.push((Place::new(c.x, 0.75, c.z).with_yaw_deg(deg), Vec3::new(0.62, 0.8, WALL_M * 0.5)));
    }
    // The hood: plates that lean in over the back and gather to a flue of sheet.
    let crown = around(0.5, 1.) + Y * 4.4;
    for i in 0..7 {
        let [a, b] = [i, i + 1].map(|i| 0.22 + 0.56 * i as f32 / 7.);
        let foot = |t: f32| around(t, HEARTH_M + 0.5) + Y * 2.35;
        let up = |t: f32| crown + (around(t, 1.) - VENT) * 0.42;
        let tint = dimmed(rgb(104, 84, 72), 0.75 + 0.1 * (i % 3) as f32);
        let [low, high] = [(foot(a) + foot(b)) * 0.5, (up(a) + up(b)) * 0.5];
        let side = (foot(b) - foot(a)).normalize();
        let rise = (high - low).normalize();
        let half = [foot(a).distance(foot(b)), up(a).distance(up(b))];
        // Two sheets, the upper narrower and lapped over the lower.
        for (from, to, wide, off) in [(-0.04, 0.56, half[0].lerp(half[1], 0.12), 0.), (0.5, 1.06, half[0].lerp(half[1], 0.62), 0.03)] {
            let [p, q] = [from, to].map(|t| low.lerp(high, t));
            let out = side.cross(rise);
            add_turned_box(&mut m.bronze, (p + q) * 0.5 + out * (off + 0.007 * (i % 2) as f32), [side, rise, out], Vec3::new(wide * 0.53, p.distance(q) * 0.5, 0.014), dimmed(tint, 1. - 4. * off))?;
        }
        if i % 2 == 0 {
            beam(&mut m.bronze, around(a, HEARTH_M + 0.42) + Y * 1.4, foot(a) + Y * 0.05, 0.08, soot())?;
        }
        beam(&mut m.bronze, foot(a), foot(b), 0.09, soot())?;
    }
    let top = roof_over(&room, crown.x, crown.z) - crown.y + 0.5;
    turned(&mut m.bronze, crown - Y * 0.08, [(0., 0.5, 0.), (0.4, 0.46, 0.), (0.42, 0.5, 0.), (0.52, 0.5, 0.), (0.54, 0.44, 0.), (top, 0.44, 0.)], 16, dimmed(rgb(104, 84, 72), 0.7))?;
    moulds(&mut m, &mut k.rng)?;
    lay(k, m, vec![room.place()])
}

/// Moulds of clay in a row before the mouth, and two ladles with long arms.
fn moulds(m: &mut Casting, rng: &mut Rng) -> EngineResult<()> {
    let [u, v] = turn(MOUTH_DEG);
    let row = VENT + v * 3.7 - u * 2.9;
    for i in 0..4 {
        let p = row - v * 0.62 * i as f32 + u * rng.range([-0.05, 0.05]);
        block(&mut m.stone, p + Y * 0.12, [u, Y, v], Vec3::new(0.3, 0.15, 0.24), dimmed(rgb(196, 150, 118), rng.range([0.7, 1.])), SPLIT, rng)?;
        if i < 2 {
            m.light.add_box(p + Y * 0.272, Vec3::new(0.24, 0.02, 0.05), dimmed(cherry(), 0.7 - 0.3 * i as f32))?;
        }
    }
    m.lamps.push((row + Y * 0.7, rgb(255, 104, 40), 0.7, 3.6));
    for (a, b) in [(row + u * 0.5 - v * 2.2, row + u * 0.35 - v * 0.2), (row - u * 0.6 - v * 1.9, row - u * 0.7 - v * 0.1)] {
        let run = (b - a).normalize();
        beam(&mut m.bronze, a + Y * 0.12, b + Y * 0.05, 0.045, soot())?;
        turned(&mut m.bronze, a - run * 0.14 + Y * 0.02, [(0., 0.1, 0.), (0.16, 0.15, 0.), (0.16, 0.12, 0.), (0.04, 0.08, 0.)], 14, dimmed(soot(), 0.8))?;
    }
    Ok(())
}

/// The screw press: an iron arch on a bed of oak, a screw as thick as a leg,
/// and the long arm with a ball at each end that two of them swing.
fn press(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    for (x, z) in [(-0.75, 0.), (0.75, 0.)] {
        block(&mut m.stone, Vec3::new(x, 0.2, z), [X, Y, Z], Vec3::new(0.62, 0.36, 0.72), rgb(190, 180, 170), SPLIT, &mut k.rng)?;
    }
    for z in [-0.34, 0.34] {
        beam(&mut m.enamel, Vec3::new(-1.45, 0.76, z), Vec3::new(1.45, 0.76, z), 0.44, dimmed(oak(), 0.8 + 0.2 * z))?;
    }
    m.bronze.add_box(Vec3::new(0., 1.08, 0.), Vec3::new(1.9, 0.22, 0.72), soot())?;
    // The die on its bolster, the punch over it, and the blank between them.
    turned(&mut m.bronze, Y * 1.19, [(0., 0.26, 0.), (0.2, 0.24, 0.), (0.21, 0.13, 0.), (0.34, 0.12, 0.)], 18, rgb(120, 106, 96))?;
    turned(&mut m.light, Y * 1.531, [(0., 0.07, 0.), (0.022, 0.07, 0.), (0.022, 0.004, 0.)], 14, dimmed(cherry(), 0.7))?;
    for x in BOTH {
        beam(&mut m.bronze, Vec3::new(x * 0.74, 1.15, 0.), Vec3::new(x * 0.7, 2.75, 0.), 0.32, dimmed(soot(), 0.95))?;
        beam(&mut m.bronze, Vec3::new(x * 0.72, 2.68, 0.), Vec3::new(x * 0.26, 3.12, 0.), 0.36, dimmed(soot(), 0.9))?;
        boss(&mut m.bronze, Vec3::new(x * 0.7, 2.74, 0.), 0.24, dimmed(soot(), 0.8))?;
        // Bolts through the bed.
        for z in [-0.26, 0.26] {
            turned(&mut m.bronze, Vec3::new(x * 0.84, 1.18, z), [(0., 0.07, 0.), (0.07, 0.07, 0.), (0.08, 0.04, 0.), (0.14, 0.035, 0.)], 6, rgb(150, 126, 106))?;
        }
    }
    turned(&mut m.bronze, Y * 2.86, [(0., 0.34, 0.), (0.5, 0.31, 0.), (0.56, 0.2, 0.)], 18, soot())?;
    // The screw, its thread as rings.
    let mut thread = vec![(0., 0.1, 0.), (0.12, 0.13, 0.)];
    for i in 0..26 {
        let y = 0.14 + 0.09 * i as f32;
        thread.extend([(y, 0.115, 0.), (y + 0.03, 0.155, 0.), (y + 0.055, 0.155, 0.)]);
    }
    thread.extend([(2.52, 0.115, 0.), (2.56, 0.2, 0.), (2.8, 0.2, 0.), (2.86, 0.08, 0.)]);
    lathe(&mut m.bronze, Y * 1.57, [Y, X], &thread, 16, |_| rgb(168, 150, 132))?;
    m.bronze.add_box(Y * 1.75, Vec3::new(1.1, 0.16, 0.34), dimmed(soot(), 0.85))?;
    let [u, v] = turn(38.);
    let hub = Y * 4.26;
    for s in BOTH {
        let end = hub + u * s * 1.75 - Y * 0.06;
        beam(&mut m.bronze, hub, end, 0.13, rgb(112, 96, 84))?;
        turned(&mut m.bronze, end - Y * 0.27, [(0., 0.05, 0.), (0.06, 0.18, 0.), (0.18, 0.27, 0.), (0.32, 0.27, 0.), (0.45, 0.17, 0.), (0.5, 0.05, 0.)], 18, soot())?;
        // The ropes they pull it round by, worn black.
        rope(&mut m.enamel, end - Y * 0.24, end + v * s * 0.5 - Y * 2.5, 0.16, 0.03)?;
    }
    m.stops.push((Y * 1.6, Vec3::new(1.4, 1.6, 0.66)));
    let mut at = room.place();
    at.position = at.to_matrix().transform_point3(PRESS);
    let (mut floor, mut gold) = (Casting::default(), Mesh::new());
    for (p, r, h) in [(PRESS + Vec3::new(-0.7, 0., -2.), 1.15, 0.42), (PRESS + Vec3::new(2.4, 0., -0.5), 0.9, 0.5), (PRESS + Vec3::new(1.6, 0., 2.), 0.7, 0.3)] {
        heap(&mut floor, &mut gold, p, r, h, &mut k.rng)?;
    }
    heaped(k, gold, room.place())?;
    strewn(&mut floor, &room, PRESS - Z * 1.2, [3.4, 3.], 260, &mut k.rng)?;
    lay(k, floor, vec![room.place()])?;
    lay(k, m, vec![at.with_yaw_deg(room.place().yaw_degrees + PRESS_DEG)])
}

/// What stands along the hall: benches in the aisles, trays, brass in coils.
fn hall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    for (at, long, deg, hot) in [(Vec3::new(-6.1, 0., -7.6), 2.8, 90., 0.25), (Vec3::new(11.6, 0., 2.8), 3.4, 90., 0.), (Vec3::new(-11.4, 0., -4.), 3., 90., 0.)] {
        let rng = &mut k.rng;
        let top = bench(&mut m, at, [long, 0.95], deg, rng)?;
        let [u, v] = turn(deg);
        tray(&mut m, at + u * (long * 0.5 - 0.75) + Y * top, deg + 6., hot, rng)?;
        for i in 0..5 {
            let p = at - u * (long * 0.5 - 0.3 - 0.21 * i as f32) + v * rng.range([-0.25, 0.25]) + Y * top;
            stack(&mut m.lens, p, 4 + (rng.f32() * 9.) as usize, 0.06, rng)?;
        }
        // Punches in a row, and the hammer for them.
        for i in 0..4 {
            let p = at + u * (-0.1 + 0.11 * i as f32) - v * 0.32 + Y * top;
            turned(&mut m.bronze, p, [(0., 0.032, 0.), (0.13, 0.028, 0.), (0.17, 0.04, 0.), (0.18, 0.02, 0.)], 8, rgb(140, 124, 112))?;
        }
        beam(&mut m.enamel, at + v * 0.3 + Y * (top + 0.05), at + u * 0.42 + v * 0.24 + Y * (top + 0.05), 0.035, oak())?;
        beam(&mut m.bronze, at + v * 0.2 + Y * (top + 0.055), at + v * 0.4 + Y * (top + 0.055), 0.09, soot())?;
    }
    for (x, z, deg, r) in [(11.8, -4.6, 70., 0.55), (11.2, -5.7, 82., 0.42), (-11.8, 0.4, 100., 0.5)] {
        coil(&mut m, Vec3::new(x, 0., z), deg, r)?;
    }
    // Set down wherever there was room for them, in the light of the mouth.
    for (x, z, deg, hot) in [(-1.7, 0.7, 20., 0.35), (0.7, -0.3, 74., 0.6), (-3.7, -2.6, 130., 0.), (2.4, 1.7, 8., 0.)] {
        if let Some(p) = room.floor(Vec3::new(x, 0.6, z)) {
            tray(&mut m, p + Y * 0.01, deg, hot, &mut k.rng)?;
        }
    }
    strewn(&mut m, &room, Vec3::new(-2., 0., 1.), [6., 7.], 300, &mut k.rng)?;
    lay(k, m, vec![room.place()])
}

/// By the way in: a tray that cools on two stones, the only light they allow.
fn cooling(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_0")?;
    let mut m = Casting::default();
    // The room is turned about: its mouth lies at +x.
    let at = Vec3::new(-3.4, 0., 1.9);
    for s in BOTH {
        block(&mut m.stone, at + Vec3::new(0., 0.24, s * 0.42), [X, Y, Z], Vec3::new(0.34, 0.36, 0.2), rgb(170, 160, 152), SPLIT, &mut k.rng)?;
    }
    for (i, y) in [0.6, 0.7].into_iter().enumerate() {
        tray(&mut m, at + Y * y, 90. + 9. * i as f32, 0.85, &mut k.rng)?;
    }
    m.lamps.push((at + Y * 1.35, rgb(255, 92, 34), 2.6, 8.));
    m.stops.push((at + Y * 0.4, Vec3::new(0.4, 0.4, 0.62)));
    strewn(&mut m, &room, at, [2.6, 2.6], 26, &mut k.rng)?;
    lay(k, m, vec![room.place()])
}

/// The store: shelves of blanks along the walls, and brass that is still ribbon.
fn store(k: &mut Works) -> EngineResult<()> {
    let room = k.room("blank_store")?;
    let feet = k.feet(&room, 15, 0.5, 2.9);
    let mut m = Casting::default();
    for x in BOTH {
        for z in BOTH {
            beam(&mut m.enamel, Vec3::new(x * 1.05, -0.1, z * 0.22), Vec3::new(x * 1.05, 2.15, z * 0.22), 0.1, oak())?;
        }
    }
    for y in [0.3, 0.95, 1.6] {
        for z in BOTH {
            beam(&mut m.enamel, Vec3::new(-1.12, y - 0.075, z * 0.17), Vec3::new(1.12, y - 0.075, z * 0.17), 0.08, dimmed(oak(), 0.75))?;
        }
        decking(&mut m.enamel, Vec3::new(-1.15, y, 0.), Vec3::new(1.15, y, 0.), 0.54, 0., oak(), &mut k.rng)?;
        for i in 0..11 {
            if k.rng.chance(0.8) {
                let p = Vec3::new(-0.95 + 0.19 * i as f32, y + 0.026, k.rng.range([-0.12, 0.12]));
                stack(&mut m.lens, p, 5 + (k.rng.f32() * 12.) as usize, 0.07, &mut k.rng)?;
            }
        }
    }
    m.stops.push((Y * 1.05, Vec3::new(1.15, 1.05, 0.3)));
    let shelves: Vec<_> = feet.iter().step_by(3).take(3).map(|f| f.place(&room)).collect();
    if shelves.is_empty() {
        return Err(bad("the blank store has no wall for a shelf"));
    }
    lay(k, m, shelves)?;
    let mut m = Casting::default();
    coil(&mut m, Vec3::new(0.3, 0., 0.), 74., 0.52)?;
    coil(&mut m, Vec3::new(-0.62, 0., 0.2), 96., 0.36)?;
    // A tray somebody has just set down there.
    tray(&mut m, Vec3::new(0.1, 0.02, 1.), 20., 0.7, &mut k.rng)?;
    m.lamps.push((Vec3::new(0.1, 0.75, 1.1), rgb(255, 92, 34), 1.5, 7.));
    let rest: Vec<_> = feet.iter().skip(1).step_by(3).take(1).map(|f| f.place(&room)).collect();
    lay(k, m, rest)
}

/// Where Obol counts by ear: a long table with a slab of slate to drop coins
/// on, heaps that rang false behind it, and a pan of coin on the coals.
fn counting(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    let at = Vec3::new(2.4, 0., 13.);
    let rng = &mut k.rng;
    let top = bench(&mut m, at, [3.4, 1.05], 0., rng)?;
    block(&mut m.stone, at + Vec3::new(-0.8, top + 0.03, -0.05), [X, Y, Z], Vec3::new(0.34, 0.04, 0.28), rgb(120, 124, 132), SPLIT, rng)?;
    for i in 0..9 {
        let p = at + Vec3::new(0.05 + 0.17 * i as f32, top, rng.range([-0.3, 0.3]));
        stack(&mut m.lens, p, 3 + (rng.f32() * 11.) as usize, 0.05, rng)?;
    }
    let mut gold = Mesh::new();
    for (p, r, h) in [(Vec3::new(5.2, 0., 10.8), 1.7, 1.05), (Vec3::new(-4.9, 0., 15.4), 1.5, 0.9), (Vec3::new(4., 0., 17.), 1.2, 0.7), (Vec3::new(-5.4, 0., 9.), 1., 0.5), (Vec3::new(5.4, 0., 0.6), 1.3, 0.75), (Vec3::new(-5.2, 0., -7.4), 1.1, 0.6)] {
        heap(&mut m, &mut gold, p, r, h, rng)?;
        m.stops.push((p + Y * h * 0.3, Vec3::new(r * 0.6, h * 0.35, r * 0.5)));
    }
    // The pan: three legs, a bowl of coals, coin on a grid over them.
    let pan = Vec3::new(-2.7, 0., 12.4);
    for i in 0..3 {
        let a = TAU * i as f32 / 3.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        beam(&mut m.bronze, pan + d * 0.52 - Y * 0.06, pan + d * 0.34 + Y * 0.62, 0.07, soot())?;
    }
    turned(&mut m.bronze, pan + Y * 0.52, [(0., 0.2, 0.), (0.12, 0.44, 0.), (0.24, 0.5, 0.), (0.24, 0.45, 0.), (0.13, 0.38, 0.)], 20, soot())?;
    m.beds.push((pan + Y * 0.68, 0.34));
    for i in 0..26 {
        let a = 2.4 * i as f32;
        let r = 0.075 * (i as f32).sqrt();
        turned(&mut m.light, pan + Vec3::new(a.sin() * r, 0.76 + 0.004 * (i % 3) as f32, a.cos() * r), [(0., 0.045, 0.), (0.014, 0.045, 0.), (0.014, 0.004, 0.)], 9, dimmed(cherry(), rng.range([0.45, 0.8])))?;
    }
    m.lamps.push((pan + Y * 1.35, rgb(255, 126, 54), 6.5, 11.));
    m.stops.push((pan + Y * 0.4, Vec3::new(0.42, 0.4, 0.42)));
    strewn(&mut m, &room, Vec3::new(0., 0., 11.), [5., 6.5], 420, rng)?;
    strewn(&mut m, &room, Vec3::new(0., 0., -4.), [5., 9.], 160, rng)?;
    knots(&mut m, Vec3::new(4.6, 0., 14.2), 62., rng)?;
    heaped(k, gold, room.place())?;
    lay(k, m, vec![room.place()])
}

/// Obol's books: cords on a rail, a knot for every sack. He reads them with
/// his thumb.
fn knots(m: &mut Casting, at: Vec3, deg: f32, rng: &mut Rng) -> EngineResult<()> {
    let [u, v] = turn(deg);
    for s in BOTH {
        let foot = at + u * s * 1.05;
        beam(&mut m.enamel, foot - Y * 0.15, foot + Y * 2.25, 0.12, oak())?;
        beam(&mut m.enamel, foot + v * 0.42 - Y * 0.1, foot + Y * 0.9, 0.08, dimmed(oak(), 0.8))?;
        beam(&mut m.enamel, foot - v * 0.42 - Y * 0.1, foot + Y * 0.9, 0.08, dimmed(oak(), 0.8))?;
    }
    beam(&mut m.enamel, at - u * 1.25 + Y * 2.16, at + u * 1.25 + Y * 2.16, 0.1, dimmed(oak(), 0.9))?;
    for i in 0..9 {
        let top = at + u * (-0.84 + 0.21 * i as f32) + Y * 2.14;
        let long = rng.range([0.7, 1.7]);
        let end = top - Y * long + v * rng.range([-0.04, 0.04]);
        rope(&mut m.enamel, top, end, 0., 0.014)?;
        let mut y = 0.18;
        while y < long {
            boss(&mut m.enamel, top.lerp(end, y / long), 0.032, rgb(168, 138, 96))?;
            y += rng.range([0.07, 0.2]);
        }
    }
    m.turned.push((Place::new(at.x, 1.1, at.z).with_yaw_deg(deg), Vec3::new(1.15, 1.1, 0.12)));
    Ok(())
}

/// Where the night shift sleeps: slag from the furnace, still warm, in a ring
/// of stones between the beds.
fn beds(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_1")?;
    let mut m = Casting::default();
    let at = Vec3::new(-2.6, 0.12, 2.8);
    for i in 0..14 {
        let a = 2.4 * i as f32;
        let p = at + Vec3::new(a.sin(), 0., a.cos()) * 0.11 * (i as f32).sqrt();
        let glows = i % 3 != 1;
        let size = k.rng.range([0.05, 0.09]);
        let tint = if glows { dimmed(cherry(), k.rng.range([0.2, 0.55])) } else { dimmed(soot(), 0.4) };
        block(if glows { &mut m.light } else { &mut m.bronze }, p, [X, Y, Z], Vec3::new(size, size * 0.8, size), tint, SPLIT, &mut k.rng)?;
    }
    m.lamps.push((at + Y * 0.8, rgb(255, 96, 40), 2.4, 8.5));
    lay(k, m, vec![room.place()])
}

/// The nook of purses that rang true. There are not many.
fn good_coin(k: &mut Works) -> EngineResult<()> {
    let room = k.room("good_coin")?;
    let mut m = Casting::default();
    let at = Vec3::new(-1.9, 0., 0.6);
    let top = bench(&mut m, at, [1.5, 0.6], 90., &mut k.rng)?;
    for i in 0..3 {
        stack(&mut m.lens, at + Vec3::new(0., top, -0.4 + 0.3 * i as f32), 6 - i, 0.05, &mut k.rng)?;
    }
    m.lamps.push((at + Vec3::new(1.2, 1.9, 0.), rgb(255, 176, 96), 0.9, 5.));
    // One stub of a candle: whoever sees to this shelf can see.
    turned(&mut m.enamel, at + Vec3::new(0.12, top, 0.55), [(0., 0.05, 0.), (0.1, 0.045, 0.), (0.11, 0.01, 0.)], 10, rgb(226, 214, 180))?;
    turned(&mut m.light, at + Vec3::new(0.12, top + 0.11, 0.55), [(0., 0.008, 0.), (0.03, 0.018, 0.), (0.08, 0.003, 0.)], 8, warm())?;
    lay(k, m, vec![room.place()])
}

/// The engraver's cell: a bench, the dies, and the sun they cut on the wall
/// for practice, big enough to count its rays. There are eleven.
fn engraver(k: &mut Works) -> EngineResult<()> {
    let room = k.room("engravers_cell")?;
    let foot = *k.feet(&room, 13, 0.55, 2.3).first().ok_or_else(|| bad("the engraver's cell has no wall free of its way"))?;
    let mut m = Casting::default();
    let top = bench(&mut m, Vec3::ZERO, [1.9, 0.75], 0., &mut k.rng)?;
    for i in 0..4 {
        turned(&mut m.bronze, Vec3::new(-0.7 + 0.24 * i as f32, top, 0.1), [(0., 0.08, 0.), (0.12, 0.07, 0.), (0.13, 0.05, 0.), (0.12, 0.045, 0.)], 14, rgb(150, 136, 124))?;
    }
    // A plate as wide as a shield, stood up on the bench against the rock.
    let c = Vec3::new(0.36, top + 0.44, -0.16);
    let out = Vec3::new(0., 0.22, 1.).normalize();
    let up = X.cross(out) * -1.;
    lathe(&mut m.lens, c - out * 0.03, [out, X], &[(0., 0.42, 0.), (0.03, 0.42, 0.), (0.03, 0.39, 0.), (0.02, 0.38, 0.), (0.02, 0.004, 0.)], 32, |_| dimmed(brass(), 0.8))?;
    lathe(&mut m.lens, c - out * 0.012, [out, X], &[(0., 0.12, 0.), (0.03, 0.11, 0.), (0.035, 0.004, 0.)], 24, |_| rgb(255, 206, 120))?;
    for i in 0..11 {
        let a = TAU * i as f32 / 11.;
        let d = X * a.sin() + up * a.cos();
        beam(&mut m.lens, c + d * 0.155, c + d * (0.32 - 0.05 * (i % 2) as f32), 0.026, rgb(255, 206, 120))?;
    }
    turned(&mut m.enamel, Vec3::new(-0.8, top, -0.2), [(0., 0.05, 0.), (0.07, 0.045, 0.), (0.08, 0.01, 0.)], 10, rgb(226, 214, 180))?;
    turned(&mut m.light, Vec3::new(-0.8, top + 0.08, -0.2), [(0., 0.008, 0.), (0.03, 0.018, 0.), (0.08, 0.003, 0.)], 8, warm())?;
    m.lamps.push((Vec3::new(-0.5, top + 0.75, 0.5), rgb(255, 184, 108), 1.6, 5.5));
    lay(k, m, vec![foot.place(&room)])
}
