//! The dry vestibule and its black pool, the octagon of the index, and the
//! drowned stacks.
use super::*;

/// Half across, height of the springs, height of the crown, half along.
const VESTIBULE: [f32; 4] = [13., 6.3, 15., 18.];
/// The basin in the vestibule's frame: x and z from, x and z to.
const BASIN: [f32; 4] = [-11., -15., -3., 5.];

pub(super) fn vestibule(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "vestibule")?;
    let [a, spring, crown, b] = VESTIBULE;
    let in_basin = |x: f32, z: f32, by: f32| {
        x > BASIN[0] - by && x < BASIN[2] + by && z > BASIN[1] - by && z < BASIN[3] + by
    };
    let colors = [worn_marble(), rgb(118, 124, 138), rgb(82, 74, 118)];
    room.pave(w, [a, b], 1.6, colors, |x, z| {
        x.abs() < a - 0.9 && z.abs() < b - 0.9 && !in_basin(x, z, 1.)
    })?;
    kerb(&mut room)?;
    let bronze = rgb(150, 104, 66);
    for i in 0..7 {
        let z = -15. + 5. * i as f32;
        for k in BOTH {
            let p = v(k * (a - 0.7), 0., z);
            if !room.free(p + Y, 0.8) {
                continue;
            }
            // A foot of riveted bronze carries each rib of the vault.
            beam(&mut room.m.stone, p, p + Y * 1.2, 1.35, worn_marble())?;
            beam(
                &mut room.m.bronze,
                p + Y * 1.2,
                p + Y * spring,
                0.72,
                bronze,
            )?;
            room.m.stops.push((p + Y * 3., v(0.7, 3., 0.7)));
            for j in 0..6 {
                boss(
                    &mut room.m.bronze,
                    p + v(-k * 0.37, 1.7 + 0.8 * j as f32, 0.),
                    0.09,
                    brass(),
                )?;
            }
        }
        arch(
            &mut room.m.bronze,
            v(0., spring, z),
            X,
            [a - 0.7, crown - spring - 0.6, 0.],
            0.62,
            24,
            bronze,
        )?;
    }
    coffers(&mut room)?;
    balcony(&mut room)?;
    for (k, z) in [(1., -12.5), (1., 2.5), (1., 12.5), (1., -2.5)] {
        let p = v(k * (a - 0.5), 0., z);
        // One gave way to the proctors' door.
        if room.free(p + Y, 1.7) {
            niche(&mut room, p, -k)?;
        }
    }
    for (z, x) in [(-7.5, 3.), (7.5, 0.)] {
        orb_lamp(
            &mut room.m,
            v(x, 7.4, z),
            v(x, crown + 0.6, z),
            0.55,
            violet(),
            14.,
            17.,
        )?;
    }
    room.m.lamps.push((v(-7., 0.4, -5.), sea_light(), 6., 12.));
    let mut rng = Rng::new(301);
    rubble(&mut room.m, v(8.5, 0., -14.), &mut rng, 9, 1.8)?;
    candles(&mut room.m, v(9.6, 0.02, 5.4), &mut rng, 6)?;
    for _ in 0..34 {
        let z = -15. + 5. * (rng.f32() * 7.).floor();
        let t = rng.range([0.12, 0.88]);
        let (x, y) = arc_line(40, a - 0.8, crown - spring - 1., 0.)[(t * 40.) as usize];
        weed(
            &mut room.m.cloth,
            v(x, spring + y, z),
            rng.range([0.5, 2.4]),
            &mut rng,
        )?;
    }
    Ok(room)
}

/// The rim of the black pool, with steps that go down into it.
fn kerb(room: &mut Room) -> EngineResult<()> {
    let [x0, z0, x1, z1] = BASIN;
    let mut part = Mesh::new();
    let corners = [v(x0, 0., z0), v(x1, 0., z0), v(x1, 0., z1), v(x0, 0., z1)];
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let n = (a.distance(b) / 1.7).round() as usize;
        for j in 0..n {
            let [p, q] = [j, j + 1].map(|j| a.lerp(b, j as f32 / n as f32));
            if room.rng.f32() < 0.12 {
                continue;
            }
            let c = dimmed(marble(), room.rng.range([0.7, 1.]));
            beam(
                &mut part,
                p + Y * 0.02,
                q + Y * room.rng.range([0., 0.05]),
                0.66,
                c,
            )?;
        }
    }
    room.m.stone.append_translated(&part, Vec3::ZERO)?;
    for i in 0..4 {
        let y = -0.35 - 0.42 * i as f32;
        room.m.stone.add_box(
            v(x1 - 0.5 - 0.5 * i as f32, y, 0.),
            v(1., 0.4, 4.),
            dimmed(worn_marble(), 0.9 - 0.12 * i as f32),
        )?;
    }
    Ok(())
}

