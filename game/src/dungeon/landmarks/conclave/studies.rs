//! The rooms nobody was shown: the proctors' lodging, the study of the
//! twelfth, the bed that stayed dry, and the door she pulled shut.
use super::*;
use engine::vegetation::{wild_plant_model, WildPlant};

fn oak(k: f32) -> Color {
    dimmed(rgb(104, 86, 76), k)
}

/// A table `wide` across x and `deep` across z, on four legs.
fn table(room: &mut Room, p: Vec3, [wide, deep]: [f32; 2], high: f32) -> EngineResult<()> {
    let m = &mut room.m.enamel;
    m.add_box(p + Y * (high - 0.05), v(wide, 0.1, deep), oak(1.))?;
    m.add_box(
        p + Y * (high - 0.17),
        v(wide - 0.3, 0.14, deep - 0.3),
        oak(0.6),
    )?;
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let q = p + v(x * (wide * 0.5 - 0.12), 0., z * (deep * 0.5 - 0.12));
        beam(m, q, q + Y * (high - 0.1), 0.13, oak(0.7))?;
    }
    let half = v(wide * 0.5, high * 0.5, deep * 0.5);
    room.m.stops.push((p + Y * high * 0.5, half));
    Ok(())
}

/// Two beds above one another with their heads on the wall behind `-out`.
fn bunk(room: &mut Room, p: Vec3, out: f32, slept_in: bool) -> EngineResult<()> {
    let m = &mut room.m;
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let q = p + v(x * 1.02, 0., z * 0.5);
        beam(&mut m.enamel, q, q + Y * 2.5, 0.12, oak(0.75))?;
        boss(&mut m.bronze, q + Y * 2.56, 0.08, silver())?;
    }
    for (i, y) in [0.45, 1.75].into_iter().enumerate() {
        m.enamel.add_box(p + Y * y, v(2.1, 0.12, 1.02), oak(0.8))?;
        m.cloth.add_box(
            p + Y * (y + 0.14),
            v(1.94, 0.17, 0.9),
            dimmed(rgb(150, 142, 120), 0.8),
        )?;
        m.cloth.add_box(
            p + v(-out * 0.72, y + 0.27, 0.),
            v(0.4, 0.12, 0.62),
            rgb(172, 166, 146),
        )?;
        if i == 0 || slept_in {
            // A blanket of the house's blue, thrown back.
            m.cloth.add_box(
                p + v(out * 0.4, y + 0.25, 0.03 * i as f32),
                v(1.06, 0.07, 0.97),
                rgb(38, 72, 92),
            )?;
        }
    }
    m.stops.push((p + Y * 1.2, v(1.08, 1.2, 0.56)));
    Ok(())
}

/// Where the proctors sleep: bunks, their bells for every hall, a long table.
pub(super) fn lodge(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "proctors_lodge")?;
    room.floor_rough = 0.62;
    let mut rng = Rng::new(311);
    let colors = [rgb(118, 122, 130), rgb(92, 96, 108), rgb(70, 82, 98)];
    room.pave(w, [9., 7.], 1.2, colors, |x, z| {
        x.abs() < 8.3 && z.abs() < 6.3
    })?;
    for (z, slept_in) in [(-5.2, true), (-2.7, false), (3.1, true), (5.6, false)] {
        bunk(&mut room, v(-7.5, 0., z), 1., slept_in)?;
    }
    table(&mut room, v(4.6, 0., 2.6), [4.4, 1.2], 0.94)?;
    for (x, z) in [(3.2, 1.45), (4.9, 1.4), (5.9, 3.8), (3.8, 3.85)] {
        table(&mut room, v(x, 0., z), [0.9, 0.42], 0.5)?;
    }
    spilt_books(&mut room.m, v(4., 0.94, 2.6), &mut rng, 5, 0.4)?;
    candles(&mut room.m, v(5.6, 0.95, 2.6), &mut rng, 5)?;
    bells(&mut room)?;
    if room.free(v(-4., 1., -6.4), 1.4) {
        bookcase(&mut room.m, v(-4., 0., -6.8), Z, 3., 3.2, &mut rng)?;
    }
    orb_lamp(
        &mut room.m,
        v(-1., 3.7, 0.),
        v(-1., 5.6, 0.),
        0.36,
        sea_light(),
        8.,
        12.,
    )?;
    Ok(room)
}

