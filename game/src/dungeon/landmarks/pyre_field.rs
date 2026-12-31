//! The Pyre-Field Catacombs beyond their shelves: the room where the shrouds
//! are sewn, the ward of those who were not dead yet, a lodger's hole behind
//! the shelves, the dyers' own cellar, and the hall Sexton Grieve still digs.
//! (Shelves, lamps and the fallen floor are forms of their own, in `graves`.)
use super::bel_khaz::bench;
use super::bellkeeper::candles;
use super::forms::{dimmed, lathe};
use super::hewn::{axes, block, stone_of, SAWN, SPLIT};
use super::room::Room;
use super::works::{cord, decking, drift, Loose, Works};
use super::*;
use crate::dungeon::weather;
use solvane_areas::noise::{fbm2, Rng};

/// How far the dye stands under the rim of a vat, and the rim over the floor.
const RIM_M: f32 = 1.05;
/// What the graves are dug in, and the stone at their heads.
const SOIL: (&str, f32) = ("trodden_earth", 2.2);
const HEADSTONES: (&str, f32) = ("limestone", 2.4);

fn lime() -> Color {
    rgb(216, 204, 186)
}

fn pine() -> Color {
    rgb(176, 138, 96)
}

fn linen() -> Color {
    rgb(226, 214, 190)
}

/// Ashbury blue: what the village was famous for.
fn blue() -> Color {
    rgb(44, 74, 158)
}

fn earth() -> [Color; 2] {
    [rgb(150, 122, 96), rgb(92, 74, 58)]
}

fn candle_light() -> Color {
    rgb(255, 196, 120)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    linen_room(&mut k)?;
    lodger(&mut k)?;
    ward(&mut k)?;
    dye_cellar(&mut k)?;
    den(&mut k)?;
    dug_floor(&mut k)?;
    own_grave(&mut k)?;
    Ok(k.art)
}

fn lay(k: &mut Works, room: &Room, mut m: Casting) -> EngineResult<()> {
    if m.cloth.face_count() > 0 {
        weather::canvas().apply_triplanar(&mut m.cloth)?;
    }
    k.lay(m, vec![room.place()])
}

/// The floor under a spot of the room.
fn floor(room: &Room, x: f32, z: f32) -> EngineResult<Vec3> {
    room.floor(Vec3::new(x, 0., z)).ok_or_else(|| bad(format!("nothing to stand on at {x}, {z}")))
}

/// Earth heaped over `half` metres across and along, as high as `high` says at
/// a spot from its middle; the rim lies under the floor.
fn heap(m: &mut Mesh, at: Vec3, half: [f32; 2], seed: u64, high: impl Fn(Vec2) -> f32) -> EngineResult<()> {
    let n = half.map(|h| (h * 2. / 0.16).ceil() as usize);
    let mut ids = Vec::with_capacity((n[0] + 1) * (n[1] + 1));
    for j in 0..=n[1] {
        for i in 0..=n[0] {
            let p = Vec2::new(i as f32 / n[0] as f32 * 2. - 1., j as f32 / n[1] as f32 * 2. - 1.) * Vec2::from(half);
            let rim = i == 0 || j == 0 || i == n[0] || j == n[1];
            let clods = fbm2(seed, p.x * 3.1, p.y * 3.1, 3) * 0.09;
            let y = if rim { -0.1 } else { high(p) + clods };
            let id = m.add_point(at + Vec3::new(p.x, y, p.y))?;
            let t = (0.5 + fbm2(seed ^ 11, p.x * 1.4, p.y * 1.4, 3)).clamp(0., 1.);
            m.set_point_color(id, earth()[0].lerp(earth()[1], t))?;
            ids.push(id);
        }
    }
    let row = n[0] + 1;
    for j in 0..n[1] {
        for i in 0..n[0] {
            let a = j * row + i;
            m.add_quad(ids[a], ids[a + row], ids[a + row + 1], ids[a + 1])?;
        }
    }
    Ok(())
}

