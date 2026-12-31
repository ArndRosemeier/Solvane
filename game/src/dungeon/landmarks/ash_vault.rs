//! The Ash Vault: the star clock of the Silver Concord's surveyors, hung in the middle of a
//! hall with a gallery round it, broken since the second moon fell. The watch's bunks, the
//! winder's drum, and star-ash in every corner.
use super::forms::dimmed;
use super::hewn::{axes, block, stone_of, SPLIT};
use super::room::Room;
use super::super::{tide::Wheel, weather};
use super::works::{arch, decking, doorway, drift, foot_along, roof_over, Works};
use super::*;

/// The gallery over the floor of the hall, and how far out its edge runs (m).
const GALLERY_M: f32 = 8.;
const EDGE_M: f32 = 11.75;
/// The middle of the clock over the floor of the hall.
const HEART_M: f32 = 12.2;
/// The moon that is left goes round once in this many seconds.
const MOON_S: f32 = 74.;

fn red() -> [Color; 2] {
    // The stone is redder than the hall's own rock, so it is cooled down to it.
    [rgb(208, 226, 224), rgb(182, 196, 196)]
}
fn brass() -> Color {
    rgb(196, 142, 74)
}
fn verdigris() -> Color {
    rgb(104, 132, 110)
}
fn silver() -> Color {
    rgb(214, 224, 236)
}
fn cot() -> Color {
    rgb(142, 112, 84)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    mouth(&mut k)?;
    gallery(&mut k)?;
    clock(&mut k)?;
    fallen_ring(&mut k)?;
    dial(&mut k)?;
    bunks(&mut k)?;
    winding_drum(&mut k)?;
    second_moon(&mut k)?;
    ways(&mut k)?;
    ash(&mut k)?;
    Ok(k.art)
}

/// Eight cut stones round the way in, and a bronze moon over the keystone.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> =
        k.w.mouths().map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())).collect();
    let mut m = Casting::default();
    for side in BOTH {
        let mut pier = Mesh::new();
        for i in 0..3 {
            let c = Vec3::new(side * 3.65, 0.42 + 0.86 * i as f32, 3.2);
            block(&mut pier, c, axes(0.), Vec3::new(0.6, 0.42, 0.66), red()[i % 2], SPLIT, &mut k.rng)?;
        }
        m.solid(&pier);
        m.stone.append_translated(&pier, Vec3::ZERO)?;
    }
    arch(&mut m.stone, Vec3::new(0., 2.6, 3.2), X, [3.6, 3.1], [0.8, 1.15], red(), &mut k.rng)?;
    hoop(&mut m.bronze, Vec3::new(0., 6.9, 3.2), X, Y, 0.62, 0.12, brass())?;
    k.lay(m, places)
}

/// The eight sides of the hall: the middle of each side's edge, the way along it, the way out.
fn sides() -> impl Iterator<Item = (usize, Vec3, Vec3)> {
    (0..8).map(|i| {
        let a = TAU * i as f32 / 8.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        (i, out.cross(Y), out)
    })
}

