//! The Hollow Sun's upper two parts: the twelve hours of the great dial, eleven of them
//! stolen, and what lies behind its false walls. There is Nix's hoard, the room where the
//! apprentices slept, the watch's own way with the bench where the relief should have come,
//! and the yard where the guards were cut.
use super::cooper_den::lantern;
use super::forms::{dimmed, hoop, lathe};
use super::hewn::{axes, block, SAWN, SPLIT};
use super::room::Room;
use super::works::{decking, drift, foot_along, Foot, Works};
use super::*;

pub(super) const ID: &str = "hollow_sun";

pub(super) fn brass() -> Color {
    rgb(214, 168, 88)
}
pub(super) fn gold() -> Color {
    rgb(226, 158, 62)
}
pub(super) fn old_oak() -> Color {
    rgb(128, 98, 70)
}
pub(super) fn pale_stone() -> [Color; 3] {
    [rgb(232, 214, 186), rgb(208, 190, 164), rgb(244, 230, 206)]
}
pub(super) fn amber() -> Color {
    rgb(255, 176, 84)
}

/// Half across one of the brass hours.
const HOUR_M: f32 = 0.9;
/// How far from the middle of the great dial its hours were set into the floor.
const DIAL_M: f32 = 11.4;
/// The one they have not got loose yet.
const LAST_HOUR: usize = 4;

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    dial_floor(&mut k)?;
    hoard(&mut k)?;
    apprentices(&mut k)?;
    relief_room(&mut k)?;
    mason_yard(&mut k)?;
    super::hollow_sun_low::prepare(&mut k)?;
    Ok(k.art)
}

/// What the pickers rub until it shines.
pub(super) fn polished(k: &mut Works, room: &Room, m: Mesh) -> EngineResult<()> {
    polished_at(k, m, vec![room.place()])
}

pub(super) fn polished_at(k: &mut Works, mut m: Mesh, places: Vec<Place>) -> EngineResult<()> {
    super::finish::gilding()?.apply_triplanar(&mut m)?;
    m.set_surface_material(engine::mesh::SurfaceMaterial { metallic: 0.72, roughness: 0.4, ..Default::default() });
    k.show(m, places);
    Ok(())
}

/// An hour of the dial: a brass plate, its rim and as many bars on it as it counts. `out` is
/// the way its face looks.
fn hour(m: &mut Mesh, c: Vec3, out: Vec3, up: Vec3, n: usize) -> EngineResult<()> {
    let r = HOUR_M;
    let shade = dimmed(gold(), 0.8 + 0.04 * (n * 5 % 6) as f32);
    let rim = [(-0.06, r * 0.94, 0.), (-0.04, r, 0.), (0.05, r, 0.), (0.065, r * 0.95, 0.), (0.065, r * 0.84, 0.), (0.02, r * 0.8, 0.), (0.02, r * 0.16, 0.), (0.07, r * 0.13, 0.), (0.07, 0.01, 0.)];
    lathe(m, c, [out, up], &rim, 28, |_| shade)?;
    let side = up.cross(out);
    let (rows, face) = (n.div_ceil(4), c + out * 0.035);
    for i in 0..n {
        let (row, col) = (i / 4, i % 4);
        let in_row = (n - row * 4).min(4) as f32;
        let p = face + side * ((col as f32 - (in_row - 1.) * 0.5) * 0.17) + up * (((rows - 1) as f32 * 0.5 - row as f32) * 0.36 + 0.0);
        let p = if p.distance(face) < 0.1 { p + up * 0.34 } else { p };
        beam(m, p - up * 0.13, p + up * 0.13, 0.055, rgb(255, 220, 140))?;
    }
    Ok(())
}

