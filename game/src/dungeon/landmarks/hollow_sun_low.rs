//! The Hollow Sun below the sun temple: the clock, its archive and its engine. What the dead
//! still work at stands in their rooms: the winding wheel, the counting bench, the copying desks,
//! the winch. White lamps burn where the clock's light does not reach, and behind false walls lie
//! the clockmaker's room, the chart that Ved kept, the winder's mirrors and Solenne's last summer.
use super::forms::{boss, dimmed, hoop, lathe};
use super::hewn::{axes, block, SAWN, SPLIT};
use super::hollow_sun::{amber, brass, candle, gold, old_oak, pale_stone, polished, table};
use super::room::Room;
use super::works::{drift, foot_along, roof_over, rope, Foot, Works};
use super::*;

/// The one light that the clock does not rule.
pub(super) fn white() -> Color {
    rgb(226, 236, 255)
}
fn straw() -> Color {
    rgb(222, 178, 86)
}
fn paper() -> Color {
    rgb(214, 194, 150)
}
fn ink() -> Color {
    rgb(52, 38, 32)
}

/// A spot of the room, in its own metres.
fn floor(room: &Room, x: f32, z: f32) -> Vec3 {
    let p = Vec3::new(x, 0., z);
    room.floor(p).unwrap_or(p)
}

pub(super) fn prepare(k: &mut Works) -> EngineResult<()> {
    let wheel = winding_wheel(k)?;
    counting_bench(k)?;
    for (room, spots) in [("dripstone", [[-2.2, 1.8], [2., -2.4]]), ("index", [[-3.5, -1.], [3.6, 1.2]]), ("plumb", [[-2.4, 1.2], [2.4, -1.2]])] {
        let room = k.room(room)?;
        let mut m = Casting::default();
        for [x, z] in spots {
            white_lamp(&mut m, &room, floor(&room, x, z))?;
        }
        k.lay(m, vec![room.place()])?;
    }
    night_lamp(k)?;
    copying_room(k)?;
    true_chart(k)?;
    let winch = winch(k)?;
    mirror_walk(k)?;
    summer_room(k)?;
    super::hollow_sun_dress::prepare(k, &[("brass_wheel", wheel), ("windlass", winch)])
}

/// A globe of white glass in a brass cage, on a chain where the roof is low enough and on a stand
/// where it is not.
fn white_lamp(m: &mut Casting, room: &Room, foot: Vec3) -> EngineResult<()> {
    let roof = roof_over(room, foot.x, foot.z);
    let c = foot.with_y(foot.y + if roof < 7. { 2.6 } else { 1.95 });
    if roof < 7. {
        beam(&mut m.bronze, c + Y * 0.2, c.with_y(roof + 0.15), 0.035, dimmed(brass(), 0.5))?;
    } else {
        let stand = [(-0.08, 0.3, 0.), (0.05, 0.3, 0.), (0.1, 0.1, 0.), (0.9, 0.05, 0.), (0.95, 0.08, 0.), (1., 0.05, 0.), (1.68, 0.045, 0.), (1.74, 0.16, 0.), (1.78, 0.02, 0.)];
        turned(&mut m.bronze, foot, stand, 12, dimmed(brass(), 0.7))?;
        m.stops.push((foot + Y * 0.9, Vec3::new(0.28, 0.95, 0.28)));
    }
    boss(&mut m.light, c, 0.135, white())?;
    for i in 0..3 {
        let a = PI * i as f32 / 3.;
        hoop(&mut m.bronze, c, X * a.cos() + Z * a.sin(), Y, 0.19, 0.022, brass())?;
    }
    turned(&mut m.bronze, c + Y * 0.17, [(0., 0.12, 0.), (0.03, 0.09, 0.), (0.07, 0.02, 0.)], 12, brass())?;
    m.lamps.push((c - Y * 0.32, white(), 4.2, 11.));
    Ok(())
}

