//! Boiler Sink: the great boiler that is warm again, the engine it drove, the
//! coal, the pipes that carry its heat to every room, and the counter where
//! its steam is sold by the spoonful.
use super::forms::{dimmed, lathe};
use super::hewn::{block, stone_of, SPLIT};
use super::works::{arch, decking, drift, drift_top, jar, roof_over, rope, Works, DRIFT_RINGS, DRIFT_ROUND};
use super::*;
use solvane_areas::noise::Rng;

/// The shell lies along z: half its length to the domes, how thick it is, and
/// how high its middle lies over the floor.
const SHELL_HALF_M: f32 = 5.2;
const SHELL_M: f32 = 2.05;
const SHELL_Y: f32 = 3.05;
/// Its middle, from the hall's.
const SHELL_Z: f32 = -0.4;
/// Plates between two rings of rivets.
const PLATES: usize = 6;
/// Where the stack stands on it.
const STACK_Z: f32 = -3.2;
const STACK_M: f32 = 0.72;
/// The wall mains: how thick, and how high they run over the ways out.
const MAIN_M: f32 = 0.27;
const MAIN_Y: f32 = 6.5;
/// The old engine in its room, from the room's middle.
const ENGINE_Z: f32 = 12.6;
const FLY_M: f32 = 2.35;

fn rust() -> Color {
    rgb(156, 100, 72)
}
fn soot() -> Color {
    rgb(78, 68, 64)
}
fn brass() -> Color {
    rgb(206, 158, 82)
}
fn timber() -> Color {
    rgb(112, 90, 70)
}
fn slag() -> [Color; 2] {
    [rgb(226, 222, 214), rgb(186, 184, 180)]
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    mouth(&mut k)?;
    boiler(&mut k)?;
    brickwork(&mut k)?;
    mains(&mut k)?;
    engine(&mut k)?;
    for (room, n) in [("room_0", 2), ("room_1", 1), ("room_3", 2), ("room_4", 3)] {
        risers(&mut k, room, n)?;
    }
    warm_grate(&mut k)?;
    coal(&mut k)?;
    counter(&mut k)?;
    bunks(&mut k)?;
    Ok(k.art)
}

/// A pipe from `a` to `b`, a flange every two metres and at both ends.
fn pipe(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let run = b - a;
    let long = run.length();
    let axis = run / long;
    let side = axis.any_orthonormal_vector();
    lathe(m, a, [axis, side], &[(0., r, 0.), (long, r, 0.)], 16, |s| dimmed(tint, 0.86 + 0.14 * ((s * 7) % 5) as f32 / 4.))?;
    let n = (long / 2.1).ceil().max(1.) as usize;
    for i in 0..=n {
        let at = (long * i as f32 / n as f32).clamp(0.07, long - 0.07);
        let wide = r * 1.34 + 0.012 * (i % 2) as f32;
        lathe(m, a + axis * (at - 0.055), [axis, side], &[(0., wide, 0.), (0.11, wide, 0.)], 16, |_| dimmed(tint, 0.72))?;
        let up = axis.cross(side);
        for j in 0..6 {
            let turn = TAU * j as f32 / 6.;
            let p = a + axis * at + (side * turn.cos() + up * turn.sin()) * r * 1.19;
            beam(m, p - axis * 0.1, p + axis * 0.1, 0.05, dimmed(tint, 0.5))?;
        }
    }
    Ok(())
}

/// Where a pipe turns: a round casting that takes both ends.
fn knee(m: &mut Mesh, p: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    boss(m, p, r * 1.3, dimmed(tint, 0.82))
}

/// A hand wheel on its spindle, `out` from `p`.
fn wheel(m: &mut Mesh, p: Vec3, out: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let u = out.any_orthonormal_vector();
    let v = out.cross(u);
    beam(m, p - out * 0.3, p + out * 0.05, 0.06, dimmed(tint, 0.6))?;
    hoop(m, p, u, v, r, 0.05, tint)?;
    for i in 0..3 {
        let a = PI * i as f32 / 3.;
        let d = (u * a.cos() + v * a.sin()) * r;
        beam(m, p - d + out * 0.003 * i as f32, p + d + out * 0.003 * i as f32, 0.036, dimmed(tint, 0.85))?;
    }
    boss(m, p, 0.055, dimmed(tint, 0.7))
}

