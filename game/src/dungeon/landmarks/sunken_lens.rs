//! The Sunken Lens: a lighthouse of the Concord under the sand. Bronze lamps on
//! posts, most of them out, the keeper's oil and wicks, and over a well of fire
//! the great lens itself, with its mirrors round it.
use super::forms::{dimmed, hoop, lathe};
use super::hewn::{block, stone_of, SPLIT};
use super::room::Room;
use super::works::{decking, drift, foot_along, jar, roof_over, rope, Foot, Works};
use super::*;

fn ember() -> [Color; 2] {
    [rgb(255, 214, 176), rgb(226, 178, 138)]
}
fn brass() -> Color {
    rgb(206, 150, 74)
}
fn verdigris() -> Color {
    rgb(112, 146, 122)
}
fn wood() -> Color {
    rgb(150, 108, 72)
}
fn clay() -> Color {
    rgb(188, 104, 66)
}
fn soot() -> Color {
    rgb(38, 30, 27)
}
/// Old lamp glass: green where it is thick.
fn glass() -> Color {
    rgb(132, 206, 138)
}
fn flame() -> Color {
    rgb(255, 184, 96)
}
/// A lamp that burns, so that the drake can drink its light (`bodies/lamps_low.rs`).
const BURNS: f32 = 0.38;

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    mouth(&mut k)?;
    posts(&mut k)?;
    track(&mut k)?;
    gallery(&mut k)?;
    oil_store(&mut k)?;
    wicks(&mut k)?;
    great_lens(&mut k)?;
    mirrors(&mut k)?;
    claws(&mut k)?;
    weight(&mut k)?;
    bunk(&mut k)?;
    spares(&mut k)?;
    sand(&mut k)?;
    Ok(k.art)
}

fn world(room: &Room, p: Vec3) -> Vec3 {
    room.place().to_matrix().transform_point3(p)
}

/// A ship's lamp needs a lens in steps, or it would weigh as much as the lamp room: rings of
/// prisms round a bull's eye, `r` across the half, its face along `face`.
fn stepped(m: &mut Mesh, c: Vec3, face: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let side = if face.y.abs() > 0.9 { X } else { face.cross(Y).normalize() };
    let rings = 5;
    let mut out = vec![(-0.05 * r, r * 0.98, 0.), (0., r, 0.)];
    for i in 0..rings {
        let at = |t: f32| r * (1. - 0.68 * t / rings as f32);
        out.push((0.035 * r, at(i as f32), 0.));
        out.push((0.13 * r, at(i as f32 + 0.86), 0.));
        out.push((0.04 * r, at(i as f32 + 0.97), 0.));
    }
    for (h, w) in [(0.13, 0.27), (0.2, 0.17), (0.23, 0.06)] {
        out.push((h * r, w * r, 0.));
    }
    lathe(m, c, [face, side], &out, 28, |s| dimmed(tint, if s % 2 == 0 { 1. } else { 0.86 }))
}

/// Hand over glass: it shines by itself as far as something burns behind it.
fn show_glass(k: &mut Works, mut m: Mesh, shine: f32, places: Vec<Place>) {
    m.set_surface_material(SurfaceMaterial { metallic: 0.25, roughness: 0.12, emission: shine, ..Default::default() });
    k.show(m, places);
}

