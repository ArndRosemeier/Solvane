//! Bellkeeper's Rest: a burial house whose dead were each given a string to a
//! bell. The rows with their boards and bells, the bell house round the great
//! one, the keeper's cell, and the grave whose string was tied to nothing.
use super::forms::{boss, dimmed};
use super::hewn::{axes, block, SAWN, SPLIT};
use super::room::Room;
use super::works::{arch, decking, foot_along, rope, roof_over, standing_wood, Works};
use super::*;

/// How far out of the middle of the rows the piers stand, their faces to the
/// nave and to the aisle, and where a body lies (m).
const PIER_M: [f32; 2] = [3.2, 5.2];
const LIES_M: f32 = 6.8;
/// The gallery of the bell house over its floor, and how far out its edge runs (m).
const GALLERY_M: f32 = 6.5;
const EDGE_M: f32 = 11.8;
/// The lip of the great bell over the floor, and how high the bell is (m).
const LIP_M: f32 = 1.05;
const BELL_M: f32 = 3.5;

fn grey() -> [Color; 2] {
    [rgb(214, 208, 194), rgb(186, 180, 168)]
}
fn oak() -> Color {
    rgb(150, 116, 82)
}
fn iron() -> Color {
    rgb(92, 84, 76)
}
fn bronze() -> Color {
    rgb(172, 138, 82)
}
fn green() -> Color {
    rgb(112, 132, 104)
}
fn wax() -> Color {
    rgb(238, 224, 188)
}
fn linen() -> Color {
    rgb(206, 194, 166)
}
fn flame() -> Color {
    rgb(255, 206, 128)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    mouth(&mut k)?;
    lych_room(&mut k)?;
    rows(&mut k)?;
    bell_house(&mut k)?;
    cell(&mut k)?;
    hasty_grave(&mut k)?;
    Ok(k.art)
}

/// A bell with its lip at `lip`, `r` wide there and `h` high.
pub(super) fn cast_bell(m: &mut Mesh, lip: Vec3, r: f32, h: f32, tint: Color) -> EngineResult<()> {
    let outer = [
        (0., 1., 0.),
        (0.03, 1.03, 0.),
        (0.11, 0.91, 0.),
        (0.13, 0.92, 0.),
        (0.16, 0.86, 0.),
        (0.4, 0.68, 0.),
        (0.66, 0.59, 0.),
        (0.69, 0.61, 0.),
        (0.72, 0.57, 0.),
        (0.86, 0.45, 0.),
        (0.95, 0.2, 0.),
        (1., 0.14, 0.),
    ]
    .map(|(y, x, f)| (y * h, x * r, f));
    let inner = [(0.86, 0., 0.), (0.82, 0.38, 0.), (0.4, 0.6, 0.), (0.11, 0.82, 0.), (0.004, 0.98, 0.)].map(|(y, x, f)| (y * h, x * r, f));
    let sides = if r > 0.5 { 32 } else { 14 };
    turned(m, lip, outer, sides, tint)?;
    turned(m, lip, inner, sides, dimmed(tint, 0.5))
}

/// A small bell on an iron arm that sticks out of a wall at `at` along `out`,
/// and the string that comes down from it to `end`.
fn string_bell(m: &mut Casting, at: Vec3, out: Vec3, end: Vec3, k: &mut Works) -> EngineResult<()> {
    let tip = at + out * 0.46;
    beam(&mut m.bronze, at - out * 0.25, tip + out * 0.05, 0.05, iron())?;
    beam(&mut m.bronze, at - out * 0.1 - Y * 0.34, at + out * 0.3 - Y * 0.02, 0.035, iron())?;
    let h = 0.3 * k.rng.range([0.85, 1.15]);
    let lip = tip - Y * (h + 0.07);
    cast_bell(&mut m.bronze, lip, h * 0.52, h, dimmed(bronze(), k.rng.range([0.8, 1.1])))?;
    beam(&mut m.bronze, lip + Y * h * 0.6, lip - Y * 0.05, 0.022, iron())?;
    rope(&mut m.cloth, lip - Y * 0.04, end, 0.1, 0.012)
}