/// Coffers between the ribs of the vault: frames, and a silver star in each.
fn coffers(room: &mut Room) -> EngineResult<()> {
    let [a, spring, crown, _] = VESTIBULE;
    let line = arc_line(9, a - 0.35, crown - spring - 0.25, 0.);
    for (x, y) in &line[1..9] {
        beam(
            &mut room.m.stone,
            v(*x, spring + y, -15.),
            v(*x, spring + y, 15.),
            0.44,
            worn_marble(),
        )?;
    }
    for pair in line.windows(2).skip(1).take(7) {
        for i in 0..6 {
            if room.rng.f32() < 0.25 {
                continue;
            }
            let p = v(
                (pair[0].0 + pair[1].0) * 0.5,
                spring + (pair[0].1 + pair[1].1) * 0.5,
                -12.5 + 5. * i as f32,
            );
            boss(&mut room.m.bronze, p, 0.24, silver())?;
            // Held by a strap from beam to beam.
            let [a, b] = [pair[0], pair[1]].map(|(x, y)| v(x, spring + y, p.z));
            beam(&mut room.m.bronze, a, b, 0.09, tarnish())?;
        }
    }
    Ok(())
}

/// What is left of the proctors' balcony over the return stair.
fn balcony(room: &mut Room) -> EngineResult<()> {
    let y = 5.2;
    for (z0, z1) in [(-9.8, -5.2), (-4.9, 4.4)] {
        room.m.stone.add_box(
            v(11.6, y, (z0 + z1) * 0.5),
            v(2.8, 0.5, z1 - z0),
            worn_marble(),
        )?;
        balustrade(&mut room.m, v(10.4, y + 0.25, z0), v(10.4, y + 0.25, z1))?;
        let n = ((z1 - z0) / 1.6) as usize;
        for i in 0..=n {
            let z = z0 + 0.3 + (z1 - z0 - 0.6) * i as f32 / n as f32;
            rib(
                &mut room.m.stone,
                [
                    (v(12.9, y - 1.7, z), 0.2),
                    (v(12.2, y - 0.7, z), 0.24),
                    (v(10.8, y - 0.2, z), 0.2),
                ],
                marble(),
            )?;
        }
    }
    Ok(())
}

/// A shallow arch on a wall at `p`, facing `k` along x, with an orb in it.
fn niche(room: &mut Room, p: Vec3, k: f32) -> EngineResult<()> {
    for s in BOTH {
        beam(
            &mut room.m.stone,
            p + Z * (s * 1.45),
            p + v(0., 3.1, s * 1.45),
            0.42,
            marble(),
        )?;
    }
    arch(
        &mut room.m.stone,
        p + Y * 3.1,
        Z,
        [1.45, 1.45, 0.],
        0.42,
        12,
        marble(),
    )?;
    beam(
        &mut room.m.stone,
        p + v(k * 0.2, 0.35, -1.2),
        p + v(k * 0.2, 0.35, 1.2),
        0.7,
        worn_marble(),
    )?;
    Ok(())
}

