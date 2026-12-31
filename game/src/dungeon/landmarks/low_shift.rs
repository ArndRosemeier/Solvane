//! The Low Shift: the rails that lead from the hall down to the low face,
//! the seam the dwarves were cutting there, their timber, and the lamps:
//! the chandler's, the stolen ones and those of the seventh hand.
use super::forms::dimmed;
use super::hewn::{axes, block, broken, stone_of, tumbled, Face, Lode, SPLIT};
use super::works::{decking, foot_along, roof_over, standing_wood, Works};
use super::*;

/// Between the rails, m.
const GAUGE_M: f32 = 1.1;
/// From one sleeper to the next, m.
const SLEEPER_M: f32 = 0.85;
/// The benches of the seam: how high each begins and ends, and how far it
/// stands out of the room's north wall.
const BENCHES: [(f32, f32, f32); 4] = [(-0.3, 2.5, 3.9), (2.3, 5., 2.6), (4.8, 7.5, 1.4), (7.2, 10.5, 0.4)];

fn pit_oak() -> Color {
    rgb(168, 128, 88)
}
fn brass() -> Color {
    rgb(214, 158, 84)
}
fn hemp() -> Color {
    rgb(176, 146, 100)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    rails(&mut k)?;
    seam(&mut k)?;
    timber(&mut k)?;
    staging(&mut k)?;
    chandlery(&mut k)?;
    lamp_room(&mut k)?;
    lamp_store(&mut k)?;
    seventh_hand(&mut k)?;
    Ok(k.art)
}

/// A miner's hand lamp, 40 cm tall. A lit one glows; what it lights is up to
/// the one who sets it down.
pub(super) fn lamp(m: &mut Casting, foot: Vec3, lit: bool) -> EngineResult<()> {
    turned(&mut m.lens, foot, [(0., 0.085, 0.), (0.07, 0.1, 0.), (0.1, 0.06, 0.), (0.12, 0.075, 0.)], 12, brass())?;
    let glass = [(0.12, 0.05, 0.), (0.18, 0.068, 0.), (0.24, 0.05, 0.)];
    if lit {
        turned(&mut m.light, foot, glass, 10, warm())?;
    } else {
        turned(&mut m.lens, foot, glass, 10, rgb(92, 96, 92))?;
    }
    turned(&mut m.lens, foot, [(0.24, 0.075, 0.), (0.28, 0.06, 0.), (0.32, 0.02, 0.)], 12, brass())?;
    hoop(&mut m.lens, foot + Y * 0.34, X, Y, 0.06, 0.016, iron())
}

/// A lit lamp on a hook, its top at `hook`.
pub(super) fn hung(m: &mut Casting, hook: Vec3, drop: f32, (power, reach): (f32, f32)) -> EngineResult<()> {
    let foot = hook - Y * (drop + 0.4);
    beam(&mut m.bronze, hook, foot + Y * 0.39, 0.025, iron())?;
    lamp(m, foot, true)?;
    m.lamps.push((foot + Y * 0.12, rgb(255, 196, 128), power, reach));
    Ok(())
}

/// Rope laid up in a coil on the floor or a board.
pub(super) fn coil(m: &mut Casting, foot: Vec3, r: f32, turns: usize) -> EngineResult<()> {
    for i in 0..turns {
        let out = r - 0.02 * (i % 2) as f32;
        hoop(&mut m.cloth, foot + Y * (0.035 + 0.055 * i as f32), X, Z, out, 0.055, dimmed(hemp(), 0.86 + 0.05 * (i % 3) as f32))?;
    }
    Ok(())
}

/// The way the ore goes, from the hall to the seam: whoever is lost follows
/// the rails. The corners are rounded, for carts turn slowly.
fn way() -> Vec<Vec3> {
    let corners = [
        (9644.5, 114.3, -1083.),
        (9644.5, 114.3, -1080.),
        (9644.5, 106., -1052.),
        (9644.5, 106., -1041.),
        (9656., 106., -1041.),
        (9679., 101., -1032.),
        (9690., 101., -1032.),
        (9700., 101., -1022.),
        (9714., 98., -1017.),
        (9730., 93., -1008.),
        (9731., 90., -997.),
        (9722., 88., -995.),
        (9708., 88., -996.),
        (9700., 88., -999.5),
    ]
    .map(Vec3::from);
    let mut out = vec![corners[0]];
    for w in corners.windows(3) {
        let [a, b, c] = [w[0], w[1], w[2]];
        let cut = |to: Vec3| b + (to - b).normalize() * (b.distance(to) * 0.45).min(4.5);
        let (from, to) = (cut(a), cut(c));
        for i in 0..=8 {
            let t = i as f32 / 8.;
            out.push(from.lerp(b, t).lerp(b.lerp(to, t), t));
        }
    }
    out.push(corners[corners.len() - 1]);
    out
}