/// A lamp on a post: a stepped foot, a reeded shaft, a cage, and in it a globe or what is left of one.
fn post(m: &mut Casting, globe: &mut Mesh, foot: Vec3, high: f32, whole: bool) -> EngineResult<()> {
    let head = foot + Y * high;
    turned(
        &mut m.bronze,
        foot,
        [
            (-0.12, 0.42, 0.),
            (0.1, 0.42, 0.),
            (0.12, 0.34, 0.),
            (0.26, 0.31, 0.),
            (0.4, 0.15, 0.),
            (0.52, 0.12, 0.018),
            (high * 0.62, 0.095, 0.018),
            (high * 0.64, 0.15, 0.),
            (high * 0.68, 0.15, 0.),
            (high * 0.7, 0.09, 0.),
            (high * 0.96, 0.08, 0.),
            (high, 0.26, 0.),
            (high + 0.05, 0.28, 0.),
            (high + 0.07, 0.1, 0.),
        ],
        20,
        verdigris(),
    )?;
    let r = 0.36;
    let c = head + Y * (r + 0.03);
    for i in 0..6 {
        let out = Vec2::from_angle(TAU * i as f32 / 6.);
        let out = Vec3::new(out.x, 0., out.y);
        let bow = |t: f32| c + out * (r + 0.035) * (PI * t).sin() - Y * (r + 0.035) * (PI * t).cos();
        // Of a broken lamp two bars of the cage are bent out.
        let bent = if !whole && i < 2 { out * 0.16 } else { Vec3::ZERO };
        root(&mut m.bronze, [(bow(0.14), 0.02), (bow(0.4) + bent, 0.02), (bow(0.66) + bent * 1.7, 0.018), (if whole || i > 1 { bow(0.96) } else { bow(0.8) + bent * 2.4 }, 0.016)], 0., brass())?;
    }
    if whole {
        let ball: [(f32, f32, f32); 11] = std::array::from_fn(|i| {
            let a = PI * i as f32 / 10.;
            (-r * a.cos(), (r * a.sin()).max(0.03), 0.)
        });
        turned(globe, c, ball, 26, glass())?;
        turned(&mut m.bronze, c + Y * (r + 0.01), [(0., 0.12, 0.), (0.05, 0.1, 0.), (0.07, 0.03, 0.), (0.2, 0.012, 0.)], 14, brass())?;
    } else {
        for i in 0..5 {
            let out = Vec2::from_angle(1.3 * i as f32);
            let out = Vec3::new(out.x, 0., out.y);
            let from = c - Y * r * 0.86 + out * 0.17;
            shard(globe, from, from + out * 0.12 + Y * (0.14 + 0.05 * (i % 3) as f32), 0.05, glass())?;
        }
    }
    m.stops.push((foot + Y * high * 0.5, Vec3::new(0.3, high * 0.5, 0.3)));
    Ok(())
}

/// Up in the sand the two lamps that lit the keepers home. One still does.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = k.w.mouths().map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())).collect();
    for place in places {
        let (mut m, mut lit, mut dead) = (Casting::default(), Mesh::new(), Mesh::new());
        post(&mut m, &mut lit, Vec3::new(-3.1, 0., 0.6), 2.5, true)?;
        post(&mut m, &mut dead, Vec3::new(3.1, 0., 0.6), 2.5, false)?;
        k.light(Lamp::point(place.to_matrix().transform_point3(Vec3::new(-2.6, 3., 1.)), flame(), 4.5, 9.).flicker(BURNS));
        k.lay(m, vec![place])?;
        show_glass(k, lit, 1.4, vec![place]);
        show_glass(k, dead, 0., vec![place]);
    }
    Ok(())
}

/// The lamps of the rooms: where, how high, and whether one burns (1), is out (0) or broken (-1).
const POSTS: [(&str, &[([f32; 2], f32, i32)]); 4] = [
    ("room_0", &[([-5.4, 3.2], 2.4, 1), ([5.6, 2.6], 2.4, -1), ([5.2, -3.8], 2.4, 0)]),
    ("room_2", &[([-9.6, 4.6], 3.1, 1), ([9.8, 4.2], 3.1, -1), ([10., -4.8], 3.1, 1), ([5.2, 9.8], 3.1, 0), ([-3.2, -10.4], 3.1, -1), ([4.6, -10.6], 3.1, 1)]),
    ("room_4", &[([-8.4, 5.4], 2.8, 1), ([8.6, -4.4], 2.8, 0), ([8., 6.4], 2.8, 1)]),
    ("room_5", &[([-6.4, -4.6], 2.8, 0), ([6.6, -2.], 2.8, 1), ([5.6, 6.6], 2.8, -1)]),
];

fn posts(k: &mut Works) -> EngineResult<()> {
    for (id, lamps) in POSTS {
        let room = k.room(id)?;
        let (mut m, mut lit, mut dead) = (Casting::default(), Mesh::new(), Mesh::new());
        for &([x, z], high, state) in lamps {
            let foot = room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad(format!("{id}: no floor under the lamp at {x}, {z}")))?;
            post(&mut m, if state > 0 { &mut lit } else { &mut dead }, foot, high, state >= 0)?;
            if state > 0 {
                let inward = -Vec3::new(x, 0., z).normalize() * 0.6;
                k.light(Lamp::point(world(&room, foot + inward + Y * (high + 0.45)), flame(), 6.5, 10.5).flicker(BURNS));
            }
            // What fell out of a broken one.
            for i in 0..if state < 0 { 9 } else { 0 } {
                let a = k.rng.range([0., TAU]);
                let p = foot + Vec3::new(a.sin(), 0., a.cos()) * k.rng.range([0.55, 1.6]);
                let Some(p) = room.floor(p) else { continue };
                let lean = Vec3::new((a * 3.).sin(), 0.25, (a * 3.).cos()) * k.rng.range([0.1, 0.24]);
                shard(&mut dead, p - lean * 0.2, p + lean, 0.03 + 0.008 * (i % 3) as f32, glass())?;
            }
        }
        k.lay(m, vec![room.place()])?;
        show_glass(k, lit, 1.4, vec![room.place()]);
        show_glass(k, dead, 0., vec![room.place()]);
    }
    Ok(())
}