pub(super) fn index(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "index")?;
    let r = 16.;
    let eight = |x: f32, z: f32, r: f32| x.abs().max(z.abs()).max((x.abs() + z.abs()) * 0.7071) < r;
    let colors = [rgb(130, 134, 146), rgb(56, 62, 78), rgb(150, 128, 92)];
    room.pave(w, [r, r], 1.3, colors, |x, z| eight(x, z, r - 0.9))?;
    for i in 0..8 {
        // A pier in each corner of the octagon, a rib from it to the crown.
        let d = round(TAU * (i as f32 + 0.5) / 8.);
        let p = d * (r * 1.06);
        if room.free(p + Y, 0.8) {
            column(&mut room.m, p, 8.4, 0.62, None)?;
        }
        let path: [(Vec3, f32); 9] = std::array::from_fn(|j| {
            let t = j as f32 / 8. * PI * 0.5;
            (
                d * (r * 1.04 * t.cos() + 0.9) + Y * (8.4 + 8. * t.sin()),
                0.34,
            )
        });
        for q in path.windows(2) {
            beam(&mut room.m.bronze, q[0].0, q[1].0, 0.42, tarnish())?;
        }
        let q = round(TAU * (i as f32 + 1.5) / 8.) * (r * 1.04);
        beam(&mut room.m.stone, p + Y * 8.5, q + Y * 8.5, 0.6, marble())?;
        if i % 2 == 0 {
            drawers(&mut room, i)?;
        }
    }
    hoop(&mut room.m.bronze, Y * 16.3, X, Z, 1.3, 0.3, silver())?;
    armillary(&mut room.m, Y * 10., 2.7)?;
    // The axles its rings turn on, and the rod it hangs from.
    beam(&mut room.m.bronze, Y * 7.2, Y * 18., 0.12, tarnish())?;
    for (axis, r) in [(X, 2.7), (Z, 2.45)] {
        beam(
            &mut room.m.bronze,
            Y * 10. - axis * r,
            Y * 10. + axis * r,
            0.07,
            tarnish(),
        )?;
    }
    room.m.lamps.push((Y * 9., violet(), 22., 22.));
    desk(&mut room)?;
    let mut rng = Rng::new(302);
    for i in 0..4 {
        let d = round(TAU * (i as f32 + 0.62) / 4.) * 10.8;
        spilt_books(&mut room.m, d, &mut rng, 14, 1.5)?;
    }
    Ok(room)
}

/// Nested silver rings with a moon of pale glass: the academy's sign.
fn armillary(m: &mut Casting, p: Vec3, r: f32) -> EngineResult<()> {
    let axes = [
        (X, Y),
        (Z, Y),
        (X, Z),
        ((X + Z).normalize(), Y),
        ((X + Y).normalize(), Z),
    ];
    for (i, (a, b)) in axes.into_iter().enumerate() {
        hoop(
            &mut m.bronze,
            p,
            a,
            b,
            r * (1. - 0.11 * i as f32),
            r * 0.04,
            if i % 2 == 0 { silver() } else { brass() },
        )?;
    }
    boss(&mut m.light, p, r * 0.24, violet())
}

/// A wall of card drawers on one of the slanting sides: brass pulls, some
/// drawers drawn, some gone.
fn drawers(room: &mut Room, i: usize) -> EngineResult<()> {
    let out = -round(TAU * i as f32 / 8. + PI / 4.);
    let side = out.cross(Y).normalize();
    let foot = -out * 15.3;
    if !room.free(foot + Y, 1.) {
        return Ok(());
    }
    let oak = rgb(74, 60, 56);
    let (cols, rows, w, h) = (12, 11, 0.74, 0.5);
    let at = |x: f32, y: f32, z: f32| foot + side * x + Y * y + out * z;
    let axes = [side, Y, -out];
    let (wide, high) = (cols as f32 * w, rows as f32 * h);
    add_turned_box(
        &mut room.m.enamel,
        at(0., high * 0.5 + 0.3, 0.3),
        axes,
        v(wide * 0.5 + 0.2, high * 0.5 + 0.3, 0.3),
        dimmed(oak, 0.6),
    )?;
    add_turned_box(
        &mut room.m.enamel,
        at(0., high + 0.75, 0.4),
        axes,
        v(wide * 0.5 + 0.35, 0.14, 0.5),
        oak,
    )?;
    for c in 0..cols {
        for r in 0..rows {
            let roll = room.rng.f32();
            let pull = if roll < 0.07 { 0.42 } else { 0.03 };
            if roll > 0.96 {
                continue;
            }
            let (x, y) = (
                (c as f32 + 0.5) * w - wide * 0.5,
                (r as f32 + 0.5) * h + 0.45,
            );
            let tint = dimmed(rgb(120, 96, 78), room.rng.range([0.7, 1.]));
            add_turned_box(
                &mut room.m.enamel,
                at(x, y, 0.5 + pull * 0.5),
                axes,
                v(w * 0.45, h * 0.42, 0.14 + pull * 0.5),
                tint,
            )?;
            boss(&mut room.m.bronze, at(x, y, 0.68 + pull), 0.045, brass())?;
        }
    }
    let mid = foot + out * 0.4 + Y * 3.2;
    room.m.turned.push((
        Place::new(mid.x, mid.y, mid.z).with_yaw_deg(flat::yaw_of(out)),
        v(wide * 0.5 + 0.2, 3.2, 0.5),
    ));
    let lamp = at(0., high + 1.6, 1.);
    room.m.lamps.push((lamp, candle(), 5., 9.));
    let mut rng = Rng::new(60 + i as u64);
    candles(&mut room.m, at(2., high + 0.9, 0.4), &mut rng, 5)
}

