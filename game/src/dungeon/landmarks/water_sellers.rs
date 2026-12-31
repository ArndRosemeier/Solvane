//! The Caravan Pool Grotto: who sells the water, who keeps the lionesses,
//! who paints the wall, and what the old camp dug out and kept to itself.
//! (The flowstone, the spring's rim and the awnings are [`super::lairs`].)
use super::croc::hoard;
use super::forms::dimmed;
use super::hewn::{axes, block, stone_of, SPLIT};
use super::low_shift::{coil, hung, lamp};
use super::wild::nest;
use super::works::{cord, drift, jar, roof_over, rope, Works};
use super::*;

const BOTH: [f32; 2] = [-1., 1.];

fn plank() -> Color {
    rgb(158, 126, 90)
}

fn clay() -> Color {
    rgb(214, 142, 96)
}

fn pale() -> Color {
    rgb(236, 226, 204)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    toll_table(&mut k)?;
    keeper(&mut k)?;
    painter(&mut k)?;
    diggers(&mut k)?;
    basin(&mut k)?;
    silver(&mut k)?;
    Ok(k.art)
}

/// A board on two trestles, its top `half` wide and deep, 0.9 m over `at`.
fn table(m: &mut Casting, at: Vec3, along: Vec3, half: [f32; 2]) -> EngineResult<()> {
    let deep = along.cross(Y);
    for i in 0..3 {
        let c = at + Y * 0.9 + deep * (i as f32 - 1.) * half[1] * 0.67;
        add_turned_box(&mut m.enamel, c, [along, Y, deep], Vec3::new(half[0], 0.03, half[1] * 0.32), dimmed(plank(), 0.86 + 0.1 * i as f32))?;
    }
    for s in BOTH {
        let foot = at + along * s * half[0] * 0.78;
        for t in BOTH {
            beam(&mut m.enamel, foot + deep * t * half[1] * 0.9 - Y * 0.03, foot + deep * t * half[1] * 0.3 + Y * 0.88, 0.07, plank())?;
        }
        beam(&mut m.enamel, foot - deep * half[1] * 0.7 + Y * 0.32, foot + deep * half[1] * 0.7 + Y * 0.32, 0.055, dimmed(plank(), 0.8))?;
    }
    m.stops.push((at + Y * 0.46, Vec3::new(half[0] * 0.8, 0.46, half[0].min(half[1] * 2.))));
    Ok(())
}

/// Where one pays, just inside: a table, a bowl of silver, a ladle, and the
/// rope that used to be enough.
fn toll_table(k: &mut Works) -> EngineResult<()> {
    let room = k.room("camel_gate")?;
    let mut m = Casting::default();
    let at = room.floor(Vec3::new(4.6, 0., 1.4)).ok_or_else(|| bad("the toll table has no floor"))?;
    table(&mut m, at, Z, [1.05, 0.42])?;
    let top = at + Y * 0.93;
    turned(&mut m.bronze, top + Z * 0.55, [(0., 0.07, 0.), (0.03, 0.12, 0.), (0.1, 0.19, 0.), (0.11, 0.17, 0.), (0.05, 0.1, 0.)], 16, dimmed(iron(), 1.5))?;
    for _ in 0..16 {
        let off = Vec3::new(k.rng.range([-0.09, 0.09]), 0.08 + k.rng.range([0., 0.03]), 0.55 + k.rng.range([-0.09, 0.09]));
        turned(&mut m.bronze, top + off, [(0., 0.02, 0.), (0.005, 0.02, 0.)], 8, rgb(226, 226, 220))?;
    }
    for (z, h) in [(-0.7, 0.3), (-0.38, 0.24)] {
        jar(&mut m.stone, top + Z * z, h, false, dimmed(clay(), k.rng.range([0.8, 1.1])))?;
    }
    coil(&mut m, top + Z * 0.08 + X * 0.05, 0.2, 3)?;
    // Its cut end hangs over the edge.
    rope(&mut m.cloth, top + Z * 0.1 - X * 0.2 + Y * 0.05, top + Z * 0.16 - X * 0.47 - Y * 0.5, 0.05, 0.028)?;
    k.lay(m, vec![room.place()])
}