/// Points `step` metres apart along a line.
fn paced(line: &[Vec3], step: f32) -> Vec<Vec3> {
    let mut out = vec![line[0]];
    let mut left = step;
    for ends in line.windows(2) {
        let long = ends[0].distance(ends[1]);
        while left <= long {
            out.push(ends[0].lerp(ends[1], left / long));
            left += step;
        }
        left -= long;
    }
    out
}

fn rails(k: &mut Works) -> EngineResult<()> {
    let at: Vec<Vec3> = paced(&way(), SLEEPER_M)
        .into_iter()
        .filter_map(|p| Some(p.with_y(k.w.drawn_floor(p.x, p.y + 0.4, p.z)?)))
        .collect();
    // In lengths of ten sleepers, so that what is far off is not drawn.
    let mut from = 0;
    while from + 1 < at.len() {
        let upto = (from + 10).min(at.len() - 1);
        let home = at[from];
        let mut m = Casting::default();
        for i in from..upto {
            let (a, b) = (at[i] - home, at[i + 1] - home);
            if a.distance(b) > SLEEPER_M * 1.8 {
                continue;
            }
            let run = (b - a).normalize();
            // The rail before the corner and the one after meet over the same sleeper.
            let across = |i: usize| {
                let (l, r) = (at[i.saturating_sub(1)], at[(i + 1).min(at.len() - 1)]);
                (r - l).normalize().cross(Y).normalize()
            };
            for side in BOTH {
                let [p, q] = [(a, i), (b, i + 1)].map(|(p, i)| p + across(i) * side * GAUGE_M * 0.5 + Y * 0.13);
                beam(&mut m.bronze, p, q, 0.075, dimmed(iron(), 1.3))?;
            }
            let wood = dimmed(pit_oak(), k.rng.range([0.5, 0.8]));
            let long = Vec3::new(GAUGE_M * k.rng.range([0.7, 0.84]), 0.07, 0.11);
            let side = run.cross(Y).normalize();
            let up = side.cross(run);
            block(&mut m.enamel, a + Y * 0.02, [side, up, side.cross(up)], long, wood, SPLIT, &mut k.rng)?;
        }
        k.lay(m, vec![Place::new(home.x, home.y, home.z)])?;
        from = upto;
    }
    Ok(())
}

/// How far a bench stands out of the wall at `x`: least at its ends.
fn proud(depth: f32, x: f32) -> f32 {
    depth * (1. - 0.55 * (x / 12.5).powi(4))
}

/// Red iron ore with gold in it, slanting through the basalt.
fn lode_at(p: Vec3) -> Lode {
    let bent = 0.8 * (p.x * 0.5 + p.y * 0.3).sin() + 0.4 * (p.x * 1.1).sin();
    let across = p.y * 0.85 + p.x * 0.42 + bent;
    match across {
        a if (2.2..3.6).contains(&a) || (6.4..7.3).contains(&a) => Lode::Gold,
        a if (-3.4..9.2).contains(&a) => Lode::Iron,
        _ => Lode::None,
    }
}

fn seam(k: &mut Works) -> EngineResult<()> {
    let room = k.room("low_face")?;
    let (mut rock, mut ore) = (Mesh::new(), Mesh::new());
    let mut m = Casting::default();
    let wall = -room.size.z;
    for (low, high, depth) in BENCHES {
        // Short faces side by side follow the curve of the bench.
        for i in 0..9 {
            let x = -12.6 + 2.8 * i as f32;
            let out = proud(depth, x + 1.4);
            let next = proud(depth, x + 4.2);
            let u = Vec3::new(2.8, 0., next - out).normalize();
            let f = Face { foot: Vec3::new(x, low + 0.3, wall + out), u, w: Y, long: 2.8, high: high - low - 0.5 };
            broken(&mut k.rng, [&mut rock, &mut ore, &mut m.lens], &f, 1.35, |p| room.air(p) > -1.4, lode_at)?;
            let mid = Vec3::new(x + 1.4, (low + high) * 0.5, wall + out * 0.5 - 0.3);
            if out > 0.5 && room.air(mid.with_z(wall + 0.6)) > 0. {
                m.stops.push((mid, Vec3::new(1.4, (high - low) * 0.5, out * 0.5 + 0.35)));
            }
        }
    }
    heaps(k, &room, &mut ore)?;
    let home = vec![room.place()];
    stone_of("basalt_face", 3.6, &mut rock)?;
    ore.set_surface_material(SurfaceMaterial { roughness: 0.62, metallic: 0.4, ..SurfaceMaterial::DEFAULT });
    stone_of("ore_seam", 2.6, &mut ore)?;
    k.show(rock, home.clone());
    k.show(ore, home.clone());
    k.lay(m, home)
}