/// The registrar's ring desk, open towards each of the four doors.
fn desk(room: &mut Room) -> EngineResult<()> {
    let n = 20;
    for i in 0..n {
        if matches!(i % 5, 0 | 4) {
            continue;
        }
        let a = TAU * (i as f32 + 0.5) / n as f32;
        let d = round(a);
        let p = d * 4.4;
        let axes = [Y.cross(d), Y, d];
        add_turned_box(
            &mut room.m.enamel,
            p + Y * 0.52,
            axes,
            v(0.67, 0.52, 0.3),
            rgb(82, 66, 62),
        )?;
        add_turned_box(
            &mut room.m.stone,
            p + Y * 1.09,
            axes,
            v(0.75, 0.06, 0.48),
            marble(),
        )?;
        room.m.turned.push((
            Place::new(p.x, 0.58, p.z).with_yaw_deg(a.to_degrees()),
            v(0.72, 0.58, 0.4),
        ));
        if i % 3 == 0 {
            let mut rng = Rng::new(800 + i as u64);
            spilt_books(&mut room.m, p + Y * 1.14, &mut rng, 3, 0.3)?;
        }
    }
    let mut rng = Rng::new(42);
    candles(&mut room.m, round(0.785) * 4.4 + Y * 1.15, &mut rng, 5)
}

pub(super) fn stacks(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "stacks")?;
    let mut rng = Rng::new(303);
    for j in 0..4 {
        for k in BOTH {
            let z = 10. - 6. * j as f32;
            let foot = v(k * 7., 0., z);
            if !room.free(foot + Y, 2.) {
                continue;
            }
            // Ranges stand back to back across the hall, two fell over.
            if (j, k > 0.) == (2, true) || (j, k > 0.) == (3, false) {
                fallen_case(&mut room.m, foot, k, &mut rng)?;
                continue;
            }
            for s in BOTH {
                bookcase(
                    &mut room.m,
                    foot + Z * (s * 0.02),
                    Z * s,
                    6.6,
                    5.6,
                    &mut rng,
                )?;
            }
        }
    }
    // Dry stepping stones: capitals of the porch, one stride apart.
    for i in 0..11 {
        // Beside the middle, which is for wading.
        let p = v(
            2.4 + (i as f32 * 1.7).sin() * 0.4,
            0.,
            14.2 - 2.1 * i as f32,
        );
        let c = dimmed(marble(), rng.range([0.7, 1.]));
        turned(
            &mut room.m.stone,
            p,
            [
                (-0.1, 0.7, 0.),
                (0.55, 0.78, 0.),
                (0.82, 0.98, 0.),
                (1., 0.96, 0.),
            ],
            14,
            c,
        )?;
        room.m.stops.push((p + Y * 0.45, v(0.72, 0.55, 0.72)));
    }
    // Steps out of the water to the reading dais in its apse.
    for i in 0..4 {
        let mut step = Mesh::new();
        let h = 0.375 * (i + 1) as f32;
        let wide = 8.6 - 0.8 * i as f32;
        let sunk = 0.2 + 0.03 * i as f32;
        step.add_box(
            v(0., (h - sunk) * 0.5, -13.5 - 0.55 * i as f32),
            v(wide, h + sunk, 1.1),
            dimmed(marble(), 0.75 + 0.08 * i as f32),
        )?;
        room.m.solid(&step);
        room.m.stone.append_translated(&step, Vec3::ZERO)?;
    }
    for x in [-3.4, 3.4] {
        candles(&mut room.m, v(x, 1.53, -18.4), &mut rng, 7)?;
        column(&mut room.m, v(x * 1.6, 1.5, -16.3), 5.2, 0.42, None)?;
    }
    reading_apse(&mut room, &mut rng)?;
    arch(
        &mut room.m.stone,
        v(0., 6.6, -16.3),
        X,
        [5.4, 2.4, 0.3],
        0.5,
        16,
        marble(),
    )?;
    for i in 0..4 {
        let z = -11. + 7. * i as f32;
        // One low rib from wall to wall under the flat roof.
        arch(
            &mut room.m.stone,
            v(0., 9.2, z),
            X,
            [11.2, 4.6, 0.],
            0.6,
            24,
            worn_marble(),
        )?;
        orb_lamp(
            &mut room.m,
            v(0., 7.6, z + 3.),
            v(0., 14.8, z + 3.),
            0.42,
            sea_light(),
            9.,
            13.,
        )?;
        for _ in 0..3 {
            let (x, y) = arc_line(20, 10.9, 4.4, 0.)[4 + (rng.f32() * 13.) as usize];
            weed(
                &mut room.m.cloth,
                v(x, 9.2 + y, z),
                rng.range([1., 4.]),
                &mut rng,
            )?;
        }
    }
    Ok(room)
}

