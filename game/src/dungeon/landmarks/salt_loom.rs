//! The Salt Loom: where the pilots of Solkara spun their sounding line, in a cave cut through
//! rock salt, and the spiders that spin there now. Salt breaks into cubes: everything of it is
//! square and sharp, and some of it lets light through.
use super::forms::dimmed;
use super::hewn::{axes, block, tumbled, Dress};
use super::room::Room;
use super::wild::{cocoon, silk, web};
use super::works::{foot_along, roof_over, rope, Foot, Works};
use super::*;

/// Salt has clean edges, a few of them knocked off.
const CLEFT: Dress = Dress { chip_m: 0.09, worn: 0.45 };

/// The walls' stone in the colour the walls have it.
fn salt() -> [Color; 3] {
    [rgb(206, 246, 255), rgb(190, 234, 255), rgb(226, 246, 255)]
}
fn hemp() -> Color {
    rgb(150, 124, 86)
}
fn tarred() -> Color {
    rgb(70, 58, 48)
}
fn driftwood() -> Color {
    rgb(150, 134, 116)
}
fn lead() -> Color {
    rgb(120, 126, 136)
}
fn old_bronze() -> Color {
    rgb(176, 136, 82)
}

/// How many heaps of fallen salt lie round each room, and how many of its clear cubes shine.
const ROOMS: [(&str, usize, usize); 7] =
    [("room_0", 11, 2), ("room_1", 15, 2), ("room_2", 9, 2), ("room_3", 17, 4), ("line_store", 7, 1), ("salt_garden", 9, 0), ("watch_cell", 4, 0)];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    k.bleached = true;
    for (id, heaps, clear) in ROOMS {
        fallen_salt(&mut k, id, heaps, clear)?;
    }
    way_in(&mut k)?;
    winding_room(&mut k)?;
    rope_walk(&mut k)?;
    great_loom(&mut k)?;
    mirror(&mut k)?;
    line_store(&mut k)?;
    garden(&mut k)?;
    watch_cell(&mut k)?;
    ways(&mut k)?;
    Ok(k.art)
}

/// Threads and ropes: one mesh to a room, drawn at the room.
fn strung(k: &mut Works, room: &Room, mut m: Mesh) -> EngineResult<()> {
    if m.face_count() > 0 {
        super::finish::cloth()?.apply_triplanar(&mut m)?;
    }
    k.show(m, vec![room.place()]);
    Ok(())
}

fn strand(m: &mut Mesh, a: Vec3, b: Vec3, slack: f32, r: f32) -> EngineResult<()> {
    root(m, [(a, r), (a.lerp(b, 0.5) - Y * slack, r * 0.8), (b, r)], 0., silk())
}

/// `p` on the floor as it is drawn, which is not quite level.
fn down(room: &Room, p: Vec3) -> Vec3 {
    room.floor(p).unwrap_or(p) - Y * 0.02
}

/// A cube of clear salt, and smaller ones grown into its faces the same way up.
fn clear_cube(m: &mut Mesh, c: Vec3, half: f32, tip: f32, k: &mut Works) -> EngineResult<()> {
    let tints = [rgb(150, 206, 238), rgb(176, 220, 244), rgb(118, 178, 224), rgb(204, 232, 244)];
    let h = Vec3::new(half, half * k.rng.range([0.8, 1.15]), half * k.rng.range([0.85, 1.1]));
    let grown = tumbled(tip, &mut k.rng);
    let tint = |k: &mut Works| tints[(k.rng.f32() * 3.99) as usize];
    let own = tint(k);
    block(m, c, grown, h, own, CLEFT, &mut k.rng)?;
    for n in 0..5 {
        let face = n % 3;
        let mut at = [0., 1., 2.].map(|_: f32| k.rng.range([-0.8, 0.8]));
        at[face] = if k.rng.f32() < 0.5 { -1. } else { 1. };
        let c = c + grown[0] * at[0] * h.x + grown[1] * at[1] * h.y + grown[2] * at[2] * h.z;
        let small = Vec3::new(k.rng.range([0.8, 1.2]), k.rng.range([0.8, 1.2]), 1.) * half * k.rng.range([0.16, 0.46]);
        let tint = tint(k);
        block(m, c, grown, small, tint, CLEFT, &mut k.rng)?;
    }
    Ok(())
}

