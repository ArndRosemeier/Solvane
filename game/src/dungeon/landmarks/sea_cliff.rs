//! The Sea-Cliff Roosts: driftwood nests on ledges of chalk, the ropes and
//! baskets of the egg-gatherers, and what the harpies took off passing ships.
use super::forms::dimmed;
use super::hewn::{axes, block, SPLIT};
use super::room::Room;
use super::ship::rag;
use super::wild::{egg, feather, nest};
use super::works::{decking, foot_along, jar, rope, wooden, Works};
use super::*;

fn chalk() -> [Color; 2] {
    [rgb(255, 255, 250), rgb(228, 230, 226)]
}
/// Wood the sea has had for years.
fn driftwood() -> Color {
    rgb(206, 196, 178)
}
fn tarry() -> Color {
    rgb(96, 82, 68)
}
fn wicker() -> Color {
    rgb(186, 146, 92)
}
fn shell() -> Color {
    rgb(196, 222, 214)
}
/// What the surf throws up on a cave's roof.
const SURF: [u8; 3] = [112, 198, 232];

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    k.bleached = true;
    mouths(&mut k)?;
    landing(&mut k)?;
    for (id, n, r) in [
        ("window_gallery", 9, 1.05),
        ("great_roost", 11, 1.7),
        ("matriarchs_bowl", 11, 1.35),
    ] {
        nests(&mut k, id, n, r)?;
    }
    shelves(&mut k)?;
    ropes(&mut k)?;
    capstan(&mut k)?;
    bowl(&mut k)?;
    logs(&mut k)?;
    surf_light(&mut k)?;
    moult(&mut k)?;
    Ok(k.art)
}

/// A basket of split willow, its bail up.
fn basket(m: &mut Mesh, foot: Vec3, r: f32) -> EngineResult<()> {
    let tall = r * 1.35;
    turned(
        m,
        foot,
        [
            (0., r * 0.7, 0.),
            (tall * 0.12, r * 0.84, 0.02),
            (tall * 0.5, r * 0.98, 0.02),
            (tall * 0.88, r, 0.02),
            (tall, r * 1.05, 0.),
            (tall * 0.97, r * 0.9, 0.),
            (tall * 0.45, r * 0.85, 0.),
            (tall * 0.42, r * 0.1, 0.),
        ],
        18,
        wicker(),
    )?;
    for t in [0.2, 0.42, 0.64, 0.86] {
        hoop(
            m,
            foot + Y * tall * t,
            X,
            Z,
            r * (0.9 + 0.13 * t),
            0.045,
            dimmed(wicker(), 0.82),
        )?;
    }
    let ear = |s: f32| foot + Y * tall * 0.95 + X * s * r * 0.95;
    root(
        m,
        [
            (ear(-1.), 0.025),
            (foot + Y * tall * 1.9 - X * r * 0.5, 0.025),
            (foot + Y * tall * 1.9 + X * r * 0.5, 0.025),
            (ear(1.), 0.025),
        ],
        0.2,
        wicker(),
    )
}