/// A wheel with teeth in the plane of `u` and `v`.
pub(super) fn gear(m: &mut Mesh, c: Vec3, [u, v]: [Vec3; 2], r: f32, teeth: usize, tint: Color) -> EngineResult<()> {
    let axle = u.cross(v).normalize();
    for s in BOTH {
        hoop(m, c + axle * (s * 0.09), u, v, r, r * 0.09, dimmed(tint, 0.9))?;
    }
    hoop(m, c, u, v, r * 0.96, r * 0.13, tint)?;
    hoop(m, c, u, v, r * 0.2, r * 0.1, dimmed(tint, 0.8))?;
    let spokes = if r > 1.5 { 8 } else { 5 };
    for i in 0..spokes {
        let a = TAU * i as f32 / spokes as f32;
        let d = u * a.cos() + v * a.sin();
        beam(m, c + d * (r * 0.16), c + d * (r * 0.92), r * 0.075, dimmed(tint, 0.85))?;
    }
    for i in 0..teeth {
        let a = TAU * i as f32 / teeth as f32;
        let d = u * a.cos() + v * a.sin();
        beam(m, c + d * (r * 0.98), c + d * (r * 1.09), r * TAU / teeth as f32 * 0.42, dimmed(tint, 0.95))?;
    }
    beam(m, c - axle * 0.35, c + axle * 0.35, r * 0.09, dimmed(tint, 0.6))
}

/// A pail of brass with its hoop, its foot at `p`.
fn pail(m: &mut Mesh, p: Vec3) -> EngineResult<()> {
    turned(m, p, [(0., 0.02, 0.), (0., 0.15, 0.), (0.32, 0.2, 0.), (0.34, 0.215, 0.), (0.34, 0.19, 0.), (0.1, 0.15, 0.), (0.1, 0.01, 0.)], 14, dimmed(gold(), 0.75))?;
    for (y, r) in [(0.08, 0.172), (0.25, 0.195)] {
        hoop(m, p + Y * y, X, Z, r, 0.022, dimmed(gold(), 0.5))?;
    }
    Ok(())
}

/// The great wheel that lifts what the clock lets run down, two cranks on its axle, and an endless
/// chain of pails that goes up into the roof.
fn winding_wheel(k: &mut Works) -> EngineResult<Vec3> {
    let room = k.room("brass_wheel")?;
    let mut m = Casting::default();
    let mut shining = Mesh::new();
    // It is wide: it stands where no way comes near it.
    let Some(foot) = k.feet(&room, 20, 3.4, 7.5).first().copied() else { return Err(bad("no wall in the brass wheel's room is free for the wheel")) };
    let (out, side) = (foot.out, foot.out.cross(Y));
    let hub = foot.at + Y * 3.7;
    gear(&mut shining, hub, [side, Y], 3.1, 44, gold())?;
    for s in BOTH {
        // Its bearings, and the crank that two of them turn.
        let pier = foot.at + out * (s * 1.1);
        block(&mut m.stone, pier + Y * 1.4, axes(flat::yaw_of(out)), Vec3::new(0.55, 1.6, 0.4), pale_stone()[0], SAWN, &mut k.rng)?;
        block(&mut m.stone, pier + Y * 3.36, axes(flat::yaw_of(out)), Vec3::new(0.7, 0.3, 0.5), pale_stone()[1], SAWN, &mut k.rng)?;
        m.stops.push((pier + Y * 1.5, Vec3::splat(0.4) + Vec3::new(0.2, 1.3, 0.2)));
    }
    beam(&mut m.bronze, hub - out * 1.7, hub + out * 2.5, 0.2, dimmed(brass(), 0.5))?;
    let elbow = hub + out * 2.4 + (side * 0.5 - Y).normalize() * 2.1;
    beam(&mut m.bronze, hub + out * 2.4, elbow, 0.13, dimmed(brass(), 0.55))?;
    beam(&mut m.enamel, elbow, elbow + out * 1.1, 0.11, old_oak())?;
    // The pails: up on one side, down on the other.
    for s in BOTH {
        let x = hub + side * (s * 3.25);
        let top = room.wall(x, Y, 24.).map_or(hub.y + 3., |p| p.y);
        rope(&mut m.cloth, x.with_y(0.25), x.with_y(top + 0.2), 0., 0.035)?;
        let mut y = 0.9 + if s > 0. { 0.8 } else { 0. };
        while y < top - 0.8 {
            pail(&mut m.bronze, x.with_y(y) + out * 0.24)?;
            y += 1.6;
        }
    }
    m.turned.push((Place::new(foot.at.x, 2., foot.at.z).with_yaw_deg(flat::yaw_of(out)), Vec3::new(3.1, 2., 0.4)));
    for i in 0..5 {
        let p = foot.at + out * (2.7 + 0.3 * (i % 2) as f32) + side * (-3.4 + 0.62 * i as f32);
        if let Some(p) = room.floor(p) {
            pail(&mut m.bronze, p)?;
        }
    }
    m.lamps.push((hub + out * 3. + Y * 0.6, amber(), 4.5, 13.));
    polished(k, &room, shining)?;
    k.lay(m, vec![room.place()])?;
    Ok(foot.at)
}