/// Candles that have stood here a long time, in what ran off them.
pub(super) fn candles(m: &mut Casting, foot: Vec3, n: usize, k: &mut Works) -> EngineResult<()> {
    let wide = 0.1 + 0.05 * n as f32;
    turned(&mut m.lens, foot, [(-0.03, wide * 1.2, 0.03), (0.015, wide, 0.03), (0.05, wide * 0.6, 0.), (0.055, 0.01, 0.)], 14, dimmed(wax(), 0.86))?;
    for i in 0..n {
        let a = TAU * (i as f32 / n as f32 + k.rng.range([0., 0.1]));
        let p = foot + Vec3::new(a.sin(), 0., a.cos()) * if n == 1 { 0. } else { wide * 0.62 };
        let (h, r) = (k.rng.range([0.1, 0.36]), k.rng.range([0.028, 0.045]));
        turned(&mut m.lens, p, [(0., r * 1.7, 0.), (0.06, r * 1.1, 0.), (h, r, 0.), (h + 0.012, r * 0.7, 0.), (h, 0.004, 0.)], 9, wax())?;
        turned(&mut m.light, p + Y * (h + 0.01), [(0., 0.006, 0.), (0.025, 0.017, 0.), (0.085, 0.003, 0.)], 6, flame())?;
    }
    Ok(())
}

/// Two piers and an arch at the way in, and the bell one rings for the keeper.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = k.w.mouths().map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())).collect();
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
    arch(&mut m.stone, Vec3::new(0., 2.95, 3.2), X, [3.65, 2.9], [0.75, 1.05], grey(), &mut k.rng)?;
    let hang = Vec3::new(0., 5.35, 3.2);
    beam(&mut m.bronze, hang, hang + Y * 0.5, 0.08, iron())?;
    cast_bell(&mut m.bronze, hang - Y * 0.72, 0.38, 0.74, green())?;
    beam(&mut m.bronze, hang - Y * 0.2, hang - Y * 0.78, 0.04, iron())?;
    k.lay(m, places)
}

/// Where whoever is brought lies for a night: a slab, and the first string.
fn lych_room(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_0")?;
    let mut m = Casting::default();
    let c = Vec3::new(0.6, 0., -0.4);
    block(&mut m.stone, c + Y * 0.32, axes(38.), Vec3::new(0.52, 0.36, 1.02), grey()[1], SPLIT, &mut k.rng)?;
    block(&mut m.stone, c + Y * 0.76, axes(38.), Vec3::new(0.66, 0.1, 1.18), grey()[0], SPLIT, &mut k.rng)?;
    let mut stop = Place::new(c.x, 0.43, c.z).with_yaw_deg(38.);
    stop.scale = 1.;
    m.turned.push((stop, Vec3::new(0.62, 0.43, 1.12)));
    candles(&mut m, c + Vec3::new(-0.36, 0.85, -0.7), 3, k)?;
    candles(&mut m, c + Vec3::new(0.5, 0.85, 0.5), 2, k)?;
    m.lamps.push((c + Y * 1.9, flame(), 5., 9.));
    // It comes out of the roof, where it would hang into a hand.
    let top = roof_over(&room, c.x, c.z) + 0.3;
    rope(&mut m.cloth, Vec3::new(c.x, top, c.z), c + Vec3::new(0.1, 0.98, 0.05), 0., 0.016)?;
    hoop(&mut m.cloth, c + Vec3::new(0.1, 0.95, 0.05), X, Y, 0.06, 0.022, linen())?;
    k.lay(m, vec![room.place()])
}

/// Where along the rows the bays lie: the middle of each gap between two piers.
fn bays(room: &Room) -> Vec<f32> {
    let x = (PIER_M[0] + PIER_M[1]) * 0.5;
    let open = |z: f32| room.air(Vec3::new(x, 1.4, z)) > 0.;
    let (mut out, mut from) = (vec![], None);
    for i in 0..=400 {
        let z = room.size.z * (i as f32 / 200. - 1.);
        match (open(z) && i < 400, from) {
            (true, None) => from = Some(z),
            (false, Some(a)) => {
                if z - a > 2. {
                    out.push((a + z) * 0.5);
                }
                from = None;
            }
            _ => {}
        }
    }
    out
}