/// One grave filled in and patted round, its head to +z.
fn mound(m: &mut Mesh, at: Vec3, high: f32, seed: u64) -> EngineResult<()> {
    const HALF: [f32; 2] = [0.62, 1.2];
    heap(m, at, HALF, seed, |p| {
        let (u, v) = (p.x / HALF[0], p.y / HALF[1]);
        high * ((1. - u * u).max(0.) * (1. - v.powi(6)).max(0.)).powf(0.6) - 0.05
    })
}

/// Hands over what was heaped up and what stands at its head.
fn show_earth(k: &mut Works, room: &Room, mut soil: Mesh) -> EngineResult<()> {
    soil.smooth_normals(70.);
    stone_of(SOIL.0, SOIL.1, &mut soil)?;
    k.show(soil, vec![room.place()]);
    Ok(())
}

fn show_stones(k: &mut Works, room: &Room, mut stones: Mesh) -> EngineResult<()> {
    stone_of(HEADSTONES.0, HEADSTONES.1, &mut stones)?;
    k.show(stones, vec![room.place()]);
    Ok(())
}

/// Cloth that hangs from the line between `a` and `b` in folds.
fn hanging(m: &mut Mesh, a: Vec3, b: Vec3, drop: f32, seed: f32, tint: Color) -> EngineResult<()> {
    const N: [usize; 2] = [16, 7];
    let out = (b - a).normalize().cross(Y);
    let at = |i: usize, j: usize, side: f32| {
        let (u, v) = (i as f32 / N[0] as f32, j as f32 / N[1] as f32);
        let fold = (u * 17. + seed).sin() * 0.05 + (u * 7.3 + seed * 2.1).sin() * 0.05;
        let hem = 1. + 0.05 * (u * 9. + seed).sin();
        a.lerp(b, u) - Y * (v * drop * hem) + out * (fold * (0.3 + v) + side * 0.006)
    };
    for side in BOTH {
        let mut rows: Vec<Vec<PointId>> = vec![];
        for j in 0..=N[1] {
            let row = (0..=N[0]).map(|i| {
                let id = m.add_point(at(i, j, side))?;
                let deep = 0.82 + 0.18 * (i as f32 * 1.06 + seed).sin();
                m.set_point_color(id, dimmed(tint, deep * (1. - 0.12 * j as f32 / N[1] as f32)))?;
                Ok(id)
            });
            rows.push(row.collect::<EngineResult<_>>()?);
        }
        for j in 0..N[1] {
            for i in 0..N[0] {
                let q = [rows[j][i], rows[j + 1][i], rows[j + 1][i + 1], rows[j][i + 1]];
                if side > 0. {
                    m.add_quad(q[0], q[1], q[2], q[3])?;
                } else {
                    m.add_quad(q[3], q[2], q[1], q[0])?;
                }
            }
        }
    }
    Ok(())
}

/// A bolt of cloth, lying along x.
fn bolt(m: &mut Mesh, mid: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let round = [(-0.46, 0.012, 0.), (-0.46, r * 0.5, 0.), (-0.45, r, 0.), (0.45, r, 0.), (0.46, r * 0.5, 0.), (0.46, 0.012, 0.)];
    lathe(m, mid, [X, Y], &round, 12, |i| dimmed(tint, 0.88 + 0.04 * (i % 4) as f32))
}