/// The toothed track on which the light once went round, high on the hall's wall. It is broken
/// where the ways were cut through.
fn track(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    let n = 88;
    let spot = |i: usize| {
        let a = TAU * i as f32 / n as f32;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let hit = room.wall(Y * 7.7, out, 17.2)?;
        Some((hit - out * 0.12, out))
    };
    for i in 0..n {
        let (Some((a, out)), Some((b, _))) = (spot(i), spot(i + 1)) else { continue };
        if a.distance(b) > 1.7 {
            continue;
        }
        beam(&mut m.bronze, a, b, 0.34, if i % 7 == 0 { brass() } else { verdigris() })?;
        beam(&mut m.bronze, a + out * 0.4 - Y * 0.5, a - out * 0.02 - Y * 0.1, 0.16, dimmed(verdigris(), 0.8))?;
        let tooth = a.lerp(b, 0.5) - out * 0.12;
        beam(&mut m.bronze, tooth, tooth - out * 0.24, 0.17, brass())?;
    }
    // A length of it that came down, on the sand by the wall.
    if let Some(foot) = foot_along(&room, Y * 1.2, Vec3::new(1., 0., 0.12).normalize(), 1.1) {
        let side = foot.out.cross(Y);
        let bit = |t: f32| foot.at + side * (3.2 * t) + foot.out * (0.8 - 0.9 * t * t) + Y * (0.16 + 0.55 * (t + 1.) * 0.5);
        for i in 0..8 {
            let t = |i: usize| -1. + i as f32 / 4.;
            beam(&mut m.bronze, bit(t(i)), bit(t(i + 1)), 0.34, verdigris())?;
            let c = bit(t(i) + 0.12);
            beam(&mut m.bronze, c, c + foot.out * 0.34 + Y * 0.02, 0.17, brass())?;
        }
        m.stops.push((foot.at + foot.out * 0.5 + Y * 0.3, Vec3::new(0.5, 0.35, 3.)));
    }
    k.lay(m, vec![room.place()])
}

/// A small lamp to carry: a foot, a font, a glass chimney.
fn hand_lamp(m: &mut Casting, globe: &mut Mesh, foot: Vec3, s: f32) -> EngineResult<()> {
    turned(&mut m.bronze, foot, [(-0.01, 0.1 * s, 0.), (0.02, 0.1 * s, 0.), (0.05, 0.04 * s, 0.), (0.09, 0.09 * s, 0.), (0.15, 0.1 * s, 0.), (0.19, 0.05 * s, 0.), (0.21, 0.055 * s, 0.)], 16, brass())?;
    hoop(&mut m.bronze, foot + X * 0.12 * s + Y * 0.12, X, Y, 0.045 * s, 0.018, brass())?;
    turned(globe, foot + Y * 0.21, [(0., 0.045 * s, 0.), (0.06, 0.07 * s, 0.), (0.14, 0.05 * s, 0.), (0.27, 0.032 * s, 0.)], 14, glass())
}

/// The spot on the wall over `foot`, so far out that nothing of the rock stands out before it
/// over `half` a length to either side.
fn clear_of_wall(room: &Room, foot: Foot, y: f32, half: f32) -> Option<Vec3> {
    let side = foot.out.cross(Y);
    let from = foot.at + foot.out * 1.6 + Y * y;
    let deep = (-3..=3).filter_map(|i| room.wall(from + side * (half * i as f32 / 3.), -foot.out, 4.).map(|hit| (from - hit).dot(foot.out)));
    let least = deep.reduce(f32::min)?;
    Some(from - foot.out * least)
}

/// A plank on two brackets against the wall over `foot`, `half` long: its middle comes back.
fn shelf(m: &mut Casting, room: &Room, foot: Foot, y: f32, half: f32) -> Option<EngineResult<Vec3>> {
    let side = foot.out.cross(Y);
    let mid = clear_of_wall(room, foot, y, half)? + foot.out * 0.2;
    let made = beam_flat(&mut m.enamel, mid - side * half, mid + side * half, foot.out).and_then(|()| {
        for s in BOTH {
            let at = mid + side * s * half * 0.72;
            beam(&mut m.bronze, at - foot.out * 0.3 - Y * 0.32, at + foot.out * 0.1 - Y * 0.05, 0.05, iron())?;
        }
        Ok(mid + Y * 0.035)
    });
    Some(made)
}