/// A dial of brass with a pale face and one needle, looking along `out`.
fn dial(m: &mut Casting, p: Vec3, out: Vec3, r: f32, turn: f32) -> EngineResult<()> {
    let u = out.any_orthonormal_vector();
    lathe(&mut m.bronze, p - out * 0.09, [out, u], &[(0., r * 0.9, 0.), (0.07, r, 0.), (0.1, r, 0.), (0.1, r * 0.86, 0.), (0.08, r * 0.86, 0.)], 20, |_| brass())?;
    lathe(&mut m.enamel, p - out * 0.03, [out, u], &[(0., r * 0.84, 0.), (0.024, r * 0.84, 0.)], 20, |_| rgb(232, 224, 200))?;
    let v = out.cross(u);
    let d = u * turn.cos() + v * turn.sin();
    beam(&mut m.bronze, p + out * 0.012 - d * r * 0.16, p + out * 0.012 + d * r * 0.7, 0.024, rgb(40, 32, 30))
}

/// A head of iron and brick round the way in, and a pipe that leaks daylight.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths()).map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())).collect();
    let mut m = Casting::default();
    arch(&mut m.stone, Vec3::new(0., 2.9, 3.4), X, [4.3, 3.1], [0.7, 0.9], slag(), &mut k.rng)?;
    for side in BOTH {
        let foot = Vec3::new(side * 4.45, -0.3, 2.6);
        pipe(&mut m.bronze, foot, foot + Y * 5.6, 0.24, rust())?;
        knee(&mut m.bronze, foot + Y * 5.6, 0.24, rust())?;
        wheel(&mut m.bronze, foot + Vec3::new(-side * 0.1, 1.7, -0.5), -Z, 0.3, brass())?;
        m.stops.push((foot + Y * 1.8, Vec3::new(0.3, 1.8, 0.3)));
    }
    pipe(&mut m.bronze, Vec3::new(-4.45, 5.3, 2.6), Vec3::new(4.45, 5.3, 2.6), 0.24, rust())?;
    k.lay(m, places)
}

/// Rivets along two rings a plate's edge apart.
fn rivets(m: &mut Mesh, c: Vec3, r: f32, n: usize) -> EngineResult<()> {
    for i in 0..n {
        let a = TAU * (i as f32 + 0.5) / n as f32;
        let out = Vec3::new(a.cos(), a.sin(), 0.);
        beam(m, c + out * (r - 0.03), c + out * (r + 0.036), 0.075, dimmed(rust(), 0.62 + 0.1 * (i % 3) as f32))?;
    }
    Ok(())
}