/// Smooth as glass, unlike anything else in the cave.
fn clear(glow: f32) -> engine::mesh::SurfaceMaterial {
    engine::mesh::SurfaceMaterial { roughness: 0.14, ..super::super::glow(glow) }
}

/// Clear cubes at a wall's foot, and the light they give.
fn shining(k: &mut Works, room: &Room, foot: Foot, big: f32, strength: f32) -> EngineResult<()> {
    let mut m = Mesh::new();
    let side = foot.out.cross(Y);
    for (s, out, up, share) in [(0., -0.5, 0.55, 1.), (0.85, -0.45, 0.35, 0.68), (-0.75, -0.3, 0.28, 0.55), (0.25, 0.2, 0.2, 0.4), (-0.2, -0.75, 1.35, 0.6)] {
        let c = foot.at + side * s * big + foot.out * out * big + Y * up * big;
        clear_cube(&mut m, c, big * share * 0.62, 16., k)?;
    }
    m.set_surface_material(clear(0.2));
    k.show(m, vec![room.place()]);
    let at = room.place().to_matrix().transform_point3(foot.at + foot.out * (0.5 + big * 0.7) + Y * (1. + big * 0.5));
    k.light(Lamp::point(at, rgb(168, 214, 255), strength, 11.));
    Ok(())
}

/// Blocks that came off the walls in beds and cubes, and the clear ones among them.
fn fallen_salt(k: &mut Works, id: &str, heaps: usize, clear: usize) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    let feet = k.feet(&room, heaps, 0.35, 3.);
    for (i, foot) in feet.iter().enumerate() {
        // The bench stands there.
        if id == "line_store" && foot.at.x < -3.6 && foot.at.z.abs() < 3.6 {
            continue;
        }
        if clear > 0 && i % (feet.len() / clear).max(1) == 1 {
            shining(k, &room, *foot, [0.8, 0.62, 0.95][i % 3], if id == "room_3" { 5. } else { 3.2 })?;
            continue;
        }
        let side = foot.out.cross(Y);
        let big = k.rng.range([0.4, 0.95]);
        let square = flat::yaw_of(foot.out) + k.rng.range([-9., 9.]);
        // The bed it broke from still stands behind it, in steps.
        for (step, (s, back, up, share)) in [(0., 0.3, 0.5, 1.), (0.9, 0.35, 0.36, 0.78), (-0.95, 0.2, 0.3, 0.64)].into_iter().enumerate() {
            let half = Vec3::new(big * share * k.rng.range([0.8, 1.2]), big * share * 0.75, big * share);
            let c = foot.at + side * s * big * 1.3 - foot.out * back * big + Y * up * big;
            block(&mut m.stone, c, axes(square + 7. * step as f32), half, salt()[(i + step) % 3], CLEFT, &mut k.rng)?;
            m.stops.push((c, half * 0.92));
        }
        for _ in 0..5 {
            let small = big * k.rng.range([0.1, 0.3]);
            let c = foot.at + side * k.rng.range([-1.6, 1.6]) * big + foot.out * k.rng.range([0.5, 1.7]) * big;
            let c = down(&room, c) + Y * (small * 0.55 - 0.05);
            block(&mut m.stone, c, tumbled(24., &mut k.rng), Vec3::splat(small), salt()[i % 3], CLEFT, &mut k.rng)?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// Two posts and a beam the pilots hung their catch from, and the first web.
fn way_in(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths()).map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())).collect();
    let mut m = Casting::default();
    let mut lines = Mesh::new();
    for (side, lean) in [(-1., 0.25), (1., 0.45)] {
        let (a, b) = (Vec3::new(side * 3.9, -0.4, 1.6), Vec3::new(side * (3.9 - lean), 4.9, 1.6));
        beam(&mut m.enamel, a, b, 0.34, driftwood())?;
        m.stops.push((a.lerp(b, 0.5), Vec3::new(0.3, 2.6, 0.25)));
    }
    beam(&mut m.enamel, Vec3::new(-4.4, 4.62, 1.45), Vec3::new(4.3, 4.85, 1.45), 0.3, dimmed(driftwood(), 0.85))?;
    for (i, x) in [-2.6, -1.9, 0.8, 1.6, 2.7].into_iter().enumerate() {
        let long = [0.9, 1.5, 0.7, 1.2, 1.7][i];
        let top = Vec3::new(x, 4.6, 1.42);
        rope(&mut lines, top, top - Y * long, 0.02, 0.018)?;
        plumb(&mut m.bronze, top - Y * (long + 0.3), 0.3)?;
    }
    // What they carried out lies on both sides of the way.
    for (x, z, big) in [(-5.6, 2.4, 0.7), (-6.1, 4.2, 0.45), (5.7, 2.2, 0.55), (6.2, 3.8, 0.75), (5.4, 5.3, 0.3)] {
        let half = Vec3::new(big, big * 0.7, big * 0.85);
        let c = Vec3::new(x, big * 0.25, z);
        block(&mut m.stone, c, tumbled(14., &mut k.rng), half, salt()[2], CLEFT, &mut k.rng)?;
        m.stops.push((c, half * 0.9));
    }
    web(&mut lines, Vec3::new(-2.6, 3.4, 1.7), [X * 1.35, Y * 1.2], 1.15, 0.3, &mut k.rng)?;
    super::finish::cloth()?.apply_triplanar(&mut lines)?;
    k.show(lines, places.clone());
    k.lay(m, places)
}

