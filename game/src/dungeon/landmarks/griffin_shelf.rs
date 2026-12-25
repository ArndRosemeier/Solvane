//! The Griffin Shelf: nests on ledges over four hundred metres of air, the
//! bent pines that hold on there, the jumping-off timbers of the flying
//! school, and the rangers' hide with its list of names.
use super::forms::dimmed;
use super::hewn::{axes, block, Dress, SPLIT};
use super::sea_cliff::scatter;
use super::ship::rag;
use super::wild::{egg, feather, nest};
use super::works::{decking, drift, drift_top, foot_along, roof_over, rope, wooden, Works};
use super::*;

fn limestone() -> [Color; 2] {
    [rgb(250, 246, 236), rgb(222, 216, 204)]
}
/// Branches the wind has bleached.
fn silver_wood() -> Color {
    rgb(172, 156, 136)
}
fn hewn_pine() -> Color {
    rgb(168, 118, 76)
}
fn plume() -> [Color; 2] {
    [rgb(206, 158, 96), rgb(92, 66, 48)]
}
fn eggshell() -> Color {
    rgb(232, 214, 178)
}
const ROUGH: Dress = Dress {
    chip_m: 0.35,
    worn: 1.,
};

pub(super) fn prepare(mut k: Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<Art> {
    k.bleached = true;
    post(&mut k)?;
    wind_hall(&mut k)?;
    for (id, n, r) in [
        ("lower_shelf", 7, 1.5),
        ("flying_school", 9, 1.8),
        ("feather_cave", 6, 1.3),
    ] {
        nests(&mut k, id, n, r)?;
    }
    jumps(&mut k)?;
    hide(&mut k)?;
    hoard(&mut k)?;
    crown(&mut k)?;
    pines(&mut k, land)?;
    for (id, n) in [
        ("wind_hall", 10),
        ("lower_shelf", 14),
        ("flying_school", 26),
        ("feather_cave", 60),
        ("crown_nest", 26),
    ] {
        let room = k.room(id)?;
        let mut m = Mesh::new();
        scatter(&mut k, &room, n, &mut m, [0.45, 1.05], plume())?;
        wooden(&mut m)?;
        k.show(m, vec![room.place()]);
    }
    Ok(k.art)
}

/// The rangers' way in: two posts, a lintel with a notch for every bird that
/// fledged, a bell, and the hand-line.
fn post(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    for side in BOTH {
        let foot = Vec3::new(side * 3.35, -0.5, 2.);
        beam(
            &mut m.enamel,
            foot,
            foot + Vec3::new(side * -0.12, 5.8, 0.),
            0.42,
            hewn_pine(),
        )?;
        beam(
            &mut m.enamel,
            foot + Vec3::new(side * 1.3, 0., 0.2),
            foot + Vec3::new(0., 3.2, 0.1),
            0.24,
            dimmed(hewn_pine(), 0.8),
        )?;
        m.stops.push((foot + Y * 2., Vec3::new(0.3, 2., 0.3)));
        for i in 0..4 {
            hoop(
                &mut m.enamel,
                foot + Vec3::new(side * -0.11, 4.9 + 0.09 * i as f32, 0.),
                X,
                Z,
                0.32,
                0.06,
                rgb(196, 166, 116),
            )?;
        }
        // The line in along the wall, on pins.
        rope(
            &mut m.enamel,
            foot + Vec3::new(side * -0.3, 1.6, 0.),
            Vec3::new(side * 2.5, 1.2, -6.),
            0.2,
            0.035,
        )?;
    }
    let y = 5.05;
    beam(
        &mut m.enamel,
        Vec3::new(-4.4, y, 2.),
        Vec3::new(4.4, y + 0.1, 2.),
        0.46,
        dimmed(hewn_pine(), 1.1),
    )?;
    for i in 0..36 {
        let x = -2.9 + 0.165 * i as f32;
        let deep = if i % 5 == 4 { 0.34 } else { 0.22 };
        beam(
            &mut m.enamel,
            Vec3::new(x, y - deep * 0.5, 2.235),
            Vec3::new(x + 0.02, y + deep * 0.6, 2.235),
            0.035,
            dimmed(hewn_pine(), 0.35),
        )?;
    }
    for (i, x) in [-3.7, -3.4, 3.5, 3.8].into_iter().enumerate() {
        let top = Vec3::new(x, y - 0.1, 2.3);
        rope(&mut m.enamel, top, top - Y * 0.5, 0., 0.02)?;
        for j in 0..3 {
            let lean = Vec3::new(0.18 * (j as f32 - 1.), -1., 0.04).normalize();
            let at = top - Y * (0.86 - 0.04 * (j + i % 2) as f32) + X * 0.07 * (j as f32 - 1.);
            feather(&mut m.cloth, at, [lean, Z], 0.75, plume())?;
        }
    }
    let bell = Vec3::new(2.3, y - 1.25, 2.);
    turned(
        &mut m.bronze,
        bell,
        [
            (0., 0.34, 0.),
            (0.06, 0.36, 0.),
            (0.2, 0.26, 0.),
            (0.45, 0.2, 0.),
            (0.56, 0.12, 0.),
            (0.6, 0.03, 0.),
        ],
        18,
        gold(),
    )?;
    rope(&mut m.enamel, bell + Y * 0.58, bell + Y * 1.1, 0., 0.03)?;
    k.lay(m, places)
}

/// The gap the wind comes through: stones the rangers hung in it to hear it by.
fn wind_hall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("wind_hall")?;
    let mut m = Casting::default();
    for i in 0..13 {
        let a = i as f32 * 2.4;
        let r = 0.72 * ((i as f32 + 0.5) / 13.).sqrt();
        let p = Vec3::new(a.sin() * r * room.size.x, 0., a.cos() * r * room.size.z);
        let roof = roof_over(&room, p.x, p.z);
        let long = k.rng.range([0.5, 1.15]);
        let foot = roof - k.rng.range([0.9, 2.6]) - long;
        if foot < 3. {
            continue;
        }
        rope(
            &mut m.enamel,
            p + Y * (roof + 0.15),
            p + Y * (foot + long),
            0.,
            0.018,
        )?;
        let half = Vec3::new(0.11, long * 0.5, 0.06);
        block(
            &mut m.stone,
            p + Y * (foot + long * 0.5),
            axes(k.rng.range([0., 180.])),
            half,
            limestone()[i % 2],
            SPLIT,
            &mut k.rng,
        )?;
        hoop(
            &mut m.enamel,
            p + Y * (foot + long - 0.08),
            X,
            Z,
            0.13,
            0.03,
            rgb(196, 166, 116),
        )?;
    }
    for foot in k.feet(&room, 9, 0.9, 3.5) {
        let half = Vec3::new(
            k.rng.range([0.5, 1.]),
            k.rng.range([0.6, 1.5]),
            k.rng.range([0.4, 0.8]),
        );
        let c = foot.at + Y * half.y * 0.6;
        block(
            &mut m.stone,
            c,
            axes(k.rng.range([0., 180.])),
            half,
            limestone()[0],
            ROUGH,
            &mut k.rng,
        )?;
        m.stops.push((c, Vec3::new(half.z, half.y, half.z)));
    }
    k.lay(m, vec![room.place()])
}