/// A kerb and a balustrade round the gallery. In two places it went down with the ring.
fn gallery(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let long = EDGE_M * 2. * (PI / 8.).tan();
    let mut m = Casting::default();
    for (i, along, out) in sides() {
        let axes = [along, Y, -out];
        let edge = out * EDGE_M;
        let mut kerb = Mesh::new();
        for j in 0..7 {
            let t = (j as f32 - 3.) / 7. * long;
            let half = Vec3::new(long / 14. - 0.012, 0.36, 0.36);
            block(&mut kerb, edge + along * t + Y * (GALLERY_M - 0.27), axes, half, red()[j % 2], SPLIT, &mut k.rng)?;
        }
        m.stone.append_translated(&kerb, Vec3::ZERO)?;
        // The side that faces the way in is half gone, the one across it at one end.
        let gone = |t: f32| match i {
            3 => t > -2.2,
            6 => t.abs() < 1.7,
            _ => false,
        };
        for j in 0..12 {
            let t = (j as f32 - 5.5) / 12. * long;
            if gone(t) {
                continue;
            }
            let foot = edge + along * t + Y * (GALLERY_M + 0.09);
            block(&mut m.stone, foot + Y * 0.36, axes, Vec3::new(0.11, 0.37, 0.11), red()[j % 2], SPLIT, &mut k.rng)?;
        }
        for j in 0..6 {
            let t = (j as f32 - 2.5) / 6. * long;
            if gone(t - 0.5) || gone(t + 0.5) {
                continue;
            }
            let c = edge + along * t + Y * (GALLERY_M + 0.92);
            let half = Vec3::new(long / 12. - 0.01, 0.11, 0.2);
            block(&mut m.stone, c, axes, half, red()[(j + i) % 2], SPLIT, &mut k.rng)?;
            let mut stop = Place::new(c.x, c.y - 0.45, c.z).with_yaw_deg(flat::yaw_of(out));
            stop.scale = 1.;
            m.turned.push((stop, Vec3::new(half.x, 0.56, 0.2)));
        }
        // A post at every corner, with a bronze knob the watch has polished.
        let corner = edge + along * (long * 0.5) + Y * GALLERY_M;
        if i != 2 {
            block(&mut m.stone, corner + Y * 0.6, axes, Vec3::new(0.27, 0.66, 0.27), red()[0], SPLIT, &mut k.rng)?;
            m.stops.push((corner + Y * 0.6, Vec3::new(0.27, 0.66, 0.27)));
            boss(&mut m.bronze, corner + Y * 1.42, 0.19, brass())?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// A ball, `r` out from `c`.
fn ball(m: &mut Mesh, c: Vec3, r: f32, color: Color) -> EngineResult<()> {
    let ring = |i: usize| {
        let a = PI * i as f32 / 24.;
        (-r * a.cos(), (r * a.sin()).max(r * 0.02), 0.)
    };
    turned(m, c, std::array::from_fn::<_, 25, _>(ring), 44, color)
}

/// The clock: three rings that stand still, askew since that night, a lamp for the sun, and
/// one arm that goes on carrying its moon round. The other arm ends in the air.
fn clock(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let roof = roof_over(&room, 0., 0.);
    let heart = Y * HEART_M;
    // They turn about one axle, across the hall, and it still holds them together.
    let tilt = |deg: f32| engine::glam::Quat::from_axis_angle(X, deg.to_radians()) * Y;
    let mut m = Casting::default();
    // The great meridian, two hands of bronze thick, and its two sisters inside.
    for (r, w, lean, color) in [(6.4, 0.42, 9., brass()), (6.4, 0.3, 90., verdigris()), (5.5, 0.26, 24., brass())] {
        let (a, b) = (X, tilt(lean));
        hoop(&mut m.bronze, heart, a, b, r, w, color)?;
        for i in 0..24 {
            // The marks of the hours stand proud on its inner side.
            let t = TAU * i as f32 / 24.;
            let out = a * t.cos() + b * t.sin();
            beam(&mut m.bronze, heart + out * (r - w * 0.45), heart + out * (r - w * 0.5 - 0.22), 0.09, dimmed(color, 0.8))?;
        }
    }
    for side in BOTH {
        beam(&mut m.bronze, heart + X * side * 5.3, heart + X * side * 6.75, 0.24, iron())?;
    }
    // The shaft it hangs on, and four chains, one of them slack and broken.
    beam(&mut m.bronze, heart + Y * 0.8, Y * (roof + 0.4), 0.34, iron())?;
    beam(&mut m.bronze, heart + Y * 6.3, heart + tilt(9.) * 6.4, 0.24, iron())?;
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.;
        let out = Vec3::new(a.cos(), 0., a.sin());
        let (low, high) = (heart + out * 6.4 + Y * 0.1, out * 6.6 + Y * (roof_over(&room, out.x * 6.6, out.z * 6.6) + 0.3));
        if i == 1 {
            chain(&mut m.bronze, high, high - Y * 4.2)?;
        } else {
            chain(&mut m.bronze, high, low)?;
        }
    }
    // The sun: a caged lamp that has burnt since the Concord lit it.
    ball(&mut m.light, heart, 0.62, warm())?;
    beam(&mut m.bronze, heart - Y * 0.95, heart + Y * 0.95, 0.12, iron())?;
    for i in 0..3 {
        let a = PI * i as f32 / 3.;
        hoop(&mut m.bronze, heart, Vec3::new(a.cos(), 0., a.sin()), Y, 0.86, 0.09, brass())?;
    }
    m.lamps.push((heart - Y * 1.6, rgb(255, 176, 96), 26., 24.));
    // The other arm: a stump of torn bronze that points where the second moon was.
    let gone = Vec3::new(0.86, 0.12, -0.5).normalize();
    beam(&mut m.bronze, heart + gone * 0.5, heart + gone * 2.7, 0.2, verdigris())?;
    beam(&mut m.bronze, heart + gone * 2.7, heart + gone * 3.2 - Y * 0.4, 0.13, verdigris())?;
    k.lay(m, vec![room.place()])?;

    let mut arm = Mesh::new();
    beam(&mut arm, X * 0.85, X * 4.4, 0.19, brass())?;
    beam(&mut arm, -X * 0.85, -X * 2.3, 0.26, brass())?;
    hoop(&mut arm, Vec3::ZERO, X, Z, 0.98, 0.14, brass())?;
    ball(&mut arm, -X * 2.4, 0.34, iron())?;
    weather::metal().apply_scaled(&mut arm, 1.6)?;
    let at = room.place().to_matrix().transform_point3(heart);
    let stand = Place::new(at.x, at.y, at.z).with_yaw_deg(room.place().yaw_degrees);
    k.art.rotors.push(Wheel::turning(arm.prepare(), stand, MOON_S));
    let mut moon = Mesh::new();
    ball(&mut moon, X * 4.75, 0.5, silver())?;
    super::finish::silver()?.apply_scaled(&mut moon, 1.2)?;
    k.art.rotors.push(Wheel::turning(moon.prepare(), stand, MOON_S));
    Ok(())
}

/// A chain from `a` to `b`, link by link.
fn chain(m: &mut Mesh, a: Vec3, b: Vec3) -> EngineResult<()> {
    const LINK_M: f32 = 0.44;
    let run = b - a;
    let dir = run.normalize();
    let side = dir.cross(if dir.y.abs() > 0.9 { X } else { Y }).normalize();
    let n = (run.length() / LINK_M).round() as usize;
    for i in 0..n {
        let c = a + run * ((i as f32 + 0.5) / n as f32);
        let across = if i % 2 == 0 { side } else { dir.cross(side) };
        hoop(m, c, dir * 1.25, across * 0.8, 0.2, 0.085, iron())?;
    }
    Ok(())
}

/// The outermost ring came down that night. It leans on the gallery where it broke it.
fn fallen_ring(k: &mut Works) -> EngineResult<()> {
    const R: f32 = 5.1;
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    // From the foot on the floor up to the broken edge, towards side 3 of the hall.
    let a = TAU * 3. / 8.;
    let out = Vec3::new(a.sin(), 0., a.cos());
    let foot = out * 5.2 - Y * 0.12;
    let up = (out * EDGE_M + Y * (GALLERY_M + 0.45) - foot).normalize();
    let along = out.cross(Y);
    let mid = foot + up * R;
    // Broken: two thirds of it still hold together.
    let bit = |t: f32| mid + (along * t.sin() - up * t.cos()) * R;
    let n = 34;
    for i in 0..n {
        let t = |i: usize| -2.0 + 4.35 * i as f32 / n as f32;
        beam(&mut m.bronze, bit(t(i)), bit(t(i + 1)), 0.36, if i % 5 == 0 { brass() } else { verdigris() })?;
        if i % 3 == 0 {
            let p = bit(t(i));
            beam(&mut m.bronze, p, p + (mid - p).normalize() * 0.42, 0.1, brass())?;
        }
    }
    // Its broken piece, flat in the ash.
    for i in 0..7 {
        let t = |i: usize| 0.4 + 0.16 * i as f32;
        let at = |t: f32| Vec3::new(6.4 + 5. * t.cos() - 5., 0.1, -1.5 + 5. * t.sin() - 2.);
        beam(&mut m.bronze, at(t(i)), at(t(i + 1)), 0.34, verdigris())?;
    }
    // Stones of the balustrade below it.
    for _ in 0..13 {
        let p = out * k.rng.range([7.4, 10.6]) + along * k.rng.range([-4.2, 4.2]);
        let h = Vec3::new(k.rng.range([0.16, 0.42]), k.rng.range([0.12, 0.24]), k.rng.range([0.14, 0.3]));
        let turn = axes(k.rng.range([0., 180.]));
        block(&mut m.stone, p + Y * (h.y - 0.05), turn, h, red()[1], SPLIT, &mut k.rng)?;
    }
    k.lay(m, vec![room.place()])
}

/// The hours let into the floor in bronze, for the shadow of the moons to fall on.
fn dial(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    for (r, w) in [(8.3, 0.2), (6.9, 0.13), (2.1, 0.2)] {
        hoop(&mut m.bronze, Y * -0.03, X, Z, r, w, brass())?;
    }
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let from = if i % 3 == 0 { 2.3 } else { 5.6 };
        beam(&mut m.bronze, out * from - Y * 0.02, out * 6.75 - Y * 0.02, 0.13, brass())?;
    }
    k.lay(m, vec![room.place()])
}

/// The watch slept in rows along both walls. Some of the cots gave way under the ash.
fn bunks(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let mut m = Casting::default();
    for side in BOTH {
        for (i, z) in [-10.2f32, -1.2, 10.9].into_iter().enumerate() {
            let Some(foot) = foot_along(&room, Y * 1.2 + Z * z, X * side, 1.2) else { continue };
            if room.on_a_way(foot.at, 3.4) {
                continue;
            }
            let down = side < 0. && i == 1;
            let y = if down { 0.2 } else { 0.62 };
            let (a, b) = (foot.at - Z * 1.05 + Y * y, foot.at + Z * 1.05 + Y * if down { 0.62 } else { y });
            decking(&mut m.enamel, a, b, 1.15, 0.12, cot(), &mut k.rng)?;
            for s in BOTH {
                let rail = X * s * 0.42 - Y * 0.1;
                beam(&mut m.enamel, a + rail, b + rail, 0.1, dimmed(cot(), 0.8))?;
            }
            for (p, h) in [(a, a.y), (b, b.y)] {
                for s in BOTH {
                    let leg = p + X * s * 0.52;
                    beam(&mut m.enamel, leg.with_y(-0.05), leg.with_y(h + if p == b { 0.55 } else { 0.12 }), 0.13, dimmed(cot(), 0.8))?;
                }
            }
            beam(&mut m.enamel, b - X * 0.52 + Y * 0.5, b + X * 0.52 + Y * 0.5, 0.11, dimmed(cot(), 0.9))?;
            m.stops.push((foot.at + Y * 0.35, Vec3::new(0.62, 0.35, 1.15)));
        }
    }
    k.lay(m, vec![room.place()])
}

/// What Senn winds: a drum as tall as a man, with four bars to push, and its chain that
/// goes up through the roof to the clock.
fn winding_drum(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_4")?;
    let spot = Vec3::new(0., 0., 6.2);
    let mut m = Casting::default();
    let roof = roof_over(&room, spot.x, spot.z);
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let [along, _, out] = axes(a.to_degrees());
        block(&mut m.stone, spot + out * 1.05 + Y * 0.16, [along, Y, out], Vec3::new(0.43, 0.2, 0.3), red()[i % 2], SPLIT, &mut k.rng)?;
    }
    m.stops.push((spot + Y * 1.3, Vec3::new(1.05, 1.3, 1.05)));
    chain(&mut m.bronze, spot + Y * 3.0, spot + Y * (roof + 0.3))?;
    for side in BOTH {
        let post = spot + X * side * 2.6 + Z * 0.8;
        beam(&mut m.bronze, post - Y * 0.1, post + Y * 3.4, 0.24, iron())?;
        beam(&mut m.bronze, post + Y * 3.3, spot + Y * 3.3, 0.2, iron())?;
        m.stops.push((post + Y * 1.7, Vec3::new(0.16, 1.7, 0.16)));
    }
    m.lamps.push((spot - Z * 1.8 + Y * 3.4, rgb(255, 170, 92), 9., 13.));
    k.lay(m, vec![room.place()])?;

    let mut drum = Mesh::new();
    turned(
        &mut drum,
        Y * 0.38,
        [(0., 0.95, 0.), (0.14, 0.95, 0.), (0.18, 0.7, 0.), (1.6, 0.64, 0.), (1.64, 0.92, 0.), (1.8, 0.92, 0.), (1.82, 0.3, 0.), (2.7, 0.2, 0.), (2.72, 0.02, 0.)],
        24,
        brass(),
    )?;
    for i in 0..7 {
        hoop(&mut drum, Y * (0.68 + 0.18 * i as f32), X, Z, 0.7, 0.13, iron())?;
    }
    weather::metal().apply_scaled(&mut drum, 1.6)?;
    let at = room.place().to_matrix().transform_point3(spot);
    let stand = Place::new(at.x, at.y, at.z).with_yaw_deg(room.place().yaw_degrees);
    k.art.rotors.push(Wheel::turning(drum.prepare(), stand, MOON_S * 0.5));
    Ok(())
}