/// The shell of riveted plates, its firebox, its dome and the stack.
fn boiler(k: &mut Works) -> EngineResult<()> {
    let room = k.room("boiler_hall")?;
    let mut m = Casting::default();
    let mid = Vec3::new(0., SHELL_Y, SHELL_Z);
    // Every other plate laps over its neighbours, and the back end is a dome.
    let mut profile = vec![(-SHELL_HALF_M - 0.85, 0.05, 0.), (-SHELL_HALF_M - 0.72, 0.8, 0.), (-SHELL_HALF_M - 0.42, 1.5, 0.), (-SHELL_HALF_M, SHELL_M - 0.06, 0.)];
    let plate = SHELL_HALF_M * 2. / PLATES as f32;
    for i in 0..PLATES {
        let from = -SHELL_HALF_M + plate * i as f32;
        let r = SHELL_M + 0.035 * (i % 2) as f32;
        profile.extend([(from + 0.002, r, 0.), (from + plate - 0.002, r, 0.)]);
    }
    let front = SHELL_HALF_M + 0.34;
    profile.extend([(SHELL_HALF_M + 0.02, SHELL_M + 0.13, 0.), (front, SHELL_M + 0.13, 0.), (front, SHELL_M - 0.12, 0.), (front - 0.12, SHELL_M - 0.16, 0.), (front - 0.12, 0.05, 0.)]);
    // Its skin is the plates' own picture: patches, rust and old red paint.
    let mut skin = Mesh::new();
    lathe(&mut skin, mid, [Z, X], &profile, 40, |s| dimmed(rgb(148, 178, 184), 0.72 + 0.07 * ((s * 5) % 4) as f32))?;
    for i in 0..=PLATES {
        let z = -SHELL_HALF_M + plate * i as f32;
        for off in [-0.13, 0.13] {
            if (-SHELL_HALF_M..SHELL_HALF_M).contains(&(z + off)) {
                let over = 0.035 * (((z + off + SHELL_HALF_M) / plate) as usize % 2) as f32;
                rivets(&mut m.bronze, mid + Z * (z + off), SHELL_M + over, 30)?;
            }
        }
    }
    m.stops.push((mid + Y * 0.1, Vec3::new(SHELL_M * 0.94, SHELL_M, SHELL_HALF_M + 0.5)));
    firebox(&mut m, mid + Z * (front - 0.12))?;
    // The dome that gathers the steam, with its two valves, and the ladder up to it.
    let dome = mid + Vec3::new(0., SHELL_M - 0.15, 1.7);
    turned(&mut m.bronze, dome, [(0., 0.86, 0.), (0.16, 0.86, 0.), (0.18, 0.62, 0.), (0.72, 0.6, 0.), (0.98, 0.42, 0.), (1.08, 0.12, 0.)], 24, dimmed(rust(), 0.88))?;
    for side in BOTH {
        let foot = dome + Vec3::new(side * 0.34, 0.85, 0.);
        turned(&mut m.bronze, foot, [(0., 0.1, 0.), (0.32, 0.1, 0.), (0.36, 0.17, 0.), (0.5, 0.17, 0.), (0.56, 0.06, 0.)], 14, brass())?;
        beam(&mut m.bronze, foot + Y * 0.6, foot + Vec3::new(side * 0.75, 0.68, 0.1), 0.05, dimmed(brass(), 0.7))?;
        boss(&mut m.bronze, foot + Vec3::new(side * 0.75, 0.6, 0.1), 0.12, soot())?;
    }
    for x in [-0.24, 0.24] {
        beam(&mut m.bronze, Vec3::new(SHELL_M + 0.42, -0.1, 1.7 + SHELL_Z + x), Vec3::new(0.9, SHELL_Y + SHELL_M + 0.35, 1.7 + SHELL_Z + x), 0.07, soot())?;
    }
    for i in 1..14 {
        let t = i as f32 / 14.;
        let p = Vec3::new(SHELL_M + 0.42, -0.1, 1.7 + SHELL_Z).lerp(Vec3::new(0.9, SHELL_Y + SHELL_M + 0.35, 1.7 + SHELL_Z), t);
        beam(&mut m.bronze, p - Z * 0.24, p + Z * 0.24, 0.045, dimmed(soot(), 0.9))?;
    }
    // The stack goes up through the rock, on a skirt of plates.
    let foot = Vec3::new(0., SHELL_Y + SHELL_M - 0.35, STACK_Z);
    let top = roof_over(&room, 0., STACK_Z) + 0.6 - foot.y;
    let r = STACK_M;
    let mut stack = vec![(0., r + 0.42, 0.), (0.5, r + 0.3, 0.), (0.95, r + 0.03, 0.)];
    let n = ((top - 0.95) / 1.25).ceil() as usize;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|j| 0.95 + (top - 0.95) * j as f32 / n as f32);
        let r = r + 0.03 * (i % 2) as f32;
        stack.extend([(a + 0.002, r, 0.), (b - 0.002, r, 0.)]);
    }
    lathe(&mut skin, foot, [Y, X], &stack, 24, |s| dimmed(rgb(118, 138, 144), 0.72 + 0.09 * ((s * 5) % 4) as f32))?;
    stone_of("boiler_plate", 2.6, &mut skin)?;
    k.show(skin, vec![room.place()]);
    for i in 0..n {
        let y = foot.y + 0.95 + (top - 0.95) * i as f32 / n as f32 + 0.1;
        hoop(&mut m.bronze, Vec3::new(0., y, STACK_Z), X, Z, r + 0.045, 0.06, dimmed(soot(), 0.7))?;
    }
    k.lay(m, vec![room.place()])
}

/// The firebox in the front plate at `p`: a frame, the fire, the door thrown
/// open, the gauges over it.
fn firebox(m: &mut Casting, p: Vec3) -> EngineResult<()> {
    let sill = p - Y * 0.95;
    let (w, h) = (0.72, 1.05);
    for x in BOTH {
        beam(&mut m.bronze, sill + Vec3::new(x * (w + 0.1), -0.1, 0.2), sill + Vec3::new(x * (w + 0.1), h + 0.1, 0.2), 0.3, soot())?;
    }
    for (y, k) in [(-0.12, 0.34), (h + 0.14, 0.31)] {
        beam(&mut m.bronze, sill + Vec3::new(-w - 0.28, y, 0.21), sill + Vec3::new(w + 0.28, y, 0.21), k, dimmed(soot(), 0.9))?;
    }
    // Coals on the grate, and what of them lit the plate behind.
    m.light.add_box(sill + Vec3::new(0., h * 0.5, 0.035), Vec3::new(w * 2. - 0.1, h - 0.04, 0.05), rgb(96, 36, 4))?;
    for (x, y, half) in [(-0.4, 0.1, 0.26), (0.02, 0.16, 0.34), (0.43, 0.09, 0.24)] {
        m.beds.push((sill + Vec3::new(x, y, 0.2), half));
    }
    m.lamps.push((sill + Vec3::new(0., 0.75, 1.5), rgb(255, 138, 62), 15., 13.));
    // The door on its hinge, and the latch that no longer closes.
    let hinge = sill + Vec3::new(-w - 0.3, h * 0.5, 0.36);
    let leaf = Vec3::new(-0.72, 0., 0.62).normalize();
    let c = hinge + leaf * (w + 0.12);
    add_turned_box(&mut m.bronze, c, [leaf, Y, leaf.cross(Y)], Vec3::new(w + 0.1, h * 0.5 + 0.12, 0.05), dimmed(rust(), 0.8))?;
    for y in [-0.36, 0.36] {
        beam(&mut m.bronze, hinge + Y * y - leaf * 0.12 + leaf.cross(Y) * 0.07, c + Y * y + leaf * w * 0.8 + leaf.cross(Y) * 0.07, 0.085, soot())?;
    }
    for (x, y, r, turn) in [(-0.5, 0.95, 0.24, 2.3), (0.5, 0.95, 0.24, 0.9), (0., 1.32, 0.3, 2.9)] {
        dial(m, p + Vec3::new(x, y, 0.13), Z, r, turn)?;
    }
    for x in BOTH {
        wheel(&mut m.bronze, p + Vec3::new(x * 1.35, 0.1, 0.36), Z, 0.27, brass())?;
    }
    Ok(())
}