/// A sounding lead, `h` tall, its foot at `foot`.
fn plumb(m: &mut Mesh, foot: Vec3, h: f32) -> EngineResult<()> {
    turned(m, foot, [(0., h * 0.2, 0.), (h * 0.08, h * 0.24, 0.), (h * 0.55, h * 0.17, 0.), (h * 0.85, h * 0.1, 0.), (h, h * 0.04, 0.)], 10, lead())
}

/// Line laid down in a coil, as a pilot leaves it.
fn coil(m: &mut Mesh, foot: Vec3, r: f32, turns: usize, color: Color, k: &mut Works) -> EngineResult<()> {
    for i in 0..turns {
        let c = foot + Vec3::new(k.rng.range([-0.03, 0.03]), 0.035 + 0.055 * i as f32, k.rng.range([-0.03, 0.03]));
        hoop(m, c, X, Z, r - 0.012 * (i % 3) as f32, 0.06, dimmed(color, k.rng.range([0.8, 1.1])))?;
    }
    Ok(())
}

/// A wheel on edge in the plane of `u` and up, `r` across from its hub.
fn wheel(m: &mut Mesh, hub: Vec3, u: Vec3, r: f32, spokes: usize, gone: usize) -> EngineResult<()> {
    let out = u.cross(Y);
    for off in [-0.12, 0.12] {
        hoop(m, hub + out * off, u, Y, r, 0.1, driftwood())?;
    }
    for i in 0..spokes {
        let a = TAU * i as f32 / spokes as f32 + 0.2;
        let dir = u * a.cos() + Y * a.sin();
        let long = if i < gone { 0.45 } else { 0.98 };
        beam(m, hub + dir * 0.1, hub + dir * r * long, 0.085, dimmed(driftwood(), 0.9))?;
    }
    beam(m, hub - out * 0.42, hub + out * 0.42, 0.17, tarred())
}

/// The first room: the winding wheel, line that nobody took along, and silk over half the way on.
fn winding_room(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_0")?;
    let mut m = Casting::default();
    let mut lines = Mesh::new();
    let at = Vec3::new(-0.6, 0., 5.3);
    let u = Vec3::new(0.94, 0., 0.34);
    let out = u.cross(Y);
    let hub = at + Y * 1.42;
    wheel(&mut m.enamel, hub, u, 1.25, 10, 3)?;
    for s in [-0.36, 0.36] {
        for lean in [-0.75, 0.75] {
            beam(&mut m.enamel, at + out * s + u * lean - Y * 0.1, hub + out * s, 0.13, driftwood())?;
        }
    }
    m.stops.push((at + Y * 1.2, Vec3::new(1.15, 1.2, 0.75)));
    for (x, z, r, n) in [(1.7, 4.4, 0.52, 7), (-2.6, 4.7, 0.42, 4), (2.6, 5., 0.34, 9)] {
        coil(&mut lines, down(&room, Vec3::new(x, 0., z)), r, n, hemp(), k)?;
    }
    plumb(&mut m.bronze, down(&room, Vec3::new(1.2, 0., 3.7)), 0.42)?;
    plumb(&mut m.bronze, down(&room, Vec3::new(-2., 0., 4.1)), 0.34)?;
    // The line still runs off the wheel, up into the silk.
    let high = Vec3::new(-3.4, roof_over(&room, -3.4, 0.5) + 0.1, 0.5);
    rope(&mut lines, hub + Y * 1.25, high, 0.5, 0.022)?;
    let ends = curtain(k, &room, &mut lines, Vec3::new(-6.3, 3.5, 0.4), 2.1, 0.12)?;
    curtain(k, &room, &mut lines, Vec3::new(1.6, 4.3, -5.6), 1.6, 0.1)?;
    curtain(k, &room, &mut lines, Vec3::new(-4.9, 3.9, 4.6), 1.5, 0.3)?;
    // Over the way to the rope walk, high enough to go under.
    curtain(k, &room, &mut lines, Vec3::new(-3.6, 4.4, -7.2), 1.8, 0.2)?;
    cocoon(&mut lines, ends + Vec3::new(1.4, 1.9, 1.6), 2.5, 1.3, 0.3, &mut k.rng)?;
    strung(k, &room, lines)?;
    k.lay(m, vec![room.place()])
}