/// The moon they took off the clock before morning, on a stand of its own.
fn second_moon(k: &mut Works) -> EngineResult<()> {
    let room = k.room("second_moon")?;
    let spot = Vec3::new(2.4, 0., 1.4);
    let mut m = Casting::default();
    for (i, (y, r)) in [(0.2, 0.95), (0.56, 0.7)].into_iter().enumerate() {
        block(&mut m.stone, spot + Y * y, axes(22. * i as f32), Vec3::new(r, 0.19, r), red()[i % 2], SPLIT, &mut k.rng)?;
    }
    m.stops.push((spot + Y * 0.9, Vec3::new(0.8, 0.9, 0.8)));
    hoop(&mut m.bronze, spot + Y * 0.86, X, Z, 0.42, 0.13, brass())?;
    m.lamps.push((spot + Y * 2.3 - X * 0.8, rgb(150, 196, 255), 10., 10.));
    k.lay(m, vec![room.place()])?;
    let mut moon = Mesh::new();
    ball(&mut moon, spot + Y * 1.32, 0.56, silver())?;
    super::finish::silver()?.apply_scaled(&mut moon, 1.2)?;
    k.show(moon, vec![room.place()]);
    Ok(())
}

/// A frame of cut stone round every open way out of the hall. The false wall on the
/// gallery has none: its joint is all that shows.
fn ways(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_3")?;
    let mut m = Casting::default();
    for dir in [-Z, X, -X] {
        doorway(&mut m, &room, dir, GALLERY_M, [4.3, 4.6], red(), &mut k.rng)?;
    }
    doorway(&mut m, &room, Z, 0., [4.7, 4.8], red(), &mut k.rng)?;
    k.lay(m, vec![room.place()])
}