/// The saddles of fire brick under the shell, and the low walls along it,
/// broken where somebody has helped themselves.
fn brickwork(k: &mut Works) -> EngineResult<()> {
    let room = k.room("boiler_hall")?;
    let mut brick = Mesh::new();
    let mut m = Casting::default();
    for z in [-4.1, -1.3, 1.5, 4.1] {
        let c = Vec3::new(0., 0.58, SHELL_Z + z);
        brick.add_box(c, Vec3::new(2.9, 1.56, 0.9), rgb(255, 238, 226))?;
        for x in BOTH {
            brick.add_box(c + Vec3::new(x * 1.62, 0.42, 0.), Vec3::new(0.6, 1.5, 0.78), rgb(240, 220, 208))?;
        }
    }
    for x in BOTH {
        let mut z = -SHELL_HALF_M - 0.2;
        let mut i = 0;
        while z < SHELL_HALF_M {
            let long = k.rng.range([0.7, 1.5]).min(SHELL_HALF_M + 0.2 - z).max(0.3);
            let high = if (x > 0. && (0.8..2.6).contains(&z)) || k.rng.f32() < 0.14 { 0.32 } else { k.rng.range([0.86, 1.18]) };
            let c = Vec3::new(x * (2.42 + 0.008 * (i % 2) as f32), high * 0.5 - 0.1, SHELL_Z + z + long * 0.5);
            brick.add_box(c, Vec3::new(0.46 + 0.02 * (i % 2) as f32, high + 0.2, long - 0.006), dimmed(rgb(255, 236, 224), k.rng.range([0.78, 1.])))?;
            z += long;
            i += 1;
        }
        m.stops.push((Vec3::new(x * 2.42, 0.5, SHELL_Z), Vec3::new(0.26, 0.55, SHELL_HALF_M + 0.2)));
    }
    stone_of("thornwall_brick", 1.7, &mut brick)?;
    k.show(brick, vec![room.place()]);
    // Bricks that came out of it.
    for _ in 0..26 {
        let x = if k.rng.chance(0.5) { 1. } else { -1. } * k.rng.range([2.9, 3.6]);
        let at = Vec3::new(x, 0., k.rng.range([-5.4, 4.6]));
        let at = room.floor(at).unwrap_or(at) + Y * 0.035;
        let turn = k.rng.range([0., TAU]);
        let u = Vec3::new(turn.cos(), 0., turn.sin());
        block(&mut m.stone, at, [u, Y, u.cross(Y)], Vec3::new(0.13, 0.05, 0.065), rgb(196, 116, 92), SPLIT, &mut k.rng)?;
    }
    k.lay(m, vec![room.place()])
}

