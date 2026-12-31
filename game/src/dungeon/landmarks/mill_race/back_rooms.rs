//! What lies off the mill's own way: the rats' cellar full of caked meal, the
//! room the miller kept for a second breakfast, and the haulers' shelf behind
//! the falling water.
use super::super::works::{decking, drift, drift_top, foot_along, roof_over, rope, standing_wood, Works};
use super::super::forms::lathe;
use super::*;

/// Meal: where it is clean, and where it is not.
fn meal() -> [Color; 2] {
    [rgb(255, 250, 234), rgb(222, 202, 164)]
}

pub(super) fn furnish(k: &mut Works) -> EngineResult<()> {
    cellar(k)?;
    snug(k)?;
    haulers(k)
}

/// The heap in the cellar: its middle on the floor, how wide and deep it is
/// half across, and how high.
const HEAP: (Vec3, [f32; 2], f32) = (Vec3::new(0.6, 0., -5.7), [4.8, 3.2], 3.5);

/// A hill of meal that caked when the damp got at it, and the rats' doors in
/// it. What still sifts down the old chute keeps it warm.
fn cellar(k: &mut Works) -> EngineResult<()> {
    let room = k.room("meal_cellar")?;
    let (at, half, high) = HEAP;
    let mut heap = Mesh::new();
    drift(&mut heap, at, half, high, 380, meal())?;
    for (i, (x, z, a, h)) in [
        (-3.8f32, -7.2f32, 1.7f32, 0.8f32),
        (4.9, -7.4, 1.8, 1.),
        // What was trodden out over the floor.
        (3.4, -1.4, 2.6, 0.24),
        (-2.2, -1.2, 2.2, 0.22),
        (0.8, 1.9, 2.8, 0.2),
        (6.4, 1.2, 2., 0.22),
        (-5.6, 2.4, 2.1, 0.22),
        (-1.8, 5.2, 2., 0.2),
    ].into_iter().enumerate() {
        drift(&mut heap, Vec3::new(x, 0., z), [a, a * 0.8], h, 381 + i as u64, meal())?;
    }
    // Their doors, gnawed round and worn: a dark mouth in a lip of cake.
    let mut mouths = Mesh::new();
    for (ring, spoke, r) in [(5, 5, 0.86f32), (5, 8, 0.56), (3, 4, 0.48), (4, 2, 0.6), (3, 7, 0.4)] {
        let [here, over, side] = [[ring, spoke], [ring - 1, spoke], [ring, spoke + 1]].map(|s| drift_top(at, half, high, 380, s));
        let across = (side - here).normalize();
        let out = across.cross(over - here).normalize();
        let out = if out.y < 0. { -out } else { out };
        // Upright enough to look like a door, not a well.
        let out = (out + (here - at).with_y(0.).normalize() * 0.9).normalize();
        let across = out.cross(Y).normalize();
        let up = across.cross(out);
        hoop(&mut heap, here, across, up, r, r * 0.62, dimmed(meal()[1], 0.94))?;
        lathe(&mut mouths, here, [out, across], &[(-0.3, r * 1.02, 0.), (0.03, r * 0.98, 0.), (0.04, 0.01, 0.)], 14, |_| rgb(34, 26, 20))?;
    }
    heap.smooth_normals(50.);
    finish::meal()?.apply_scaled(&mut heap, 1.)?;
    k.show(heap, vec![room.place()]);
    k.show(mouths, vec![room.place()]);
    let mut m = Casting::default();
    chute(&mut m, &room, k)?;
    // The shovels that lost.
    for (spoke, lean) in [(10, 0.35f32), (3, -0.5)] {
        let foot = drift_top(at, half, high, 380, [5, spoke]) + Y * 0.16;
        let top = foot + Vec3::new(lean, 1.5, 0.3);
        let along = (top - foot).normalize();
        beam(&mut m.enamel, foot, top, 0.06, oak())?;
        let side = along.cross(Z).normalize();
        beam(&mut m.enamel, top - side * 0.16, top + side * 0.16, 0.07, dimmed(oak(), 0.8))?;
        add_turned_box(&mut m.bronze, foot - along * 0.16, [side, along, side.cross(along)], Vec3::new(0.17, 0.24, 0.02), iron())?;
    }
    let mut sacks = Mesh::new();
    for (x, z, long) in [(-6.6f32, -1.6f32, 1.), (-6.2, 0.2, 0.9), (6.9, 3.9, 1.), (6.2, 4.8, 0.86), (7.2, -1.9, 0.94), (-0.6, 7.4, 0.9)] {
        if let Some(p) = room.floor(Vec3::new(x, 0., z)) {
            sack(&mut sacks, p, long, super::flour_cloth(), &mut k.rng)?;
            drift(&mut sacks, p + Vec3::new(long * 0.62, 0., 0.1), [0.6, 0.42], 0.12, k.rng.next_u64(), meal())?;
        }
    }
    finish::cloth()?.apply_triplanar(&mut sacks)?;
    m.cloth.append_translated(&sacks, Vec3::ZERO)?;
    k.lay(m, vec![room.place()])?;
    flour(k, "meal_cellar", 9)
}