/// Where the shrouds are cut and sewn: somebody lies on the table, sewn up to
/// the chest, and the bolts of linen are stacked against the way down.
fn linen_room(k: &mut Works) -> EngineResult<()> {
    let room = k.room("linen_room")?;
    let mut m = Casting::default();
    let table = floor(&room, -5.7, -0.6)?;
    bench(&mut m, table, Z, [1.3, 0.5], &mut k.rng)?;
    m.sleeper(table + Y * 0.81, 1.85, &mut k.rng)?;
    hanging(&mut m.cloth, table + Vec3::new(0.52, 0.8, 1.2), table + Vec3::new(0.52, 0.8, -0.2), 0.62, 1.3, linen())?;
    candles(&mut m, table + Vec3::new(-0.36, 0.8, 1.1), 3, k)?;
    m.lamps.push((table + Vec3::new(0.2, 1.7, 0.9), candle_light(), 9., 8.));
    for (x, z) in [(-3.6, 5.7), (3.4, 5.7), (3.6, -5.9), (0.6, -5.9)] {
        let foot = floor(&room, x, z)?;
        for s in BOTH {
            for t in BOTH {
                beam(&mut m.enamel, foot + Vec3::new(s * 1.05, -0.05, t * 0.3), foot + Vec3::new(s * 1.05, 1.95, t * 0.3), 0.1, pine())?;
            }
        }
        for (n, y) in [0.25, 0.95, 1.65].into_iter().enumerate() {
            decking(&mut m.enamel, foot + X * -1.1 + Y * y, foot + X * 1.1 + Y * y, 0.7, 0., pine(), &mut k.rng)?;
            for i in 0..4 {
                if k.rng.f32() < 0.2 {
                    continue;
                }
                let p = foot + Vec3::new(if i % 2 == 0 { -0.52 } else { 0.5 }, y + 0.19 + 0.02 * (i / 2) as f32, if i < 2 { -0.16 } else { 0.17 });
                // One bolt in the whole room is blue.
                let tint = if n == 1 && i == 1 && x > 3.5 { blue() } else { dimmed(linen(), k.rng.range([0.74, 1.])) };
                bolt(&mut m.cloth, p, 0.15, tint)?;
            }
        }
        m.stops.push((foot + Y * 0.95, Vec3::new(1.1, 0.95, 0.38)));
    }
    // Finished ones hang from a line, waiting for somebody.
    for (x, z) in [(-7., -3.9), (-7., 3.4)] {
        let (a, b) = (Vec3::new(x + 0.2, 3.1, z), Vec3::new(x + 3.8, 3.1, z));
        cord(&mut m.cloth, a - X * 1.4 + Y * 0.12, b, [0., 0.02], rgb(120, 104, 84))?;
        let peg = b.with_y(super::works::roof_over(&room, b.x, b.z) + 0.1);
        cord(&mut m.cloth, b, peg, [0., 0.02], rgb(120, 104, 84))?;
        for i in 0..2 {
            let from = a + X * (0.15 + 1.8 * i as f32);
            hanging(&mut m.cloth, from, from + X * 1.45, 1.75, 0.7 * i as f32 + z, dimmed(linen(), 0.9))?;
        }
    }
    lay(k, &room, m)
}

/// Whoever is not dead and lives behind the shelves: a bed of other people's
/// linen, a candle, and boots that do not match.
fn lodger(k: &mut Works) -> EngineResult<()> {
    let room = k.room("still_shelf")?;
    let mut m = Casting::default();
    let bed = floor(&room, 2., 3.7)?;
    decking(&mut m.enamel, bed + X * -1.15 + Y * 0.5, bed + X * 1.15 + Y * 0.5, 0.95, 0., pine(), &mut k.rng)?;
    for s in BOTH {
        block(&mut m.stone, bed + X * s * 0.9 + Y * 0.2, axes(0.), Vec3::new(0.14, 0.27, 0.42), lime(), SPLIT, &mut k.rng)?;
    }
    drift(&mut m.cloth, bed + Y * 0.49, [1.1, 0.42], 0.22, 5, [linen(), dimmed(linen(), 0.7)])?;
    drift(&mut m.cloth, bed + Vec3::new(0.78, 0.6, 0.), [0.28, 0.32], 0.2, 9, [blue(), dimmed(blue(), 0.6)])?;
    hanging(&mut m.cloth, bed + Vec3::new(-1., 0.55, -0.49), bed + Vec3::new(0.7, 0.55, -0.49), 0.4, 2.2, dimmed(blue(), 1.2))?;
    m.stops.push((bed + Y * 0.3, Vec3::new(1.15, 0.3, 0.48)));
    let stool = floor(&room, -0.2, 3.9)?;
    block(&mut m.stone, stool + Y * 0.2, axes(14.), Vec3::new(0.26, 0.24, 0.26), lime(), SPLIT, &mut k.rng)?;
    m.stops.push((stool + Y * 0.2, Vec3::new(0.24, 0.24, 0.24)));
    candles(&mut m, stool + Y * 0.44, 2, k)?;
    m.lamps.push((stool + Vec3::new(0.1, 1.2, -0.3), candle_light(), 9., 8.));
    for (x, shade, tall) in [(0.62, rgb(92, 62, 42), 0.3), (0.95, rgb(48, 44, 42), 0.42)] {
        let boot = floor(&room, x, 2.8)?;
        add_turned_box(&mut m.cloth, boot + Y * 0.05 - Z * 0.07, axes(6.), Vec3::new(0.05, 0.05, 0.15), shade)?;
        add_turned_box(&mut m.cloth, boot + Y * (tall * 0.5) + Z * 0.04, axes(6.), Vec3::new(0.055, tall * 0.5, 0.06), dimmed(shade, 1.1))?;
    }
    lay(k, &room, m)
}