/// What was broken out and not yet carried up.
fn heaps(k: &mut Works, room: &super::room::Room, ore: &mut Mesh) -> EngineResult<()> {
    for (x, z, r) in [(6.4, -6.1, 1.5), (-2.2, -6.3, 1.1), (-11.4, 7.2, 1.2), (9.8, 8.4, 1.0)] {
        for i in 0..(r * 42.) as usize {
            let (a, d) = (k.rng.range([0., TAU]), k.rng.f32().sqrt() * r);
            let size = k.rng.range([0.09, 0.3]) * (1.25 - 0.5 * d / r);
            let up = (r - d) * 0.55 * k.rng.f32();
            let p = Vec3::new(x + a.sin() * d, 0., z + a.cos() * d);
            let Some(p) = room.floor(p) else { continue };
            let half = Vec3::new(size, size * k.rng.range([0.6, 0.9]), size * k.rng.range([0.7, 1.]));
            let tint = if i % 5 == 0 { rgb(255, 214, 120) } else { dimmed(rgb(255, 176, 150), k.rng.range([0.6, 1.])) };
            block(ore, p + Y * (up + size * 0.3), tumbled(50., &mut k.rng), half, tint, SPLIT, &mut k.rng)?;
        }
    }
    Ok(())
}

/// A pit prop from the floor to `top`, its foot on a sole of wood.
fn prop(k: &mut Works, m: &mut Casting, posts: &mut Mesh, x: f32, z: f32, top: f32) -> EngineResult<()> {
    let tint = dimmed(pit_oak(), k.rng.range([0.72, 1.]));
    let mut post = Mesh::new();
    let lean = Vec3::new(k.rng.range([-0.06, 0.06]), 0., k.rng.range([-0.06, 0.06]));
    beam(&mut post, Vec3::new(x, -0.3, z), Vec3::new(x, top, z) + lean, 0.46, tint)?;
    m.solid(&post);
    posts.append_translated(&post, Vec3::ZERO)?;
    block(&mut m.enamel, Vec3::new(x, 0.06, z), axes(k.rng.range([-8., 8.])), Vec3::new(0.5, 0.12, 0.4), dimmed(tint, 0.7), SPLIT, &mut k.rng)?;
    for y in [0.7, top - 0.7] {
        for side in BOTH {
            beam(&mut m.bronze, Vec3::new(x - 0.27, y, z + side * 0.245), Vec3::new(x + 0.27, y, z + side * 0.245), 0.07, iron())?;
            beam(&mut m.bronze, Vec3::new(x + side * 0.245, y, z - 0.27), Vec3::new(x + side * 0.245, y, z + 0.27), 0.07, iron())?;
        }
    }
    Ok(())
}