/// The boards of the old chute, out of the roof over the heap, and the light
/// that comes down with the meal.
fn chute(m: &mut Casting, room: &super::super::room::Room, k: &mut Works) -> EngineResult<()> {
    let (at, _, high) = HEAP;
    let c = at + Z * 1.1;
    let top = roof_over(room, c.x, c.z) + 0.8;
    let low = high + 0.55;
    for side in BOTH {
        for i in 0..3 {
            let off = (i as f32 - 1.) * 0.34;
            let short = k.rng.range([0., 0.45]);
            let tint = dimmed(oak(), k.rng.range([0.72, 1.]));
            beam(&mut m.enamel, c + Vec3::new(side * 0.62, low + short, off), c + Vec3::new(side * 0.62, top, off), 0.3, tint)?;
            beam(&mut m.enamel, c + Vec3::new(off, low + short * 0.7, side * 0.66), c + Vec3::new(off, top, side * 0.66), 0.28, dimmed(tint, 0.9))?;
        }
    }
    for (y, d) in [(low + 0.5, 0.), (low + 1.3, 0.02)] {
        for side in BOTH {
            beam(&mut m.bronze, c + Vec3::new(-0.86, y + d, side * 0.85), c + Vec3::new(0.86, y + d, side * 0.85), 0.08, iron())?;
            beam(&mut m.bronze, c + Vec3::new(side * 0.82, y + 0.1, -0.88), c + Vec3::new(side * 0.82, y + 0.1, 0.88), 0.08, iron())?;
        }
    }
    m.lamps.push((c + Vec3::new(0.4, low - 0.9, 2.2), rgb(255, 240, 212), 9., 13.));
    Ok(())
}