/// A web before the wall nearest to `c`, tied to the rock all round. Returns its middle.
fn curtain(k: &mut Works, room: &Room, m: &mut Mesh, c: Vec3, size: f32, torn: f32) -> EngineResult<Vec3> {
    let look = c.with_y(0.).normalize();
    let side = look.cross(Y);
    let u = side * size;
    let v = (Y - look * 0.2).normalize() * size * 0.9;
    web(m, c, [u, v], 1.2, torn, &mut k.rng)?;
    // Tied from its hub outward, so that every tie lies on the web.
    for turn in [-0.06f32, 0.1, 0.25, 0.4, 0.56] {
        let (sin, cos) = (turn * TAU).sin_cos();
        let out = (u * cos + v * sin).normalize();
        let dir = (out + look * 0.35).normalize();
        if let Some(hit) = room.wall(c, dir, 12.) {
            strand(m, c, hit + dir * 0.2, 0.05, 0.014)?;
        }
    }
    Ok(c)
}

/// The rope walk: a row of posts the line ran over while it was twisted, now the frame of a web.
fn rope_walk(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_1")?;
    let mut m = Casting::default();
    let mut lines = Mesh::new();
    let long = room.size.z;
    let mut last: Option<[Vec3; 3]> = None;
    for i in 0..7 {
        let z = long * (0.72 - 0.24 * i as f32);
        let foot = Vec3::new(-2.9, 0., z);
        // One has fallen over.
        if i == 4 {
            beam(&mut m.enamel, foot + Y * 0.1, foot + Vec3::new(-0.9, 0.16, 2.1), 0.19, driftwood())?;
            last = None;
            continue;
        }
        let top = foot + Y * 2.15;
        beam(&mut m.enamel, foot - Y * 0.4, top, 0.2, driftwood())?;
        beam(&mut m.enamel, top + X * 0.62 - Y * 0.22, top - X * 0.62 - Y * 0.22, 0.12, dimmed(driftwood(), 0.85))?;
        let pegs = [-0.5, 0., 0.5].map(|x| {
            let peg = top + X * x - Y * 0.24;
            (peg, peg + Y * 0.32)
        });
        for (a, b) in pegs {
            beam(&mut m.enamel, a, b, 0.05, tarred())?;
        }
        m.stops.push((foot + Y * 1.05, Vec3::new(0.14, 1.1, 0.14)));
        let here = pegs.map(|p| p.1 - Y * 0.04);
        if let Some(before) = last {
            for (j, (a, b)) in before.into_iter().zip(here).enumerate() {
                if (i + j) % 4 != 3 {
                    rope(&mut lines, a, b, 0.1 + 0.07 * j as f32, 0.02)?;
                }
            }
        }
        last = Some(here);
    }
    // The twisting wheel at the near end, and what lay beside it.
    let hub = Vec3::new(-3.1, 1.3, long * 0.86);
    wheel(&mut m.enamel, hub, X, 1.05, 8, 2)?;
    for s in [-0.36, 0.36] {
        beam(&mut m.enamel, hub.with_y(-0.2) + Z * s, hub + Z * s, 0.16, driftwood())?;
    }
    m.stops.push((hub.with_y(1.1), Vec3::new(1., 1.1, 0.45)));
    for (x, z, r, n) in [(3.6, 9.5, 0.5, 8), (3.9, 3.4, 0.4, 5), (3.4, -4.2, 0.55, 10), (-4.3, -7.5, 0.4, 6)] {
        coil(&mut lines, down(&room, Vec3::new(x, 0., z)), r, n, if n > 7 { hemp() } else { tarred() }, k)?;
        plumb(&mut m.bronze, down(&room, Vec3::new(x + r + 0.25, 0., z - 0.2)), 0.36)?;
    }
    // Overhead the silk goes from wall to wall.
    for i in 0..9 {
        let z = long * (0.8 - 0.19 * i as f32) + k.rng.range([-0.4, 0.4]);
        let up = k.rng.range([4.2, 6.]);
        let from = Vec3::new(0., up, z);
        let tilt = k.rng.range([-0.25, 0.25]);
        let ends = [X, -X].map(|x| room.wall(from, (x + Z * tilt * x.x).normalize(), 12.));
        let [Some(a), Some(b)] = ends else { continue };
        for j in 0..3 {
            let off = Vec3::new(0., 0.16 * j as f32, 0.22 * j as f32);
            strand(&mut lines, a + off + X * 0.2, b + off * 0.6 - X * 0.2, 0.25 + 0.15 * j as f32, 0.012)?;
        }
        if i % 3 == 1 {
            let c = a.lerp(b, 0.34 + 0.3 * (i % 2) as f32) - Y * 0.3;
            web(&mut lines, c, [X * 1.3, (Y + Z * 0.3).normalize() * 1.15], 1.25, 0.2, &mut k.rng)?;
        }
        if i % 3 == 2 {
            let top = a.lerp(b, 0.75);
            cocoon(&mut lines, top, top.y - 1.7, 1.1, 0.26, &mut k.rng)?;
        }
    }
    strung(k, &room, lines)?;
    k.lay(m, vec![room.place()])
}