/// Where the debtors of the temple were counted: a bench of stone with rings in it, the tallies on
/// the wall behind it, and a scale.
fn counting_bench(k: &mut Works) -> EngineResult<()> {
    let room = k.room("debtors")?;
    let mut m = Casting::default();
    let feet = k.feet(&room, 9, 0.55, 3.);
    for foot in feet.iter().take(3) {
        let side = foot.out.cross(Y);
        let yaw = flat::yaw_of(foot.out);
        block(&mut m.stone, foot.at + Y * 0.4, axes(yaw), Vec3::new(1.5, 0.09, 0.34), pale_stone()[2], SAWN, &mut k.rng)?;
        for s in [-1.1, 0., 1.1] {
            block(&mut m.stone, foot.at + side * s + Y * 0.13, axes(yaw), Vec3::new(0.15, 0.22, 0.28), pale_stone()[1], SAWN, &mut k.rng)?;
            let ring = foot.at + side * (s + 0.35) - foot.out * 0.4 + Y * 1.15;
            hoop(&mut m.bronze, ring, side, Y, 0.1, 0.028, iron())?;
            let end = foot.at + side * (s + 0.42) + foot.out * 0.1 + Y * 0.53;
            for i in 0..9 {
                let p = |t: f32| ring.lerp(end, t) - Y * (0.1 + 0.5 * t * (1. - t));
                let (a, b) = (p(i as f32 / 9.), p((i + 1) as f32 / 9.));
                beam(&mut m.bronze, a, b, if i % 2 == 0 { 0.03 } else { 0.018 }, iron())?;
            }
        }
        // Strokes, five to a bundle.
        for i in 0..38 {
            let (row, n) = (i / 19, i % 19);
            let p = foot.at - foot.out * 0.52 + side * (-1.35 + 0.115 * n as f32 + 0.09 * (n / 5) as f32) + Y * (1.55 + 0.33 * row as f32);
            let Some(hit) = room.wall(p + foot.out * 0.6, -foot.out, 1.6) else { continue };
            let p = hit + foot.out * 0.012;
            beam(&mut m.cloth, p, p + Y * 0.2 + side * if n % 5 == 4 { -0.42 } else { 0.012 }, 0.02, rgb(232, 224, 200))?;
        }
        m.turned.push((Place::new(foot.at.x, 0.24, foot.at.z).with_yaw_deg(yaw), Vec3::new(1.5, 0.25, 0.34)));
    }
    k.lay(m, vec![room.place()])
}

/// Somebody who built the clock and would not sit in its light.
fn night_lamp(k: &mut Works) -> EngineResult<()> {
    let room = k.room("night_lamp")?;
    let mut m = Casting::default();
    let mut shining = Mesh::new();
    white_lamp(&mut m, &room, floor(&room, 0.4, 0.2))?;
    // The bench, and on it the clock as it was meant to be: water in glass, no sun at all.
    if let Some(foot) = foot_along(&room, Vec3::new(-0.6, 1.1, 0.), -Z, 0.8) {
        table(k, &mut m, foot.at, X, 2.6)?;
        let top = foot.at + Y * 0.83;
        for (x, h, full) in [(-0.8, 0.62, 0.8), (-0.45, 0.5, 0.5), (-0.1, 0.38, 0.2)] {
            let p = top + X * x;
            turned(&mut m.bronze, p, [(0., 0.09, 0.), (0.03, 0.085, 0.), (0.05, 0.02, 0.)], 12, brass())?;
            turned(&mut m.lens, p + Y * 0.05, [(0., 0.02, 0.), (0., 0.055, 0.), (h * full, 0.055, 0.), (h * full, 0.005, 0.)], 12, rgb(120, 176, 190))?;
            for a in [0., 2.1, 4.2f32] {
                let d = X * a.cos() * 0.066 + Z * a.sin() * 0.066;
                beam(&mut m.bronze, p + d + Y * 0.03, p + d + Y * (h + 0.05), 0.014, brass())?;
            }
            hoop(&mut m.bronze, p + Y * (h + 0.05), X, Z, 0.066, 0.02, brass())?;
        }
        gear(&mut shining, top + X * 0.35 + Y * 0.32, [X, Y], 0.27, 24, gold())?;
        gear(&mut shining, top + X * 0.76 + Y * 0.24, [X, Y], 0.12, 12, gold())?;
        candle(&mut m, top + X * 1.1, 0.05)?;
        m.lamps.push((top + X * 0.2 + Y * 0.9 + foot.out * 0.4, white(), 2., 6.));
    }
    // A bed that was made, and a blanket folded on it.
    if let Some(foot) = foot_along(&room, Vec3::new(0., 1., 0.6), X, 0.75) {
        let yaw = flat::yaw_of(foot.out);
        block(&mut m.enamel, foot.at + Y * 0.3, axes(yaw), Vec3::new(1.05, 0.07, 0.5), old_oak(), SAWN, &mut k.rng)?;
        for (s, o) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            let p = foot.at + foot.out.cross(Y) * (s * 0.92) + foot.out * (o * 0.4);
            beam(&mut m.enamel, p - Y * 0.05, p + Y * 0.4, 0.1, dimmed(old_oak(), 0.75))?;
        }
        block(&mut m.cloth, foot.at + Y * 0.42, axes(yaw + 1.), Vec3::new(0.98, 0.06, 0.45), rgb(196, 182, 150), SPLIT, &mut k.rng)?;
        block(&mut m.cloth, foot.at + foot.out.cross(Y) * 0.55 + Y * 0.52, axes(yaw + 6.), Vec3::new(0.3, 0.05, 0.34), rgb(66, 84, 116), SPLIT, &mut k.rng)?;
        m.turned.push((Place::new(foot.at.x, 0.28, foot.at.z).with_yaw_deg(yaw), Vec3::new(1.05, 0.28, 0.5)));
    }
    polished(k, &room, shining)?;
    k.lay(m, vec![room.place()])
}