/// The mains: from the dome to both long walls, and along them into the rock.
fn mains(k: &mut Works) -> EngineResult<()> {
    let room = k.room("boiler_hall")?;
    let mut m = Casting::default();
    let dome = Vec3::new(0., SHELL_Y + SHELL_M + 0.85, 1.7 + SHELL_Z);
    let high = Y * MAIN_Y;
    pipe(&mut m.bronze, dome, dome.with_y(MAIN_Y), MAIN_M, rust())?;
    knee(&mut m.bronze, dome.with_y(MAIN_Y), MAIN_M, rust())?;
    let ends = [-room.size.z * 0.86, room.size.z * 0.86];
    for side in BOTH {
        // As near the wall as its nearest point lets it: the ways open lower down.
        let reach = |z: f32| room.wall(high + Z * z, X * side, 30.).map(|p| p.x.abs());
        let near = (0..15).filter_map(|i| reach(ends[0] + (ends[1] - ends[0]) * i as f32 / 14.)).fold(f32::MAX, f32::min);
        if near == f32::MAX {
            return Err(bad("the mains need a wall on both sides of the boiler hall"));
        }
        let x = side * (near - MAIN_M - 0.12);
        let turn = Vec3::new(x, MAIN_Y, dome.z);
        pipe(&mut m.bronze, dome.with_y(MAIN_Y), turn, MAIN_M, dimmed(rust(), 0.92))?;
        knee(&mut m.bronze, turn, MAIN_M, rust())?;
        for (z, way) in [(ends[0], -Z), (ends[1], Z)] {
            let to = room.wall(turn.with_z(z * 0.8), way, 30.).map_or(z, |p| p.z) + way.z * 0.5;
            pipe(&mut m.bronze, turn, turn.with_z(to), MAIN_M, dimmed(rust(), 0.96))?;
        }
        for i in 0..5 {
            let z = ends[0] * 0.92 + (ends[1] - ends[0]) * 0.92 * i as f32 / 4.;
            let Some(wall) = room.wall(high + Z * z, X * side, 30.) else { continue };
            if wall.x.abs() - x.abs() < 1.6 {
                beam(&mut m.bronze, Vec3::new(x - side * 0.3, MAIN_Y - MAIN_M - 0.07, z), Vec3::new(wall.x + side * 0.4, MAIN_Y - MAIN_M - 0.07, z), 0.1, soot())?;
            }
        }
        wheel(&mut m.bronze, turn + Vec3::new(-side * 1.2, -0.62, 0.), -Y, 0.32, brass())?;
        m.bronze.append_translated(&stub(turn + Vec3::new(-side * 1.2, 0., 0.))?, Vec3::ZERO)?;
    }
    // Chains that once held a hoist.
    for (x, z) in [(3.4, 8.4), (-4.2, 9.6), (4.6, -7.2)] {
        let top = roof_over(&room, x, z) + 0.2;
        rope(&mut m.bronze, Vec3::new(x, top, z), Vec3::new(x + 0.05, 4.1, z), 0., 0.035)?;
        hoop(&mut m.bronze, Vec3::new(x + 0.05, 3.94, z), X, Y, 0.16, 0.05, soot())?;
    }
    k.lay(m, vec![room.place()])
}

/// The stem between a main and the hand wheel under it.
fn stub(p: Vec3) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    pipe(&mut m, p - Y * 0.48, p, 0.12, brass())?;
    Ok(m)
}

/// The engine that stopped years ago: its bed, its cylinder and the fly wheel.
fn engine(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    let mut brick = Mesh::new();
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, ENGINE_Z + z);
    brick.add_box(at(1.5, 0.3, -0.2), Vec3::new(1.7, 1., 6.2), rgb(244, 226, 214))?;
    brick.add_box(at(-1.55, 0.35, 1.9), Vec3::new(0.9, 1.1, 1.5), rgb(230, 212, 202))?;
    stone_of("thornwall_brick", 1.7, &mut brick)?;
    k.show(brick, vec![room.place()]);
    m.stops.push((at(1.5, 0.9, -0.2), Vec3::new(0.85, 0.9, 3.1)));
    m.stops.push((at(-1.55, 0.6, 1.9), Vec3::new(0.45, 0.6, 0.75)));
    // The cylinder, lagged with staves, and the rod that stopped half way out.
    let axis = 1.62;
    let back = at(1.5, axis, -3.1);
    let shell = [(0., 0.62, 0.), (0.16, 0.62, 0.), (0.17, 0.5, 0.), (1.75, 0.5, 0.), (1.76, 0.62, 0.), (1.92, 0.62, 0.), (1.95, 0.2, 0.), (2.15, 0.18, 0.)];
    lathe(&mut m.bronze, back, [Z, X], &shell, 24, |s| dimmed(rust(), 0.74 + 0.08 * (s % 3) as f32))?;
    for y in [0.86, 1.02] {
        m.bronze.add_box(at(1.5, y, -2.15), Vec3::new(0.9 - 0.3 * (y - 0.86) / 0.16, 0.2, 1.5), soot())?;
    }
    let cross = at(1.5, axis, 0.1);
    beam(&mut m.bronze, back + Z * 2., cross, 0.13, rgb(176, 168, 158))?;
    add_turned_box(&mut m.bronze, cross, [X, Y, Z], Vec3::new(0.3, 0.24, 0.26), soot())?;
    // Crank, shaft and wheel. The wheel's pit is the floor.
    let shaft = at(0., 1.9, 1.9);
    let pin = shaft + Vec3::new(1.5, 0.42, -0.36);
    beam(&mut m.bronze, cross, pin, 0.17, dimmed(rust(), 0.9))?;
    beam(&mut m.bronze, shaft + Vec3::new(1.34, 0., 0.), pin.with_x(1.34), 0.2, soot())?;
    beam(&mut m.bronze, pin - X * 0.24, pin + X * 0.14, 0.13, rgb(176, 168, 158))?;
    beam(&mut m.bronze, shaft - X * 2.1, shaft + X * 1.9, 0.24, dimmed(rust(), 0.8))?;
    for (x, w) in [(1.75, 0.34), (-1.6, 0.4)] {
        beam(&mut m.bronze, at(x, 0.7, 1.9), at(x, 2.06, 1.9), w, soot())?;
    }
    let hub = shaft - X * 0.6;
    for (r, w) in [(FLY_M, 0.3), (FLY_M - 0.2, 0.18)] {
        hoop(&mut m.bronze, hub.with_y(FLY_M - 0.05), Y, Z, r, w, dimmed(rust(), 0.9))?;
    }
    let c = hub.with_y(FLY_M - 0.05);
    for i in 0..4 {
        let a = PI * (i as f32 + 0.3) / 4.;
        let d = Vec3::new(0., a.cos(), a.sin()) * (FLY_M - 0.1);
        beam(&mut m.bronze, c - d + X * 0.01 * i as f32, c + d + X * 0.01 * i as f32, 0.17, dimmed(rust(), 0.76))?;
    }
    boss(&mut m.bronze, c, 0.42, soot())?;
    m.stops.push((c, Vec3::new(0.2, FLY_M, FLY_M)));
    dial(&mut m, at(1.5, 2.36, -2.1), Vec3::new(-0.8, 0.2, -0.56).normalize(), 0.22, 3.9)?;
    beam(&mut m.bronze, at(1.5, 2., -2.1), at(1.53, 2.3, -2.06), 0.07, brass())?;
    k.lay(m, vec![room.place()])
}