/// What the water never reached: two cases round the apse, a reading table
/// each side of the chest and what was being read that night.
fn reading_apse(room: &mut Room, rng: &mut Rng) -> EngineResult<()> {
    const FLOOR: f32 = 1.5;
    bookcase(&mut room.m, v(0., FLOOR, -24.3), Z, 4.4, 3.7, rng)?;
    for k in BOTH {
        let out = v(-k, 0., 0.35).normalize();
        // West of the table a wall without a case: the proctors come that way.
        if k > 0. {
            bookcase(&mut room.m, v(k * 4.9, FLOOR, -21.), out, 3.4, 3.7, rng)?;
        }
        let p = v(k * 2.7, FLOOR, -21.6);
        room.m
            .enamel
            .add_box(p + Y * 0.8, v(1.7, 0.1, 0.9), rgb(112, 88, 74))?;
        for (x, z) in [(-0.7, -0.34), (0.7, -0.34), (-0.7, 0.34), (0.7, 0.34)] {
            beam(
                &mut room.m.enamel,
                p + v(x, 0., z),
                p + v(x, 0.78, z),
                0.1,
                rgb(74, 58, 54),
            )?;
        }
        room.m.stops.push((p + Y * 0.42, v(0.85, 0.42, 0.45)));
        candles(&mut room.m, p + v(k * 0.5, 0.85, 0.1), rng, 3)?;
        spilt_books(&mut room.m, p + v(-k * 0.2, 0.86, 0.), rng, 4, 0.3)?;
        spilt_books(&mut room.m, v(k * 2.4, FLOOR + 0.03, -18.2), rng, 9, 1.)?;
    }
    Ok(())
}

/// A range that toppled against its neighbour's place and spilt.
fn fallen_case(m: &mut Casting, foot: Vec3, k: f32, rng: &mut Rng) -> EngineResult<()> {
    let up = (Y * 0.42 + Z * 0.9).normalize();
    let axes = [X, up, X.cross(up)];
    let mid = foot + up * 2.7 + Y * 0.5;
    add_turned_box(&mut m.enamel, mid, axes, v(3.3, 2.8, 0.34), rgb(62, 52, 50))?;
    for j in 0..8 {
        let p = mid + up * (-2.45 + 0.7 * j as f32) - axes[2] * 0.36;
        beam(
            &mut m.enamel,
            p - X * 3.2,
            p + X * 3.2,
            0.09,
            rgb(84, 68, 62),
        )?;
    }
    m.stops.push((mid, v(3.3, 1.5, 2.6)));
    spilt_books(m, foot + v(-k * 1.5, -0.1, 1.5), rng, 26, 2.2)
}
