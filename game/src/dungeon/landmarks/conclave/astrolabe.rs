//! The Astrolabe of the Sundering: a dome of glass under the bay, the great
//! orrery with its shattered moon, and the ring walk of the twelve seats.
use super::*;

const WALL: f32 = 34.;
const WALK: (f32, f32) = (29., 1.5);
const RIBS: usize = 16;

/// The dome's line: 0 at its foot on the arcade, 1 at the crown.
fn shell(a: f32, t: f32) -> Vec3 {
    let t = t * PI * 0.5;
    round(a) * (32.3 * t.cos()) + Y * (8.4 + 26.8 * t.sin())
}

pub(super) fn dome(w: &Warren, wheels: &mut Vec<tide::Wheel>) -> EngineResult<Room> {
    let mut room = Room::new(w, "astrolabe")?;
    let colors = [rgb(62, 66, 86), rgb(44, 48, 68), rgb(128, 112, 178)];
    room.pave(w, [29., 29.], 2.1, colors, |x, z| {
        Vec2::new(x, z).length() < WALK.0 - 1.6
    })?;
    floor(&mut room)?;
    ring_walk(&mut room)?;
    storey(&mut room, WALL, 1.5, 7.2, 24, 0.62)?;
    glass(&mut room)?;
    orrery(&mut room, wheels)?;
    seats(&mut room)?;
    Ok(room)
}

/// The sky as it stood that night, in rings of silver.
fn floor(room: &mut Room) -> EngineResult<()> {
    for (r, w) in [
        (8., 0.2),
        (8.6, 0.1),
        (14., 0.14),
        (20., 0.2),
        (20.7, 0.1),
        (26., 0.14),
    ] {
        hoop(&mut room.m.bronze, Y * 0.03, X, Z, r, w, silver())?;
    }
    for i in 0..48 {
        let d = round(TAU * i as f32 / 48.);
        let (a, b) = if i % 4 == 0 { (8.6, 26.) } else { (20., 20.7) };
        beam(
            &mut room.m.bronze,
            d * a - Y * 0.01,
            d * b - Y * 0.01,
            0.1,
            if i % 4 == 0 { tarnish() } else { brass() },
        )?;
    }
    for i in 0..12 {
        // The twelve signs, one lit.
        let p = round(TAU * (i as f32 + 0.5) / 12.) * 23.2 + Y * 0.03;
        hoop(&mut room.m.bronze, p, X, Z, 1.4, 0.12, brass())?;
        hoop(&mut room.m.bronze, p, X, Z, 0.8, 0.07, silver())?;
        boss(
            &mut room.m.light,
            p - Y * 0.04,
            0.22,
            if i == 11 {
                rgb(255, 120, 90)
            } else {
                dimmed(violet(), 0.7)
            },
        )?;
    }
    Ok(())
}

/// The raised walk: its face, its balustrade and four flights of steps.
fn ring_walk(room: &mut Room) -> EngineResult<()> {
    let (r, y) = WALK;
    let n = 64;
    for i in 0..n {
        let mid = TAU * (i as f32 + 0.5) / n as f32;
        let turn = (mid / (TAU / 4.) - 0.5).rem_euclid(1.);
        let flight = (turn - 0.5).abs() > 0.5 - 0.065;
        let out = round(mid);
        let half = v(PI * r / n as f32, y * 0.5 + 0.1, 0.6);
        if !room.free(out * r + Y * 0.5, 0.9) {
            continue;
        }
        let c = dimmed(marble(), room.rng.range([0.7, 1.]));
        add_turned_box(
            &mut room.m.stone,
            out * (r + 0.4) + Y * (y * 0.5 - 0.08),
            [Y.cross(out), Y, out],
            half,
            c,
        )?;
        let p = out * (r + 0.4) + Y * (y * 0.5 - 0.08);
        room.m.turned.push((
            Place::new(p.x, p.y, p.z).with_yaw_deg(mid.to_degrees()),
            half,
        ));
        if flight {
            continue;
        }
        let [p, q] = [i, i + 1].map(|i| round(TAU * i as f32 / n as f32) * (r + 0.35) + Y * y);
        balustrade(&mut room.m, p, q)?;
    }
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.;
        let out = round(a);
        for j in 0..5 {
            let h = y * (j + 1) as f32 / 6.;
            let sunk = 0.3 + 0.02 * j as f32;
            let p = out * (r - 2.1 + 0.46 * j as f32) + Y * ((h - sunk) * 0.5);
            let half = v(3.4 - 0.1 * j as f32, (h + sunk) * 0.5, 0.36);
            add_turned_box(
                &mut room.m.stone,
                p,
                [Y.cross(out), Y, out],
                half,
                dimmed(marble(), 0.8 + 0.04 * j as f32),
            )?;
            room.m
                .turned
                .push((Place::new(p.x, p.y, p.z).with_yaw_deg(a.to_degrees()), half));
        }
    }
    Ok(())
}