/// The deep hall: one pillar, and warp strung from it to every wall. What the pilots lost hangs in it.
fn great_loom(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    let mut lines = Mesh::new();
    let pillar = Vec3::new(0., 0., -room.size.z * 0.36);
    let mut bells = 0;
    // Each fan: the way it goes, how wide it opens, how high it ends.
    for (way, open, rise) in [(-68f32, 46f32, 0.16), (64., 44., 0.2), (-150., 40., 0.1), (152., 40., 0.12)] {
        const WARP: usize = 11;
        let mut warp: Vec<[Vec3; 2]> = vec![];
        for i in 0..WARP {
            let t = i as f32 / (WARP - 1) as f32;
            let a = (way + (t - 0.5) * open).to_radians();
            let dir = Vec3::new(a.sin(), 0., a.cos());
            let from = pillar + dir * 2.5 + Y * (3.4 + 5.4 * t);
            let Some(hit) = room.wall(from, (dir + Y * rise).normalize(), 30.) else { continue };
            // As tight as a string, so that the weft lies on it.
            let ends = [from - dir, hit + dir * 0.4];
            strand(&mut lines, ends[0], ends[1], 0., 0.02)?;
            warp.push(ends);
        }
        // The weft, a few rows of it, torn where something went through.
        for row in 0..7 {
            let t = 0.2 + 0.105 * row as f32;
            for pair in warp.windows(2) {
                if k.rng.f32() < 0.18 {
                    continue;
                }
                strand(&mut lines, pair[0][0].lerp(pair[0][1], t), pair[1][0].lerp(pair[1][1], t + 0.012), 0.05, 0.012)?;
            }
        }
        for i in [2, 6] {
            let Some([a, b]) = warp.get(i) else { continue };
            let on = a.lerp(*b, 0.45 + 0.05 * (bells % 3) as f32);
            let foot = on.y - 0.9 - 0.3 * (bells % 2) as f32;
            strand(&mut lines, on, on.with_y(foot + 0.55), 0., 0.016)?;
            bell(&mut m.bronze, on.with_y(foot), 0.5 + 0.08 * (bells % 3) as f32)?;
            bells += 1;
        }
    }
    // Her own web hangs at the pillar, over the place where she sits.
    strand(&mut lines, pillar + Vec3::new(0., 6.4, 2.55), pillar + Vec3::new(0., 7., 1.2), 0., 0.03)?;
    web(&mut lines, pillar + Vec3::new(0., 6.4, 2.55), [X * 2.6, (Y + Z * 0.15).normalize() * 2.5], 1.25, 0.04, &mut k.rng)?;
    for (x, z) in [(-7.5, 5.2), (8.2, 3.4), (-9.6, -2.), (5.6, 7.6)] {
        let top = Vec3::new(x, roof_over(&room, x, z), z);
        let long = k.rng.range([1.3, 2.]);
        cocoon(&mut lines, top, k.rng.range([2.8, 3.8]), long, long * 0.23, &mut k.rng)?;
    }
    strung(k, &room, lines)?;
    k.lay(m, vec![room.place()])?;
    // Cold light high at the pillar, so that the threads stand out against the dark.
    let lit = |p: Vec3| room.place().to_matrix().transform_point3(pillar + p);
    k.light(Lamp::point(lit(Vec3::new(0., 8.6, 4.4)), rgb(176, 210, 250), 9., 17.));
    k.light(Lamp::point(lit(Vec3::new(-7., 4.2, 5.)), rgb(150, 196, 250), 3., 12.));
    k.light(Lamp::point(lit(Vec3::new(7.5, 4.6, 4.)), rgb(150, 196, 250), 3., 12.));
    Ok(())
}