/// Twelve beds for twelve hours in the floor of the False Dawn. Eleven are empty.
fn dial_floor(k: &mut Works) -> EngineResult<()> {
    let room = k.room("false_dawn")?;
    let mut m = Casting::default();
    let mut shining = Mesh::new();
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let p = out * DIAL_M;
        // Not where a column stands.
        if room.air(p + Y * 2.) < 1. {
            continue;
        }
        let Some(p) = room.floor(p) else { continue };
        hoop(&mut m.stone, p - Y * 0.03, X, Z, HOUR_M + 0.16, 0.2, pale_stone()[i % 3])?;
        if i == LAST_HOUR {
            hour(&mut shining, p + Y * 0.03, Y, out, i + 1)?;
            // Two wedges under its rim, and the bar they left there.
            let side = out.cross(Y);
            beam(&mut m.bronze, p + side * 0.7 + Y * 0.06, p + side * 1.95 + Y * 0.62, 0.07, rgb(96, 88, 80))?;
            block(&mut m.enamel, p + side * 1.2 + Y * 0.12, axes(flat::yaw_of(out)), Vec3::new(0.1, 0.14, 0.16), old_oak(), SAWN, &mut k.rng)?;
            continue;
        }
        // The bolts that held it, sheared off.
        for j in 0..4 {
            let b = TAU * (j as f32 + 0.5) / 4.;
            let q = p + Vec3::new(b.sin(), 0., b.cos()) * 0.6;
            beam(&mut m.bronze, q - Y * 0.06, q + Vec3::new(k.rng.range([-0.03, 0.03]), 0.1, 0.02), 0.08, dimmed(brass(), 0.6))?;
        }
    }
    polished(k, &room, shining)?;
    k.lay(m, vec![room.place()])
}

/// A table on trestles, its long side along `side`, its top at 0.82 m.
pub(super) fn table(k: &mut Works, m: &mut Casting, at: Vec3, side: Vec3, long: f32) -> EngineResult<()> {
    let out = side.cross(Y);
    let top = Y * 0.78;
    decking(&mut m.enamel, at - side * long * 0.5 + top, at + side * long * 0.5 + top, 0.8, 0., old_oak(), &mut k.rng)?;
    for s in BOTH {
        let foot = at + side * (s * (long * 0.5 - 0.25));
        for o in BOTH {
            beam(&mut m.enamel, foot + out * (o * 0.34) - Y * 0.05, foot + out * (o * 0.1) + Y * 0.76, 0.085, dimmed(old_oak(), 0.75))?;
        }
        beam(&mut m.enamel, foot - out * 0.36 + Y * 0.735, foot + out * 0.36 + Y * 0.735, 0.09, dimmed(old_oak(), 0.7))?;
    }
    m.turned.push((Place::new(at.x, at.y + 0.42, at.z).with_yaw_deg(flat::yaw_of(out)), Vec3::new(long * 0.5, 0.42, 0.4)));
    Ok(())
}

/// A candle in its own wax, burning.
pub(super) fn candle(m: &mut Casting, p: Vec3, h: f32) -> EngineResult<()> {
    turned(&mut m.cloth, p, [(0., 0.07, 0.), (0.012, 0.06, 0.), (0.02, 0.032, 0.), (h, 0.028, 0.), (h, 0.004, 0.)], 9, rgb(232, 220, 186))?;
    rib(&mut m.light, [(p + Y * (h + 0.01), 0.006), (p + Y * (h + 0.045), 0.015), (p + Y * (h + 0.1), 0.002)], amber())
}

/// `p` on the ground at a wall's foot, where the floor runs up into the wall.
fn settled(room: &Room, p: Vec3) -> Vec3 {
    let mut y = 1.;
    while y > -0.3 && room.air(p.with_y(y)) > 0.02 {
        y -= 0.03;
    }
    p.with_y(y)
}