/// Boards down the middle, and in every bay of the aisles a slab for one of
/// them, its candles, and its string up to its bell. One was left empty.
fn rows(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let bays = bays(&room);
    if bays.len() < 5 {
        return Err(bad("the rows have no bays"));
    }
    let mut m = Casting::default();
    let end = room.size.z - 1.2;
    decking(&mut m.enamel, Vec3::new(0., 0.012, -end), Vec3::new(0., 0.012, end), 2.9, 0.05, oak(), &mut k.rng)?;
    for side in BOTH {
        for (i, &z) in bays.iter().enumerate() {
            // The last bay of each aisle holds what the keeper needs.
            if i + 1 == bays.len() {
                continue;
            }
            // `x` runs to the north here: the keeper's door is in the south aisle.
            let empty = side < 0. && i == 3;
            grave_place(&mut m, &room, side, z, empty, k)?;
        }
        // Two long strings run along the piers and on to the bell house.
        for (y, r) in [(4.02, 0.02), (4.2, 0.014)] {
            let x = side * (PIER_M[0] - 0.12);
            for w in bays.windows(2) {
                let [a, b] = [(w[0] + w[1]) * 0.5 - 0.9, (w[0] + w[1]) * 0.5 + 0.9].map(|z| Vec3::new(x, y, z));
                rope(&mut m.cloth, a, b, 0., r)?;
                boss(&mut m.bronze, a.lerp(b, 0.5), 0.06, iron())?;
            }
            for w in bays.windows(3) {
                let [a, b] = [(w[0] + w[1]) * 0.5 + 0.9, (w[1] + w[2]) * 0.5 - 0.9].map(|z| Vec3::new(x, y, z));
                rope(&mut m.cloth, a, b, 0.2, r)?;
            }
        }
    }
    for (i, w) in bays.windows(2).enumerate() {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let foot = Vec3::new(side * (PIER_M[0] - 0.42), 0., (w[0] + w[1]) * 0.5);
        candles(&mut m, foot, 4, k)?;
        m.lamps.push((foot + Vec3::new(-side * 0.7, 1.7, 0.), flame(), 3.6, 9.));
    }
    k.lay(m, vec![room.place()])
}

fn grave_place(m: &mut Casting, room: &Room, side: f32, z: f32, empty: bool, k: &mut Works) -> EngineResult<()> {
    let c = Vec3::new(side * LIES_M, 0., z);
    // The slab lies in the floor. Whoever gets up steps off it.
    for (dx, half) in [(-0.62f32, 0.6f32), (0.62, 0.6)] {
        let tint = dimmed(grey()[(dx > 0.) as usize], k.rng.range([0.86, 1.]));
        let over = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)].iter().filter_map(|(x, z)| room.floor(c + Vec3::new(dx + x * half, 0., z * 0.6)));
        let top = over.map(|p| p.y).reduce(f32::max).ok_or_else(|| bad("a grave place has no floor"))? + 0.035;
        block(&mut m.stone, c + Vec3::new(dx, top - 0.11, 0.), axes(0.), Vec3::new(half, 0.11, 0.6), tint, SAWN, &mut k.rng)?;
    }
    if !empty {
        let Some(wall) = room.wall(c + Y * 0.6, X * side, 6.) else { return Err(bad("a grave place needs a wall")) };
        let head = Vec3::new(wall.x - side * 0.1, 0.52, z);
        block(&mut m.stone, head, axes(0.), Vec3::new(0.2, 0.62, 0.52), grey()[0], SPLIT, &mut k.rng)?;
        m.stops.push((head, Vec3::new(0.2, 0.6, 0.5)));
    }
    let candle = c + Vec3::new(side * 0.95, 0., 1.0 * if (z * 7.).sin() > 0. { 1. } else { -1. });
    candles(m, candle, 2 + (k.rng.f32() * 2.) as usize, k)?;
    m.lamps.push((candle + Vec3::new(-side * 0.35, 0.75, 0.), flame(), 2.2, 4.5));
    // The bell hangs on the pier that ends the bay.
    let x = side * (PIER_M[0] + PIER_M[1]) * 0.5;
    let Some(pier) = room.wall(Vec3::new(x, 2.6, z), -Z, 5.) else { return Err(bad("a grave place needs a pier")) };
    let end = if empty { Vec3::new(x, 1.2, pier.z + 0.52) } else { c + Vec3::new(-side * 0.1, 0.27, 0.) };
    string_bell(m, pier, Z, end, k)?;
    if empty {
        // Folded on the slab: what nobody was sewn into.
        for i in 0..3 {
            let half = Vec3::new(0.3 - 0.02 * i as f32, 0.035, 0.24 - 0.015 * i as f32);
            add_turned_box(&mut m.cloth, c + Vec3::new(side * 0.4, 0.065 + 0.072 * i as f32, 0.02 * i as f32), axes(6. * i as f32), half, dimmed(linen(), 0.9 + 0.05 * i as f32))?;
        }
    }
    Ok(())
}