/// A ship's bell, `h` tall, its mouth at `foot`.
fn bell(m: &mut Mesh, foot: Vec3, h: f32) -> EngineResult<()> {
    let r = h * 0.5;
    turned(
        m,
        foot,
        [(0., r * 0.86, 0.), (0., r, 0.), (h * 0.12, r * 0.86, 0.), (h * 0.45, r * 0.6, 0.), (h * 0.78, r * 0.52, 0.), (h * 0.92, r * 0.3, 0.), (h, r * 0.12, 0.), (h * 1.1, r * 0.1, 0.)],
        18,
        old_bronze(),
    )?;
    boss(m, foot + Y * h * 0.02, r * 0.2, dimmed(old_bronze(), 0.6))
}

/// The mirror: silk only at the walls, or it would hide the light on the water.
fn mirror(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut lines = Mesh::new();
    for foot in k.feet(&room, 5, 1.3, 4.) {
        curtain(k, &room, &mut lines, foot.at + Y * 3.4, 1.5, 0.2)?;
    }
    strung(k, &room, lines)
}

/// Where the line master kept the good line: a bench, coils on pegs, candles that burned down.
fn line_store(k: &mut Works) -> EngineResult<()> {
    let room = k.room("line_store")?;
    let mut m = Casting::default();
    let mut lines = Mesh::new();
    let Some(foot) = foot_along(&room, Vec3::new(0., 1.2, -1.), -X, 0.75) else { return Err(bad("line_store: no wall behind its bench")) };
    let side = foot.out.cross(Y);
    let top = foot.at + Y * 0.86;
    for (j, z) in [-0.3, 0., 0.3].into_iter().enumerate() {
        let o = foot.out * z;
        beam(&mut m.enamel, top - side * (1.5 - 0.05 * j as f32) + o, top + side * 1.55 + o, 0.27, dimmed(driftwood(), 0.8 + 0.12 * j as f32))?;
    }
    for (s, z) in [(-1.25, -0.28), (-1.25, 0.28), (1.25, -0.28), (1.25, 0.28)] {
        let p = foot.at + side * s + foot.out * z;
        beam(&mut m.enamel, p - Y * 0.2, p + Y * 0.76, 0.13, driftwood())?;
    }
    m.stops.push((foot.at + Y * 0.5, Vec3::new(1.6, 0.5, 0.42)));
    coil(&mut lines, top + Y * 0.13 + side * 0.7, 0.26, 4, silk(), k)?;
    plumb(&mut m.bronze, top + Y * 0.135 - side * 0.35, 0.3)?;
    plumb(&mut m.bronze, top + Y * 0.135 - side * 0.65 + foot.out * 0.1, 0.22)?;
    // Coils on pegs, one row along each long wall that has no way through it.
    for look in [X, -X] {
        for i in 0..4 {
            let from = Vec3::new(0., 1.9 + 0.12 * (i % 2) as f32, -2.4 + 1.5 * i as f32);
            let Some(hit) = room.wall(from, look, 12.) else { continue };
            if hit.distance(from) > 6.4 || room.on_a_way(hit.with_y(0.), 2.9) {
                continue;
            }
            beam(&mut m.enamel, hit + look * 0.3, hit - look * 0.28, 0.07, tarred())?;
            let r = 0.3 + 0.04 * (i % 3) as f32;
            for j in 0..4 {
                hoop(&mut lines, hit - look * (0.02 + 0.055 * j as f32) - Y * (r - 0.02), Z, Y, r, 0.05, dimmed(hemp(), 0.8 + 0.08 * j as f32))?;
            }
        }
    }
    strung(k, &room, lines)?;
    k.lay(m, vec![room.place()])?;
    let at = room.place().to_matrix().transform_point3(top + Y * 0.9 + foot.out * 0.5);
    k.light(Lamp::point(at, rgb(255, 190, 116), 2.6, 8.));
    Ok(())
}