/// Up on the cliff the gatherers' sheer-legs, down on the beach the ribs of a
/// lugger that did not get round the point.
fn mouths(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    for (i, place) in places.into_iter().enumerate() {
        let mut m = Casting::default();
        if i == 0 {
            let top = Vec3::new(0.25, 6.4, 2.4);
            for side in BOTH {
                let foot = Vec3::new(side * 3.9, -0.4, 2.2);
                beam(
                    &mut m.enamel,
                    foot,
                    top + X * side * -0.25 + Y * 0.4,
                    0.3,
                    tarry(),
                )?;
                m.stops.push((foot + Y * 1.5, Vec3::new(0.35, 1.5, 0.35)));
                rope(
                    &mut m.enamel,
                    top,
                    Vec3::new(side * 6., 0.1, 5.),
                    0.25,
                    0.035,
                )?;
            }
            for j in 0..6 {
                hoop(
                    &mut m.enamel,
                    top - Y * (0.16 + 0.08 * j as f32),
                    X,
                    Z,
                    0.4 + 0.03 * j as f32,
                    0.07,
                    wicker(),
                )?;
            }
            boss(&mut m.bronze, top - Y * 0.75, 0.2, iron())?;
            rope(&mut m.enamel, top - Y * 0.75, top - Y * 2.1, 0., 0.03)?;
            basket(&mut m.enamel, top - Y * 3.35, 0.46)?;
            basket(&mut m.enamel, Vec3::new(-4.4, -0.05, 3.6), 0.5)?;
            basket(&mut m.enamel, Vec3::new(-5.2, -0.05, 2.8), 0.42)?;
        } else {
            for (z, lean) in [(1.6, 0.25), (3.3, -0.1), (5.1, 0.35)] {
                for side in BOTH {
                    let high = if z > 5. && side > 0. { 0.6 } else { 1. };
                    let rib = [
                        (Vec3::new(side * 2.9, -0.5, z), 0.24),
                        (Vec3::new(side * 3.9, 1.7 * high, z + lean * 0.4), 0.22),
                        (Vec3::new(side * 3.6, 3.7 * high, z + lean * 0.8), 0.19),
                        (Vec3::new(side * 2.5, 5.3 * high, z + lean), 0.12),
                    ];
                    root(&mut m.enamel, rib, 0.45, dimmed(driftwood(), 0.8))?;
                    m.stops
                        .push((Vec3::new(side * 3.6, 1.2, z), Vec3::new(0.5, 1.2, 0.3)));
                }
            }
            for (y, x) in [(1.3, 3.86), (2.2, 3.96), (3.1, 3.84)] {
                beam(
                    &mut m.enamel,
                    Vec3::new(-x, y, 1.),
                    Vec3::new(-x - 0.1, y - 0.1, 5.6),
                    0.16,
                    dimmed(driftwood(), 0.9),
                )?;
            }
        }
        k.lay(m, vec![place])?;
    }
    Ok(())
}

/// Where the eggs were packed: tables of planks, trays, baskets, and the pot
/// the gatherers were paid from.
fn landing(k: &mut Works) -> EngineResult<()> {
    let room = k.room("egg_landing")?;
    let mut m = Casting::default();
    decking(
        &mut m.enamel,
        Vec3::new(-1.5, 0.86, 0.),
        Vec3::new(1.5, 0.86, 0.),
        1.,
        0.08,
        driftwood(),
        &mut k.rng,
    )?;
    for x in BOTH {
        for z in BOTH {
            beam(
                &mut m.enamel,
                Vec3::new(x * 1.45, -0.1, z * 0.52),
                Vec3::new(x * 1.25, 0.8, z * 0.32),
                0.12,
                tarry(),
            )?;
        }
    }
    for (i, x) in [-1.05, -0.35, 0.4, 1.1].into_iter().enumerate() {
        for j in 0..3 {
            let p = Vec3::new(x + 0.13 * (j % 2) as f32, 0.9, -0.26 + 0.24 * j as f32);
            egg(
                &mut m.stone,
                p,
                0.25,
                (i + j) % 4 == 1,
                dimmed(shell(), k.rng.range([0.85, 1.05])),
            )?;
        }
    }
    basket(&mut m.enamel, Vec3::new(2.3, 0., 0.3), 0.46)?;
    basket(&mut m.enamel, Vec3::new(2.95, 0., -0.35), 0.38)?;
    jar(
        &mut m.stone,
        Vec3::new(-2.2, 0., 0.1),
        0.95,
        true,
        rgb(196, 148, 118),
    )?;
    m.stops.push((Y * 0.45, Vec3::new(1.5, 0.45, 0.5)));
    m.stops
        .push((Vec3::new(2.4, 0.4, 0.), Vec3::new(0.5, 0.4, 0.5)));
    let places = k
        .feet(&room, 12, 1.1, 3.9)
        .into_iter()
        .step_by(4)
        .map(|f| f.place(&room))
        .collect();
    k.lay(m, places)
}

/// Nests along a room's walls, three sorts, some with eggs and some past it.
fn nests(k: &mut Works, id: &str, n: usize, r: f32) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = k.feet(&room, n, r * 1.25, r + 3.1);
    for kind in 0..3 {
        let places: Vec<Place> = feet
            .iter()
            .skip(kind)
            .step_by(3)
            .map(|f| f.place(&room))
            .collect();
        let mut m = Casting::default();
        let r = r * [1., 0.78, 1.16][kind];
        let high = r * [0.75, 0.95, 0.62][kind];
        nest(&mut m, Vec3::ZERO, r, high, driftwood(), &mut k.rng)?;
        for j in 0..[3, 2, 4][kind] {
            let a = 2.2 * j as f32 + kind as f32;
            let p = Vec3::new(a.sin(), 0., a.cos()) * r * 0.38 + Y * high * 0.47;
            egg(&mut m.stone, p, 0.4, kind == 1 || j == 3, shell())?;
        }
        k.lay(m, places)?;
    }
    Ok(())
}