/// A sheet with circles and a sun on it, that hangs before a wall or from a roof: `out` is where it
/// looks. The sun of all but one is struck out.
fn chart(k: &mut Works, m: &mut Casting, c: Vec3, out: Vec3, half: Vec2, struck: bool) -> EngineResult<()> {
    let side = out.cross(Y);
    block(&mut m.cloth, c, axes(flat::yaw_of(out)), Vec3::new(half.x, half.y, 0.012), dimmed(paper(), if struck { 0.72 } else { 1. }), SPLIT, &mut k.rng)?;
    for s in BOTH {
        beam(&mut m.enamel, c + Y * (s * half.y) - side * (half.x + 0.12), c + Y * (s * half.y) + side * (half.x + 0.12), 0.06, dimmed(old_oak(), 0.8))?;
    }
    let r = half.x.min(half.y);
    for face in [out, -out] {
        let c = c + face * 0.02;
        for (i, f) in [0.3, 0.52, 0.74, 0.9].into_iter().enumerate() {
            hoop(&mut m.cloth, c, side, Y, r * f, 0.012, ink())?;
            let a = 0.8 + 1.7 * i as f32;
            lathe(&mut m.cloth, c + (side * a.cos() + Y * a.sin()) * (r * f), [face, Y], &[(0., r * 0.045, 0.), (0.008, r * 0.04, 0.), (0.008, 0.001, 0.)], 10, |_| ink())?;
        }
        let sun = if struck { &mut m.cloth } else { &mut m.bronze };
        lathe(sun, c, [face, Y], &[(0., r * 0.17, 0.), (0.01, r * 0.16, 0.), (0.01, 0.001, 0.)], 18, |_| if struck { dimmed(gold(), 0.6) } else { gold() })?;
        for i in 0..12 {
            let a = TAU * i as f32 / 12.;
            let d = side * a.cos() + Y * a.sin();
            beam(&mut m.cloth, c + d * (r * 0.19), c + d * (r * 0.26), 0.012, ink())?;
        }
        if struck {
            for s in BOTH {
                let d = (side * s + Y * 0.7) * (r * 0.24);
                beam(&mut m.cloth, c - d + face * 0.018, c + d + face * 0.018, 0.045, rgb(120, 26, 20))?;
            }
        }
    }
    Ok(())
}