/// Sixteen great ribs, lighter hoops, and the panes between them.
fn glass(room: &mut Room) -> EngineResult<()> {
    let rows = 9;
    let n = RIBS * 2;
    let at = |i: usize, j: usize| shell(TAU * i as f32 / n as f32, j as f32 / rows as f32 * 0.93);
    for i in 0..n {
        for j in 0..rows {
            let p = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let mid = p.iter().sum::<Vec3>() * 0.25;
            // Panes stand behind their leads.
            pane(
                &mut room.sea,
                p.map(|q| q + (q - Y * 8.).normalize() * 0.2),
                Y * 8. - mid,
                sea_light(),
            )?;
            let great = i % 2 == 0;
            beam(
                &mut room.m.bronze,
                p[0],
                p[3],
                if great { 0.62 } else { 0.26 },
                if great { silver() } else { tarnish() },
            )?;
            beam(
                &mut room.m.bronze,
                p[0],
                p[1],
                if j % 3 == 0 { 0.4 } else { 0.24 },
                tarnish(),
            )?;
            if great && j % 3 == 0 {
                boss(&mut room.m.bronze, p[0], 0.55, silver())?;
            }
        }
    }
    let crown = shell(0., 0.93);
    hoop(
        &mut room.m.bronze,
        Y * crown.y,
        X,
        Z,
        crown.z,
        0.7,
        silver(),
    )?;
    // The eye of the dome: moon light comes down through the whole bay.
    for i in 0..RIBS {
        let [a, b] = [i, i + 1].map(|i| TAU * i as f32 / RIBS as f32);
        let q = |a: f32| round(a) * crown.z + Y * (crown.y + 0.1);
        pane(
            &mut room.m.light,
            [q(a), q(b), Y * (crown.y + 0.9), Y * (crown.y + 0.9)],
            -Y,
            dimmed(violet(), 0.8),
        )?;
    }
    shaft(
        &mut room.arcs,
        Y * (crown.y - 0.4),
        Y * 0.1,
        11.,
        dimmed(violet(), 0.42),
    )?;
    room.m.lamps.push((Y * 30., violet(), 70., 40.));
    for i in 0..8 {
        let d = round(TAU * (i as f32 + 0.5) / 8.);
        room.m
            .lamps
            .push((d * 25. + Y * 13., sea_light(), 24., 22.));
    }
    Ok(())
}

fn silvered(mut m: Mesh) -> EngineResult<PreparedMesh> {
    finish::bronze()?.apply_triplanar(&mut m)?;
    m.set_surface_material(SurfaceMaterial {
        metallic: 0.72,
        roughness: 0.42,
        ..Default::default()
    });
    Ok(m.prepare())
}