/// Twelve small bells on two rails, one for every hall, with a cord each.
fn bells(room: &mut Room) -> EngineResult<()> {
    for (row, y) in [2.1, 3.1].into_iter().enumerate() {
        let x = 8.35;
        beam(
            &mut room.m.enamel,
            v(x, y + 0.32, -5.2),
            v(x, y + 0.32, 0.6),
            0.16,
            oak(0.7),
        )?;
        for i in 0..6 {
            let p = v(x, y, -4.8 + 1.0 * i as f32);
            let tint = if (row, i) == (1, 4) {
                tarnish()
            } else {
                brass()
            };
            beam(&mut room.m.bronze, p, p + Y * 0.3, 0.04, tarnish())?;
            turned(
                &mut room.m.bronze,
                p - Y * 0.24,
                [
                    (0., 0.17, 0.),
                    (0.05, 0.14, 0.),
                    (0.16, 0.1, 0.),
                    (0.24, 0.06, 0.),
                    (0.27, 0.02, 0.),
                ],
                12,
                tint,
            )?;
            boss(&mut room.m.bronze, p - Y * 0.26, 0.035, tarnish())?;
        }
    }
    for z in [-5.2, 0.6] {
        beam(
            &mut room.m.enamel,
            v(8.35, 0., z),
            v(8.35, 3.6, z),
            0.2,
            oak(0.6),
        )?;
    }
    room.m.stops.push((v(8.35, 1.8, -2.3), v(0.25, 1.8, 3.1)));
    Ok(())
}

/// Her study: one chair, her own moon on the wall, a chart too many.
pub(super) fn study(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "ysmere_study")?;
    room.floor_rough = 0.62;
    let mut rng = Rng::new(312);
    let colors = [rgb(104, 92, 88), rgb(78, 70, 72), rgb(96, 88, 132)];
    room.pave(w, [6., 5.5], 1.1, colors, |x, z| {
        x.abs() < 5.3 && z.abs() < 4.8
    })?;
    bookcase(&mut room.m, v(-5.8, 0., 0.4), X, 7., 3.6, &mut rng)?;
    let desk = v(-0.6, 0., 2.7);
    table(&mut room, desk, [3.2, 1.3], 0.98)?;
    candles(&mut room.m, desk + v(-1.2, 0.99, 0.2), &mut rng, 6)?;
    // The twelfth chart, held open by four pebbles off the beach.
    room.m.cloth.add_box(
        desk + v(0.35, 1.0, 0.),
        v(1.5, 0.012, 0.95),
        rgb(210, 200, 172),
    )?;
    for (x, z) in [(-0.32, -0.4), (1.02, -0.4), (-0.32, 0.4), (1.02, 0.4)] {
        boss(
            &mut room.m.stone,
            desk + v(x, 1.03, z),
            0.055,
            worn_marble(),
        )?;
    }
    hoop(
        &mut room.m.bronze,
        desk + v(0.35, 1.012, 0.),
        X,
        Z,
        0.3,
        0.012,
        dark_marble(),
    )?;
    // Her chair is pushed back, as if somebody had got up a moment ago.
    let chair = v(0.7, 0., 0.7);
    table(&mut room, chair, [0.72, 0.68], 0.52)?;
    room.m
        .enamel
        .add_box(chair + v(0., 1.02, -0.32), v(0.72, 1.02, 0.09), oak(0.9))?;
    her_moon(&mut room)?;
    spilt_books(&mut room.m, v(-3.2, 0.03, -2.4), &mut rng, 12, 1.1)?;
    spilt_books(&mut room.m, v(3.3, 0.03, 3.4), &mut rng, 9, 0.8)?;
    candles(&mut room.m, v(4.2, 0.03, 4.), &mut rng, 6)?;
    Ok(room)
}