/// Nests of whole branches along a room's walls.
fn nests(k: &mut Works, id: &str, n: usize, r: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = k.feet(&room, n, r * 1.2, r + 3.);
    for kind in 0..2 {
        let places: Vec<Place> = feet
            .iter()
            .skip(kind)
            .step_by(2)
            .map(|f| f.place(&room))
            .collect();
        let r = r * [1., 0.8][kind];
        let mut m = Casting::default();
        nest(&mut m, Vec3::ZERO, r, r * 0.62, silver_wood(), &mut k.rng)?;
        for j in 0..3 {
            let a = 2.1 * j as f32 + kind as f32;
            let p = Vec3::new(a.sin(), 0., a.cos()) * r * 0.4 + Y * r * 0.28;
            egg(&mut m.stone, p, 0.52, kind == 1 || j == 1, eggshell())?;
        }
        k.lay(m, places)?;
    }
    Ok(())
}

/// Timbers run out over the drop, worn by claws: from these they jump.
fn jumps(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [("flying_school", 9), ("lower_shelf", 7), ("crown_nest", 7)] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for i in 0..n {
            // The seaward half: the ledge ends there, in the open.
            let a = PI * (0.62 + 0.76 * (i as f32 + 0.5) / n as f32);
            let look = Vec3::new(a.sin(), 0., a.cos());
            let lip = look * Vec3::new(room.size.x, 0., room.size.z) * 0.92;
            if room.on_a_way(lip, 2.6) {
                continue;
            }
            let side = look.cross(Y);
            let out = k.rng.range([1.6, 3.4]);
            let from = lip - look * 2.2 + Y * 0.12;
            let to = lip + look * out + Y * k.rng.range([0.1, 0.7]);
            let r = k.rng.range([0.16, 0.24]);
            root(
                &mut m.enamel,
                [(from, r), (lip + Y * 0.24, r * 0.95), (to, r * 0.6)],
                0.7,
                silver_wood(),
            )?;
            for j in 0..7 {
                let t = 0.06 + 0.08 * j as f32;
                let p = (lip + Y * 0.24).lerp(to, t) + Y * r * (0.93 - 0.35 * t);
                beam(
                    &mut m.enamel,
                    p - side * 0.1,
                    p + side * 0.08 + look * 0.12,
                    0.02,
                    rgb(228, 206, 170),
                )?;
            }
            for s in BOTH {
                let c = lip - look * 1.3 + side * s * 0.42 + Y * 0.12;
                block(
                    &mut m.stone,
                    c,
                    axes(k.rng.range([0., 180.])),
                    Vec3::new(0.32, 0.26, 0.28),
                    limestone()[1],
                    ROUGH,
                    &mut k.rng,
                )?;
            }
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// Where the rangers lie to watch: hurdles, a bench, and the log of names.
fn hide(k: &mut Works) -> EngineResult<()> {
    let room = k.room("flying_school")?;
    let feet = k.feet(&room, 16, 1., 3.4);
    let Some(foot) = feet.iter().max_by(|a, b| a.at.z.total_cmp(&b.at.z)) else {
        return Err(bad("the rangers find no room for their hide"));
    };
    let mut m = Casting::default();
    for x in BOTH {
        beam(
            &mut m.enamel,
            Vec3::new(x * 1.5, -0.3, 0.7),
            Vec3::new(x * 1.45, 2.3, 0.6),
            0.16,
            hewn_pine(),
        )?;
        beam(
            &mut m.enamel,
            Vec3::new(x * 1.5, 2.3, 0.65),
            Vec3::new(x * 1.5, 2.6, -0.9),
            0.13,
            hewn_pine(),
        )?;
    }
    for i in 0..9 {
        let z = 0.75 - 0.19 * i as f32;
        beam(
            &mut m.enamel,
            Vec3::new(-1.8, 2.36 + 0.04 * i as f32, z),
            Vec3::new(1.8, 2.4 + 0.035 * i as f32, z + 0.05),
            0.11,
            silver_wood(),
        )?;
    }
    decking(
        &mut m.enamel,
        Vec3::new(-1.1, 0.48, -0.1),
        Vec3::new(1.1, 0.48, -0.1),
        0.42,
        0.,
        hewn_pine(),
        &mut k.rng,
    )?;
    rag(
        &mut m.cloth,
        Vec3::new(-1.45, 2.2, 0.62),
        Vec3::new(0.4, 2.22, 0.62),
        0.9,
        812,
    )?;
    m.stops.push((Y * 0.3, Vec3::new(1.2, 0.3, 0.3)));
    m.stops
        .push((Vec3::new(-1.5, 1.1, 0.65), Vec3::new(0.12, 1.1, 0.12)));
    m.stops
        .push((Vec3::new(1.5, 1.1, 0.65), Vec3::new(0.12, 1.1, 0.12)));
    k.lay(m, vec![foot.place(&room)])
}

/// The feather cave: years of moult and what the young ones were fed.
fn hoard(k: &mut Works) -> EngineResult<()> {
    let room = k.room("feather_cave")?;
    let mut m = Mesh::new();
    for (i, foot) in k.feet(&room, 9, 1., 3.2).into_iter().enumerate() {
        let half = [k.rng.range([1.5, 2.6]), k.rng.range([1.2, 1.9])];
        let tints = [rgb(222, 196, 150), rgb(134, 98, 66)];
        let high = k.rng.range([0.5, 1.1]);
        drift(&mut m, foot.at, half, high, 820 + i as u64, tints)?;
        for _ in 0..12 {
            // On the drift itself, by one of its own points.
            let spot = [(k.rng.f32() * 6.) as usize, (k.rng.f32() * 22.) as usize];
            let p = drift_top(foot.at, half, high, 820 + i as u64, spot) - Y * 0.03;
            let b = k.rng.range([0., TAU]);
            let dir = Vec3::new(b.sin(), k.rng.range([-0.1, 0.5]), b.cos()).normalize();
            let up = (Y - dir * dir.y).normalize();
            let long = k.rng.range([0.5, 1.2]);
            feather(&mut m, p, [dir, up], long, plume())?;
        }
    }
    super::finish::cloth()?.apply_triplanar(&mut m)?;
    k.show(m, vec![room.place()]);
    Ok(())
}

/// The old hen's nest: forty years of branches on a table of rock, with the
/// flags of three expeditions woven in.
fn crown(k: &mut Works) -> EngineResult<()> {
    let room = k.room("crown_nest")?;
    let feet = k.feet(&room, 18, 3.8, 6.4);
    // Furthest out to sea.
    let Some(foot) = feet.iter().min_by(|a, b| a.at.z.total_cmp(&b.at.z)) else {
        return Err(bad("the crown nest finds no room"));
    };
    let mut m = Casting::default();
    for i in 0..11 {
        let a = TAU * i as f32 / 11.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        let half = Vec3::new(1.05, k.rng.range([0.45, 0.7]), 0.85);
        block(
            &mut m.stone,
            d * 2.9 + Y * 0.35,
            axes(a.to_degrees() + k.rng.range([-9., 9.])),
            half,
            limestone()[i % 2],
            ROUGH,
            &mut k.rng,
        )?;
    }
    m.stops.push((Y * 0.45, Vec3::new(3., 0.45, 3.)));
    nest(&mut m, Y * 0.6, 3.1, 1.5, silver_wood(), &mut k.rng)?;
    for i in 0..3 {
        let a = 2.1 * i as f32;
        egg(
            &mut m.stone,
            Vec3::new(a.sin(), 0., a.cos()) * 0.85 + Y * 1.3,
            0.85,
            false,
            dimmed(eggshell(), 1.05),
        )?;
    }
    for (i, (x, z, h, tint)) in [
        (-2.7, -1.2, 4.6, [150u8, 46, 40]),
        (2.5, -1.7, 5.4, [64, 88, 132]),
        (0.4, -3., 3.8, [158, 128, 58]),
    ]
    .into_iter()
    .enumerate()
    {
        let (foot, top) = (Vec3::new(x, 0.6, z), Vec3::new(x * 1.25, h, z * 1.2));
        beam(&mut m.enamel, foot, top, 0.11, hewn_pine())?;
        let mut flag = Mesh::new();
        let arm = top + Vec3::new(1.25, -0.1, 0.35);
        beam(&mut m.enamel, top - Y * 0.12, arm, 0.05, hewn_pine())?;
        rag(
            &mut flag,
            top - Y * 0.14,
            arm - Y * 0.02,
            1.7,
            830 + i as u64,
        )?;
        let dye = rgb(tint[0], tint[1], tint[2]);
        flag.paint_all(dye);
        m.cloth.append_translated(&flag, Vec3::ZERO)?;
    }
    k.lay(m, vec![foot.place(&room)])
}

/// Pines that grew the way the wind let them, in the cracks at the back of
/// every ledge.
fn pines(k: &mut Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
    let kinds = [0u32, 1].map(|i| tree_model(TreeSpecies::StonePine, i));
    let mut places: [Vec<Place>; 2] = Default::default();
    for (id, n) in [
        ("lower_shelf", 9),
        ("flying_school", 11),
        ("crown_nest", 11),
    ] {
        // The ledges lie open: their wall leans back, and ends at the crag's top.
        let room = k.room(id)?.under_sky(land);
        for (i, _) in k.feet(&room, n, 0.35, 3.3).into_iter().enumerate() {
            // Out of the wall over the ledge, not on the floor of it.
            let a = TAU * (i as f32 + k.rng.f32()) / n as f32;
            let up = k.rng.range([2.6, 7.5]);
            let Some(foot) = foot_along(&room, Y * up, Vec3::new(a.sin(), 0., a.cos()), -0.25)
            else {
                continue;
            };
            let mut p = foot.place(&room);
            p.position = room
                .place()
                .to_matrix()
                .transform_point3(foot.at + Y * (up - 0.3));
            let size = k.rng.range([0.24, 0.42]);
            places[i % 2].push(p.with_pitch_deg(k.rng.range([14., 34.])).with_scale(size));
        }
    }
    for (model, places) in kinds.into_iter().zip(places) {
        k.show(model?.mid, places);
    }
    Ok(())
}