/// The eight sides of the bell house: which, the way along it, the way out.
fn sides() -> impl Iterator<Item = (usize, Vec3, Vec3)> {
    (0..8).map(|i| {
        let a = TAU * i as f32 / 8.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        (i, out.cross(Y), out)
    })
}

fn bell_house(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    let mut posts = Mesh::new();
    great_bell(&mut m, &mut posts)?;
    gallery(&mut m, &mut posts, k)?;
    let wheel = Vec3::new(0., LIP_M + BELL_M + 1.55, 0.);
    // A string for every one of them, from all round.
    for i in 0..24 {
        let a = TAU * (i as f32 + k.rng.range([0.2, 0.8])) / 24.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let Some(from) = room.wall(Y * k.rng.range([7.9, 9.]), out, 20.) else { continue };
        rope(&mut m.cloth, from + out * 0.2, wheel + Vec3::new(out.x * 0.9, k.rng.range([-0.3, 0.3]), out.z * 0.35), k.rng.range([0.3, 0.9]), 0.012)?;
    }
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let foot = Vec3::new(a.sin(), 0., a.cos()) * 10.9;
        candles(&mut m, foot, 3 + i % 4, k)?;
        m.lamps.push((foot * 0.93 + Y * 1.8, flame(), 3., 8.));
    }
    m.lamps.push((Vec3::new(3.4, 2.6, 2.6), flame(), 5., 10.));
    m.lamps.push((Vec3::new(-3.4, 2.6, -2.6), flame(), 5., 10.));
    // One sees the bell from the far end of the rows.
    m.lamps.push((Vec3::new(-5.4, 4.2, 0.6), flame(), 7., 11.));
    keepers_chair(&mut m, &mut posts, Vec3::new(9.2, 0., -2.6), k)?;
    standing_wood(&mut posts)?;
    k.show(posts, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// Two metres of green bronze in a frame of oak, over a drum of stone.
fn great_bell(m: &mut Casting, posts: &mut Mesh) -> EngineResult<()> {
    cast_bell(&mut m.bronze, Y * LIP_M, 1.95, BELL_M, green())?;
    beam(&mut m.bronze, Y * (LIP_M + BELL_M * 0.8), Y * (LIP_M + 0.2), 0.12, iron())?;
    boss(&mut m.bronze, Y * (LIP_M + 0.16), 0.3, iron())?;
    turned(&mut m.stone, Y * -0.1, [(0., 1.5, 0.), (0.36, 1.5, 0.), (0.45, 1.38, 0.), (0.46, 0.02, 0.)], 24, grey()[1])?;
    m.stops.push((Y * 2.3, Vec3::new(1.45, 2.3, 1.45)));
    let high = LIP_M + BELL_M + 1.1;
    for x in BOTH {
        for z in BOTH {
            let foot = Vec3::new(x * 2.75, -0.1, z * 1.9);
            beam(posts, foot, Vec3::new(x * 2.55, high, z * 1.05), 0.42, oak())?;
            m.stops.push((foot + Vec3::new(-x * 0.05, 1.3, -z * 0.15), Vec3::new(0.26, 1.3, 0.34)));
            beam(&mut m.enamel, Vec3::new(x * 2.6, high - 1.3, z * 1.2), Vec3::new(x * 1.2, high - 0.05, z * 1.02), 0.2, dimmed(oak(), 0.84))?;
        }
        beam(&mut m.enamel, Vec3::new(x * 2.68, 0.34, -2.2), Vec3::new(x * 2.68, 0.34, 2.2), 0.3, dimmed(oak(), 0.9))?;
        beam(&mut m.enamel, Vec3::new(x * 2.56, high + 0.12, -1.5), Vec3::new(x * 2.56, high + 0.12, 1.5), 0.4, oak())?;
    }
    // The headstock, its iron, and the wheel one end of it.
    let axle = high + 0.45;
    beam(&mut m.enamel, Vec3::new(-3.1, axle, 0.), Vec3::new(3.1, axle, 0.), 0.5, dimmed(oak(), 0.95))?;
    for x in [-0.35f32, 0.35] {
        beam(&mut m.bronze, Vec3::new(x, LIP_M + BELL_M * 0.9, 0.), Vec3::new(x, axle + 0.3, 0.), 0.13, iron())?;
    }
    let hub = Vec3::new(1.5, axle, 0.);
    hoop(&mut m.enamel, hub, Y, Z, 1.75, 0.2, oak())?;
    for i in 0..5 {
        let a = PI * (i as f32 + 0.3) / 5.;
        let d = Vec3::new(0., a.cos(), a.sin()) * 1.72;
        beam(&mut m.enamel, hub - d, hub + d, 0.13, dimmed(oak(), 0.86))?;
    }
    // The rope one pulls, off the wheel's rim.
    rope(&mut m.cloth, hub + Z * 1.85, Vec3::new(1.6, 1., 2.5), 0., 0.035)?;
    for i in 0..4 {
        hoop(&mut m.cloth, Vec3::new(1.6, 1.02 + 0.05 * i as f32, 2.5), X, Z, 0.05, 0.05, linen())?;
    }
    Ok(())
}

/// An oak rail round the gallery. One bay of it went down with the ladder.
fn gallery(m: &mut Casting, posts: &mut Mesh, k: &mut Works) -> EngineResult<()> {
    let long = EDGE_M * 2. * (PI / 8.).tan();
    for (i, along, out) in sides() {
        let edge = out * (EDGE_M + 0.24) + Y * GALLERY_M;
        let n = 5;
        let at = |j: usize| edge + along * ((j as f32 / n as f32 - 0.5) * long);
        for j in 0..n {
            let gone = i == 2 && j == 2;
            let p = at(j);
            beam(posts, p - Y * 0.5, p + Y * if gone { 0.62 } else { 1.08 }, 0.17, dimmed(oak(), k.rng.range([0.8, 1.])))?;
            if gone {
                continue;
            }
            for (y, w) in [(1.02, 0.15), (0.56, 0.1)] {
                let sag = k.rng.range([-0.02, 0.02]);
                beam(&mut m.enamel, p + Y * (y + sag) - along * 0.06, at(j + 1) + Y * (y - sag) + along * 0.06, w, dimmed(oak(), k.rng.range([0.8, 1.])))?;
            }
            let mid = p.lerp(at(j + 1), 0.5);
            let mut stop = Place::new(mid.x, mid.y + 0.5, mid.z).with_yaw_deg(flat::yaw_of(out));
            stop.scale = 1.;
            m.turned.push((stop, Vec3::new(long / n as f32 * 0.5, 0.55, 0.12)));
        }
        // Cut stones under the edge, some of them down on the floor.
        for j in 0..6 {
            let t = ((j as f32 + 0.5) / 6. - 0.5) * long;
            let half = Vec3::new(long / 12. - 0.012, 0.24, 0.3);
            let c = out * (EDGE_M + 0.1) + along * t + Y * (GALLERY_M - 0.26);
            block(&mut m.stone, c, [along, Y, -out], half, grey()[(i + j) % 2], SPLIT, &mut k.rng)?;
        }
        // A pier at each corner, where the rock breaks unevenly.
        let to = (out + along * (PI / 8.).tan()).normalize();
        let c = to * (EDGE_M / (PI / 8.).cos() + 0.25);
        for (y, half) in [(GALLERY_M - 0.35, Vec3::new(0.62, 0.55, 0.62)), (GALLERY_M + 0.66, Vec3::new(0.46, 0.5, 0.46)), (GALLERY_M + 1.24, Vec3::new(0.58, 0.1, 0.58))] {
            block(&mut m.stone, c + Y * y, [to.cross(Y), Y, -to], half, grey()[i % 2], SPLIT, &mut k.rng)?;
        }
        let mut stop = Place::new(c.x, GALLERY_M + 0.6, c.z).with_yaw_deg(flat::yaw_of(to));
        stop.scale = 1.;
        m.turned.push((stop, Vec3::new(0.46, 0.65, 0.46)));
    }
    Ok(())
}

/// The keeper's chair, turned to the bell, and a table with a lamp by it.
fn keepers_chair(m: &mut Casting, posts: &mut Mesh, at: Vec3, k: &mut Works) -> EngineResult<()> {
    // It looks west, at the bell.
    let [side, _, back] = axes(90.);
    for s in BOTH {
        for b in BOTH {
            let p = at + side * (s * 0.3) + back * (b * 0.28);
            let high = if b > 0. { 1.42 } else { 0.78 };
            beam(posts, p - Y * 0.04, p + Y * high, 0.08, dimmed(oak(), 0.8))?;
        }
        beam(&mut m.enamel, at + side * (s * 0.3) - back * 0.32 + Y * 0.8, at + side * (s * 0.3) + back * 0.28 + Y * 0.8, 0.08, dimmed(oak(), 0.9))?;
    }
    add_turned_box(&mut m.enamel, at + Y * 0.5, [side, Y, back], Vec3::new(0.32, 0.04, 0.31), oak())?;
    for y in [0.8f32, 1.05, 1.3] {
        add_turned_box(&mut m.enamel, at + back * 0.28 + Y * y, [side, Y, back], Vec3::new(0.3, 0.09, 0.025), dimmed(oak(), 0.92))?;
    }
    m.stops.push((at + Y * 0.6, Vec3::new(0.34, 0.6, 0.36)));
    let table = at + Vec3::new(0.2, 0., -1.4);
    for x in BOTH {
        for z in BOTH {
            beam(posts, table + Vec3::new(x * 0.4, -0.04, z * 0.55), table + Vec3::new(x * 0.36, 0.76, z * 0.5), 0.09, dimmed(oak(), 0.8))?;
        }
    }
    decking(&mut m.enamel, table + Vec3::new(0., 0.79, -0.7), table + Vec3::new(0., 0.79, 0.7), 1., 0., oak(), &mut k.rng)?;
    m.stops.push((table + Y * 0.4, Vec3::new(0.5, 0.4, 0.7)));
    cast_bell(&mut m.bronze, table + Vec3::new(-0.1, 0.86, 0.3), 0.12, 0.2, bronze())?;
    beam(&mut m.enamel, table + Vec3::new(-0.1, 1.05, 0.3), table + Vec3::new(-0.1, 1.2, 0.3), 0.04, oak())?;
    candles(m, table + Vec3::new(0.15, 0.85, -0.35), 3, k)?;
    m.lamps.push((table + Vec3::new(-0.5, 1.7, 0.), flame(), 4., 7.));
    Ok(())
}

/// The bed, and over it the board of bells: a string from every one of them
/// ends within reach of the pillow.
fn cell(k: &mut Works) -> EngineResult<()> {
    let room = k.room("keepers_cell")?;
    let mut m = Casting::default();
    let mut posts = Mesh::new();
    // Local -z is west here, the way in comes from the north, the way on leaves east.
    let Some(foot) = foot_along(&room, Vec3::new(0., 1.2, -1.), -Z, 0.62) else { return Err(bad("the keeper's bed needs a wall")) };
    let bed = foot.at + X * 0.9;
    for x in BOTH {
        for z in BOTH {
            let p = bed + Vec3::new(x * 1., 0., z * 0.44);
            beam(&mut posts, p - Y * 0.04, p + Y * if x < 0. { 0.95 } else { 0.55 }, 0.1, dimmed(oak(), 0.85))?;
        }
        beam(&mut m.enamel, bed + Vec3::new(-1., 0.36, x * 0.44), bed + Vec3::new(1., 0.36, x * 0.44), 0.11, oak())?;
    }
    add_turned_box(&mut m.cloth, bed + Y * 0.44, axes(0.), Vec3::new(0.96, 0.1, 0.4), dimmed(linen(), 0.8))?;
    add_turned_box(&mut m.cloth, bed + Vec3::new(0.3, 0.53, 0.02), axes(3.), Vec3::new(0.62, 0.06, 0.42), rgb(108, 92, 84))?;
    add_turned_box(&mut m.cloth, bed + Vec3::new(-0.72, 0.57, 0.), axes(-7.), Vec3::new(0.17, 0.07, 0.3), linen())?;
    m.stops.push((bed + Y * 0.3, Vec3::new(1., 0.3, 0.46)));
    let Some(wall) = room.wall(bed + Y * 1.7, -Z, 4.) else { return Err(bad("the bells need a wall")) };
    let board = Vec3::new(bed.x, 1.75, wall.z + 0.1);
    for row in 0..2 {
        let y = board.y + 0.55 * row as f32;
        beam(&mut m.enamel, Vec3::new(board.x - 1.15, y, board.z), Vec3::new(board.x + 1.15, y, board.z), 0.13, dimmed(oak(), 0.84))?;
        for i in 0..8 {
            let p = Vec3::new(board.x - 1. + 0.285 * i as f32, y - 0.06, board.z + 0.12);
            beam(&mut m.bronze, p - Z * 0.12, p + Z * 0.02, 0.025, iron())?;
            cast_bell(&mut m.bronze, p - Y * 0.17, 0.075, 0.16, dimmed(bronze(), k.rng.range([0.7, 1.1])))?;
        }
    }
    for i in 0..8 {
        let x = board.x - 1. + 0.285 * i as f32;
        let top = roof_over(&room, x, board.z + 0.35) + 0.2;
        rope(&mut m.cloth, Vec3::new(x, board.y + 0.62, board.z + 0.08), Vec3::new(x, top, board.z + 0.35), 0., 0.009)?;
    }
    candles(&mut m, bed + Vec3::new(-1.4, 0., 0.3), 4, k)?;
    m.lamps.push((bed + Vec3::new(-0.6, 1.5, 0.9), flame(), 4.5, 7.));
    standing_wood(&mut posts)?;
    k.show(posts, vec![room.place()]);
    k.lay(m, vec![room.place()])
}

/// A grave that was shut too soon. The string comes out of the roof and ends.
fn hasty_grave(k: &mut Works) -> EngineResult<()> {
    let room = k.room("hasty_grave")?;
    let mut m = Casting::default();
    // Nails went over the stone in fives, higher where whoever it was could stand.
    for (look, side) in [(X, Z), (-X, Z), (Z, X)] {
        for i in 0..7 {
            let c = side * k.rng.range([-2., 2.]) + Y * k.rng.range([0.5, 1.9]);
            let lean = k.rng.range([-0.12, 0.12]);
            let long = k.rng.range([0.25, 0.6]);
            for j in 0..4 + i % 2 {
                let at = |t: f32| c + side * (0.06 * j as f32 + lean * t) + Y * (long * t + 0.02 * (j % 3) as f32);
                let (Some(a), Some(b)) = (room.wall(at(0.), look, 6.), room.wall(at(1.), look, 6.)) else { continue };
                if a.distance(b) < 0.9 && !room.on_a_way(a.with_y(0.), 2.) {
                    beam(&mut m.stone, a, b, 0.013, rgb(112, 102, 90))?;
                }
            }
        }
    }
    let c = Vec3::new(-0.4, 0., 0.9);
    let top = roof_over(&room, c.x, c.z) + 0.3;
    rope(&mut m.cloth, Vec3::new(c.x, top, c.z), Vec3::new(c.x + 0.05, 1.75, c.z), 0., 0.018)?;
    boss(&mut m.cloth, Vec3::new(c.x + 0.05, 1.74, c.z), 0.05, linen())?;
    candles(&mut m, Vec3::new(1.9, 0., 1.7), 2, k)?;
    m.lamps.push((Vec3::new(1.4, 1.1, 1.2), flame(), 2.6, 5.));
    k.lay(m, vec![room.place()])
}