/// A mask with a long beak on a peg, looking along `out`.
fn mask(m: &mut Casting, peg: Vec3, out: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let c = dimmed(rgb(118, 92, 68), rng.range([0.7, 1.1]));
    lathe(&mut m.cloth, peg, [out, Y], &[(0., 0.13, 0.), (0.07, 0.125, 0.), (0.12, 0.075, 0.), (0.13, 0.05, 0.)], 12, |_| c)?;
    lathe(&mut m.cloth, peg - Y * 0.03, [(out - Y * 0.28).normalize(), Y], &[(0.09, 0.066, 0.), (0.24, 0.04, 0.), (0.36, 0.006, 0.)], 10, |_| dimmed(c, 0.85))?;
    let side = out.cross(Y);
    for s in BOTH {
        lathe(&mut m.lens, peg + out * 0.1 + side * s * 0.058 + Y * 0.045, [out, Y], &[(0., 0.036, 0.), (0.018, 0.032, 0.), (0.024, 0.004, 0.)], 10, |_| rgb(70, 96, 92))?;
    }
    Ok(())
}

/// The ward of the Not Yet: cots in two rows, and on the pegs by the wall the
/// masks of those who shut the door.
fn ward(k: &mut Works) -> EngineResult<()> {
    let room = k.room("ward")?;
    let mut m = Casting::default();
    let cots = [(-5.2, -4.7), (-1.8, -4.7), (1.6, -4.7), (5., -4.7), (-5.2, 4.7), (2.8, 4.7)];
    for (i, (x, z)) in cots.into_iter().enumerate() {
        let foot = floor(&room, x, z)?;
        let (a, b) = (foot - Z * 1.05 + Y * 0.5, foot + Z * 1.05 + Y * 0.5);
        decking(&mut m.enamel, a, b, 0.95, 0.08, dimmed(pine(), 0.75), &mut k.rng)?;
        for (end, up) in [(a, if z < 0. { 0.42 } else { 0.05 }), (b, if z < 0. { 0.05 } else { 0.42 })] {
            for s in BOTH {
                beam(&mut m.enamel, end.with_y(foot.y - 0.05) + X * s * 0.44, end + X * s * 0.44 + Y * up, 0.09, dimmed(pine(), 0.6))?;
            }
            beam(&mut m.enamel, end - X * 0.44 + Y * (up - 0.05), end + X * 0.44 + Y * (up - 0.05), 0.08, dimmed(pine(), 0.65))?;
        }
        if i % 3 == 1 {
            // This one never got up.
            m.sleeper(foot + Y * 0.53, 1.8, &mut k.rng)?;
        } else {
            drift(&mut m.cloth, foot + Y * 0.5, [0.42, 0.95], 0.13, i as u64 + 20, [dimmed(linen(), 0.85), rgb(140, 124, 104)])?;
        }
        m.stops.push((foot + Y * 0.28, Vec3::new(0.48, 0.28, 1.08)));
    }
    for i in 0..5 {
        let from = Vec3::new(4., 1.75, -2.4 + 1.2 * i as f32);
        if let Some(p) = room.wall(from, X, 6.) {
            beam(&mut m.enamel, p + X * 0.1, p - X * 0.12, 0.05, pine())?;
            if i != 3 {
                mask(&mut m, p - X * 0.1 - Y * 0.08, -X, &mut k.rng)?;
            }
        }
    }
    let table = floor(&room, 5.4, 0.9)?;
    candles(&mut m, table, 3, k)?;
    m.lamps.push((table + Vec3::new(-0.3, 1.1, 0.), candle_light(), 8., 8.));
    lay(k, &room, m)
}