/// The grate on the landing where the first two rats lie: the main runs under it, and its glow is
/// the first warm thing one sees down here.
fn warm_grate(k: &mut Works) -> EngineResult<()> {
    let camp = Vec3::new(-2034.9, 16.81, 3819.64);
    let floor = k.w.drawn_floor(camp.x, camp.y + 1., camp.z).ok_or_else(|| EngineError::InvalidValue(format!("no floor under the warm grate at {camp}")))?;
    let (long, wide) = (0.95, 0.6);
    let mut m = Casting::default();
    m.light.add_box(Y * 0.02, Vec3::new(long * 2., 0.05, wide * 2.), rgb(196, 70, 14))?;
    for side in BOTH {
        beam(&mut m.bronze, Vec3::new(-long - 0.08, 0.05, side * wide), Vec3::new(long + 0.08, 0.05, side * wide), 0.13, dimmed(rust(), 0.55))?;
        beam(&mut m.bronze, Vec3::new(side * long, 0.053, -wide), Vec3::new(side * long, 0.053, wide), 0.12, dimmed(rust(), 0.5))?;
    }
    for i in 1..10 {
        let x = -long + long * 0.2 * i as f32;
        beam(&mut m.bronze, Vec3::new(x, 0.07, -wide - 0.02), Vec3::new(x, 0.07, wide + 0.02), 0.05, dimmed(rust(), 0.45 + 0.05 * (i % 3) as f32))?;
    }
    m.lamps.push((Y * 0.55, rgb(255, 132, 58), 7., 8.));
    k.lay(m, vec![Place::new(camp.x, floor, camp.z).with_yaw_deg(24.)])
}

/// Pipes that come out of a wall's foot and go back into it over head height,
/// each with its wheel and a dial.
fn risers(k: &mut Works, id: &str, n: usize) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = k.feet(&room, 11, 0.42, 3.);
    let step = (feet.len() / n.max(1)).max(1);
    let places: Vec<_> = feet.iter().step_by(step).take(n).map(|f| f.place(&room)).collect();
    let mut m = Casting::default();
    for (x, top, r) in [(-0.42, 3.1, 0.17), (0.3, 2.55, 0.11)] {
        let foot = Vec3::new(x, -0.3, 0.05);
        pipe(&mut m.bronze, foot, foot.with_y(top), r, rust())?;
        knee(&mut m.bronze, foot.with_y(top), r, rust())?;
        pipe(&mut m.bronze, foot.with_y(top), Vec3::new(x, top, -1.7), r, dimmed(rust(), 0.9))?;
    }
    pipe(&mut m.bronze, Vec3::new(-0.42, 1.2, 0.05), Vec3::new(0.3, 1.2, 0.05), 0.08, brass())?;
    wheel(&mut m.bronze, Vec3::new(-0.42, 1.62, 0.46), Z, 0.24, brass())?;
    dial(&mut m, Vec3::new(0.3, 1.75, 0.26), Z, 0.17, 1.4)?;
    m.stops.push((Vec3::new(-0.06, 1.3, 0.), Vec3::new(0.6, 1.3, 0.3)));
    k.lay(m, places)
}