/// A board 7 cm thick and 34 wide from `a` to `b`, its width along `out`.
fn beam_flat(m: &mut Mesh, a: Vec3, b: Vec3, out: Vec3) -> EngineResult<()> {
    for (i, w) in [-0.13f32, 0., 0.13].into_iter().enumerate() {
        beam(m, a + out * w, b + out * w, 0.126, dimmed(wood(), [0.9, 1., 0.84][i]))?;
    }
    Ok(())
}

/// Shelves of lamps that the keepers filled every noon. Nobody has for a while.
fn gallery(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_1")?;
    let (mut m, mut dead) = (Casting::default(), Mesh::new());
    for x in [-7.6f32, 4.4] {
        let Some(foot) = foot_along(&room, Vec3::new(x, 1.2, 0.), -Z, 0.3) else { continue };
        let side = foot.out.cross(Y);
        for y in [1.15, 1.95] {
            let Some(mid) = shelf(&mut m, &room, foot, y, 1.25) else { continue };
            let mid = mid?;
            for i in 0..5 {
                if (i + (y * 3.) as usize) % 4 == 3 {
                    continue;
                }
                hand_lamp(&mut m, &mut dead, mid + side * (0.46 * (i as f32 - 2.)) + Y * 0.03, k.rng.range([0.85, 1.15]))?;
            }
        }
    }
    k.lay(m, vec![room.place()])?;
    show_glass(k, dead, 0., vec![room.place()]);
    Ok(())
}