/// Star-ash: it came down the shaft that night and lies in every corner.
fn ash(k: &mut Works) -> EngineResult<()> {
    let rooms = [("room_0", 7, 0.8), ("room_1", 6, 0.8), ("room_2", 9, 0.9), ("room_4", 7, 0.8), ("stair_landing", 4, 0.6), ("keepers_cell", 3, 0.5)];
    for (id, n, big) in rooms {
        let room = k.room(id)?;
        let feet = k.feet(&room, n, 0.6 * big, 3.);
        drifts(k, &room, feet.into_iter().map(|f| (f.at, big)).collect(), 40)?;
    }
    let hall = k.room("room_3")?;
    let mut heaps = vec![];
    for (i, along, out) in sides() {
        // At the foot of the gallery, clear of the ways out and of the sleepers.
        for t in [-3.1, 2.9] {
            let p = out * (EDGE_M - 0.9) + along * t;
            if !hall.on_a_way(p, 3.4) {
                heaps.push((p, 0.85 + 0.12 * (i % 3) as f32));
            }
        }
    }
    drifts(k, &hall, heaps, 70)
}

fn drifts(k: &mut Works, room: &Room, heaps: Vec<(Vec3, f32)>, seed: u64) -> EngineResult<()> {
    let mut m = Mesh::new();
    for (i, (at, big)) in heaps.into_iter().enumerate() {
        let half = [k.rng.range([1.3, 2.4]) * big, k.rng.range([1.1, 1.9]) * big];
        let high = k.rng.range([0.35, 0.8]) * big;
        drift(&mut m, at, half, high, seed + i as u64, [rgb(214, 208, 206), rgb(160, 154, 156)])?;
    }
    stone_of("well_ash", 3.2, &mut m)?;
    k.show(m, vec![room.place()]);
    Ok(())
}