/// Staves, three hoops, and dye to a hand under the rim.
fn vat(m: &mut Casting, at: Vec3, r: f32, tint: Color) -> EngineResult<()> {
    let staves = [(-0.04, r * 0.9, 0.), (RIM_M, r, 0.), (RIM_M + 0.02, r - 0.03, 0.), (RIM_M, r - 0.09, 0.), (0.7, r - 0.11, 0.)];
    lathe(&mut m.enamel, at, [Y, X], &staves, 26, |i| dimmed(rgb(132, 104, 80), 0.72 + 0.09 * ((i * 7) % 4) as f32))?;
    for (y, t) in [(0.16, 0.918), (0.55, 0.95), (0.93, 0.988)] {
        hoop(&mut m.bronze, at + Y * y, X, Z, r * t + 0.015, 0.05, dimmed(iron(), 1.2))?;
    }
    lathe(&mut m.lens, at, [Y, X], &[(0.84, r - 0.06, 0.), (0.842, r * 0.5, 0.), (0.846, 0.01, 0.)], 26, |_| tint)?;
    m.stops.push((at + Y * RIM_M * 0.5, Vec3::new(r * 0.8, RIM_M * 0.5, r * 0.8)));
    Ok(())
}

/// Where the blue came from: four vats that have not dried, and cloth on the
/// poles that has.
fn dye_cellar(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dye_cellar")?;
    let mut m = Casting::default();
    let deep = [rgb(24, 46, 150), rgb(34, 66, 176), rgb(20, 38, 120), rgb(58, 96, 196)];
    for (i, (x, z)) in [(5.7, -5.8), (6., -1.9), (-6., -0.6), (5.9, 7.)].into_iter().enumerate() {
        let at = floor(&room, x, z)?;
        vat(&mut m, at, [1.35, 1.5, 1.6, 1.25][i], deep[i])?;
        m.lamps.push((at + Y * 1.9 - X * x.signum() * 0.5, rgb(150, 178, 240), 2.4, 6.));
        // What ran over the rim, and where they walked in it.
        for n in 0..5 {
            let a = n as f32 * 1.7 + i as f32;
            let p = at + Vec3::new(a.sin(), 0., a.cos()) * (1.75 + 0.2 * (n % 3) as f32);
            if room.floor(p).is_some_and(|f| (f.y - at.y).abs() < 0.05) {
                lathe(&mut m.lens, p, [Y, X], &[(0.004, 0.3 + 0.06 * (n % 3) as f32, 0.), (0.012, 0.2, 0.), (0.014, 0.01, 0.)], 11, |_| dimmed(deep[i], 0.7))?;
            }
        }
    }
    // The paddle still stands in the biggest.
    let big = floor(&room, -6., -0.6)?;
    beam(&mut m.enamel, big + Vec3::new(0.5, 0.6, 0.3), big + Vec3::new(-0.55, 2.5, -0.35), 0.07, pine())?;
    for (n, z) in [-4., 1.6, 5.2].into_iter().enumerate() {
        let from = Vec3::new(0., 3.55, z);
        let (Some(a), Some(b)) = (room.wall(from, -X, 12.), room.wall(from, X, 12.)) else { continue };
        beam(&mut m.enamel, a - X * 0.1, b + X * 0.1, 0.11, dimmed(pine(), 0.8))?;
        let mut x = a.x + 0.7;
        while x + 1.5 < b.x - 0.4 {
            let mid = x + 0.75;
            // Over the way they are short enough to walk under.
            let drop = if mid.abs() < 2.8 { 0.95 } else { 1.7 };
            if k.rng.f32() < 0.8 {
                let tint = blue().lerp(rgb(110, 146, 214), k.rng.f32() * 0.8);
                hanging(&mut m.cloth, Vec3::new(x, 3.5, z), Vec3::new(x + 1.35, 3.5, z), drop * k.rng.range([0.85, 1.1]), n as f32 * 2. + x, tint)?;
            }
            x += 1.7;
        }
    }
    let shelf = floor(&room, -5.6, 6.8)?;
    bench(&mut m, shelf, X, [1.2, 0.42], &mut k.rng)?;
    for i in 0..4 {
        bolt(&mut m.cloth, shelf + Vec3::new(-0.55 + 1. * (i % 2) as f32, 0.96 + 0.27 * (i / 2) as f32, 0.04), 0.14, blue().lerp(rgb(150, 176, 226), 0.25 * i as f32))?;
    }
    candles(&mut m, shelf + Vec3::new(1.05, 0.8, -0.2), 2, k)?;
    m.lamps.push((shelf + Vec3::new(0.8, 1.9, -0.6), candle_light(), 10., 10.));
    lay(k, &room, m)
}