/// Rings that still turn round a moon in pieces.
fn orrery(room: &mut Room, wheels: &mut Vec<tide::Wheel>) -> EngineResult<()> {
    let mid = Y * 17.;
    let heart = room.at.position + mid;
    let at = Place::new(heart.x, heart.y, heart.z);
    for (i, (r, tilt, period)) in [
        (5.6, 0.35f32, 64.),
        (7.4, -0.55, -97.),
        (9.4, 0.8, 150.),
        (11.4, 0.18, -230.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut m = Mesh::new();
        let a = (X * tilt.cos() + Y * tilt.sin()).normalize();
        let c = [silver(), brass()][i % 2];
        hoop(&mut m, Vec3::ZERO, a, Z, r, 0.34, c)?;
        hoop(&mut m, Vec3::ZERO, a, Z, r - 0.45, 0.1, tarnish())?;
        for j in 0..24 {
            let t = TAU * j as f32 / 24.;
            let d = a * t.sin() + Z * t.cos();
            beam(&mut m, d * (r - 0.45), d * (r + 0.3), 0.1, tarnish())?;
        }
        for j in 0..=i {
            // The wanderers, each on its own stalk.
            let t = 1.3 * i as f32 + 2.2 * j as f32;
            let p = (a * t.sin() + Z * t.cos()) * r;
            boss(
                &mut m,
                p,
                0.42 + 0.16 * ((i + j) % 3) as f32,
                [brass(), rgb(96, 140, 170), rgb(170, 120, 96)][(i + j) % 3],
            )?;
        }
        wheels.push(tide::Wheel::turning(silvered(m)?, at, period));
    }
    shattered_moon(at, wheels)?;
    boss(&mut room.m.light, mid, 1.15, rgb(214, 176, 255))?;
    room.m.lamps.push((mid - Y * 4.5, violet(), 80., 36.));
    // It hangs on three chains from the crown, over an empty ring of steps.
    for i in 0..3 {
        let d = round(TAU * i as f32 / 3.);
        beam(
            &mut room.m.bronze,
            d * 3.5 + Y * 35.,
            d * 1.6 + Y * 20.4,
            0.2,
            tarnish(),
        )?;
        rib(
            &mut room.m.bronze,
            [
                (d * 1.6 + Y * 20.4, 0.16),
                (d * 2.5 + Y * 18.5, 0.2),
                (d * 1.2 + Y * 16., 0.12),
            ],
            silver(),
        )?;
    }
    Ok(())
}

fn shattered_moon(at: Place, wheels: &mut Vec<tide::Wheel>) -> EngineResult<()> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(52);
    for i in 0..46 {
        // Plates of a shell, spread on a golden spiral, further off to one side.
        let y = 1. - 2. * (i as f32 + 0.5) / 46.;
        let a = i as f32 * 2.39996;
        let n = round(a) * (1. - y * y).sqrt() + Y * y;
        let away = 2.7 + (n.x + 0.6).max(0.).powi(2) * 0.8 + rng.range([0., 0.25]);
        let x = n.any_orthonormal_vector();
        let tip = (n + x * rng.range([-0.3, 0.3])).normalize();
        let x = tip.any_orthonormal_vector();
        let s = rng.range([0.34, 0.62]);
        add_turned_box(
            &mut m,
            n * away,
            [x, tip, x.cross(tip)],
            v(s, 0.16, s * 0.8),
            dimmed(rgb(214, 214, 224), rng.range([0.6, 1.])),
        )?;
    }
    finish::marble()?.apply_triplanar(&mut m)?;
    wheels.push(tide::Wheel::turning(m.prepare(), at, 380.));
    Ok(())
}

/// The seats of the twelve on the walk, each with its brazier of candles. All
/// face the moon but two: the eleventh has fallen in, and the twelfth is turned
/// to the door Ysmere went through (world_bible/08_the_loom_key.md).
fn seats(room: &mut Room) -> EngineResult<()> {
    let mut rng = Rng::new(308);
    for i in 0..12 {
        let a = TAU * (i as f32 + 0.25) / 12.;
        let out = round(a);
        let p = out * 31.3 + Y * WALK.1;
        if !room.free(p, 2.) {
            continue;
        }
        // Where the back of the seat points; the way in lies along +x.
        let back = if i == 11 { -X } else { out };
        let axes = [Y.cross(back), Y, back];
        if i != 10 {
            add_turned_box(
                &mut room.m.stone,
                p + Y * 0.45,
                axes,
                v(0.8, 0.45, 0.6),
                marble(),
            )?;
            add_turned_box(
                &mut room.m.stone,
                p + Y * 1.7 + back * 0.5,
                axes,
                v(0.84, 1.73, 0.16),
                worn_marble(),
            )?;
            for k in BOTH {
                add_turned_box(
                    &mut room.m.stone,
                    p + axes[0] * (k * 0.76) + Y * 0.7,
                    axes,
                    v(0.14, 0.685, 0.63),
                    marble(),
                )?;
                boss(
                    &mut room.m.bronze,
                    p + axes[0] * (k * 0.76) + Y * 3.45 + back * 0.5,
                    0.16,
                    silver(),
                )?;
            }
            hoop(
                &mut room.m.bronze,
                p + Y * 2.6 + back * 0.3,
                axes[0],
                Y,
                0.42,
                0.08,
                brass(),
            )?;
            room.m.turned.push((
                Place::new(p.x, p.y + 1., p.z).with_yaw_deg(engine::flat::yaw_of(back)),
                v(0.95, 1., 0.7),
            ));
        } else {
            let mut own = Rng::new(i as u64);
            rubble(&mut room.m, p, &mut own, 6, 0.8)?;
        }
        if i % 2 == 0 {
            candles(&mut room.m, p + Y.cross(out) * 1.7, &mut rng, 7)?;
        } else {
            spilt_books(&mut room.m, p - Y.cross(out) * 1.9, &mut rng, 7, 0.6)?;
        }
    }
    Ok(())
}