/// A heap of coal with its lumps, `half` across and along.
fn heap(m: &mut Casting, at: Vec3, half: [f32; 2], h: f32, rng: &mut Rng) -> EngineResult<()> {
    let seed = rng.next_u64();
    drift(&mut m.stone, at, half, h, seed, [rgb(58, 56, 60), rgb(34, 33, 38)])?;
    let lumps = (half[0] * half[1] * 26.) as usize;
    for _ in 0..lumps {
        // On the heap as it is drawn, between two of its points, none in the air.
        let ring = 1 + (rng.f32().sqrt() * (DRIFT_RINGS - 1) as f32) as usize;
        let k = (rng.f32() * DRIFT_ROUND as f32) as usize;
        let [a, b] = [k, k + 1].map(|k| drift_top(at, half, h, seed, [ring, k]));
        let p = a.lerp(b, rng.f32()) + Y * 0.02;
        let turn = rng.range([0., TAU]);
        let u = Vec3::new(turn.cos(), rng.range([-0.4, 0.4]), turn.sin()).normalize();
        let v = u.cross(Z).normalize();
        let s = rng.range([0.05, 0.17]);
        block(&mut m.stone, p, [u, v, u.cross(v)], Vec3::new(s, s * 0.7, s * 0.85), dimmed(rgb(74, 72, 80), rng.range([0.6, 1.1])), SPLIT, rng)?;
    }
    m.stops.push((at + Y * h * 0.3, Vec3::new(half[0] * 0.6, h * 0.35, half[1] * 0.6)));
    Ok(())
}

/// A shovel that leans or lies from `a` (its blade) to `b`.
fn shovel(m: &mut Casting, a: Vec3, b: Vec3) -> EngineResult<()> {
    let run = (b - a).normalize();
    let side = run.cross(Y).normalize();
    beam(&mut m.enamel, a + run * 0.3, b, 0.05, timber())?;
    beam(&mut m.enamel, b - side * 0.09, b + side * 0.09, 0.05, timber())?;
    add_turned_box(&mut m.bronze, a + run * 0.18, [side, run, side.cross(run)], Vec3::new(0.15, 0.2, 0.014), soot())
}

/// Coal: a heap by the firebox, the store it came from, and the shovels.
fn coal(k: &mut Works) -> EngineResult<()> {
    let hall = k.room("boiler_hall")?;
    let mut m = Casting::default();
    heap(&mut m, Vec3::new(-6.6, 0., 10.3), [2.3, 1.9], 1.25, &mut k.rng)?;
    heap(&mut m, Vec3::new(2.6, 0., 7.6), [0.8, 0.6], 0.34, &mut k.rng)?;
    shovel(&mut m, Vec3::new(-4.5, 0.03, 8.4), Vec3::new(-3.4, 0.09, 9.4))?;
    shovel(&mut m, Vec3::new(-2.86, 0.02, 3.2), Vec3::new(-2.72, 1.22, 3.1))?;
    k.lay(m, vec![hall.place()])?;
    let store = k.room("room_1")?;
    let feet = k.feet(&store, 9, 1.5, 3.6);
    for (i, foot) in feet.iter().step_by(2).take(3).enumerate() {
        let mut m = Casting::default();
        let wide = [1.9, 1.4, 1.6][i];
        heap(&mut m, Vec3::ZERO, [wide, 1.1], [1.3, 0.8, 1.][i], &mut k.rng)?;
        // The boards that kept it in.
        for x in BOTH {
            beam(&mut m.enamel, Vec3::new(x * (wide + 0.1), -0.2, 1.1), Vec3::new(x * (wide + 0.1), 1.15, 1.1), 0.16, timber())?;
        }
        for (j, y) in [0.16, 0.5].into_iter().enumerate() {
            let lean = 0.1 * (i % 2) as f32;
            beam(&mut m.enamel, Vec3::new(-wide - 0.2, y, 1.2 + 0.01 * j as f32), Vec3::new(wide + 0.2, y + lean, 1.2 + 0.01 * j as f32), 0.13, dimmed(timber(), 0.8 + 0.15 * j as f32))?;
        }
        k.lay(m, vec![foot.place(&store)])?;
    }
    Ok(())
}