/// Nix's own room behind the kiln: every hour of the dial but one, and all the small brass.
fn hoard(k: &mut Works) -> EngineResult<()> {
    let room = k.room("hoard")?;
    let mut m = Casting::default();
    let mut shining = Mesh::new();
    let numbers = (0..12).filter(|i| *i != LAST_HOUR).map(|i| i + 1).collect::<Vec<_>>();
    let mut left = numbers.into_iter();
    // They lean on the two walls that no way leads through.
    for (look, spots) in [(-X, [-3.4, -1.3, 0.9, 3.1]), (Z, [-3.5, -1.55, 1.55, 3.7])] {
        for s in spots {
            let from = look.cross(Y) * s * if look == Z { 1. } else { -1. } + Y * 0.7;
            let Some(mut foot) = foot_along(&room, from, look, 0.62) else { continue };
            foot.at = settled(&room, foot.at + foot.out * 0.12) - foot.out * 0.12;
            let Some(n) = left.next() else { break };
            let lean = k.rng.range([0.2, 0.32]);
            let up = (Y - foot.out * lean).normalize();
            let face = (foot.out + Y * lean).normalize();
            let c = foot.at + up * (HOUR_M - 0.03);
            hour(&mut shining, c, face, up, n)?;
            m.stops.push((foot.at + Y * 0.85, Vec3::splat(0.3) + Vec3::new(foot.out.z.abs(), 0.6, foot.out.x.abs()) * 0.5));
        }
    }
    // The last three in a pile, each a little off the one below.
    let pile = room.floor(Vec3::new(3.7, 0., -3.4)).unwrap_or(Vec3::new(3.7, 0., -3.4));
    for (i, n) in left.enumerate() {
        let off = Vec3::new([0., 0.12, -0.08][i % 3], 0.06 + 0.135 * i as f32, [0., -0.07, 0.1][i % 3]);
        hour(&mut shining, pile + off, Y, (X + Z * (0.4 * i as f32)).normalize(), n)?;
    }
    m.stops.push((pile + Y * 0.22, Vec3::new(0.85, 0.22, 0.85)));
    // Teeth, pins and small wheels, swept into heaps.
    for (x, z, r, h) in [(-3.6, -4.2, 1.15, 0.42), (4.1, 3.9, 0.95, 0.34), (-1.2, -4.6, 0.7, 0.2)] {
        let at = Vec3::new(x, 0., z);
        drift(&mut m.bronze, at, [r, r * 0.85], h, (x * 17. + z * 5.) as i64 as u64, [dimmed(brass(), 0.62), dimmed(brass(), 0.9)])?;
        for i in 0..14 {
            let a = k.rng.range([0., TAU]);
            let d = r * k.rng.range([0.1, 0.95]);
            let up = h * (1. - d / r).powi(2) * 0.7 + 0.01;
            let [u, v, _] = super::hewn::tumbled(40., &mut k.rng);
            let c = at + Vec3::new(a.sin() * d, up, a.cos() * d);
            hoop(&mut m.bronze, c, u, v.cross(u).normalize(), k.rng.range([0.06, 0.17]), 0.04, dimmed(brass(), 0.75 + 0.03 * (i % 9) as f32))?;
        }
    }
    let at = Vec3::new(1.7, 0., 0.9);
    table(k, &mut m, at, X, 1.9)?;
    for (x, z, n) in [(-0.6, 0.1, 9), (-0.42, 0.18, 5), (-0.5, -0.12, 7), (0.1, 0.2, 3)] {
        for i in 0..n {
            let c = at + Vec3::new(x + 0.006 * (i % 3) as f32, 0.83 + 0.022 * i as f32, z);
            turned(&mut m.bronze, c, [(0., 0.06, 0.), (0.018, 0.06, 0.), (0.018, 0.01, 0.)], 10, dimmed(brass(), 0.85 + 0.05 * (i % 4) as f32))?;
        }
    }
    for (x, z, h) in [(0.55, -0.15, 0.2), (0.7, 0.12, 0.12)] {
        candle(&mut m, at + Vec3::new(x, 0.82, z), h)?;
    }
    m.lamps.push((at + Vec3::new(0.6, 1.35, 0.), amber(), 3.4, 9.));
    lantern(&mut m, &room, Vec3::new(-2.2, 0., 0.6), 2.7)?;
    // Light along both walls, so that the hours shine out of the dark.
    for p in [Vec3::new(-3.4, 1.5, -1.2), Vec3::new(-2.4, 1.6, 3.2), Vec3::new(2.7, 1.6, 3.2)] {
        m.lamps.push((p, amber(), 2.2, 6.));
    }
    polished(k, &room, shining)?;
    k.lay(m, vec![room.place()])
}

/// A bed of boards along a wall, `out` into the room.
fn bunk(k: &mut Works, m: &mut Casting, foot: Foot, high: f32) -> EngineResult<()> {
    let side = foot.out.cross(Y);
    let (a, b) = (foot.at - side * 0.95 + Y * high, foot.at + side * 0.95 + Y * high);
    decking(&mut m.enamel, a, b, 0.85, 0.08, old_oak(), &mut k.rng)?;
    for s in BOTH {
        beam(&mut m.enamel, a + foot.out * (s * 0.45) - Y * 0.06, b + foot.out * (s * 0.45) - Y * 0.06, 0.09, dimmed(old_oak(), 0.8))?;
    }
    // A blanket thrown back.
    block(&mut m.cloth, foot.at - side * 0.35 + Y * (high + 0.07), axes(flat::yaw_of(foot.out) + 4.), Vec3::new(0.52, 0.035, 0.37), rgb(150, 74, 52), SPLIT, &mut k.rng)
}