/// The Moon as it was, whole, in silver on the wall behind her desk, and the
/// twelve lines the Conclave meant to pull it by. Hers is cut.
fn her_moon(room: &mut Room) -> EngineResult<()> {
    let mid = v(-0.6, 2.95, 5.25);
    room.m
        .stone
        .add_box(mid + Z * 0.16, v(3.9, 3.7, 0.2), dark_marble())?;
    for (r, w, c) in [(1.12, 0.09, silver()), (1.6, 0.05, brass())] {
        hoop(&mut room.m.bronze, mid, X, Y, r, w, c)?;
    }
    boss(&mut room.m.light, mid, 0.34, dimmed(marble(), 0.5))?;
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let at = |r: f32| mid + X * (a.sin() * r) + Y * (a.cos() * r);
        let from = if i == 5 { 1.4 } else { 0.5 };
        beam(&mut room.m.bronze, at(from), at(1.6), 0.03, silver())?;
    }
    room.m.lamps.push((mid - Z * 1.2, violet(), 4., 8.));
    Ok(())
}

/// The gardener shut one bed off when the glass broke, and it still grows.
pub(super) fn garden(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "dry_garden")?;
    room.floor_rough = 0.62;
    let colors = [rgb(150, 152, 150), rgb(112, 120, 116), rgb(96, 128, 104)];
    room.pave(w, [7., 7.], 1.2, colors, |x, z| x.hypot(z) < 6.1)?;
    for a in beds(&room) {
        bed(&mut room, round(a) * BEDS_M, a)?;
    }
    // A stone seat in the middle, and the can beside it.
    room.m
        .stone
        .add_box(v(-0.4, 0.24, 0.9), v(1.8, 0.48, 0.6), worn_marble())?;
    room.m.stops.push((v(-0.4, 0.24, 0.9), v(0.9, 0.24, 0.3)));
    turned(
        &mut room.m.bronze,
        v(1.1, 0., 1.1),
        [
            (0., 0.16, 0.),
            (0.3, 0.17, 0.),
            (0.4, 0.09, 0.),
            (0.46, 0.1, 0.),
        ],
        12,
        tarnish(),
    )?;
    orb_lamp(
        &mut room.m,
        v(0., 4.3, 0.),
        v(0., 7.2, 0.),
        0.46,
        rgb(255, 224, 168),
        15.,
        15.,
    )?;
    Ok(room)
}

/// How far the beds stand from the middle.
const BEDS_M: f32 = 4.9;

/// Where the six beds stand (radians), but for the one in the way.
fn beds(room: &Room) -> Vec<f32> {
    (0..6)
        .map(|i| TAU * (i as f32 + 0.5) / 6.)
        .filter(|a| room.free(round(*a) * BEDS_M + Y, 1.5))
        .collect()
}

/// The gardener's herbs, a kind to a bed. They have had one long summer.
pub(super) fn herbs(w: &Warren, batches: &mut Batch) -> EngineResult<()> {
    let room = Room::new(w, "dry_garden")?;
    let to_world = room.at.to_matrix();
    let mut rng = Rng::new(313);
    let kinds = [
        (WildPlant::Lavender, 1.0, 9),
        (WildPlant::Foxglove, 0.85, 7),
        (WildPlant::Heather, 1.1, 10),
        (WildPlant::Bluebell, 1.2, 12),
        (WildPlant::Rockrose, 0.9, 7),
        (WildPlant::Poppy, 1.0, 10),
    ];
    for (a, (kind, scale, n)) in beds(&room).into_iter().zip(kinds) {
        let out = round(a);
        let places = (0..n)
            .map(|i| {
                let along = (i as f32 + rng.range([0.2, 0.8])) / n as f32 * 2.2 - 1.1;
                let q = out * (BEDS_M + rng.range([-0.4, 0.4])) + Y.cross(out) * along;
                let q = to_world.transform_point3(q + Y * 0.66);
                Place::new(q.x, q.y, q.z)
                    .with_yaw_deg(rng.range([0., 360.]))
                    .with_scale(scale * rng.range([0.8, 1.15]))
            })
            .collect();
        batches.push((wild_plant_model(kind, 0)?.near.prepare(), places));
    }
    Ok(())
}