/// The great roost goes up in ledges: nests on both, whitewashed below.
fn shelves(k: &mut Works) -> EngineResult<()> {
    let room = k.room("great_roost")?;
    let mut m = Casting::default();
    for (level, y) in [7., 13.].into_iter().enumerate() {
        for i in 0..9 {
            let a = TAU * (i as f32 + 0.5 * level as f32) / 9.;
            let look = Vec3::new(a.sin(), 0., a.cos());
            let Some(hit) = room.wall(Y * (y + 1.3), look, 40.) else {
                continue;
            };
            let mut p = hit - look * 1.35;
            while p.y > 0. && room.air(p) > 0.05 {
                p.y -= 0.1;
            }
            // Only where there is a ledge under it.
            if (p.y - y).abs() > 1.4 {
                continue;
            }
            let r = k.rng.range([0.85, 1.2]);
            nest(&mut m, p, r, r * 0.8, dimmed(driftwood(), 0.92), &mut k.rng)?;
            for j in 0..3 {
                let b = 2.1 * j as f32;
                egg(
                    &mut m.stone,
                    p + Vec3::new(b.sin(), 0., b.cos()) * 0.3 + Y * r * 0.39,
                    0.36,
                    j == 2,
                    shell(),
                )?;
            }
        }
    }
    k.lay(m, vec![room.place()])
}