/// Six children learned the clock here. They built their own, and hid it behind a wall.
fn apprentices(k: &mut Works) -> EngineResult<()> {
    let room = k.room("apprentices")?;
    let mut m = Casting::default();
    for look in [Z, -Z] {
        for x in [-1.6, 1.5] {
            let Some(foot) = foot_along(&room, Vec3::new(x, 0.9, 0.), look, 0.62) else { continue };
            for high in [0.42, 1.45] {
                bunk(k, &mut m, foot, high)?;
            }
            for (s, o) in [(-1., 1.), (1., 1.), (-1., -1.), (1., -1.)] {
                let p = foot.at + X * (s * 0.95) + foot.out * (o * 0.45);
                beam(&mut m.enamel, p - Y * 0.05, p + Y * 1.75, 0.1, dimmed(old_oak(), 0.72))?;
            }
            m.stops.push((foot.at + Y * 0.85, Vec3::new(1., 0.85, 0.5)));
        }
    }
    // Their sun clock: a post, three tilted rings and a sun that a child beat out of a pan.
    let at = Vec3::new(3.7, 0., 1.4);
    turned(&mut m.stone, at, [(-0.1, 0.5, 0.), (0.12, 0.5, 0.), (0.16, 0.34, 0.), (0.6, 0.27, 0.), (0.66, 0.38, 0.), (0.76, 0.38, 0.), (0.76, 0.02, 0.)], 12, pale_stone()[0])?;
    beam(&mut m.bronze, at + Y * 0.7, at + Y * 1.5, 0.05, brass())?;
    let c = at + Y * 1.5;
    for (r, tilt) in [(0.62f32, 0.42f32), (0.47, -0.3), (0.33, 0.9)] {
        let u = (X + Y * tilt).normalize();
        hoop(&mut m.bronze, c, u, Z, r, 0.035, brass())?;
        beam(&mut m.bronze, c - u * r, c + u * r, 0.022, dimmed(brass(), 0.8))?;
    }
    for (r, turn) in [(0.62, 0.4f32), (0.47, 2.3), (0.33, 4.4)] {
        let p = c + (X * turn.cos() + Z * turn.sin()) * r + Y * (turn.cos() * r * if r > 0.6 { 0.42 } else if r > 0.4 { -0.3 } else { 0.9 });
        super::forms::boss(&mut m.bronze, c.lerp(p, 0.93), 0.07, dimmed(brass(), 0.8))?;
    }
    super::forms::boss(&mut m.light, c, 0.13, amber())?;
    m.lamps.push((c + Vec3::new(-0.3, 0.35, 0.), amber(), 3.2, 9.));
    m.stops.push((at + Y * 0.85, Vec3::new(0.45, 0.95, 0.45)));
    // How tall they were, cut into the wall beside it, year by year.
    if let Some(foot) = foot_along(&room, Vec3::new(0., 1., 0.4), X, 0.) {
        for i in 0..7 {
            let p = foot.at + foot.out * 0.01 + Y * (0.86 + 0.09 * i as f32) + Z * (0.05 * (i % 2) as f32 - 0.7);
            beam(&mut m.cloth, p - Z * 0.09, p + Z * 0.09, 0.02, rgb(232, 226, 206))?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// Where the relief should have come: a bench, a bell, and a cloak that was folded for it.
fn relief_room(k: &mut Works) -> EngineResult<()> {
    let room = k.room("relief_room")?;
    let mut m = Casting::default();
    let look = Vec3::new(0.74, 0., -0.67);
    if let Some(foot) = foot_along(&room, Y * 0.8, look, 0.5) {
        let side = foot.out.cross(Y);
        block(&mut m.stone, foot.at + Y * 0.42, axes(flat::yaw_of(foot.out)), Vec3::new(1.3, 0.07, 0.3), pale_stone()[2], SAWN, &mut k.rng)?;
        for s in BOTH {
            block(&mut m.stone, foot.at + side * (s * 0.95) + Y * 0.16, axes(flat::yaw_of(foot.out)), Vec3::new(0.14, 0.22, 0.25), pale_stone()[1], SAWN, &mut k.rng)?;
        }
        m.turned.push((Place::new(foot.at.x, 0.25, foot.at.z).with_yaw_deg(flat::yaw_of(foot.out)), Vec3::new(1.3, 0.25, 0.3)));
        for i in 0..3 {
            let half = Vec3::new(0.24 - 0.012 * i as f32, 0.026, 0.19 - 0.01 * i as f32);
            block(&mut m.cloth, foot.at - side * 0.75 + Y * (0.515 + 0.05 * i as f32), axes(flat::yaw_of(foot.out) + 3. * i as f32), half, rgb(120, 44, 38), SPLIT, &mut k.rng)?;
        }
        candle(&mut m, foot.at + side * 0.95 + Y * 0.49, 0.07)?;
        // The bell hangs over the bench on its bracket, its rope worn thin.
        let hook = foot.at - foot.out * 0.55 + Y * 2.35;
        let end = foot.at + foot.out * 0.05 + Y * 2.35;
        beam(&mut m.bronze, hook, end, 0.08, dimmed(brass(), 0.5))?;
        beam(&mut m.bronze, hook - Y * 0.5, end - foot.out * 0.1, 0.06, dimmed(brass(), 0.5))?;
        let mouth = end - Y * 0.52;
        turned(&mut m.bronze, mouth, [(0., 0.2, 0.), (0.01, 0.23, 0.), (0.07, 0.19, 0.), (0.2, 0.14, 0.), (0.31, 0.12, 0.), (0.37, 0.05, 0.), (0.5, 0.03, 0.)], 16, brass())?;
        beam(&mut m.cloth, mouth + Y * 0.12, mouth - Y * 0.55, 0.024, rgb(170, 146, 104))?;
        m.lamps.push((foot.at + foot.out * 0.6 + side * 0.9 + Y * 1.2, amber(), 2.6, 8.));
    }
    // Two of their glass spears still lean in the corner.
    if let Some(foot) = foot_along(&room, Y, Vec3::new(-0.2, 0., 1.), 0.28) {
        for (s, long) in [(-0.2, 2.5), (0.22, 2.35)] {
            let a = foot.at + X * s + foot.out * 0.32 - Y * 0.03;
            let b = foot.at + X * (s * 0.7) - foot.out * 0.2 + Y * long;
            beam(&mut m.bronze, a, b, 0.05, dimmed(brass(), 0.6))?;
            let d = (b - a).normalize();
            rib(&mut m.lens, [(b - d * 0.05, 0.03), (b + d * 0.12, 0.07), (b + d * 0.5, 0.004)], amber())?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// A guard still in its stone: `done` 0 is the squared block, 2 has a head, arms and legs.
fn unfinished(k: &mut Works, m: &mut Casting, foot: Foot, done: usize) -> EngineResult<()> {
    let yaw = flat::yaw_of(foot.out) + k.rng.range([-7., 7.]);
    let [side, _, ahead] = axes(yaw);
    let tint = pale_stone()[done % 3];
    let mut cut = |m: &mut Casting, c: Vec3, h: Vec3| block(&mut m.stone, foot.at + side * c.x + Y * c.y + ahead * c.z, axes(yaw), h, tint, SAWN, &mut k.rng);
    cut(m, Vec3::new(0., 0.12, 0.), Vec3::new(0.72, 0.2, 0.6))?;
    match done {
        0 => cut(m, Vec3::new(0., 1.42, 0.), Vec3::new(0.58, 1.14, 0.46))?,
        1 => {
            cut(m, Vec3::new(0., 0.95, 0.), Vec3::new(0.56, 0.66, 0.44))?;
            cut(m, Vec3::new(0., 1.86, 0.), Vec3::new(0.5, 0.3, 0.34))?;
            cut(m, Vec3::new(0., 2.32, 0.03), Vec3::new(0.2, 0.22, 0.21))?;
        }
        _ => {
            for s in BOTH {
                cut(m, Vec3::new(s * 0.23, 0.75, 0.), Vec3::new(0.17, 0.5, 0.21))?;
                cut(m, Vec3::new(s * 0.52, 1.5, 0.02), Vec3::new(0.13, 0.46, 0.17))?;
            }
            cut(m, Vec3::new(0., 1.6, 0.), Vec3::new(0.41, 0.44, 0.28))?;
            cut(m, Vec3::new(0., 2.24, 0.03), Vec3::new(0.18, 0.23, 0.2))?;
        }
    }
    m.stops.push((foot.at + Y * 1.25, Vec3::new(0.62, 1.25, 0.62)));
    // The chips lie where they fell.
    drift(&mut m.stone, foot.at + foot.out * 0.9, [1.2, 0.7], 0.14, yaw.to_bits().into(), [pale_stone()[1], pale_stone()[2]])?;
    for _ in 0..9 {
        let c = foot.at + side * k.rng.range([-1.2, 1.2]) + foot.out * k.rng.range([0.7, 1.7]) + Y * 0.06;
        let half = Vec3::splat(k.rng.range([0.05, 0.14]));
        block(&mut m.stone, c, super::hewn::tumbled(30., &mut k.rng), half, pale_stone()[2], SPLIT, &mut k.rng)?;
    }
    Ok(())
}

/// The yard where the guards were cut, walled up with its last three unfinished.
fn mason_yard(k: &mut Works) -> EngineResult<()> {
    let room = k.room("mason_yard")?;
    let mut m = Casting::default();
    for (done, x) in [(0, -3.6), (1, -0.6), (2, 2.4)] {
        let Some(foot) = foot_along(&room, Vec3::new(x, 1., 0.), -Z, 1.15) else { continue };
        unfinished(k, &mut m, foot, done)?;
        if done == 1 {
            scaffold(k, &mut m, foot)?;
        }
    }
    m.lamps.push((Vec3::new(-0.8, 2.3, -2.6), amber(), 2.6, 8.));
    // The grinder's bench, with eyes for guards that were never cut.
    if let Some(foot) = foot_along(&room, Vec3::new(0.8, 1., 0.), Z, 0.75) {
        table(k, &mut m, foot.at, X, 2.6)?;
        for (i, x) in [-1., -0.62, -0.2, 0.3, 0.74].into_iter().enumerate() {
            let c = foot.at + X * x + Y * 0.86 + foot.out * (0.1 * (i % 3) as f32 - 0.1);
            let r = [0.13, 0.1, 0.14, 0.09, 0.12][i];
            let part = if i == 2 { &mut m.light } else { &mut m.lens };
            turned(part, c, [(-0.03, 0.02, 0.), (-0.02, r * 0.8, 0.), (0.01, r, 0.), (0.05, r * 0.72, 0.), (0.075, 0.01, 0.)], 14, amber())?;
        }
        m.lamps.push((foot.at + foot.out * 0.5 + Y * 1.5, amber(), 3.6, 10.));
        turned(&mut m.stone, foot.at + X * 2.1 + foot.out * 0.1, [(-0.08, 0.32, 0.), (0.55, 0.3, 0.), (0.6, 0.44, 0.), (0.75, 0.44, 0.), (0.75, 0.02, 0.)], 16, pale_stone()[1])?;
        m.stops.push((foot.at + X * 2.1 + foot.out * 0.1 + Y * 0.37, Vec3::new(0.4, 0.37, 0.4)));
    }
    k.lay(m, vec![room.place()])
}

/// Poles and one stage of planks round a block, as high as a mason needs for a head.
fn scaffold(k: &mut Works, m: &mut Casting, foot: Foot) -> EngineResult<()> {
    let side = foot.out.cross(Y);
    let wood = |by: f32| dimmed(old_oak(), by);
    for s in BOTH {
        for o in [-0.75, 0.75] {
            let p = foot.at + side * (s * 1.05) + foot.out * o;
            beam(&mut m.enamel, p - Y * 0.08, p + Y * 2.75, 0.1, wood(0.85))?;
        }
        let a = foot.at + side * (s * 1.05) + Y * 1.12;
        beam(&mut m.enamel, a - foot.out * 0.9, a + foot.out * 1., 0.085, wood(0.7))?;
        beam(&mut m.enamel, a - foot.out * 0.8 + Y * 1.45, a + foot.out * 0.8 + Y * 1.4, 0.085, wood(0.7))?;
    }
    let edge = foot.at + foot.out * 0.95 + Y * 1.165;
    decking(&mut m.enamel, edge - side * 1.2, edge + side * 1.2, 0.5, 0.15, old_oak(), &mut k.rng)?;
    m.stops.push((foot.at + Y * 1.25, Vec3::new(1.1, 1.25, 0.9)));
    Ok(())
}