/// Two bents across the low face: props, a cap over them, and struts from
/// the cap up to the roof.
fn timber(k: &mut Works) -> EngineResult<()> {
    let room = k.room("low_face")?;
    let (mut m, mut upright) = (Casting::default(), Mesh::new());
    for (z, posts, cap) in [(-5.1, [-10.2, -4.2, 4.2, 10.2].as_slice(), 6.4), (5.2, [-9.4, -3., 7.2].as_slice(), 6.1)] {
        for &x in posts {
            // (The way from the office to the incline runs through the gap of the second bent.)
            prop(k, &mut m, &mut upright, x, z, cap)?;
            for side in BOTH {
                let (from, to) = (Vec3::new(x, cap - 1.5, z), Vec3::new(x + side * 1.4, cap + 0.02, z));
                if to.x.abs() < 11.4 {
                    beam(&mut m.enamel, from, to, 0.24, dimmed(pit_oak(), 0.72))?;
                }
            }
            // Up from the cap to the rock it holds.
            let roof = roof_over(&room, x, z).min(room.size.y);
            if roof > cap + 1. {
                beam(&mut upright, Vec3::new(x, cap + 0.2, z), Vec3::new(x * 0.94, roof + 0.3, z), 0.36, dimmed(pit_oak(), 0.8))?;
            }
        }
        let ends = 12.6;
        for (a, b) in [(-ends, 0.35), (-0.35, ends)] {
            // Two trunks lashed where they overlap.
            let lift = if a < -1. { 0.2 } else { 0.22 };
            let push = if a < -1. { -0.24 } else { 0.24 };
            beam(&mut m.enamel, Vec3::new(a, cap + lift, z + push), Vec3::new(b, cap + lift, z + push), 0.44, dimmed(pit_oak(), 0.9))?;
        }
        for x in [-0.2, 0.2] {
            hoop(&mut m.cloth, Vec3::new(x, cap + 0.21, z), Y, Z, 0.58, 0.07, hemp())?;
        }
    }
    for (x, z, cap) in [(-6.9, -5.1, 6.4), (2.2, -5.1, 6.4), (7.4, -5.1, 6.4), (-6.2, 5.2, 6.1), (5.4, 5.2, 6.1)] {
        hung(&mut m, Vec3::new(x, cap - 0.02, z), k.rng.range([1.1, 1.9]), (3.2, 10.))?;
    }
    standing_wood(&mut upright)?;
    k.show(upright, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// Planks before the second bench, a ladder up to them, and the picks.
fn staging(k: &mut Works) -> EngineResult<()> {
    let room = k.room("low_face")?;
    let mut m = Casting::default();
    let (z0, z1, y) = (-8.6, -6.2, 2.75);
    for x in [-12., -6.2] {
        let mut leg = Mesh::new();
        beam(&mut leg, Vec3::new(x, -0.3, z1), Vec3::new(x, y + 1., z1), 0.24, dimmed(pit_oak(), 0.86))?;
        m.solid(&leg);
        m.enamel.append_translated(&leg, Vec3::ZERO)?;
        beam(&mut m.enamel, Vec3::new(x, y - 0.2, z0), Vec3::new(x, y - 0.2, z1 + 0.3), 0.2, dimmed(pit_oak(), 0.7))?;
    }
    beam(&mut m.enamel, Vec3::new(-12., y + 0.92, z1), Vec3::new(-6.2, y + 0.92, z1), 0.13, dimmed(pit_oak(), 0.9))?;
    decking(&mut m.enamel, Vec3::new(-12.4, y, -7.4), Vec3::new(-5.8, y, -7.4), 2.5, 0.06, pit_oak(), &mut k.rng)?;
    m.stops.push((Vec3::new(-9.1, y - 0.06, -7.4), Vec3::new(3.3, 0.12, 1.25)));
    // The ladder leans on the end of the planks.
    let (foot, head) = (Vec3::new(-3.9, 0., -6.9), Vec3::new(-5.75, y + 0.9, -6.9));
    for side in BOTH {
        let off = Z * side * 0.3;
        beam(&mut m.enamel, foot + off, head + off, 0.1, dimmed(pit_oak(), 0.95))?;
    }
    for i in 1..9 {
        let p = foot.lerp(head, i as f32 / 9.);
        beam(&mut m.enamel, p - Z * 0.36, p + Z * 0.36, 0.055, dimmed(pit_oak(), 0.8))?;
    }
    for (x, tip) in [(-10.7, 0.35), (-10.2, -0.2), (3.4, 0.3)] {
        // A pick against the rock.
        let up = if x < 0. { y + 0.05 } else { 0. };
        let (a, z) = (Vec3::new(x, up, -6.6), -7.2);
        let b = Vec3::new(x + tip, up + 1.05, z);
        beam(&mut m.enamel, a, b, 0.05, dimmed(pit_oak(), 1.1))?;
        beam(&mut m.bronze, b - X * 0.34 - Y * 0.08, b, 0.06, iron())?;
        beam(&mut m.bronze, b, b + X * 0.34 - Y * 0.08, 0.06, iron())?;
    }
    lamp(&mut m, Vec3::new(-8.3, y + 0.05, -7.9), true)?;
    m.lamps.push((Vec3::new(-8.3, y + 0.35, -7.6), rgb(255, 196, 128), 2.2, 7.));
    k.lay(m, vec![room.place()])
}

/// A board along x on brackets out of the wall behind it (at -z).
fn shelf(m: &mut Casting, mid: Vec3, long: f32, deep: f32) -> EngineResult<()> {
    let half = Vec3::new(long * 0.5, 0.035, deep * 0.5);
    add_turned_box(&mut m.enamel, mid - Y * 0.035, [X, Y, Z], half, dimmed(pit_oak(), 0.84))?;
    for side in BOTH {
        let x = mid + X * side * (long * 0.5 - 0.25);
        beam(&mut m.bronze, x - Y * 0.42 - Z * (deep * 0.5 + 0.1), x - Y * 0.08 + Z * deep * 0.3, 0.05, iron())?;
    }
    Ok(())
}

/// The chandler's stall: a counter of planks, shelves behind it, and light
/// enough to be seen from the haul road.
fn chandlery(k: &mut Works) -> EngineResult<()> {
    let room = k.room("chandlery")?;
    let mut m = Casting::default();
    let z = -1.05;
    let mut top = Mesh::new();
    for i in 0..3 {
        let c = Vec3::new(k.rng.range([-0.05, 0.05]), 1.02, z - 0.31 + 0.31 * i as f32);
        add_turned_box(&mut top, c, [X, Y, Z], Vec3::new(2.1, 0.045, 0.145), dimmed(pit_oak(), k.rng.range([0.85, 1.05])))?;
    }
    for x in [-1.6, 1.6] {
        for side in BOTH {
            beam(&mut top, Vec3::new(x, -0.05, z + side * 0.42), Vec3::new(x, 0.98, z + side * 0.2), 0.12, dimmed(pit_oak(), 0.7))?;
        }
        beam(&mut top, Vec3::new(x, 0.4, z - 0.32), Vec3::new(x, 0.4, z + 0.32), 0.09, dimmed(pit_oak(), 0.7))?;
    }
    m.solid(&top);
    m.enamel.append_translated(&top, Vec3::ZERO)?;
    for i in 0..9 {
        let p = Vec3::new(-1.85 + 0.27 * i as f32, 1.065, z + 0.16 * if i % 2 == 0 { 1. } else { -1. });
        lamp(&mut m, p, i % 3 == 0)?;
    }
    coil(&mut m, Vec3::new(1.2, 1.065, z), 0.24, 4)?;
    m.lamps.push((Vec3::new(-0.6, 1.7, z + 0.2), rgb(255, 196, 128), 3.4, 8.5));
    hung(&mut m, Vec3::new(1.9, roof_over(&room, 1.9, 1.4) + 0.1, 1.4), 1.3, (2.6, 8.))?;
    // The shelves, against the rock as it was really cut.
    if let Some(foot) = foot_along(&room, Y * 1.4, -Z, 0.32) {
        for (row, y) in [1.15, 1.95, 2.75].into_iter().enumerate() {
            shelf(&mut m, foot.at + Y * y, 6.4, 0.5)?;
            for i in 0..14 {
                let p = foot.at + Vec3::new(-2.95 + 0.45 * i as f32 + k.rng.range([-0.06, 0.06]), y, k.rng.range([-0.06, 0.08]));
                match (i + row * 5) % 7 {
                    0 | 3 | 5 => lamp(&mut m, p, (i + row) % 5 == 0)?,
                    1 => coil(&mut m, p, 0.17, 3)?,
                    2 | 6 => turned(&mut m.stone, p, [(0., 0.1, 0.), (0.16, 0.14, 0.), (0.28, 0.08, 0.), (0.34, 0.1, 0.)], 12, rgb(214, 150, 112))?,
                    _ => {}
                }
            }
        }
        m.stops.push((foot.at + Y * 1.5, Vec3::new(3.3, 1.5, 0.35)));
    }
    for (x, z, r, n) in [(-4.3, 1.9, 0.42, 7), (-4.9, 0.6, 0.36, 5), (4.4, -2.6, 0.42, 8)] {
        if let Some(p) = room.floor(Vec3::new(x, 0., z)) {
            coil(&mut m, p, r, n)?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// The board where every hand of the shift hung up a lamp: thirty pegs, and
/// what the thieves have left of them.
fn lamp_room(k: &mut Works) -> EngineResult<()> {
    let room = k.room("lamp_room")?;
    let bearing = 22f32.to_radians();
    let Some(foot) = foot_along(&room, Y * 1.6, Vec3::new(-bearing.sin(), 0., -bearing.cos()), 0.16) else {
        return Err(bad("the lamp board has no wall"));
    };
    let mut m = Casting::default();
    for (i, y) in [1.35, 2.05, 2.75].into_iter().enumerate() {
        add_turned_box(&mut m.enamel, Vec3::new(0., y, 0.), [X, Y, Z], Vec3::new(2.5, 0.12, 0.05), dimmed(pit_oak(), 0.8 + 0.06 * i as f32))?;
        for j in 0..10 {
            let peg = Vec3::new(-2.25 + 0.5 * j as f32, y, 0.05);
            beam(&mut m.bronze, peg, peg + Z * 0.16 + Y * 0.05, 0.035, iron())?;
            if [3, 11, 16, 28].contains(&(i * 10 + j)) {
                let lit = i * 10 + j == 16;
                lamp(&mut m, peg + Z * 0.14 - Y * 0.34, lit)?;
                if lit {
                    m.lamps.push((peg + Z * 0.5 - Y * 0.1, rgb(255, 196, 128), 1.6, 5.));
                }
            }
        }
    }
    for x in [-2.3, 2.3] {
        beam(&mut m.enamel, Vec3::new(x, 0., -0.06), Vec3::new(x, 3., -0.06), 0.16, dimmed(pit_oak(), 0.66))?;
    }
    k.lay(m, vec![foot.place(&room)])
}

/// What the lamp-keeper locked away in time.
fn lamp_store(k: &mut Works) -> EngineResult<()> {
    let room = k.room("lamp_store")?;
    for side in BOTH {
        let Some(foot) = foot_along(&room, Vec3::new(0., 1.4, -0.4), X * side, 0.34) else {
            continue;
        };
        let mut m = Casting::default();
        for (row, y) in [0.55, 1.25, 1.95, 2.65].into_iter().enumerate() {
            shelf(&mut m, Y * y, 5.2, 0.56)?;
            for i in 0..11 {
                if k.rng.f32() < 0.12 {
                    continue;
                }
                let lit = side > 0. && row == 1 && i == 6;
                let p = Vec3::new(-2.4 + 0.48 * i as f32, y, k.rng.range([-0.08, 0.1]));
                lamp(&mut m, p, lit)?;
                if lit {
                    m.lamps.push((p + Y * 0.3 + Z * 0.4, rgb(255, 196, 128), 2., 6.5));
                }
            }
        }
        m.stops.push((Y * 1.4, Vec3::new(2.65, 1.4, 0.36)));
        k.lay(m, vec![foot.place(&room)])?;
    }
    Ok(())
}

/// The nook of the one who is on nobody's roll, and the lamp that burns in
/// the way behind the office: it shows through the joint.
fn seventh_hand(k: &mut Works) -> EngineResult<()> {
    let room = k.room("seventh_hand")?;
    let mut m = Casting::default();
    let roof = roof_over(&room, 0.8, 0.6);
    hung(&mut m, Vec3::new(0.8, roof + 0.1, 0.6), 1.1, (2.8, 8.))?;
    if let Some(foot) = foot_along(&room, Y * 1.3, -X, 0.) {
        // Mended lamps along the wall, smallest first.
        for i in 0..7 {
            let z = foot.at.z - 1.5 + 0.5 * i as f32;
            let Some(foot) = foot_along(&room, Vec3::new(0., 0.8, z), -X, 0.3) else { continue };
            if let Some(p) = room.floor(foot.at) {
                lamp(&mut m, p, i == 6)?;
            }
        }
    }
    k.lay(m, vec![room.place()])?;
    let behind = Vec3::new(9701.2, 91., -957.6);
    let Some(y) = k.w.drawn_floor(behind.x, behind.y + 0.4, behind.z) else {
        return Err(bad("nothing to stand the seventh lamp on"));
    };
    let mut m = Casting::default();
    lamp(&mut m, Vec3::ZERO, true)?;
    m.lamps.push((Y * 0.5, rgb(255, 196, 128), 2.4, 9.));
    k.lay(m, vec![Place::new(behind.x, y, behind.z)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rails_run_evenly_from_the_hall_to_the_seam() {
        let at = paced(&way(), SLEEPER_M);
        assert!(at.len() > 150);
        for ends in at.windows(2) {
            let long = ends[0].distance(ends[1]);
            assert!(long > SLEEPER_M * 0.9 && long < SLEEPER_M * 1.01, "{ends:?}");
        }
    }
}