/// Where the soot-hounds came through the wall: ash trodden in from the
/// fields, a bed scraped together in it, and what still smoulders under them.
fn den(k: &mut Works) -> EngineResult<()> {
    let room = k.room("den")?;
    let line = [[1.1, -0.1], [0.45, 0.05], [0.05, 0.3]];
    let _ = Loose { stone: ("cinder_field", 2.6), tints: [rgb(236, 226, 214), rgb(164, 154, 146)], deep: [0.1, -0.06, 0.24], waves: 0.36, line: &line }.over(k, &room)?;
    let mut soil = Mesh::new();
    let bed = floor(&room, -2.6, 0.4)?;
    // A ring with a hollow in it, as a dog turns itself one.
    heap(&mut soil, bed, [2.1, 1.8], 21, |p| {
        let r = (p / Vec2::new(1.9, 1.6)).length();
        0.46 * (-((r - 0.62) / 0.2).powi(2)).exp() - 0.12 * engine::ease::smoothstep(0.8, 1., r)
            + 0.1 * (1. - r).max(0.)
    })?;
    show_earth(k, &room, soil)?;
    let mut m = Casting::default();
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let p = bed + Vec3::new(a.sin(), 0., a.cos()) * (0.13 * (i as f32).sqrt() + 0.05);
        let r = k.rng.range([0.05, 0.1]);
        let ember = [(0.12, r, 0.), (0.12 + r, r * 0.8, 0.), (0.14 + r * 1.3, 0.01, 0.)];
        lathe(&mut m.lens, p, [Y, X], &ember, 6, |_| dimmed(rgb(255, 104, 34), 0.4 + 0.6 * ((i * 5) % 3) as f32 / 2.))?;
    }
    m.lamps.push((bed + Y * 1.1, rgb(255, 132, 62), 8., 8.));
    lay(k, &room, m)
}

/// A stone for one grave, its face to -z when `side` is 1.
fn headstone(m: &mut Casting, stones: &mut Mesh, foot: Vec3, big: f32, rng: &mut Rng) -> EngineResult<()> {
    let lean = axes(rng.range([-4., 4.]));
    let c = dimmed(lime(), rng.range([0.62, 0.95]));
    block(stones, foot + Y * 0.36 * big, lean, Vec3::new(0.33, 0.42, 0.085) * big, c, SAWN, rng)?;
    block(stones, foot + Y * 0.84 * big, lean, Vec3::new(0.22, 0.09, 0.08) * big, dimmed(c, 1.04), SAWN, rng)?;
    m.stops.push((foot + Y * 0.45 * big, Vec3::new(0.32, 0.47, 0.09) * big));
    Ok(())
}