/// The salt garden: clear cubes as large as chests, growing out of the walls and over each other.
fn garden(k: &mut Works) -> EngineResult<()> {
    let room = k.room("salt_garden")?;
    let mut m = Mesh::new();
    let mut stops = Casting::default();
    let feet = k.feet(&room, 12, 0.2, 3.4);
    for (i, foot) in feet.iter().enumerate() {
        let side = foot.out.cross(Y);
        for j in 0..4 {
            let half = k.rng.range([0.35, 0.95]) * if j == 0 { 1.1 } else { 0.7 };
            let c = foot.at + side * k.rng.range([-1., 1.]) - foot.out * k.rng.range([0., 0.6]) + Y * (half * 0.5 + 0.75 * j as f32);
            clear_cube(&mut m, c, half, 28., k)?;
            if j == 0 {
                stops.stops.push((c, Vec3::splat(half * 0.85)));
            }
        }
        if i % 4 == 1 {
            let at = room.place().to_matrix().transform_point3(foot.at + foot.out * 1.3 + Y * 1.8);
            k.light(Lamp::point(at, rgb(150, 212, 255), 3.4, 10.));
        }
    }
    // Some grow down from the roof.
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let r = 0.6 + 0.42 * i as f32;
        let (x, z) = (a.sin() * r, a.cos() * r);
        let half = k.rng.range([0.3, 0.8]);
        clear_cube(&mut m, Vec3::new(x, roof_over(&room, x, z) - half * 0.35, z), half, 35., k)?;
    }
    m.set_surface_material(clear(0.05));
    k.show(m, vec![room.place()]);
    k.lay(stops, vec![room.place()])
}

/// The last watchman sat here with a candle and waited for the spinning to stop.
fn watch_cell(k: &mut Works) -> EngineResult<()> {
    let room = k.room("watch_cell")?;
    let at = room.place().to_matrix().transform_point3(Vec3::new(0.6, 0.9, -1.2));
    k.light(Lamp::point(at, rgb(255, 176, 98), 1.7, 6.));
    let mut lines = Mesh::new();
    coil(&mut lines, down(&room, Vec3::new(-0.4, 0., 1.3)), 0.4, 5, tarred(), k)?;
    strung(k, &room, lines)
}

/// The ways between: clear cubes on one side and then the other, and threads high across.
fn ways(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_1")?;
    let turn = room.place().to_matrix().inverse();
    let mut lines = Mesh::new();
    for piece in &k.w.file().pieces {
        let PieceKind::Tunnel { points, daylight, .. } = &piece.kind else { continue };
        // The spiders never found the pilots' own ways.
        let spun = ["room_0_to_room_1", "room_1_to_room_3", "room_0_to_room_2"].contains(&piece.id.as_str());
        if *daylight {
            continue;
        }
        let ends: Vec<Vec3> = points.iter().map(|p| turn.transform_point3(Vec3::from_array(*p))).collect();
        for (n, pair) in ends.windows(2).enumerate().filter(|(_, p)| p[0].distance(p[1]) > 5.) {
            let run = (pair[1] - pair[0]).with_y(0.).normalize();
            let c = pair[0].lerp(pair[1], 0.55);
            let across = run.cross(Y) * if n % 2 == 0 { 1. } else { -1. };
            for side in [across, -across] {
                if let Some(hit) = room.wall(c + Y, side, 5.) {
                    shining(k, &room, Foot { at: hit.with_y(c.y), out: -side }, 0.42, if spun { 2.6 } else { 1.7 })?;
                    break;
                }
            }
            for j in 0..if spun { 4 } else { 0 } {
                let p = c + run * (j as f32 * 0.9 - 1.4) + Y * (3.3 + 0.25 * (j % 2) as f32);
                if let (Some(q), Some(r)) = (room.wall(p, across, 5.), room.wall(p, -across, 5.)) {
                    strand(&mut lines, q + across * 0.2, r - across * 0.2, 0.15 + 0.1 * j as f32, 0.012)?;
                }
            }
        }
    }
    strung(k, &room, lines)
}