/// Earth in a marble trough. What grows in it: [`herbs`].
fn bed(room: &mut Room, p: Vec3, a: f32) -> EngineResult<()> {
    let out = round(a);
    let axes = [Y.cross(out), Y, out];
    let part = |mesh: &mut Mesh, c: Vec3, half: Vec3, tint| {
        let q = p + axes[0] * c.x + Y * c.y + out * c.z;
        add_turned_box(mesh, q, axes, half, tint)
    };
    part(
        &mut room.m.stone,
        v(0., 0.3, 0.),
        v(1.35, 0.32, 0.72),
        worn_marble(),
    )?;
    part(
        &mut room.m.cloth,
        v(0., 0.64, 0.),
        v(1.24, 0.05, 0.62),
        rgb(66, 48, 34),
    )?;
    room.m.turned.push((
        Place::new(p.x, p.y + 0.34, p.z).with_yaw_deg(a.to_degrees()),
        v(1.38, 0.36, 0.76),
    ));
    Ok(())
}

/// The way she went. Two leaves of black marble in a silver ring, shut from
/// the far side, and a line of light between them that breathes.
pub(super) fn shut_door(w: &Warren) -> EngineResult<Room> {
    let mut room = Room::new(w, "shut_door")?;
    let mut rng = Rng::new(314);
    let colors = [rgb(60, 64, 78), rgb(40, 44, 58), rgb(110, 96, 164)];
    room.pave(w, [6., 6.5], 1.2, colors, |x, z| {
        x.abs() < 5.2 && z.abs() < 5.7
    })?;
    let mid = v(0., 3.05, 5.7);
    for k in BOTH {
        // Each leaf is a half round of long slabs.
        for i in 0..6 {
            let x = 0.24 + 0.42 * i as f32;
            let half = (2.98f32.powi(2) - x.powi(2)).max(0.2).sqrt();
            room.m.stone.add_box(
                mid + v(k * (x + 0.02), 0., 0.14 - 0.02 * (i % 2) as f32),
                v(0.4, half * 2., 0.36),
                dimmed(dark_marble(), 0.8 + 0.1 * (i % 2) as f32),
            )?;
        }
    }
    for (r, w, c) in [(2.95, 0.34, silver()), (3.3, 0.14, brass())] {
        hoop(&mut room.m.bronze, mid, X, Y, r, w, c)?;
    }
    for i in 0..12 {
        let a = TAU * (i as f32 + 0.5) / 12.;
        let p = mid + X * (a.sin() * 2.95) + Y * (a.cos() * 2.95) - Z * 0.2;
        boss(&mut room.m.bronze, p, 0.16, tarnish())?;
    }
    pane(
        &mut room.m.light,
        [
            mid + v(-0.035, -2.6, -0.07),
            mid + v(0.035, -2.6, -0.07),
            mid + v(0.035, 2.6, -0.07),
            mid + v(-0.035, 2.6, -0.07),
        ],
        -Z,
        violet(),
    )?;
    shaft(
        &mut room.arcs,
        mid - Z * 0.2,
        v(0., 1.2, -2.),
        1.4,
        dimmed(violet(), 0.3),
    )?;
    room.m.stops.push((mid + Z * 0.2, v(3.1, 3.05, 0.4)));
    room.m.lamps.push((mid - Z * 1.4, violet(), 14., 14.));
    // What people left who came here to listen.
    for (x, n) in [(-3.4, 8), (3.2, 6)] {
        candles(&mut room.m, v(x, 0.03, 4.3), &mut rng, n)?;
    }
    spilt_books(&mut room.m, v(-2.2, 0.03, 1.6), &mut rng, 7, 0.9)?;
    Ok(room)
}