/// Between the spring and the den: beds for the lionesses, a hard one for
/// whoever feeds them, and the peg where the horn hangs.
fn keeper(k: &mut Works) -> EngineResult<()> {
    let room = k.room("keepers_hollow")?;
    let mut m = Casting::default();
    let feet = k.feet(&room, 13, 1.7, 2.7);
    let [bunk, ref beds @ ..] = feet[..] else { return Err(bad("the keeper's hollow has no wall free")) };
    for (i, foot) in beds.iter().step_by(2).take(3).enumerate() {
        nest(&mut m, foot.at, 1.35 - 0.08 * i as f32, 0.34, rgb(168, 136, 96), &mut k.rng)?;
    }
    let along = bunk.out.cross(Y);
    let at = bunk.at - bunk.out * 0.8;
    for s in BOTH {
        block(&mut m.stone, at + along * s * 0.75 + Y * 0.16, axes(20. * s), Vec3::new(0.2, 0.22, 0.34), pale(), SPLIT, &mut k.rng)?;
    }
    for i in 0..4 {
        let c = at + Y * 0.42 + bunk.out * (i as f32 - 1.5) * 0.2;
        add_turned_box(&mut m.enamel, c, [along, Y, along.cross(Y)], Vec3::new(1.05, 0.032, 0.092), dimmed(plank(), k.rng.range([0.75, 1.])))?;
    }
    drift(&mut m.cloth, at + Y * 0.45, [0.9, 0.34], 0.1, 5941, [rgb(196, 160, 112), rgb(138, 104, 70)])?;
    m.stops.push((at + Y * 0.24, Vec3::new(0.75, 0.24, 0.75)));
    // The post with the second horn: the first one is on the belt.
    let post = bunk.at + along * 1.75 - bunk.out * 0.4;
    beam(&mut m.enamel, post - Y * 0.2, post + Y * 2.1, 0.12, plank())?;
    beam(&mut m.enamel, post + Y * 1.8, post + Y * 1.86 + bunk.out * 0.34, 0.05, plank())?;
    let hangs = post + Y * 1.86 + bunk.out * 0.28;
    let horn = [(0., 0.075), (0.16, 0.062), (0.32, 0.045), (0.46, 0.026), (0.55, 0.012)];
    let path = horn.map(|(t, r): (f32, f32)| (hangs - Y * (0.2 + 0.4 * (t * 2.6).sin()) + along * (t - 0.24), r));
    root(&mut m.stone, path, 0.1, rgb(238, 222, 184))?;
    for i in [0, 3] {
        cord(&mut m.cloth, hangs, path[i].0, [0., 0.012], rgb(96, 62, 40))?;
    }
    m.stops.push((post + Y, Vec3::new(0.12, 1., 0.12)));
    let hook = bunk.at + bunk.out * 1.6;
    let roof = roof_over(&room, hook.x, hook.z);
    hung(&mut m, hook.with_y(roof + 0.1), (roof - 2.7).max(0.1), (10., 10.))?;
    k.lay(m, vec![room.place()])
}

/// The corner of whoever sold the water before there was a price: her
/// jars, her cups, her pots of paint.
fn painter(k: &mut Works) -> EngineResult<()> {
    let room = k.room("painted_shrine")?;
    let home = room.place().to_matrix().inverse();
    let here = |x: f32, z: f32| {
        let p = home.transform_point3(Vec3::new(x, 96., z));
        room.floor(p.with_y(0.)).ok_or_else(|| bad("the water seller has lost her floor"))
    };
    let along = home.transform_vector3(X);
    let mut m = Casting::default();
    let shelf = here(3938.2, 72.7)?;
    table(&mut m, shelf, along, [1.25, 0.36])?;
    // Seven cups; the last one stands by itself.
    for i in 0..7 {
        let off = -1.05 + 0.2 * i as f32 + if i == 6 { 0.28 } else { 0. };
        let foot = shelf + Y * 0.93 + along * off;
        let glaze = if i == 6 { rgb(96, 168, 172) } else { dimmed(clay(), 1. - 0.04 * i as f32) };
        turned(&mut m.stone, foot, [(0., 0.05, 0.), (0.02, 0.045, 0.), (0.1, 0.066, 0.), (0.13, 0.07, 0.), (0.12, 0.058, 0.), (0.04, 0.03, 0.)], 14, glaze)?;
    }
    let paints = [rgb(170, 56, 38), rgb(222, 178, 92), rgb(52, 40, 34)];
    for (i, tint) in paints.into_iter().enumerate() {
        let foot = shelf + Y * 0.93 + along * (0.62 + 0.2 * i as f32) + along.cross(Y) * 0.1;
        turned(&mut m.stone, foot, [(0., 0.07, 0.), (0.09, 0.08, 0.), (0.095, 0.06, 0.)], 12, clay())?;
        turned(&mut m.cloth, foot + Y * 0.082, [(0., 0.062, 0.), (0.004, 0.03, 0.)], 12, tint)?;
    }
    for (x, z, h) in [(3935.3, 72.4, 1.05), (3934.4, 71.5, 0.8), (3941.4, 72.5, 1.1), (3942.3, 71.7, 0.7)] {
        let foot = here(x, z)?;
        jar(&mut m.stone, foot, h, false, dimmed(clay(), k.rng.range([0.72, 1.08])))?;
        m.stops.push((foot + Y * h * 0.5, Vec3::new(h * 0.3, h * 0.5, h * 0.3)));
    }
    lamp(&mut m, shelf + Y * 0.93 + along * 1.12 - along.cross(Y) * 0.08, true)?;
    m.lamps.push((shelf + Y * 1.35 + along * 0.6, rgb(255, 204, 140), 7., 8.));
    k.lay(m, vec![room.place()])
}