/// Forty graves in straight rows, every one of them neat. One is open, and
/// its stone has no name yet.
fn dug_floor(k: &mut Works) -> EngineResult<()> {
    let room = k.room("dug_floor")?;
    let mut m = Casting::default();
    let (mut soil, mut stones) = (Mesh::new(), Mesh::new());
    // Bare flags where he walks: up the middle, and across to the dyers' way.
    let aisle = [[0., -1.1], [0., 0.], [-1.1, 0.], [0., 0.], [0., 1.1]];
    let _ = Loose { stone: SOIL, tints: earth(), deep: [0.05, -0.08, 0.12], waves: 0.3, line: &aisle }.over(k, &room)?;
    let pit = Vec3::new(-5., 0., 5.5);
    let mut lit = 0;
    for side in BOTH {
        for (row, z) in [-11.4, -6.4, 5.4, 10.4].into_iter().enumerate() {
            for i in 0..5 {
                let p = Vec3::new(side * (4.6 + 2.6 * i as f32), 0., z);
                if room.on_a_way(p, 1.2) || (p - pit).length() < 2.7 {
                    continue;
                }
                let Some(foot) = room.floor(p) else { continue };
                if room.air(p + Z * 1.6 + Y) <= 0. || room.air(p - Z * 1.6 + Y) <= 0. {
                    continue;
                }
                let seed = (row * 10 + i) as u64 + if side > 0. { 100 } else { 0 };
                mound(&mut soil, foot, k.rng.range([0.34, 0.46]), seed)?;
                headstone(&mut m, &mut stones, foot + Z * 1.42, 1., &mut k.rng)?;
                if (row + i) % 3 == 0 {
                    candles(&mut m, foot + Z * 1.42 + Y * 0.93, 1, k)?;
                    if lit % 2 == 0 {
                        m.lamps.push((foot + Z * 1.1 + Y * 1.7, candle_light(), 6., 7.));
                    }
                    lit += 1;
                }
            }
        }
    }
    // The open one: no deeper than the flags he lifted, its earth banked all round.
    let at = room.floor(pit).ok_or_else(|| bad("the open grave has no floor"))?;
    heap(&mut soil, at, [1.5, 2.], 77, |p| {
        let out = Vec2::new((p.x.abs() - 0.5).max(0.), (p.y.abs() - 1.05).max(0.)).length();
        let bank = (-((out - 0.42) / 0.24).powi(2)).exp();
        0.1 + 0.42 * bank - 0.2 * engine::ease::smoothstep(0.7, 0.95, out)
    })?;
    headstone(&mut m, &mut stones, room.floor(pit + Z * 2.05).ok_or_else(|| bad("the open grave has no head"))?, 1.15, &mut k.rng)?;
    let edge = room.floor(pit - X * 1.95).ok_or_else(|| bad("the open grave has no side"))?;
    decking(&mut m.enamel, edge - Z * 1.6 + Y * 0.03, edge + Z * 1.6 + Y * 0.03, 0.5, 0., pine(), &mut k.rng)?;
    m.lamps.push((edge + Y * 1.8, candle_light(), 7., 7.));
    show_earth(k, &room, soil)?;
    show_stones(k, &room, stones)?;
    lay(k, &room, m)
}

/// The last grave of the register. The sexton keeps this one tidy too, but
/// not dusted.
fn own_grave(k: &mut Works) -> EngineResult<()> {
    let room = k.room("own_grave")?;
    let mut m = Casting::default();
    let at = floor(&room, 0., 2.6)?;
    let (mut soil, mut stones) = (Mesh::new(), Mesh::new());
    mound(&mut soil, at, 0.5, 3)?;
    headstone(&mut m, &mut stones, at + Z * 1.75, 1.5, &mut k.rng)?;
    show_earth(k, &room, soil)?;
    show_stones(k, &room, stones)?;
    for (x, z, n) in [(-0.95, 1.6, 3), (0.95, 1.7, 2), (-0.8, 0.2, 1)] {
        candles(&mut m, at + Vec3::new(x, 0., z), n, k)?;
    }
    m.lamps.push((at + Vec3::new(-0.6, 1.5, 0.7), candle_light(), 9., 8.));
    // A second spade, and a place laid out for somebody's coat.
    let peg = floor(&room, 3.9, -1.5)?;
    if let Some(p) = room.wall(peg + Y * 1.8, X, 4.) {
        beam(&mut m.enamel, p + X * 0.1, p - X * 0.14, 0.05, pine())?;
        hanging(&mut m.cloth, p + Vec3::new(-0.09, -0.02, -0.28), p + Vec3::new(-0.09, -0.02, 0.28), 1.25, 4.1, rgb(70, 62, 56))?;
    }
    lay(k, &room, m)
}