/// The counter: steam in corked jars, a copper a breath, and the shelves of
/// it behind. The pit boss stands in front, where the customers would.
fn counter(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_4")?;
    let mut m = Casting::default();
    let (x, z) = (-3.3, -1.5);
    for side in BOTH {
        for dx in BOTH {
            beam(&mut m.enamel, Vec3::new(x + dx * 0.36, -0.1, z + side * 1.5), Vec3::new(x + dx * 0.36, 0.98, z + side * 1.5), 0.13, timber())?;
        }
    }
    decking(&mut m.enamel, Vec3::new(x, 1., z - 1.75), Vec3::new(x, 1., z + 1.75), 1., 0., timber(), &mut k.rng)?;
    for y in [0.22, 0.52, 0.8] {
        beam(&mut m.enamel, Vec3::new(x + 0.42, y, z - 1.6), Vec3::new(x + 0.42, y, z + 1.6), 0.24, dimmed(timber(), 0.75 + 0.2 * y))?;
    }
    m.stops.push((Vec3::new(x, 0.55, z), Vec3::new(0.55, 0.55, 1.75)));
    let glass = |rng: &mut Rng| dimmed(rgb(186, 206, 204), rng.range([0.75, 1.05]));
    for i in 0..5 {
        let at = Vec3::new(x + k.rng.range([-0.25, 0.2]), 1.04, z - 1.4 + 0.46 * i as f32);
        let tint = glass(&mut k.rng);
        jar(&mut m.enamel, at, k.rng.range([0.24, 0.36]), false, tint)?;
    }
    // The scales, which weigh steam as nothing and charge for it all the same.
    let foot = Vec3::new(x, 1.05, z + 1.1);
    turned(&mut m.bronze, foot, [(0., 0.16, 0.), (0.04, 0.15, 0.), (0.07, 0.03, 0.), (0.56, 0.025, 0.), (0.6, 0.05, 0.)], 14, brass())?;
    beam(&mut m.bronze, foot + Vec3::new(0., 0.5, -0.32), foot + Vec3::new(0., 0.58, 0.32), 0.03, brass())?;
    for (dz, y) in [(-0.3, 0.2), (0.3, 0.28)] {
        turned(&mut m.bronze, foot + Vec3::new(0., y, dz), [(0., 0.02, 0.), (0.03, 0.12, 0.), (0.05, 0.13, 0.), (0.03, 0.1, 0.)], 12, brass())?;
        beam(&mut m.bronze, foot + Vec3::new(0., y + 0.03, dz), foot + Vec3::new(0., y + 0.31, dz), 0.012, brass())?;
    }
    k.lay(m, vec![room.place()])?;
    let shelves: Vec<_> = k.feet(&room, 15, 0.45, 3.2).iter().step_by(4).take(3).map(|f| f.place(&room)).collect();
    let mut m = Casting::default();
    for side in BOTH {
        for dz in BOTH {
            beam(&mut m.enamel, Vec3::new(side * 1.2, -0.1, dz * 0.24), Vec3::new(side * 1.2, 2.2, dz * 0.24), 0.1, timber())?;
        }
    }
    for y in [0.35, 1.05, 1.75] {
        decking(&mut m.enamel, Vec3::new(-1.3, y, 0.), Vec3::new(1.3, y, 0.), 0.56, 0.04, timber(), &mut k.rng)?;
        for i in 0..6 {
            if k.rng.chance(0.75) {
                let at = Vec3::new(-1. + 0.4 * i as f32, y + 0.05, k.rng.range([-0.08, 0.08]));
                let tint = glass(&mut k.rng);
                jar(&mut m.enamel, at, k.rng.range([0.24, 0.42]), k.rng.chance(0.12), tint)?;
            }
        }
    }
    m.stops.push((Y * 1.1, Vec3::new(1.3, 1.1, 0.32)));
    k.lay(m, shelves)
}

/// Where the last stokers slept: two bunks of planks, one over the other.
fn bunks(k: &mut Works) -> EngineResult<()> {
    let room = k.room("stokers_bunk")?;
    let mut m = Casting::default();
    for x in BOTH {
        for z in BOTH {
            beam(&mut m.enamel, Vec3::new(x * 1.05, -0.1, z * 0.46), Vec3::new(x * 1.05, 2., z * 0.46), 0.12, timber())?;
        }
    }
    for y in [0.42, 1.42] {
        decking(&mut m.enamel, Vec3::new(-1.1, y, 0.), Vec3::new(1.1, y, 0.), 0.96, 0.05, timber(), &mut k.rng)?;
        beam(&mut m.enamel, Vec3::new(-1.1, y + 0.14, 0.52), Vec3::new(1.1, y + 0.14, 0.52), 0.11, dimmed(timber(), 0.85))?;
        // Sacking stuffed with straw, long flat.
        drift(&mut m.cloth, Vec3::new(0.05, y + 0.07, 0.), [0.82, 0.36], 0.13, k.rng.next_u64(), [rgb(150, 132, 100), rgb(116, 100, 78)])?;
    }
    m.stops.push((Y, Vec3::new(1.1, 1., 0.5)));
    let places = k.feet(&room, 9, 0.62, 2.6).iter().step_by(3).take(2).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}