/// The gatherers' lines, still made fast, out of every window and down every
/// drop, a basket on the longest.
fn ropes(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [
        ("window_gallery", 5),
        ("great_roost", 7),
        ("matriarchs_bowl", 5),
    ] {
        let room = k.room(id)?;
        let mut m = Casting::default();
        for i in 0..n {
            let a = TAU * (i as f32 + 0.35) / n as f32;
            let up = room.size.y * k.rng.range([0.42, 0.62]);
            let Some(foot) = foot_along(&room, Y * up, Vec3::new(a.sin(), 0., a.cos()), 0.) else {
                continue;
            };
            let pin = foot.at + Y * up;
            let tip = pin + foot.out * 0.55 + Y * 0.12;
            beam(&mut m.bronze, pin - foot.out * 0.3, tip, 0.07, iron())?;
            hoop(
                &mut m.bronze,
                tip - Y * 0.14,
                Y,
                foot.out,
                0.13,
                0.04,
                iron(),
            )?;
            let foot_at = Vec3::new(tip.x, 0., tip.z) + foot.out * 0.4;
            if room.on_a_way(foot_at, 2.) || room.air(foot_at + Y) < 0.2 {
                continue;
            }
            let end = if i % 2 == 0 { up * 0.46 } else { 0.1 };
            rope(
                &mut m.enamel,
                tip - Y * 0.26,
                foot_at.with_y(end + 0.9),
                0.,
                0.032,
            )?;
            if i % 2 == 0 {
                basket(&mut m.enamel, foot_at.with_y(end - 0.05), 0.34)?;
            } else {
                for j in 0..4 {
                    hoop(
                        &mut m.enamel,
                        foot_at + Y * (0.05 + 0.06 * j as f32),
                        X,
                        Z,
                        0.36 - 0.03 * j as f32,
                        0.055,
                        wicker(),
                    )?;
                }
            }
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// The capstan the gatherers warped their boats up with, and its rope through
/// the roof.
fn capstan(k: &mut Works) -> EngineResult<()> {
    let room = k.room("tide_cave")?;
    let feet = k.feet(&room, 14, 2.5, 4.6);
    let Some(foot) = feet.first() else {
        return Err(bad("the capstan finds no room in the tide cave"));
    };
    let mut m = Casting::default();
    let wood = dimmed(driftwood(), 0.8);
    decking(
        &mut m.enamel,
        Vec3::new(0., 0.1, -1.3),
        Vec3::new(0., 0.1, 1.3),
        2.6,
        0.05,
        wood,
        &mut k.rng,
    )?;
    turned(
        &mut m.enamel,
        Y * 0.12,
        [
            (0., 0.72, 0.),
            (0.18, 0.7, 0.),
            (0.24, 0.42, 0.05),
            (0.8, 0.34, 0.05),
            (1.14, 0.5, 0.),
            (1.2, 0.62, 0.),
            (1.46, 0.6, 0.),
            (1.54, 0.44, 0.),
        ],
        16,
        tarry(),
    )?;
    for i in 0..5 {
        hoop(
            &mut m.enamel,
            Y * (0.46 + 0.085 * i as f32),
            X,
            Z,
            0.42,
            0.075,
            wicker(),
        )?;
    }
    for i in 0..4 {
        let a = TAU * i as f32 / 4. + 0.4;
        let d = Vec3::new(a.cos(), 0., a.sin());
        beam(
            &mut m.enamel,
            d * 0.4 + Y * 1.47,
            d * 1.75 + Y * 1.5,
            0.11,
            wood,
        )?;
    }
    rope(
        &mut m.enamel,
        Vec3::new(0.42, 0.6, 0.),
        Vec3::new(0.7, 7.2, -1.9),
        0.05,
        0.04,
    )?;
    m.stops.push((Y * 0.8, Vec3::new(1.05, 0.8, 1.05)));
    k.lay(m, vec![foot.place(&room)])
}

/// The matriarch's nest: a ship's worth of timber on a stack of chalk, her
/// figurehead over it, and a sail for an awning.
fn bowl(k: &mut Works) -> EngineResult<()> {
    let room = k.room("matriarchs_bowl")?;
    let feet = k.feet(&room, 16, 3.6, 6.2);
    let Some(foot) = feet.iter().min_by(|a, b| a.at.z.total_cmp(&b.at.z)) else {
        return Err(bad("the matriarch finds no wall to build against"));
    };
    let mut m = Casting::default();
    for i in 0..13 {
        let a = TAU * i as f32 / 13.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        for (j, r) in [3., 2.75].into_iter().enumerate() {
            let half = Vec3::new(0.76, 0.42, 0.7);
            let yaw = a.to_degrees() + 8. * j as f32 + k.rng.range([-5., 5.]);
            block(
                &mut m.stone,
                d * r + Y * (0.32 + 0.82 * j as f32 + 0.007 * i as f32),
                axes(yaw),
                half,
                chalk()[(i + j) % 2],
                SPLIT,
                &mut k.rng,
            )?;
        }
    }
    block(
        &mut m.stone,
        Y * 0.62,
        axes(20.),
        Vec3::new(2.4, 0.6, 2.4),
        chalk()[1],
        SPLIT,
        &mut k.rng,
    )?;
    m.stops.push((Y * 0.75, Vec3::new(3., 0.75, 3.)));
    nest(&mut m, Y * 1.4, 2.7, 1.5, driftwood(), &mut k.rng)?;
    for i in 0..5 {
        let a = 1.25 * i as f32;
        egg(
            &mut m.stone,
            Vec3::new(a.sin(), 0., a.cos()) * 1.1 + Y * 2.12,
            0.55,
            i == 3,
            rgb(212, 232, 220),
        )?;
    }
    // The ship: three ribs and a bowsprit with a rag of sail.
    for (x, h) in [(-2.3, 6.2), (0.1, 7.2), (2.5, 5.4)] {
        let rib = [
            (Vec3::new(x, 0.6, -2.3), 0.27),
            (Vec3::new(x * 1.15, h * 0.4, -2.9), 0.24),
            (Vec3::new(x * 1.1, h * 0.75, -2.4), 0.2),
            (Vec3::new(x * 0.9, h, -1.2), 0.12),
        ];
        root(&mut m.enamel, rib, 0.4, tarry())?;
    }
    let (a, b) = (Vec3::new(-2.2, 5.6, -1.6), Vec3::new(2.35, 5.2, -1.6));
    beam(
        &mut m.enamel,
        a - X * 0.9,
        b + X * 0.7,
        0.17,
        dimmed(driftwood(), 0.85),
    )?;
    rag(&mut m.cloth, a, b, 2.7, 511)?;
    beam(
        &mut m.enamel,
        Vec3::new(0.2, 3., -2.7),
        Vec3::new(-0.5, 6.4, 3.4),
        0.32,
        tarry(),
    )?;
    m.lamps
        .push((Vec3::new(0., 4.6, 3.6), rgb(255, 238, 206), 8., 12.));
    k.lay(m, vec![foot.place(&room)])
}

/// Trunks the storms threw in at the windows, barkless and white.
fn logs(k: &mut Works) -> EngineResult<()> {
    for (id, n) in [
        ("great_roost", 7),
        ("tide_cave", 9),
        ("window_gallery", 5),
        ("matriarchs_bowl", 5),
    ] {
        let room = k.room(id)?;
        let feet = k.feet(&room, n, 0.7, 3.3);
        let mut m = Casting::default();
        for foot in feet {
            let side = foot.out.cross(Y);
            let long = k.rng.range([1.3, 2.6]);
            let r = k.rng.range([0.14, 0.27]);
            let c = foot.at + foot.out * 0.25 - Y * 0.12;
            root(
                &mut m.enamel,
                [
                    (c - side * long + Y * r * 0.7, r),
                    (
                        c - side * long * 0.3 + Y * r * 1.1 + foot.out * 0.15,
                        r * 0.9,
                    ),
                    (c + side * long * 0.4 + Y * r * 0.8, r * 0.75),
                    (c + side * long + Y * (r + 0.35), r * 0.3),
                ],
                0.4,
                driftwood(),
            )?;
            root(
                &mut m.enamel,
                [
                    (c + side * long * 0.2, r * 0.5),
                    (c + side * long * 0.4 + foot.out * 0.3 + Y * 0.6, r * 0.35),
                    (c + side * long * 0.45 + foot.out * 0.7 + Y * 1.1, r * 0.1),
                ],
                0.3,
                driftwood(),
            )?;
        }
        k.lay(m, vec![room.place()])?;
    }
    Ok(())
}

/// The sea's light comes in low and lies on the roofs.
fn surf_light(k: &mut Works) -> EngineResult<()> {
    let [r, g, b] = SURF;
    for (id, spots, power) in [
        ("tide_cave", 3, 260.),
        ("great_roost", 3, 420.),
        ("window_gallery", 2, 160.),
    ] {
        let room = k.room(id)?;
        let at = room.place().to_matrix();
        for i in 0..spots {
            let t = i as f32 - (spots - 1) as f32 * 0.5;
            let from = Vec3::new(t * room.size.x * 0.42, 0.7, room.size.z * 0.35);
            if room.air(from) <= 0. {
                continue;
            }
            let dir = Vec3::new(-t * 0.25, 1., -0.35).normalize();
            // High up, so that it lies on the roof and no beam hangs in the air.
            let from = from + dir * room.size.y * 0.5;
            if room.air(from) > 0.5 {
                k.light(Lamp::point(
                    at.transform_point3(from),
                    rgb(r, g, b),
                    power * 0.045,
                    room.size.y * 0.8,
                ));
            }
        }
    }
    Ok(())
}

fn moult(k: &mut Works) -> EngineResult<()> {
    let tints = [rgb(238, 232, 220), rgb(120, 112, 108)];
    for (id, n) in [
        ("window_gallery", 12),
        ("great_roost", 26),
        ("matriarchs_bowl", 22),
    ] {
        let room = k.room(id)?;
        let mut m = Mesh::new();
        scatter(k, &room, n, &mut m, [0.4, 0.85], tints)?;
        wooden(&mut m)?;
        k.show(m, vec![room.place()]);
    }
    Ok(())
}

/// Feathers over a room's floor, most of them towards its walls.
pub(super) fn scatter(
    k: &mut Works,
    room: &Room,
    n: usize,
    m: &mut Mesh,
    long: [f32; 2],
    tints: [Color; 2],
) -> EngineResult<()> {
    for _ in 0..n {
        let a = k.rng.range([0., TAU]);
        let t = k.rng.f32().sqrt() * 0.9;
        let p = Vec3::new(a.sin() * room.size.x, 0., a.cos() * room.size.z) * t;
        if room.air(p + Y * 0.6) < 0.55 {
            continue;
        }
        let Some(floor) = room.floor(p) else { continue };
        let b = k.rng.range([0., TAU]);
        let long = k.rng.range(long);
        // Bedded a little, for the ground is never quite level.
        feather(
            m,
            floor - Y * 0.05,
            [Vec3::new(b.sin(), 0., b.cos()), Y],
            long,
            tints,
        )?;
    }
    Ok(())
}