/// Rows of desks where the year is still being copied, charts on cords over them, and on each of
/// them the sun struck out.
fn copying_room(k: &mut Works) -> EngineResult<()> {
    let room = k.room("scriptorium")?;
    let mut m = Casting::default();
    let mut lit = 0;
    for (row, far) in [(-1., 4.4), (1., 4.4), (-1., 7.8), (1., 7.8)] {
        for i in 0..10 {
            let at = Vec3::new(-29. + 6.4 * i as f32, 0., row * far);
            if room.on_a_way(at, 2.) || room.air(at + Y * 1.2) < 1.6 {
                continue;
            }
            let Some(at) = room.floor(at) else { continue };
            let away = k.rng.range([-0.5, 0.5]);
            desk(k, &mut m, at + X * away, -row, lit % 3 == 0)?;
            lit += 1;
        }
    }
    for i in 0..5 {
        let x = -25. + 12.4 * i as f32;
        let roof = roof_over(&room, x, 0.);
        if roof < 6.2 || room.on_a_way(Vec3::new(x, 0., 0.), 2.) {
            continue;
        }
        let c = Vec3::new(x, 4.7, 0.);
        let out = if i % 2 == 0 { X } else { -X };
        chart(k, &mut m, c, out, Vec2::new(1.5, 1.1), true)?;
        for s in BOTH {
            let p = c + Z * (s * 1.4) + Y * 1.1;
            rope(&mut m.cloth, p, p.with_y(roof_over(&room, p.x, p.z) + 0.15), 0., 0.02)?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// A sloped desk with a stool before it: `way` along z is where the clerk looks.
fn desk(k: &mut Works, m: &mut Casting, at: Vec3, way: f32, burns: bool) -> EngineResult<()> {
    let ahead = Z * way;
    let yaw = flat::yaw_of(ahead);
    for s in BOTH {
        block(&mut m.enamel, at + X * (s * 0.62) + Y * 0.5, axes(yaw), Vec3::new(0.05, 0.56, 0.32), dimmed(old_oak(), 0.7), SAWN, &mut k.rng)?;
    }
    let (low, high) = (at - ahead * 0.38 + Y * 0.98, at + ahead * 0.38 + Y * 1.22);
    for i in 0..4 {
        let t = (i as f32 + 0.5) / 4.;
        let p = low.lerp(high, t);
        beam(&mut m.enamel, p - X * 0.78, p + X * 0.78, 0.186, dimmed(old_oak(), 0.85 + 0.06 * (i % 3) as f32))?;
    }
    // The sheet lies on it, half written.
    let slope = (high - low).normalize();
    let up = slope.cross(X).normalize();
    let up = if up.y < 0. { -up } else { up };
    let page = low.lerp(high, 0.52) + up * 0.105;
    block(&mut m.cloth, page, [X, up, X.cross(up)], Vec3::new(0.36, 0.008, 0.27), paper(), SPLIT, &mut k.rng)?;
    for i in 0..k.rng.count([3, 7]) {
        let p = page + slope * (0.2 - 0.055 * i as f32) + up * 0.012;
        beam(&mut m.cloth, p - X * 0.28, p + X * (0.28 - 0.1 * (i % 3) as f32), 0.012, ink())?;
    }
    let stool = at - ahead * 0.95;
    turned(&mut m.enamel, stool, [(-0.05, 0.16, 0.), (0.06, 0.17, 0.), (0.1, 0.06, 0.), (0.5, 0.05, 0.), (0.53, 0.2, 0.), (0.58, 0.2, 0.), (0.58, 0.01, 0.)], 10, dimmed(old_oak(), 0.8))?;
    m.stops.push((at + Y * 0.6, Vec3::new(0.78, 0.62, 0.42)));
    m.stops.push((stool + Y * 0.29, Vec3::new(0.18, 0.29, 0.18)));
    let p = at + X * 0.62 + ahead * 0.33 + Y * 1.3;
    candle(m, p, if burns { 0.16 } else { 0.05 })?;
    if burns {
        m.lamps.push((p + Y * 0.55 - ahead * 0.2, amber(), 2.4, 6.5));
    }
    Ok(())
}

/// The day of the eclipse, on the one chart that was not struck.
fn true_chart(k: &mut Works) -> EngineResult<()> {
    let room = k.room("true_chart")?;
    let mut m = Casting::default();
    if let Some(foot) = foot_along(&room, Vec3::new(0., 1.3, 0.), -Z, 0.35) {
        chart(k, &mut m, foot.at + Y * 2.15, foot.out, Vec2::new(1.7, 1.35), false)?;
        let c = foot.at + foot.out * 0.05 + Y * 2.15;
        // The black disc, four minutes into the sun.
        lathe(&mut m.cloth, c + foot.out * 0.012 + foot.out.cross(Y) * 0.09 + Y * 0.05, [foot.out, Y], &[(0., 0.2, 0.), (0.012, 0.195, 0.), (0.012, 0.001, 0.)], 18, |_| rgb(18, 15, 16))?;
        for s in BOTH {
            let p = foot.at + foot.out * 0.5 + foot.out.cross(Y) * (s * 1.9);
            turned(&mut m.bronze, p, [(-0.06, 0.2, 0.), (0.04, 0.2, 0.), (0.08, 0.05, 0.), (1.2, 0.035, 0.), (1.24, 0.11, 0.), (1.27, 0.01, 0.)], 12, dimmed(brass(), 0.7))?;
            candle(&mut m, p + Y * 1.26, 0.13)?;
            m.stops.push((p + Y * 0.65, Vec3::new(0.18, 0.65, 0.18)));
        }
        m.lamps.push((c + foot.out * 1.3 + Y * 0.6, white(), 3.4, 8.));
    }
    white_lamp(&mut m, &room, floor(&room, 2.6, 1.6))?;
    // What was cut out of the books, swept into a corner.
    for (x, z, r) in [(-3.1, 2.4, 0.9), (3.2, -2., 0.6)] {
        drift(&mut m.cloth, Vec3::new(x, 0., z), [r, r * 0.8], 0.22, x.to_bits() as u64, [dimmed(paper(), 0.7), paper()])?;
    }
    k.lay(m, vec![room.place()])
}

/// The winch that hauls the engine's weight up, by hand, once a night.
fn winch(k: &mut Works) -> EngineResult<Vec3> {
    let room = k.room("windlass")?;
    let mut m = Casting::default();
    let mut shining = Mesh::new();
    let feet = k.feet(&room, 12, 1.9, 4.2);
    let Some(foot) = feet.first().copied() else { return Err(bad("no wall in the winding house is free for the winch")) };
    let (out, side) = (foot.out, foot.out.cross(Y));
    let hub = foot.at + Y * 1.45;
    for s in BOTH {
        let p = foot.at + side * (s * 1.7);
        for o in BOTH {
            beam(&mut m.enamel, p + out * (o * 0.75) - Y * 0.08, p + out * (o * 0.06) + Y * 1.7, 0.18, dimmed(old_oak(), 0.8))?;
        }
        // Four spokes to push on.
        for i in 0..4 {
            let a = PI * 0.5 * i as f32 + 0.5;
            let d = out * a.cos() + Y * a.sin();
            beam(&mut m.enamel, hub + side * (s * 2.05), hub + side * (s * 2.05) + d * 1.05, 0.08, old_oak())?;
        }
    }
    beam(&mut m.bronze, hub - side * 2.2, hub + side * 2.2, 0.16, dimmed(brass(), 0.5))?;
    lathe(&mut m.enamel, hub - side * 1.2, [side, Y], &[(0., 0.5, 0.), (0.1, 0.5, 0.), (0.1, 0.34, 0.), (2., 0.34, 0.), (2., 0.5, 0.), (2.1, 0.5, 0.), (2.1, 0.01, 0.)], 18, |i| dimmed(old_oak(), 0.8 + 0.05 * (i % 4) as f32))?;
    for i in 0..13 {
        hoop(&mut m.cloth, hub - side * (0.95 - 0.13 * i as f32), out, Y, 0.37, 0.09, rgb(168, 140, 98))?;
    }
    gear(&mut shining, hub + side * 1.42, [out, Y], 0.95, 30, gold())?;
    let top = room.wall(hub, Y, 20.).map_or(6., |p| p.y);
    rope(&mut m.cloth, hub + out * 0.37, (hub + out * 0.5).with_y(top + 0.2), 0., 0.045)?;
    m.turned.push((Place::new(foot.at.x, 0.95, foot.at.z).with_yaw_deg(flat::yaw_of(out)), Vec3::new(2.2, 0.95, 0.8)));
    m.lamps.push((hub + out * 1.8 + Y * 1.4, amber(), 3.6, 10.));
    polished(k, &room, shining)?;
    k.lay(m, vec![room.place()])?;
    Ok(foot.at)
}

/// The way the winder went, past the guard: mirrors that hand one white light on from each to each.
fn mirror_walk(k: &mut Works) -> EngineResult<()> {
    let room = k.room("mirror_walk")?;
    let mut m = Casting::default();
    let mut shining = Mesh::new();
    let mut line = vec![];
    for (x, row) in [(-7.5, 1.), (-2.6, -1.), (2.6, 1.), (7.5, -1.)] {
        let Some(foot) = foot_along(&room, Vec3::new(x, 1.2, 0.), Z * row, 0.95) else { continue };
        if room.on_a_way(foot.at, 2.2) {
            continue;
        }
        let look = (foot.out + X * 0.5).normalize();
        let c = foot.at + Y * 1.75;
        // A dish of polished brass in its ring.
        lathe(&mut shining, c - look * 0.05, [look, Y], &[(0., 0.02, 0.), (0., 0.86, 0.), (0.1, 0.9, 0.), (0.12, 0.86, 0.), (0.05, 0.55, 0.), (0.03, 0.01, 0.)], 32, |_| rgb(238, 208, 150))?;
        hoop(&mut m.bronze, c, look.cross(Y), Y, 0.93, 0.07, dimmed(brass(), 0.6))?;
        for s in BOTH {
            let p = c + look.cross(Y) * (s * 0.98);
            beam(&mut m.bronze, p.with_y(-0.05), p + Y * 0.12, 0.09, dimmed(brass(), 0.5))?;
        }
        beam(&mut m.bronze, foot.at - look.cross(Y) * 1.02 + Y * 0.12, foot.at + look.cross(Y) * 1.02 + Y * 0.12, 0.1, dimmed(brass(), 0.5))?;
        m.stops.push((foot.at + Y * 1.3, Vec3::new(1., 1.3, 0.4)));
        line.push(c + look * 0.06);
        m.lamps.push((c + look * 0.8, white(), 3.2, 9.));
    }
    let lamp = floor(&room, -10.6, -1.6);
    white_lamp(&mut m, &room, lamp)?;
    line.insert(0, lamp + Y * 1.95);
    super::hollow_sun_dress::beams_between(k, &room, &line)?;
    polished(k, &room, shining)?;
    k.lay(m, vec![room.place()])
}

/// A sheaf of dry wheat, tied in its middle.
fn sheaf(k: &mut Works, m: &mut Mesh, at: Vec3, h: f32) -> EngineResult<()> {
    for i in 0..34 {
        let a = 2.4 * i as f32;
        let r = 0.022 * (i as f32).sqrt() * 1.5;
        let d = Vec3::new(a.cos(), 0., a.sin());
        let (foot, waist, top) = (at + d * r * 1.7 - Y * 0.03, at + d * r + Y * (h * 0.48), at + d * (r * 3. + 0.03) + Y * (h * k.rng.range([0.86, 1.04])));
        let tint = dimmed(straw(), k.rng.range([0.7, 1.05]));
        beam(m, foot, waist, 0.017, tint)?;
        beam(m, waist, top, 0.015, tint)?;
        beam(m, top, top + (top - waist).normalize() * 0.13, 0.036, dimmed(straw(), k.rng.range([0.85, 1.15])))?;
    }
    hoop(m, at + Y * (h * 0.48), X, Z, 0.2, 0.05, dimmed(straw(), 0.6))
}

/// The room she had built for the child who asked her to let it be summer: a window that is no
/// window with the evening sun in it, a wheat field on the wall, and a table laid for two.
fn summer_room(k: &mut Works) -> EngineResult<()> {
    let room = k.room("summer_room")?;
    let mut m = Casting::default();
    if let Some(foot) = foot_along(&room, Vec3::new(1., 1.4, 0.), X, 0.16) {
        painted_field(k, &mut m, foot)?;
        // The sun stands a hand's breadth over the wheat.
        let c = foot.at + Y * 2.3 + foot.out * 0.1;
        lathe(&mut m.light, c, [foot.out, Y], &[(0., 0.6, 0.), (0.05, 0.58, 0.), (0.09, 0.4, 0.), (0.1, 0.01, 0.)], 28, |_| rgb(255, 186, 96))?;
        m.lamps.push((c + foot.out * 1.5, rgb(255, 178, 92), 9., 19.));
    }
    for (x, z, h) in [(6.2, -5.6, 1.3), (5.4, -6., 1.1), (6.4, 5.4, 1.35), (5.5, 5.9, 1.15), (-5.8, -5.7, 1.2)] {
        let at = floor(&room, x, z);
        if room.air(at + Y) > 0.35 {
            sheaf(k, &mut m.cloth, at, h)?;
            m.stops.push((at + Y * h * 0.5, Vec3::new(0.24, h * 0.5, 0.24)));
        }
    }
    let at = floor(&room, 2.6, 0.);
    table(k, &mut m, at, Z, 1.9)?;
    for (s, small) in [(-1., false), (1., true)] {
        let p = at + X * (s * 0.02) + Z * (s * 0.55) + Y * 0.83;
        let r = if small { 0.1 } else { 0.14 };
        turned(&mut m.stone, p, [(0., r * 0.5, 0.), (0.02, r * 0.5, 0.), (r * 0.7, r, 0.), (r * 0.7, r * 0.88, 0.), (0.03, r * 0.4, 0.), (0.03, 0.005, 0.)], 14, pale_stone()[2])?;
        // Two stools, one of them for a child.
        let q = at + Z * (s * 1.55);
        let h = if small { 0.34 } else { 0.5 };
        for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            beam(&mut m.enamel, q + X * (x * 0.17) + Z * (z * 0.17) - Y * 0.04, q + X * (x * 0.12) + Z * (z * 0.12) + Y * h, 0.055, dimmed(old_oak(), 0.8))?;
        }
        block(&mut m.enamel, q + Y * h, axes(4.), Vec3::new(0.21, 0.035, 0.21), old_oak(), SAWN, &mut k.rng)?;
        m.stops.push((q + Y * (h * 0.5), Vec3::new(0.2, h * 0.5, 0.2)));
        if small {
            straw_hat(&mut m.cloth, q + Y * (h + 0.04))?;
        }
    }
    // Bread that is a stone by now, and a jug.
    boss(&mut m.enamel, at + X * 0.05 + Y * 0.89, 0.11, rgb(150, 104, 62))?;
    turned(&mut m.stone, at + X * 0.2 - Z * 0.2 + Y * 0.82, [(0., 0.07, 0.), (0.09, 0.11, 0.), (0.2, 0.06, 0.), (0.27, 0.075, 0.), (0.27, 0.06, 0.), (0.12, 0.05, 0.), (0.12, 0.005, 0.)], 14, rgb(150, 160, 168))?;
    for (x, z, r) in [(5.2, -3.4, 1.3), (5.6, 2.9, 1.5), (-1., 4.8, 1.)] {
        drift(&mut m.cloth, floor(&room, x, z), [r, r * 0.8], 0.1, x.to_bits() as u64, [dimmed(straw(), 0.65), straw()])?;
    }
    k.lay(m, vec![room.place()])
}

fn straw_hat(m: &mut Mesh, at: Vec3) -> EngineResult<()> {
    turned(m, at, [(0., 0.01, 0.), (0., 0.21, 0.), (0.018, 0.21, 0.), (0.025, 0.11, 0.), (0.1, 0.095, 0.), (0.125, 0.05, 0.), (0.13, 0.002, 0.)], 18, straw())?;
    hoop(m, at + Y * 0.035, X, Z, 0.112, 0.024, rgb(150, 46, 36))
}

/// Plaster on the back wall: an evening sky over a field of wheat, a little of it flaked off.
fn painted_field(k: &mut Works, m: &mut Casting, foot: Foot) -> EngineResult<()> {
    let side = foot.out.cross(Y);
    let yaw = flat::yaw_of(foot.out);
    let sky = [rgb(255, 196, 112), rgb(250, 178, 104), rgb(230, 156, 110), rgb(188, 134, 122), rgb(130, 112, 128)];
    for (i, tint) in sky.into_iter().enumerate() {
        let y = 1.75 + 0.42 * i as f32;
        for j in 0..6 {
            // Flaked away near the top.
            if i + 2 > 4 && k.rng.chance(0.25) {
                continue;
            }
            let c = foot.at + side * (-3.5 + 1.4 * j as f32) + Y * y;
            let tint = dimmed(tint, 1. - 0.035 * (j as f32 - 2.5).abs());
            block(&mut m.cloth, c, axes(yaw), Vec3::new(0.7, 0.21, 0.05), tint, SPLIT, &mut k.rng)?;
        }
    }
    for i in 0..5 {
        let y = 0.12 + 0.31 * i as f32;
        let tint = [rgb(150, 98, 36), rgb(178, 120, 44), rgb(200, 142, 56), rgb(216, 160, 72), rgb(226, 176, 92)][i];
        for j in 0..6 {
            let c = foot.at + side * (-3.5 + 1.4 * j as f32) + Y * y + foot.out * 0.004 * (j % 2) as f32;
            block(&mut m.cloth, c, axes(yaw), Vec3::new(0.7, 0.158, 0.05), dimmed(tint, 0.94 + 0.03 * (j % 3) as f32), SPLIT, &mut k.rng)?;
        }
    }
    // Every ear a stroke of the brush, small on the skyline and tall in front.
    for i in 0..230 {
        let row = i % 5;
        let y = 1.5 - 0.3 * row as f32;
        let s = k.rng.range([-4.1, 4.1]);
        let h = 0.12 + 0.09 * row as f32;
        let a = foot.at + side * s + Y * (y - h * 0.5) + foot.out * 0.058;
        let lean = side * k.rng.range([-0.06, 0.06]);
        beam(&mut m.cloth, a, a + Y * h + lean, 0.012 + 0.004 * row as f32, dimmed(straw(), k.rng.range([0.6, 1.12])))?;
    }
    Ok(())
}