/// The Concord's culvert, where the camp's diggers sat for two summers.
fn diggers(k: &mut Works) -> EngineResult<()> {
    let room = k.room("diggers_rest")?;
    let mut m = Casting::default();
    // Opposite their chest and what they cut into the wall.
    let mut feet = k.feet(&room, 14, 0.75, 2.4);
    feet.retain(|f| f.at.x < 0.);
    let [heap, bench, ..] = feet[..] else { return Err(bad("the diggers have nowhere to sit")) };
    drift(&mut m.cloth, heap.at - Y * 0.04, [1.1, 0.95], 0.62, 594, [rgb(150, 122, 88), rgb(112, 92, 70)])?;
    m.stops.push((heap.at + Y * 0.22, Vec3::new(0.6, 0.22, 0.6)));
    // Two shovels, left standing: they meant to go on after the meal.
    for s in BOTH {
        let foot = heap.at + heap.out.cross(Y) * s * 0.34 + Y * 0.25;
        let tip = foot + Y * 1.35 + heap.out * 0.1 * s + heap.out.cross(Y) * 0.16 * s;
        beam(&mut m.enamel, foot, tip, 0.045, plank())?;
        beam(&mut m.enamel, tip - heap.out.cross(Y) * 0.14, tip + heap.out.cross(Y) * 0.14, 0.04, plank())?;
    }
    let along = bench.out.cross(Y);
    for s in BOTH {
        block(&mut m.stone, bench.at + along * s * 0.7 + Y * 0.17, axes(9. * s), Vec3::new(0.2, 0.24, 0.22), rgb(206, 200, 184), SPLIT, &mut k.rng)?;
    }
    add_turned_box(&mut m.enamel, bench.at + Y * 0.44, [along, Y, along.cross(Y)], Vec3::new(1., 0.035, 0.24), dimmed(plank(), 0.8))?;
    m.stops.push((bench.at + Y * 0.24, Vec3::new(0.6, 0.24, 0.4)));
    lamp(&mut m, bench.at + Y * 0.475 + along * 0.6, true)?;
    m.lamps.push((bench.at + Y * 1.1 + bench.out * 0.3, rgb(255, 196, 128), 7., 9.));
    k.lay(m, vec![room.place()])
}

/// Where the water stood until it stopped: a ring of pale stone round
/// nothing, and a cup on every seat.
fn basin(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dry_basin")?;
    let mut m = Casting::default();
    let mut rim = Mesh::new();
    for i in 0..7 {
        let a = TAU * (i as f32 + 0.5) / 7.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let p = out * 3.6;
        if room.on_a_way(p, 2.4) {
            continue;
        }
        let Some(foot) = room.floor(p) else { continue };
        let c = foot + Y * 0.2;
        block(&mut rim, c, [out.cross(Y), Y, out], Vec3::new(0.62, 0.26, 0.34), pale(), SPLIT, &mut k.rng)?;
        m.stops.push((c, Vec3::new(0.5, 0.26, 0.4)));
        jar(&mut m.stone, foot + Y * 0.45, 0.24, i == 2, dimmed(clay(), k.rng.range([0.6, 0.9])))?;
    }
    // Salt, in the shape of the water.
    let mid = room.floor(Vec3::ZERO).ok_or_else(|| bad("the dry basin has no floor"))?;
    drift(&mut m.cloth, mid - Y * 0.05, [2.6, 2.4], 0.17, 290, [rgb(246, 246, 240), rgb(206, 214, 214)])?;
    stone_of("travertine_floor", 3., &mut rim)?;
    k.show(rim, vec![room.place()]);
    m.lamps.push((Y * 2.4, rgb(150, 206, 232), 9., 11.));
    k.lay(m, vec![room.place()])
}

/// A year of silver at one a cup.
fn silver(k: &mut Works) -> EngineResult<()> {
    let room = k.room("silver_hole")?;
    let mut m = Casting::default();
    let coin = [rgb(232, 234, 232), rgb(150, 156, 160)];
    for (x, z, half, high) in [(-1.9, -1.2, [1., 0.85], 0.42), (0.2, -2.3, [0.8, 0.62], 0.28), (2.2, 0.9, [0.62, 0.7], 0.2)] {
        if let Some(at) = room.floor(Vec3::new(x, 0., z)) {
            hoard(&mut m, at, half, high, coin, &mut k.rng)?;
        }
    }
    m.lamps.push((Y * 2.2, rgb(226, 232, 255), 7., 8.));
    k.lay(m, vec![room.place()])
}