/// Second breakfast for one, behind the loft.
fn snug(k: &mut Works) -> EngineResult<()> {
    let room = k.room("millers_snug")?;
    let mut m = Casting::default();
    let mut posts = Mesh::new();
    for z in [-3.2f32, 0., 3.] {
        let high = 2.5;
        let p = Vec3::new(0., 1.4, z);
        let (Some(a), Some(b)) = (room.wall(p, -X, 12.), room.wall(p, X, 12.)) else { continue };
        let [l, r] = [a.x + 0.16, b.x - 0.16];
        for x in [l, r] {
            if !room.on_a_way(Vec3::new(x, 0., z), 2.2) {
                beam(&mut posts, Vec3::new(x, -0.2, z), Vec3::new(x, high, z), 0.28, oak())?;
            }
        }
        // The ribs follow the vault, in five straight pieces.
        let spot = |i: usize| {
            let x = l + (r - l) * i as f32 / 5.;
            let y = if i == 0 || i == 5 { high - 0.1 } else { roof_over(&room, x, z) - 0.12 };
            Vec3::new(x, y, z)
        };
        for i in 0..5 {
            beam(&mut m.enamel, spot(i), spot(i + 1), 0.26, dimmed(oak(), 0.86 + 0.05 * (i % 3) as f32))?;
        }
    }
    let table = Vec3::new(3., 0., -1.6);
    laid_table(&mut m, &mut posts, table)?;
    chair(&mut m, &mut posts, table + Vec3::new(0., 0., 1.35))?;
    if let Some(foot) = foot_along(&room, Vec3::new(-1.5, 1.2, 0.), -X, 0.75) {
        stove(&mut m, &room, foot.at)?;
    }
    if let Some(foot) = foot_along(&room, Vec3::new(0.6, 1.4, 0.), -Z, 0.24) {
        for (row, y) in [1.35f32, 2.05].into_iter().enumerate() {
            decking(&mut m.enamel, foot.at + Vec3::new(-1.6, y, 0.), foot.at + Vec3::new(1.6, y, 0.), 0.4, 0., oak(), &mut k.rng)?;
            for i in 0..8 {
                let p = foot.at + Vec3::new(-1.35 + 0.38 * i as f32, y + 0.05, 0.02 * (i % 3) as f32);
                let tint = [rgb(196, 132, 92), rgb(150, 168, 160), rgb(222, 206, 172)][(i + row) % 3];
                super::super::works::jar(&mut m.stone, p, 0.22 + 0.05 * ((i * 3 + row) % 4) as f32, false, tint)?;
            }
        }
    }
    standing_wood(&mut posts)?;
    k.show(posts, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// A round table with a lamp, a plate, a loaf and a pot of tea on it.
fn laid_table(m: &mut Casting, posts: &mut Mesh, at: Vec3) -> EngineResult<()> {
    let top = 0.84;
    turned(&mut m.enamel, at, [(top - 0.08, 0.7, 0.), (top - 0.06, 0.78, 0.), (top - 0.01, 0.78, 0.), (top, 0.74, 0.), (top, 0.01, 0.)], 20, oak())?;
    turned(posts, at, [(0.02, 0.3, 0.), (0.09, 0.3, 0.), (0.16, 0.1, 0.), (0.45, 0.13, 0.), (0.7, 0.08, 0.), (top - 0.07, 0.24, 0.)], 14, dimmed(oak(), 0.86))?;
    let on = |x: f32, z: f32| at + Vec3::new(x, top, z);
    let cream = rgb(236, 226, 202);
    turned(&mut m.lens, on(0., 0.4), [(0.003, 0.1, 0.), (0.012, 0.15, 0.), (0.028, 0.19, 0.), (0.02, 0.14, 0.), (0.016, 0.01, 0.)], 18, cream)?;
    // The pot, its lid and its spout.
    let pot = on(-0.42, -0.02);
    turned(&mut m.lens, pot, [(0.003, 0.08, 0.), (0.06, 0.14, 0.), (0.14, 0.13, 0.), (0.19, 0.07, 0.), (0.21, 0.02, 0.), (0.24, 0.02, 0.), (0.25, 0., 0.)], 16, rgb(150, 74, 52))?;
    beam(&mut m.lens, pot + Vec3::new(0.1, 0.08, 0.02), pot + Vec3::new(0.24, 0.19, 0.05), 0.04, rgb(150, 74, 52))?;
    hoop(&mut m.lens, pot + Vec3::new(-0.15, 0.12, 0.), X, Y, 0.06, 0.02, rgb(150, 74, 52))?;
    let mut loaf = Mesh::new();
    let l = on(0.36, -0.02);
    root(&mut loaf, [(l + Vec3::new(-0.2, 0.06, 0.02), 0.05), (l + Vec3::new(-0.08, 0.075, 0.), 0.1), (l + Vec3::new(0.08, 0.075, 0.), 0.1), (l + Vec3::new(0.2, 0.06, 0.03), 0.05)], 0.3, rgb(196, 134, 72))?;
    m.cloth.append_translated(&loaf, Vec3::ZERO)?;
    lantern(m, on(0.02, -0.34))?;
    m.lamps.push((at + Vec3::new(-0.3, 1.75, 0.2), rgb(255, 200, 132), 6., 10.));
    m.stops.push((at + Y * 0.42, Vec3::new(0.66, 0.42, 0.66)));
    Ok(())
}

/// A table lamp, lit.
pub(super) fn lantern(m: &mut Casting, foot: Vec3) -> EngineResult<()> {
    let brass = rgb(214, 158, 84);
    turned(&mut m.lens, foot, [(0.003, 0.09, 0.), (0.05, 0.07, 0.), (0.08, 0.05, 0.)], 12, brass)?;
    turned(&mut m.light, foot, [(0.08, 0.04, 0.), (0.15, 0.06, 0.), (0.24, 0.035, 0.)], 10, rgb(255, 206, 136))?;
    turned(&mut m.lens, foot, [(0.24, 0.06, 0.), (0.27, 0.05, 0.), (0.3, 0.015, 0.)], 12, brass)
}

/// The one good chair, red once.
fn chair(m: &mut Casting, posts: &mut Mesh, at: Vec3) -> EngineResult<()> {
    for x in BOTH {
        for z in BOTH {
            let p = at + Vec3::new(x * 0.28, 0., z * 0.27);
            let high = if z > 0. { 1.25 } else { 0.5 };
            beam(posts, p - Y * 0.04, p + Y * high + Z * if z > 0. { 0.1 } else { 0. }, 0.07, dimmed(oak(), 0.8))?;
        }
    }
    let red = rgb(168, 62, 48);
    add_turned_box(&mut m.cloth, at + Y * 0.52, [X, Y, Z], Vec3::new(0.31, 0.07, 0.29), red)?;
    let lean = Vec3::new(0., 0.99, 0.12).normalize();
    add_turned_box(&mut m.cloth, at + Vec3::new(0., 0.92, 0.27), [X, lean, X.cross(lean)], Vec3::new(0.27, 0.3, 0.05), dimmed(red, 0.9))?;
    m.stops.push((at + Y * 0.5, Vec3::new(0.32, 0.5, 0.34)));
    Ok(())
}

/// An iron stove on three feet, its pipe up through the vault.
fn stove(m: &mut Casting, room: &super::super::room::Room, at: Vec3) -> EngineResult<()> {
    for i in 0..3 {
        let d = Vec3::new((TAU * i as f32 / 3.).cos(), 0., (TAU * i as f32 / 3.).sin()) * 0.3;
        beam(&mut m.bronze, at + d - Y * 0.03, at + d * 0.9 + Y * 0.24, 0.07, iron())?;
    }
    turned(
        &mut m.bronze,
        at,
        [(0.2, 0.3, 0.), (0.24, 0.42, 0.), (0.32, 0.4, 0.), (0.9, 0.4, 0.), (0.95, 0.45, 0.), (1.02, 0.43, 0.), (1.1, 0.16, 0.)],
        16,
        iron(),
    )?;
    let top = roof_over(room, at.x, at.z) + 0.3;
    turned(&mut m.bronze, at, [(1.06, 0.12, 0.), (top - 0.8, 0.12, 0.), (top - 0.78, 0.15, 0.), (top - 0.68, 0.15, 0.), (top - 0.66, 0.12, 0.), (top, 0.12, 0.)], 12, dimmed(iron(), 0.8))?;
    // Its door, ajar on the embers.
    for y in [0.46f32, 0.58, 0.7] {
        beam(&mut m.light, at + Vec3::new(0.405, y, -0.13), at + Vec3::new(0.405, y, 0.13), 0.035, rgb(255, 132, 52))?;
    }
    m.lamps.push((at + Vec3::new(0.95, 0.7, 0.), rgb(255, 150, 78), 3., 5.));
    m.stops.push((at + Y * 0.55, Vec3::new(0.4, 0.55, 0.4)));
    Ok(())
}

/// Where the crew that brought the second millstone in kept their beer: the
/// tripod and tackle, and a stone that never went up.
fn haulers(k: &mut Works) -> EngineResult<()> {
    let room = k.room("haulers_shelf")?;
    let mut m = Casting::default();
    let mut posts = Mesh::new();
    let c = Vec3::new(0.7, 0., 2.6);
    let high = (roof_over(&room, c.x, c.z) - 0.5).min(4.2);
    let head = c + Y * high;
    for i in 0..3 {
        let a = TAU * (i as f32 / 3. + 0.08);
        let foot = c + Vec3::new(a.cos(), 0., a.sin()) * 1.45;
        let over = (head - foot).normalize();
        beam(&mut posts, foot - over * 0.15, head + over * 0.22, 0.17, dimmed(oak(), 0.9 + 0.06 * i as f32))?;
        m.stops.push((foot + Y * 0.8, Vec3::new(0.16, 0.8, 0.16)));
    }
    for i in 0..4 {
        hoop(&mut m.cloth, head - Y * (0.1 - 0.05 * i as f32), X, Z, 0.21 + 0.005 * (i % 2) as f32, 0.055, rgb(176, 146, 100))?;
    }
    // Block over block, the falls between them, the hook.
    let [upper, lower] = [high - 0.62, 1.35];
    for y in [upper, lower] {
        add_turned_box(&mut posts, c + Y * y, [X, Y, Z], Vec3::new(0.1, 0.19, 0.13), dimmed(oak(), 0.8))?;
        hoop(&mut m.bronze, c + Y * y, Y, Z, 0.21, 0.035, iron())?;
    }
    let mut falls = Mesh::new();
    rope(&mut falls, head - Y * 0.1, c + Y * (upper + 0.15), 0., 0.024)?;
    for x in [-0.06f32, 0., 0.06] {
        rope(&mut falls, c + Vec3::new(x, upper - 0.15, 0.02), c + Vec3::new(x, lower + 0.15, 0.02), 0., 0.018)?;
    }
    let coil_at = Vec3::new(-2.7, 0., 2.4);
    rope(&mut falls, c + Vec3::new(-0.1, upper - 0.1, 0.), coil_at + Vec3::new(0.3, 0.28, 0.), 0.35, 0.022)?;
    for i in 0..5 {
        hoop(&mut falls, coil_at + Y * (0.035 + 0.06 * i as f32), X, Z, 0.42 - 0.02 * (i % 2) as f32, 0.062, dimmed(rgb(176, 146, 100), 0.84 + 0.06 * (i % 3) as f32))?;
    }
    m.cloth.append_translated(&falls, Vec3::ZERO)?;
    hoop(&mut m.bronze, c + Y * (lower - 0.3), X, Y, 0.1, 0.04, iron())?;
    millstone(&mut m.stone, c - Y * 0.04, 0.98, 0.36)?;
    m.stops.push((c + Y * 0.18, Vec3::new(0.72, 0.18, 0.72)));
    m.stops.push((coil_at + Y * 0.16, Vec3::new(0.34, 0.16, 0.34)));
    lantern(&mut m, c + Vec3::new(0.45, 0.32, -0.5))?;
    m.lamps.push((c + Vec3::new(0.2, 1.5, -1.2), rgb(255, 200, 132), 5., 9.));
    standing_wood(&mut posts)?;
    k.show(posts, vec![room.place()]);
    k.lay(m, vec![room.place()])
}