/// Jars as high as a man's chest, let into stone benches round the walls, and the ladles.
fn oil_store(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let chest = Vec3::new(-1121.6, 0., 5270.6);
    let mut m = Casting::default();
    let feet = k.feet_in(&room, 26, 1., 3.3);
    let mut last: Option<Vec3> = None;
    for (i, foot) in feet.into_iter().enumerate() {
        let near = engine::flat::dist(world(&room, foot.at), chest) < 2.6;
        if near || last.is_some_and(|p| p.distance(foot.at) < 1.75) {
            continue;
        }
        last = Some(foot.at);
        let along = foot.out.cross(Y);
        block(&mut m.stone, foot.at + Y * 0.2, [along, Y, foot.out], Vec3::new(0.86, 0.3, 0.72), ember()[i % 2], SPLIT, &mut k.rng)?;
        let high = k.rng.range([1.25, 1.6]);
        let tint = dimmed(clay(), k.rng.range([0.72, 1.05]));
        jar(&mut m.stone, foot.at + Y * 0.42, high, i % 4 == 2, tint)?;
        // The oil that ran down it.
        hoop(&mut m.stone, foot.at + Y * (0.42 + high * 0.9), X, Z, high * 0.2, 0.05, soot())?;
        m.stops.push((foot.at + Y * 0.8, Vec3::new(0.75, 0.8, 0.7)));
    }
    for look in [Vec3::new(0.35, 0., -1.), Vec3::new(-0.6, 0., 1.)] {
        let Some(foot) = foot_along(&room, Y * 2.6, look.normalize(), 0.1) else { continue };
        let side = foot.out.cross(Y);
        let Some(hit) = room.wall(foot.at + foot.out + Y * 2.6, -foot.out, 3.) else { continue };
        let rail = hit + foot.out * 0.14;
        beam(&mut m.bronze, rail - side * 1.3, rail + side * 1.3, 0.05, iron())?;
        for s in BOTH {
            beam(&mut m.bronze, rail + side * s * 1.1, rail + side * s * 1.1 - foot.out * 0.5, 0.05, iron())?;
        }
        for i in 0..5 {
            let top = rail + side * (0.5 * (i as f32 - 2.)) + foot.out * 0.03;
            let long = 0.55 + 0.14 * (i % 3) as f32;
            beam(&mut m.bronze, top + Y * 0.02, top - Y * long, 0.028, brass())?;
            turned(&mut m.bronze, top - Y * (long + 0.15), [(0., 0.05, 0.), (0.04, 0.13, 0.), (0.15, 0.17, 0.), (0.16, 0.15, 0.), (0.06, 0.09, 0.), (0.05, 0.004, 0.)], 16, if i % 2 == 0 { brass() } else { verdigris() })?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// Coils of wick on pegs, and the bench where they were trimmed.
fn wicks(k: &mut Works) -> EngineResult<()> {
    let room = k.room("wick_room")?;
    let mut m = Casting::default();
    for foot in k.feet_in(&room, 14, 0.2, 3.2) {
        let side = foot.out.cross(Y);
        for (i, y) in [1.75f32, 2.55].into_iter().enumerate() {
            let Some(hit) = room.wall(foot.at + foot.out + Y * y, -foot.out, 3.) else { continue };
            beam(&mut m.enamel, hit - foot.out * 0.3, hit + foot.out * 0.26 + Y * 0.04, 0.06, wood())?;
            for j in 0..5 {
                let c = hit + foot.out * (0.06 + 0.036 * j as f32) - Y * 0.24;
                hoop(&mut m.enamel, c, side, Y, 0.24 - 0.012 * (j % 2) as f32, 0.034, dimmed(rgb(232, 214, 178), if i == 0 { 1. } else { 0.8 }))?;
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// Where the lens stands in the lamp room: over the well of fire (`wonders.json`, `the_pilots_eye`).
const LENS: Vec3 = Vec3::new(1.68, 0., 1.5);

/// The great lens: a cage of eight bronze posts with a stepped glass in every bay, as high as
/// two men, and its crown. Two of the glasses are gone, and one sees the fire inside.
fn great_lens(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_4")?;
    let foot = room.floor(LENS).ok_or_else(|| bad("the great lens stands on nothing"))?;
    let (mut m, mut lit) = (Casting::default(), Mesh::new());
    const R: f32 = 2.35;
    let corner = |i: usize| {
        let d = Vec2::from_angle(TAU * i as f32 / 8.);
        Vec3::new(d.x, 0., d.y)
    };
    for i in 0..8 {
        let (a, b) = (corner(i) * R, corner(i + 1) * R);
        let mid = (a + b) * 0.5;
        let out = mid.normalize();
        // The stone round the well, in blocks.
        block(&mut m.stone, foot + mid * 1.08 + Y * 0.22, [(b - a).normalize(), Y, out], Vec3::new(0.94, 0.36, 0.36), ember()[i % 2], SPLIT, &mut k.rng)?;
        root(&mut m.bronze, [(foot + a + Y * 0.4, 0.13), (foot + a + Y * 1.9, 0.1), (foot + a + Y * 3.5, 0.1), (foot + a + Y * 5.1, 0.12)], 0., verdigris())?;
        for y in [1.05, 4.75] {
            beam(&mut m.bronze, foot + a + Y * y, foot + b + Y * y, 0.17, brass())?;
        }
        // The crown.
        root(&mut m.bronze, [(foot + a + Y * 4.95, 0.09), (foot + a * 0.86 + Y * 5.7, 0.08), (foot + a * 0.45 + Y * 6.3, 0.07), (foot + Y * 6.5, 0.06)], 0., verdigris())?;
        if i == 2 || i == 5 {
            // Broken out: teeth of it stand in the frame.
            for j in 0..5 {
                let p = foot + a.lerp(b, 0.14 + 0.18 * j as f32) + Y * 1.12;
                shard(&mut lit, p, p + Y * (0.25 + 0.2 * (j % 3) as f32) + out * 0.03, 0.09, glass())?;
            }
            continue;
        }
        hoop(&mut m.bronze, foot + mid + Y * 2.9, (b - a).normalize(), Y, 0.84, 0.11, brass())?;
        stepped(&mut lit, foot + mid * 0.99 + Y * 2.9, out, 0.8, glass())?;
        // Prisms over and under it, to bend back what goes astray.
        for y in [1.32, 1.56, 1.8, 4.0, 4.24, 4.48] {
            beam(&mut lit, foot + a.lerp(b, 0.07) + Y * y, foot + a.lerp(b, 0.93) + Y * y, 0.13, dimmed(glass(), 0.9))?;
        }
    }
    turned(&mut m.bronze, foot + Y * 6.4, [(0., 0.3, 0.), (0.1, 0.34, 0.), (0.2, 0.2, 0.), (0.5, 0.12, 0.), (0.62, 0.2, 0.), (0.78, 0.17, 0.), (1.05, 0.02, 0.)], 20, brass())?;
    m.stops.push((foot + Y * 3., Vec3::new(R * 0.98, 3., R * 0.98)));
    k.lay(m, vec![room.place()])?;
    show_glass(k, lit, 0.3, vec![room.place()]);
    // What comes through it.
    let c = foot + Y * 2.9;
    for (d, power) in [(Vec3::new(-1., 0., -0.5), 11.), (Vec3::new(0.7, 0., -1.), 8.), (Vec3::new(0.2, 0., 1.), 8.)] {
        k.light(Lamp::point(world(&room, c + d.normalize() * 3.1), rgb(196, 226, 120), power, 13.).flicker(BURNS));
    }
    Ok(())
}

/// Mirrors of polished bronze round the wall, as high as a door. Half of them came down.
fn mirrors(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_4")?;
    let (mut m, mut bright) = (Casting::default(), Mesh::new());
    let feet = k.feet_in(&room, 13, 0.55, 3.6);
    for (i, foot) in feet.into_iter().enumerate() {
        // (The reliquary stands before the south wall.)
        if foot.at.z > 8.4 && foot.at.x.abs() < 3. {
            continue;
        }
        let fell = i % 3 == 1;
        let side = foot.out.cross(Y);
        // One that fell leans on the wall on its rim, tipped back.
        let face = if fell { (foot.out + Y * 0.42).normalize() } else { foot.out };
        let up = side.cross(face).normalize() * if side.cross(face).y < 0. { -1. } else { 1. };
        let r = if fell { 1.0 } else { 1.12 };
        let c = foot.at + if fell { up * (r - 0.06) + foot.out * 0.25 } else { Y * 2.15 };
        let dish = [(-0.12, r * 0.96, 0.), (0.02, r, 0.), (0.03, r * 0.9, 0.), (-0.03, r * 0.6, 0.), (-0.06, r * 0.3, 0.), (-0.07, r * 0.01, 0.)];
        lathe(&mut bright, c, [face, side], &dish, 36, |s| if fell && s % 9 < 2 { rgb(120, 92, 58) } else { rgb(236, 190, 112) })?;
        hoop(&mut m.bronze, c + face * 0.01, side, up, r * 1.01, 0.14, verdigris())?;
        if !fell {
            for s in BOTH {
                beam(&mut m.bronze, foot.at + side * s * 0.62 - Y * 0.1, c + side * s * r * 0.98, 0.12, verdigris())?;
            }
        }
        m.stops.push((foot.at + Y * 1.2, Vec3::new(0.7, 1.2, 0.35)));
    }
    bright.set_surface_material(SurfaceMaterial { metallic: 1., roughness: 0.24, ..Default::default() });
    k.show(bright, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// Four long scores, side by side, wherever he has turned on the wall.
fn claws(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [("room_2", 9), ("room_3", 7), ("room_4", 9)] {
        let room = k.room(id)?;
        let mut m = Mesh::new();
        for i in 0..n {
            let a = TAU * (i as f32 + k.rng.range([0.1, 0.9])) / n as f32;
            let out = Vec3::new(a.sin(), 0., a.cos());
            let side = out.cross(Y);
            let y = k.rng.range([2.6, 4.2]);
            let slant = k.rng.range([-0.35, 0.35]);
            for j in 0..4 {
                let mut before: Option<Vec3> = None;
                for s in 0..5 {
                    let t = s as f32 / 4.;
                    let from = Y * (y + 1.1 - 1.7 * t - 0.12 * (j as f32 - 1.5).abs()) + side * (0.24 * j as f32 + slant * t);
                    let hit = room.wall(from, out, room.size.x.max(room.size.z) * 1.12);
                    if let (Some(p), Some(q)) = (before, hit) {
                        if p.distance(q) < 0.6 {
                            beam(&mut m, p, q, 0.055 * (1. - 0.5 * (t - 0.5).abs()), soot())?;
                        }
                    }
                    before = hit;
                }
            }
        }
        stone_of("ember_sandstone", 4., &mut m)?;
        k.show(m, vec![room.place()]);
    }
    Ok(())
}

/// The weight that turned the light, on its chain down the shaft of the stair.
fn weight(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_5")?;
    let mut m = Casting::default();
    let at = Vec3::new(2.2, 0., 1.4);
    let roof = roof_over(&room, at.x, at.z);
    let low = 3.4;
    turned(&mut m.bronze, at + Y * low, [(0., 0.3, 0.), (0.08, 0.72, 0.), (0.3, 0.8, 0.), (0.34, 0.74, 0.), (1.5, 0.74, 0.03), (1.54, 0.8, 0.), (1.76, 0.78, 0.), (1.9, 0.4, 0.), (2.1, 0.12, 0.)], 28, verdigris())?;
    let (from, to) = (low + 2.05, roof + 0.3);
    let n = ((to - from) / 0.36).round() as usize;
    for i in 0..n {
        let c = at + Y * (from + (to - from) * (i as f32 + 0.5) / n as f32);
        hoop(&mut m.bronze, c, Y * 1.25, if i % 2 == 0 { X * 0.8 } else { Z * 0.8 }, 0.17, 0.075, iron())?;
    }
    k.lay(m, vec![room.place()])
}

/// A dried fish on its string.
fn fish(m: &mut Mesh, tail: Vec3, long: f32, side: Vec3) -> EngineResult<()> {
    let grey = rgb(176, 158, 124);
    let flat = [(0., 0.1), (0.16, 0.05), (0.3, 0.17), (0.62, 0.23), (0.84, 0.17), (0.96, 0.08), (1., 0.02)];
    let out = side.cross(Y);
    skinned_fish(m, &flat, tail, long, [side, out], grey)
}

fn skinned_fish(m: &mut Mesh, flat: &[(f32, f32)], tail: Vec3, long: f32, [side, out]: [Vec3; 2], tint: Color) -> EngineResult<()> {
    super::forms::skinned(m, [flat.len(), 8], |s| dimmed(tint, if s % 4 < 2 { 1. } else { 0.72 }), |i, s| {
        // (From the head up, so that the skin faces outward.)
        let (t, w) = flat[flat.len() - 1 - i];
        let d = Vec2::from_angle(TAU * s as f32 / 8.);
        tail - Y * long * t + side * (d.x * w * long * 0.62) + out * (d.y * w * long * 0.22)
    })
}

/// The keeper's own room: he slept beside his lamps, and fed the drake here.
fn bunk(k: &mut Works) -> EngineResult<()> {
    let room = k.room("keepers_bunk")?;
    let (mut m, mut lit) = (Casting::default(), Mesh::new());
    // The bed, along the south wall.
    let bed = foot_along(&room, Vec3::new(-1.2, 1.2, 0.), Z, 0.72);
    if let Some(at) = bed.and_then(|f| clear_of_wall(&room, f, 0.6, 1.15)) {
        let out = bed.map_or(-Z, |f| f.out);
        let at = at + out * 0.62;
        let foot = Foot { at: at.with_y(room.floor(at.with_y(0.)).map_or(0., |p| p.y)), out };
        let side = foot.out.cross(Y);
        let (a, b) = (foot.at - side * 1.05 + Y * 0.5, foot.at + side * 1.05 + Y * 0.5);
        decking(&mut m.enamel, a, b, 1., 0., wood(), &mut k.rng)?;
        for p in [a, b] {
            for s in BOTH {
                let leg = p + foot.out * s * 0.46;
                beam(&mut m.enamel, leg.with_y(-0.05), leg.with_y(if p == a { 0.95 } else { 0.66 }), 0.11, dimmed(wood(), 0.8))?;
            }
        }
        // His patched blanket, and the hollow he left in it.
        for i in 0..6 {
            for j in 0..4 {
                let c = a + side * (0.5 + 0.29 * i as f32) + foot.out * (0.24 * (j as f32 - 1.5)) + Y * (0.11 + 0.025 * ((i + j) % 2) as f32);
                let tint = [rgb(168, 72, 48), rgb(86, 116, 120), rgb(204, 170, 110), rgb(112, 84, 74)][(i * 3 + j * 2 + i / 2) % 4];
                m.cloth.add_box(c, Vec3::new(side.x.abs() * 0.285 + foot.out.x.abs() * 0.235, 0.06, side.z.abs() * 0.285 + foot.out.z.abs() * 0.235), tint)?;
            }
        }
        turned(&mut m.cloth, a + side * 0.26 + Y * 0.06, [(0., 0.2, 0.), (0.05, 0.27, 0.), (0.11, 0.25, 0.), (0.15, 0.12, 0.)], 14, rgb(226, 212, 184))?;
        m.stops.push((foot.at + Y * 0.35, Vec3::new(1.15, 0.35, 0.55)));
    }
    // His shelf: one lamp for every night of the week, and all of them burn.
    if let Some(foot) = foot_along(&room, Vec3::new(1.2, 1.2, 0.), -Z, 0.3) {
        if let Some(mid) = shelf(&mut m, &room, foot, 1.75, 1.5) {
            let (mid, side) = (mid?, foot.out.cross(Y));
            for i in 0..7 {
                hand_lamp(&mut m, &mut lit, mid + side * (0.4 * (i as f32 - 3.)) + Y * 0.03, 1.)?;
            }
            k.light(Lamp::point(world(&room, mid + foot.out * 1.5 + Y * 0.7), flame(), 5., 9.).flicker(BURNS));
        }
        // Dark lamps, day by day.
        let side = foot.out.cross(Y);
        for (row, i) in (0..4).flat_map(|r| (0..5 + 4 * r).map(move |i| (r, i))) {
            let x = -1.35 + 0.085 * i as f32 + (i / 5) as f32 * 0.09;
            let from = foot.at + foot.out + side * x + Y * (1.42 - 0.22 * row as f32);
            let Some(hit) = room.wall(from, -foot.out, 3.) else { continue };
            let (a, b) = if i % 5 == 4 { (side * -0.36 - Y * 0.04, side * 0.02 + Y * 0.06) } else { (Y * -0.07, Y * 0.07) };
            beam(&mut m.stone, hit + a, hit + b, 0.02, soot())?;
        }
    }
    // Fish on a line under the roof, for the drake.
    let high = 2.9;
    if let (Some(a), Some(b)) = (room.wall(Vec3::new(-1.6, high, 0.), Z, 6.), room.wall(Vec3::new(-1.6, high, 0.), -Z, 6.)) {
        rope(&mut m.enamel, a + Z * 0.1, b - Z * 0.1, 0.28, 0.02)?;
        for i in 0..9 {
            let t = (i as f32 + 1.) / 10.;
            if i == 4 || i == 5 {
                continue;
            }
            let on = a.lerp(b, t) - Y * 0.28 * 4. * t * (1. - t);
            beam(&mut m.enamel, on + Y * 0.02, on - Y * 0.14, 0.014, rgb(176, 146, 100))?;
            fish(&mut m.cloth, on - Y * 0.1, k.rng.range([0.42, 0.6]), Z)?;
        }
    }
    k.lay(m, vec![room.place()])?;
    show_glass(k, lit, 1.5, vec![room.place()]);
    Ok(())
}

/// Lenses for forty years ahead, on edge in racks with straw between them.
fn spares(k: &mut Works) -> EngineResult<()> {
    let room = k.room("spare_lenses")?;
    let (mut m, mut stock) = (Casting::default(), Mesh::new());
    for (n, foot) in k.feet_in(&room, 10, 0.75, 3.).into_iter().enumerate() {
        // (The crate that somebody opened stands in the corner.)
        if engine::flat::dist(world(&room, foot.at), Vec3::new(-1153.6, 0., 5267.2)) < 2.2 {
            continue;
        }
        let side = foot.out.cross(Y);
        for y in [0.32f32, 1.42] {
            for z in [-0.3, 0.3] {
                beam(&mut m.enamel, foot.at + foot.out * z - side * 1.05 + Y * y, foot.at + foot.out * z + side * 1.05 + Y * y, 0.1, wood())?;
            }
            for i in 0..5 {
                let c = foot.at + side * (0.4 * (i as f32 - 2.)) + Y * (y + 0.05);
                beam(&mut m.enamel, c - foot.out * 0.3, c + foot.out * 0.3, 0.09, dimmed(rgb(224, 190, 116), 0.9))?;
                if (i + n + y as usize) % 4 != 1 {
                    let r = 0.36;
                    stepped(&mut stock, c + side * 0.12 + Y * (r + 0.03), (side + foot.out * 0.55).normalize(), r, glass())?;
                }
            }
        }
        for s in BOTH {
            for z in [-0.3, 0.3] {
                beam(&mut m.enamel, foot.at + side * s * 1.05 + foot.out * z - Y * 0.1, foot.at + side * s * 1.05 + foot.out * z + Y * 2.4, 0.11, dimmed(wood(), 0.8))?;
            }
        }
        m.stops.push((foot.at + Y * 1.2, Vec3::new(1.05, 1.2, 0.4)));
    }
    k.lay(m, vec![room.place()])?;
    show_glass(k, stock, 0.12, vec![room.place()]);
    let c = Y * 2.6;
    k.light(Lamp::point(world(&room, c), rgb(206, 232, 150), 6., 9.).flicker(BURNS));
    Ok(())
}

/// The desert, where it came in.
fn sand(k: &mut Works) -> EngineResult<()> {
    for (id, n, big) in [("room_0", 8, 0.9), ("room_1", 7, 0.7), ("room_2", 13, 1.25), ("room_5", 9, 1.05), ("room_4", 7, 0.8)] {
        let room = k.room(id)?;
        let mut m = Mesh::new();
        for (i, foot) in k.feet_in(&room, n, 0.6 * big, 3.).into_iter().enumerate() {
            let half = [k.rng.range([1.5, 2.8]) * big, k.rng.range([1.2, 2.]) * big];
            let high = k.rng.range([0.4, 1.0]) * big;
            drift(&mut m, foot.at, half, high, 40 + i as u64, [rgb(255, 206, 150), rgb(222, 160, 108)])?;
        }
        stone_of("beach_sand", 3.2, &mut m)?;
        k.show(m, vec![room.place()]);
    }
    Ok(())
}
