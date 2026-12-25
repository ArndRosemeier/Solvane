//! The Mill-Race: the wheel that never stopped, its gears and stones, the
//! eel-catcher's house and the pool where the race lets everything go.
use super::super::tide::Wheel;
use super::forms::dimmed;
use super::hewn::{axes, block, SPLIT};
use super::works::{arch, decking, drift, falling, foot_along, roof_over, rope, wooden, Works};
use super::*;
use solvane_areas::noise::Rng;

fn oak() -> Color {
    rgb(122, 98, 74)
}
fn wet() -> Color {
    rgb(84, 76, 58)
}
fn char_black() -> Color {
    rgb(46, 40, 38)
}
fn cobble() -> [Color; 2] {
    [rgb(255, 255, 250), rgb(210, 212, 200)]
}
fn grit() -> Color {
    rgb(226, 220, 206)
}

/// Where the wheel's axle lies in the wheel house: along the pit's edge, its
/// height over the pit's floor, and how big the wheel is.
const AXLE_Z: f32 = 4.;
const AXLE_Y: f32 = 8.1;
const WHEEL_M: f32 = 4.55;
const WHEEL_WIDE_M: f32 = 1.9;
/// Once round, in seconds.
const TURN_S: f32 = 15.;
/// The gear on the axle, and the lantern pinion it drives.
const GEAR_M: f32 = 2.2;
const PINION_M: f32 = 0.62;

pub(super) fn prepare(mut k: Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<Art> {
    mouth(&mut k)?;
    trash_rack(&mut k)?;
    wheel(&mut k)?;
    gears(&mut k)?;
    launder(&mut k)?;
    frames(&mut k, "wheel_house")?;
    grinding(&mut k)?;
    loft(&mut k)?;
    eels(&mut k)?;
    pool(&mut k)?;
    burnt(&mut k, land)?;
    Ok(k.art)
}

/// A head-gate of oak in a cobbled arch.
fn mouth(k: &mut Works) -> EngineResult<()> {
    let places: Vec<Place> = (k.w.mouths())
        .map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw()))
        .collect();
    let mut m = Casting::default();
    arch(
        &mut m.stone,
        Vec3::new(0., 2.5, 3.3),
        X,
        [3.5, 3.],
        [0.7, 1.],
        cobble(),
        &mut k.rng,
    )?;
    for side in BOTH {
        let foot = Vec3::new(side * 3.3, -0.2, 2.5);
        beam(&mut m.enamel, foot, foot + Y * 5.4, 0.38, oak())?;
        m.stops.push((foot + Y * 1.8, Vec3::new(0.22, 1.8, 0.22)));
    }
    beam(
        &mut m.enamel,
        Vec3::new(-4.1, 5., 2.5),
        Vec3::new(4.1, 5., 2.5),
        0.4,
        oak(),
    )?;
    // The gate itself, hauled up for good.
    for i in 0..9 {
        let x = -2.6 + 0.65 * i as f32;
        beam(
            &mut m.enamel,
            Vec3::new(x, 4.25, 2.62),
            Vec3::new(x, 6.3, 2.62),
            0.3,
            dimmed(wet(), 0.8 + 0.07 * (i % 4) as f32),
        )?;
    }
    k.lay(m, places)
}

/// The rack that kept the pond's rubbish off the wheel, with what it caught.
fn trash_rack(k: &mut Works) -> EngineResult<()> {
    let room = k.room("trash_rack")?;
    let feet = k.feet(&room, 8, 0.9, 3.4);
    let mut m = Casting::default();
    for i in 0..9 {
        let x = -1.4 + 0.35 * i as f32;
        beam(
            &mut m.bronze,
            Vec3::new(x, -0.1, 0.55),
            Vec3::new(x, 2.9, -0.35),
            0.075,
            iron(),
        )?;
    }
    for (y, z) in [(0.5, 0.42), (2.6, -0.2)] {
        beam(
            &mut m.enamel,
            Vec3::new(-1.7, y, z),
            Vec3::new(1.7, y, z),
            0.2,
            wet(),
        )?;
    }
    for i in 0..13 {
        let [x, y, l] = [
            k.rng.range([-1.4, 1.4]),
            k.rng.range([0.1, 1.5]),
            k.rng.range([0.5, 1.5]),
        ];
        let a = Vec3::new(x, y, 0.62 - 0.28 * y);
        let tip = a + Vec3::new(
            k.rng.range([-1., 1.]),
            k.rng.range([-0.1, 0.8]),
            k.rng.range([0.1, 0.8]),
        ) * l;
        root(
            &mut m.enamel,
            [(a, 0.07), (a.lerp(tip, 0.5) + Y * 0.12, 0.05), (tip, 0.02)],
            0.6,
            dimmed(oak(), 0.6 + 0.05 * (i % 5) as f32),
        )?;
    }
    m.stops
        .push((Vec3::new(0., 1.2, 0.2), Vec3::new(1.7, 1.2, 0.6)));
    let places = feet.iter().take(3).map(|f| f.place(&room)).collect();
    k.lay(m, places)
}

/// Where the wheel turns, and its room's own frame.
fn hub(k: &Works) -> EngineResult<Place> {
    let pit = k.room("wheel_pit")?;
    let c = pit
        .place()
        .to_matrix()
        .transform_point3(Vec3::new(0., AXLE_Y, AXLE_Z));
    Ok(Place::new(c.x, c.y, c.z))
}

/// Two rims, eight arms a side, and boards that hold the water.
fn wheel(k: &mut Works) -> EngineResult<()> {
    let mut m = Mesh::new();
    let round = |a: f32, r: f32| Vec3::new(0., a.cos() * r, a.sin() * r);
    const RIM: usize = 24;
    let half = WHEEL_WIDE_M * 0.5;
    for side in BOTH {
        let x = X * side * half;
        for i in 0..RIM {
            let [a, b] = [i, i + 1].map(|j| TAU * j as f32 / RIM as f32);
            let shade = 0.78 + 0.3 * k.rng.f32();
            let (p, q) = (round(a, WHEEL_M - 0.36), round(b, WHEEL_M - 0.36));
            let mid = (p + q) * 0.5;
            let half = Vec3::new(
                0.09 + 0.007 * (i % 2) as f32,
                0.36,
                p.distance(q) * 0.5 - 0.012,
            );
            add_turned_box(
                &mut m,
                x + mid,
                [X, mid.normalize(), X.cross(mid.normalize())],
                half,
                dimmed(wet(), shade),
            )?;
        }
        for i in 0..4 {
            let a = TAU * (i as f32 + 0.25) / 8.;
            let off = x - X * side * (0.13 + 0.04 * (i % 2) as f32 + 0.007 * (i / 2) as f32);
            beam(
                &mut m,
                off + round(a, WHEEL_M - 0.2),
                off - round(a, WHEEL_M - 0.2),
                0.24,
                dimmed(oak(), 0.7 + 0.08 * i as f32),
            )?;
        }
    }
    for i in 0..RIM {
        let a = TAU * (i as f32 + 0.5) / RIM as f32;
        let out = round(a, 1.);
        let lean = (out + round(a + 1.571, 0.55)).normalize();
        let shade = 0.7 + 0.35 * k.rng.f32();
        add_turned_box(
            &mut m,
            round(a, WHEEL_M - 0.3),
            [X, lean, X.cross(lean)],
            Vec3::new(half - 0.1, 0.44, 0.04),
            dimmed(wet(), shade),
        )?;
    }
    axle(&mut m, -5.4, 2.6)?;
    // The gear on the same axle: a face of pegs towards the pinion.
    let gear = -X * 5.;
    ring_gear(&mut m, gear, GEAR_M)?;
    wooden(&mut m)?;
    let at = hub(k)?;
    k.art.rotors.push(Wheel::rolling(m.prepare(), at, TURN_S));
    Ok(())
}

/// An axle tree of eight sides with iron hoops, along x.
fn axle(m: &mut Mesh, from: f32, to: f32) -> EngineResult<()> {
    let n = 8;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let d = Vec3::new(0., a.cos(), a.sin());
        beam(
            m,
            X * from + d * 0.24,
            X * to + d * 0.24,
            0.24,
            dimmed(oak(), 0.72 + 0.06 * (i % 3) as f32),
        )?;
    }
    for x in [from + 0.2, -1.6, 1.6, to - 0.2] {
        hoop(m, X * x, Y, Z, 0.39, 0.09, iron())?;
    }
    Ok(())
}

/// A wheel of felloes and four crossed arms about x, pegs on its -x face.
fn ring_gear(m: &mut Mesh, c: Vec3, r: f32) -> EngineResult<()> {
    let round = |a: f32, r: f32| Vec3::new(0., a.cos() * r, a.sin() * r);
    let n = 16;
    for i in 0..n {
        let a = TAU * (i as f32 + 0.5) / n as f32;
        let out = round(a, 1.);
        // (Neighbours overlap at their ends: every other one is a little thicker.)
        let half = Vec3::new(0.13 + 0.007 * (i % 2) as f32, 0.2, r * PI / n as f32 + 0.01);
        add_turned_box(
            m,
            c + out * (r - 0.2),
            [X, out, X.cross(out)],
            half,
            dimmed(oak(), 0.7 + 0.1 * (i % 3) as f32),
        )?;
    }
    for i in 0..4 {
        let a = TAU * i as f32 / 8.;
        beam(
            m,
            c + round(a, r - 0.2),
            c - round(a, r - 0.2),
            0.17 + 0.012 * i as f32,
            dimmed(oak(), 0.8),
        )?;
    }
    let pegs = (r * 11.) as usize;
    for i in 0..pegs {
        let p = c + round(TAU * i as f32 / pegs as f32, r - 0.16) - X * 0.1;
        beam(m, p, p - X * 0.34, 0.12, rgb(168, 146, 112))?;
    }
    Ok(())
}

/// What the wheel drives: a lantern pinion on a shaft that goes up through
/// the roof, and the trestles the axle lies on.
fn gears(k: &mut Works) -> EngineResult<()> {
    let at = hub(k)?;
    let pit = k.room("wheel_house")?;
    // The pegs reach the pinion's near side at the top of the gear.
    let shaft = Vec3::new(-5.24 - PINION_M, 0., 0.);
    let mesh_y = GEAR_M - 0.16;
    let mut m = Mesh::new();
    for y in [-0.42, 0.42] {
        m.append_translated(
            &Mesh::cylinder(
                Y * (mesh_y + y),
                Y,
                PINION_M + 0.1,
                0.12,
                20,
                dimmed(oak(), 0.8),
            )?,
            Vec3::ZERO,
        )?;
    }
    for i in 0..9 {
        let a = TAU * i as f32 / 9.;
        let d = Vec3::new(a.cos(), 0., a.sin()) * PINION_M;
        beam(
            &mut m,
            d + Y * (mesh_y - 0.4),
            d + Y * (mesh_y + 0.4),
            0.1,
            rgb(168, 146, 112),
        )?;
    }
    let house = pit
        .place()
        .to_matrix()
        .inverse()
        .transform_point3(at.position + shaft);
    let floor = -house.y;
    let top = roof_over(&pit, house.x, house.z) - house.y + 0.3;
    beam(&mut m, Y * (floor + 0.35), Y * top, 0.3, oak())?;
    // The crown wheel overhead, for the chains and the hoist.
    let crown = mesh_y + 2.;
    for i in 0..18 {
        let a = TAU * i as f32 / 18.;
        let out = Vec3::new(a.cos(), 0., a.sin());
        let tooth = Y * crown + out * 1.75;
        add_turned_box(
            &mut m,
            Y * crown + out * 1.55,
            [out.cross(Y), Y, -out],
            Vec3::new(0.29, 0.12 + 0.007 * (i % 2) as f32, 0.15),
            dimmed(oak(), 0.72 + 0.1 * (i % 3) as f32),
        )?;
        beam(
            &mut m,
            tooth - out * 0.1,
            tooth + out * 0.18,
            0.12,
            rgb(168, 146, 112),
        )?;
    }
    for i in 0..3 {
        let a = PI * i as f32 / 3.;
        let out = Vec3::new(a.cos(), 0., a.sin()) * 1.5;
        let y = Y * (crown + 0.02 * i as f32);
        beam(&mut m, y + out, y - out, 0.15, dimmed(oak(), 0.86))?;
    }
    wooden(&mut m)?;
    let mut stand = at;
    stand.position += shaft;
    k.art.rotors.push(Wheel::turning(
        m.prepare(),
        stand,
        TURN_S * PINION_M / GEAR_M,
    ));

    // Trestles under the axle and a stone the shaft's foot turns in.
    let mut m = Casting::default();
    let pivot = shaft + Y * (floor + 0.14);
    block(
        &mut m.stone,
        pivot,
        axes(20.),
        Vec3::new(0.62, 0.24, 0.62),
        cobble()[1],
        SPLIT,
        &mut k.rng,
    )?;
    m.stops
        .push((shaft + Y * (floor + 1.2), Vec3::new(0.5, 1.2, 0.5)));
    for x in [-4.35, -5.55 + 0.42] {
        for side in BOTH {
            beam(
                &mut m.enamel,
                Vec3::new(x, floor - 0.2, side * 0.95),
                Vec3::new(x, -0.42, side * 0.3),
                0.26,
                wet(),
            )?;
        }
        beam(
            &mut m.enamel,
            Vec3::new(x, -0.5, -0.62),
            Vec3::new(x, -0.5, 0.62),
            0.28,
            oak(),
        )?;
        beam(
            &mut m.enamel,
            Vec3::new(x, floor + 1., -0.8),
            Vec3::new(x, floor + 1., 0.8),
            0.18,
            wet(),
        )?;
    }
    m.stops
        .push((Vec3::new(-4.7, floor + 1.3, 0.), Vec3::new(0.6, 1.3, 0.9)));
    k.lay(m, vec![at])
}

/// The trough that brings the pond to the wheel's crown, and the water.
fn launder(k: &mut Works) -> EngineResult<()> {
    let pit = k.room("wheel_pit")?;
    let c = Vec3::new(0., AXLE_Y + WHEEL_M + 0.62, AXLE_Z);
    let Some(wall) = pit.wall(Vec3::new(0., 5.5, 0.), -Z, 20.) else {
        return Err(bad("the launder needs the pit's north wall"));
    };
    let (from, to) = (wall.z - 1.2, c.z - 1.15);
    let mut m = Casting::default();
    let floor = c.y - 0.1;
    let mid = (from + to) * 0.5;
    let long = (to - from) * 0.5;
    m.enamel.add_box(
        Vec3::new(0., floor, mid),
        Vec3::new(1.7, 0.12, long * 2.),
        wet(),
    )?;
    for side in BOTH {
        for (i, y) in [0.24, 0.6].into_iter().enumerate() {
            m.enamel.add_box(
                Vec3::new(side * 0.88, floor + y, mid),
                Vec3::new(0.1 + 0.014 * i as f32, 0.35, long * 2. - 0.05 * i as f32),
                dimmed(wet(), 0.8 + 0.2 * i as f32),
            )?;
        }
    }
    // Struts down to the pit's own side walls.
    let mut z = from + 1.7;
    while z < to - 0.3 {
        beam(
            &mut m.enamel,
            Vec3::new(-1.6, floor - 0.2, z),
            Vec3::new(1.6, floor - 0.2, z),
            0.22,
            oak(),
        )?;
        for side in BOTH {
            beam(
                &mut m.enamel,
                Vec3::new(side * 1.36, floor - 0.1, z),
                Vec3::new(side * 1.42, -0.5, z),
                0.24,
                dimmed(wet(), 0.9),
            )?;
            beam(
                &mut m.enamel,
                Vec3::new(side * 1.05, floor + 0.95, z),
                Vec3::new(side * 1.08, floor - 0.2, z),
                0.16,
                oak(),
            )?;
        }
        z += 2.6;
    }
    // Water in the trough, over its lip onto the boards, and off them.
    let mut water = Mesh::new();
    let lip = Vec3::new(0., floor + 0.42, to);
    let top = [
        Vec3::new(-0.8, lip.y, from),
        Vec3::new(0.8, lip.y, from),
        Vec3::new(0.8, lip.y, to),
        Vec3::new(-0.8, lip.y, to),
    ];
    let ids = top
        .map(|p| {
            let id = water.add_point(p)?;
            water.set_point_uv(id, [p.x, p.z + 6.])?;
            Ok::<_, EngineError>(id)
        })
        .into_iter()
        .collect::<EngineResult<Vec<_>>>()?;
    water.add_quad(ids[3], ids[2], ids[1], ids[0])?;
    falling(&mut water, lip, Z, 1.6, 0.9, 1.05)?;
    let sill = 3.7;
    falling(
        &mut water,
        Vec3::new(0.2, AXLE_Y + 2.6, AXLE_Z + WHEEL_M - 0.7),
        Z,
        1.5,
        0.75,
        AXLE_Y + 2.6 - sill,
    )?;
    falling(
        &mut water,
        Vec3::new(-0.65, floor - 0.1, from + 3.1),
        -X,
        0.5,
        0.25,
        floor - 0.1 - sill,
    )?;
    k.art.live.push(conclave::waterfall(water, pit.place()));
    m.lamps.push((
        Vec3::new(0., 6.6, c.z + WHEEL_M + 0.4),
        rgb(186, 214, 206),
        12.,
        15.,
    ));
    k.lay(m, vec![pit.place()])
}

/// Oak frames across a barrel-vaulted room: posts, braces and a tie beam.
/// Where a way passes a post, the frame stands on a corbel instead.
fn frames(k: &mut Works, id: &str) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Casting::default();
    let n = (room.size.z * 2. / 5.2).round().max(2.) as usize;
    for i in 0..n {
        let z = -room.size.z + room.size.z * 2. * (i as f32 + 0.5) / n as f32;
        let from = Vec3::new(0., 1.4, z);
        let [Some(l), Some(r)] = [-X, X].map(|d| room.wall(from, d, 30.)) else {
            continue;
        };
        let high = room.size.y * 0.5;
        for (hit, side) in [(l, -1.), (r, 1.)] {
            let p = Vec3::new(hit.x - side * 0.28, 0., z);
            let clear = !room.on_a_way(p, 3.4);
            let foot = if clear { -0.3 } else { high - 1.5 };
            beam(
                &mut m.enamel,
                p + Y * foot,
                p + Y * (high + 0.3),
                0.42,
                oak(),
            )?;
            if clear {
                m.stops
                    .push((p + Y * high * 0.5, Vec3::new(0.24, high * 0.5, 0.24)));
            }
            let brace = p + Vec3::new(-side * 1.9, high + 0.05, 0.);
            beam(
                &mut m.enamel,
                p + Y * (high - 1.7),
                brace,
                0.24,
                dimmed(oak(), 0.85),
            )?;
        }
        let y = Y * (high + 0.12);
        beam(
            &mut m.enamel,
            Vec3::new(l.x - 0.4, 0., z) + y,
            Vec3::new(r.x + 0.4, 0., z) + y,
            0.4,
            dimmed(oak(), 0.94),
        )?;
        for x in [-0.3f32, 0.32] {
            let x = x * room.size.x;
            let top = roof_over(&room, x, z);
            beam(
                &mut m.enamel,
                Vec3::new(x, high, z),
                Vec3::new(x * 0.8, top + 0.2, z),
                0.2,
                dimmed(oak(), 0.8),
            )?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// A millstone, `r` round and `h` thick, its furrows cut in the upper face.
fn millstone(m: &mut Mesh, foot: Vec3, r: f32, h: f32) -> EngineResult<()> {
    turned(
        m,
        foot,
        [
            (0., r * 0.96, 0.),
            (h * 0.12, r, 0.),
            (h * 0.86, r, 0.),
            (h, r * 0.965, 0.),
            (h, r * 0.19, 0.),
            (h * 0.3, r * 0.16, 0.),
        ],
        28,
        grit(),
    )?;
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let [d, e] = [a, a + 0.42].map(|a| Vec3::new(a.cos(), 0., a.sin()));
        beam(
            m,
            foot + Y * (h - 0.012) + d * r * 0.26,
            foot + Y * (h - 0.012) + e * r * 0.9,
            0.05,
            rgb(120, 116, 106),
        )?;
    }
    Ok(())
}

/// Two pairs of stones in their tuns: one still turns.
fn grinding(k: &mut Works) -> EngineResult<()> {
    let room = k.room("grinding_floor")?;
    let mut feet = k.feet(&room, 8, 3., 4.4);
    feet.truncate(3);
    for (i, foot) in feet.iter().enumerate() {
        let mut m = Casting::default();
        let frame = 1.55;
        for x in BOTH {
            for z in BOTH {
                let p = Vec3::new(x * frame, 0., z * frame);
                beam(&mut m.enamel, p - Y * 0.3, p + Y * 1.05, 0.34, oak())?;
            }
            beam(
                &mut m.enamel,
                Vec3::new(x * frame, 0.92, -1.9),
                Vec3::new(x * frame, 0.92, 1.9),
                0.3,
                oak(),
            )?;
        }
        decking(
            &mut m.enamel,
            Vec3::new(0., 1.12, -1.75),
            Vec3::new(0., 1.12, 1.75),
            3.6,
            0.,
            oak(),
            &mut k.rng,
        )?;
        millstone(&mut m.stone, Y * 1.16, 1.35, 0.34)?;
        m.stops.push((Y * 0.75, Vec3::new(1.8, 0.75, 1.8)));
        // The hopper on its horse, over the eye.
        if i < 2 {
            for x in BOTH {
                beam(
                    &mut m.enamel,
                    Vec3::new(x * 1.25, 1.1, 0.),
                    Vec3::new(x * 0.7, 2.75, 0.),
                    0.13,
                    oak(),
                )?;
            }
            let [low, high] = [(2.15, 0.16), (3.15, 0.85)].map(|(y, r)| {
                [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                    .map(|(x, z)| Vec3::new(x * r, y, z * r))
            });
            for j in 0..4 {
                let l = (j + 1) % 4;
                sheet(
                    &mut m.enamel,
                    [low[j], low[l], high[l], high[j]],
                    dimmed(oak(), 0.85 + 0.08 * (j % 2) as f32),
                )?;
            }
        } else {
            // The runner of the third lies cracked beside it.
            m.stone.append_translated(
                &Mesh::cylinder(
                    Vec3::new(2.5, 0.12, 0.4),
                    Vec3::new(0.12, 1., 0.05),
                    1.3,
                    0.3,
                    26,
                    grit(),
                )?,
                Vec3::ZERO,
            )?;
        }
        let at = foot.place(&room);
        if i == 0 {
            let mut runner = Mesh::new();
            millstone(&mut runner, Y * 1.54, 1.3, 0.36)?;
            stone_grit(&mut runner)?;
            k.art.rotors.push(Wheel::turning(runner.prepare(), at, 3.1));
            let top = roof_over(&room, foot.at.x, foot.at.z);
            let mut spindle = Mesh::new();
            beam(&mut spindle, Y * 3.2, Y * (top + 0.2), 0.2, iron())?;
            wooden(&mut spindle)?;
            k.art
                .rotors
                .push(Wheel::turning(spindle.prepare(), at, 3.1));
        } else if i == 1 {
            millstone(&mut m.stone, Y * 1.54, 1.3, 0.36)?;
        }
        m.lamps
            .push((Vec3::new(0., 3.6, 1.6), rgb(255, 206, 140), 7., 10.));
        k.lay(m, vec![at])?;
    }
    flour(k, "grinding_floor", 7)
}

fn stone_grit(m: &mut Mesh) -> EngineResult<()> {
    super::hewn::stone_of("mill_cobble", 3., m)
}

/// Flour that no broom ever caught, in drifts along the walls.
fn flour(k: &mut Works, id: &str, n: usize) -> EngineResult<()> {
    let room = k.room(id)?;
    let mut m = Mesh::new();
    for (i, foot) in k.feet(&room, n, 0.6, 3.).into_iter().enumerate() {
        let half = [k.rng.range([1., 1.9]), k.rng.range([0.7, 1.3])];
        let high = k.rng.range([0.22, 0.55]);
        drift(
            &mut m,
            foot.at,
            half,
            high,
            300 + i as u64,
            [rgb(255, 252, 240), rgb(226, 216, 192)],
        )?;
    }
    finish::carved()?.apply_scaled(&mut m, 2.6)?;
    k.show(m, vec![room.place()]);
    Ok(())
}

/// The hoist's beam and wheel, shelves with what is left of 14 sacks.
fn loft(k: &mut Works) -> EngineResult<()> {
    let room = k.room("flour_loft")?;
    let mut m = Casting::default();
    for z in [-0.55, 0.12, 0.62] {
        let p = Vec3::new(0., 5.2, z * room.size.z);
        if let (Some(a), Some(b)) = (room.wall(p, -X, 20.), room.wall(p, X, 20.)) {
            beam(&mut m.enamel, a - X * 0.4, b + X * 0.4, 0.36, oak())?;
        }
    }
    let pulley = Vec3::new(1.2, 4.72, 0.62 * room.size.z);
    hoop(&mut m.enamel, pulley, X, Y, 0.34, 0.12, oak())?;
    beam(
        &mut m.enamel,
        pulley - X * 0.36,
        pulley + X * 0.36,
        0.09,
        oak(),
    )?;
    beam(
        &mut m.enamel,
        pulley - Y * 0.36,
        pulley + Y * 0.6,
        0.09,
        oak(),
    )?;
    rope(
        &mut m.enamel,
        pulley + X * 0.38,
        pulley + X * 0.38 - Y * 2.9,
        0.,
        0.03,
    )?;
    k.lay(m, vec![room.place()])?;
    let feet = k.feet(&room, 15, 0.75, 2.5);
    for (i, foot) in feet.iter().step_by(2).enumerate() {
        let mut m = Casting::default();
        if i % 2 == 0 {
            let grain = bin(&mut m, i)?;
            k.show(grain, vec![foot.place(&room)]);
        } else {
            rack(&mut m, k)?;
        }
        k.lay(m, vec![foot.place(&room)])?;
    }
    flour(k, "flour_loft", 6)
}

/// A flour sack on its side along x, a little of it hanging over its middle.
fn sack(m: &mut Mesh, foot: Vec3, long: f32, rng: &mut Rng) -> EngineResult<()> {
    let tint = dimmed(rgb(226, 206, 166), rng.range([0.78, 1.04]));
    let r = rng.range([0.21, 0.27]);
    let bow = rng.range([-0.06, 0.06]);
    let path: [(Vec3, f32); 7] = std::array::from_fn(|i| {
        let t = i as f32 / 6. * 2. - 1.;
        let fat = [0.05, 0.75, 1., 0.94, 1., 0.8, 0.12][i];
        (
            foot + Vec3::new(
                t * long * 0.5,
                r * (0.92 - 0.12 * t * t),
                bow * (1. - t * t),
            ),
            r * fat,
        )
    });
    root(m, path, 0.35, tint)?;
    // Its tied neck.
    hoop(
        m,
        path[6].0 - X * 0.03,
        Y,
        Z,
        r * 0.17,
        0.03,
        rgb(120, 92, 58),
    )
}

/// A plank bin, and the grain heaped in it and spilt before it.
fn bin(m: &mut Casting, i: usize) -> EngineResult<Mesh> {
    let (w, d, h) = (1.15f32, 0.72, 1.12);
    for z in BOTH {
        for y in [0.2, 0.55, 0.9] {
            beam(
                &mut m.enamel,
                Vec3::new(-w, y, z * d),
                Vec3::new(w, y, z * d),
                0.3,
                dimmed(oak(), 0.8 + 0.2 * y),
            )?;
        }
    }
    for x in BOTH {
        for y in [0.21, 0.56, 0.91] {
            beam(
                &mut m.enamel,
                Vec3::new(x * (w - 0.1), y, -d),
                Vec3::new(x * (w - 0.1), y, d),
                0.27,
                dimmed(oak(), 0.8),
            )?;
        }
        for z in BOTH {
            let p = Vec3::new(x * (w + 0.02), 0., z * (d + 0.02));
            beam(&mut m.enamel, p - Y * 0.1, p + Y * (h + 0.16), 0.2, wet())?;
        }
    }
    m.stops.push((Y * h * 0.5, Vec3::new(w, h * 0.5, d)));
    let mut grain = Mesh::new();
    let tints = [rgb(226, 178, 96), rgb(188, 136, 66)];
    drift(
        &mut grain,
        Y * (h - 0.4),
        [w * 0.98, d * 0.98],
        0.62,
        340 + i as u64,
        tints,
    )?;
    drift(
        &mut grain,
        Vec3::new(0.4, 0., d + 0.5),
        [0.9, 0.55],
        0.2,
        350 + i as u64,
        tints,
    )?;
    finish::carved()?.apply_scaled(&mut grain, 0.9)?;
    Ok(grain)
}

/// Two shelves of sacks between posts, and those that came down.
fn rack(m: &mut Casting, k: &mut Works) -> EngineResult<()> {
    let (w, d) = (1.5, 0.5);
    for x in BOTH {
        for z in BOTH {
            let p = Vec3::new(x * w, 0., z * d);
            beam(&mut m.enamel, p - Y * 0.1, p + Y * 2.3, 0.15, wet())?;
        }
    }
    let mut sacks = Mesh::new();
    for (y, n) in [(0.32, 5), (1.36, 3)] {
        decking(
            &mut m.enamel,
            Vec3::new(-w - 0.1, y, 0.),
            Vec3::new(w + 0.1, y, 0.),
            d * 2.1,
            0.,
            oak(),
            &mut k.rng,
        )?;
        for j in 0..n {
            let row = (j % 3) as f32;
            let at = Vec3::new(
                -1. + row + 0.02 * j as f32,
                y + 0.05 + 0.4 * (j / 3) as f32,
                k.rng.range([-0.12, 0.12]),
            );
            sack(&mut sacks, at, 0.92, &mut k.rng)?;
        }
    }
    sack(&mut sacks, Vec3::new(0.7, 0., 1.05), 1., &mut k.rng)?;
    finish::cloth()?.apply_triplanar(&mut sacks)?;
    m.cloth.append_translated(&sacks, Vec3::ZERO)?;
    m.stops.push((Y * 1.1, Vec3::new(w, 1.1, d)));
    Ok(())
}

/// How wide an eel trap is along its length, of its widest.
fn trap_wide(t: f32) -> f32 {
    0.35 + 0.65 * (1. - (t * 1.25 - 0.25).abs().powf(2.2)).max(0.)
}

/// A wicker trap: hoops drawn in to a throat, withies along them.
fn trap(m: &mut Mesh, a: Vec3, b: Vec3, r: f32) -> EngineResult<()> {
    let run = (b - a).normalize();
    let u = run.any_orthonormal_vector();
    let v = run.cross(u);
    let wide = |t: f32| r * trap_wide(t);
    let tint = rgb(164, 132, 88);
    for i in 0..=5 {
        let t = i as f32 / 5.;
        hoop(m, a.lerp(b, t), u, v, wide(t), 0.035, tint)?;
    }
    for i in 0..11 {
        let turn = TAU * i as f32 / 11.;
        let d = u * turn.cos() + v * turn.sin();
        let path: [(Vec3, f32); 6] = std::array::from_fn(|j| {
            let t = j as f32 / 5.;
            (a.lerp(b, t) + d * wide(t), 0.018)
        });
        root(m, path, 0.1, dimmed(tint, 0.8 + 0.05 * (i % 4) as f32))?;
    }
    Ok(())
}

/// The eel-catcher's: traps on the wall, traps from the roof, a tub.
fn eels(k: &mut Works) -> EngineResult<()> {
    let room = k.room("eel_house")?;
    let mut m = Casting::default();
    for (i, (x, z)) in [
        (-2.2f32, -4.2f32),
        (1.5, -5.2),
        (2.6, 1.8),
        (-1.6, 4.9),
        (0.6, -1.6),
    ]
    .into_iter()
    .enumerate()
    {
        let top = roof_over(&room, x, z);
        let hang = 1.3 + 0.35 * (i % 3) as f32;
        let p = Vec3::new(x, top - hang, z);
        let knot = p + Y * 0.4;
        rope(&mut m.enamel, knot, p + Y * (hang + 0.2), 0., 0.022)?;
        trap(&mut m.enamel, p, p - Y * 1.35, 0.34)?;
        for j in 0..3 {
            let a = TAU * j as f32 / 3.;
            rope(
                &mut m.enamel,
                knot,
                p + Vec3::new(a.cos(), 0., a.sin()) * 0.34 * trap_wide(0.),
                0.,
                0.016,
            )?;
        }
    }
    k.lay(m, vec![room.place()])?;
    let feet = k.feet(&room, 9, 0.9, 2.9);
    let mut tub = Casting::default();
    turned(
        &mut tub.enamel,
        Vec3::ZERO,
        [
            (-0.05, 0.78, 0.),
            (0.4, 0.84, 0.),
            (0.85, 0.88, 0.),
            (0.86, 0.79, 0.),
            (0.55, 0.76, 0.),
            (0.54, 0.02, 0.),
        ],
        18,
        wet(),
    )?;
    for y in [0.2, 0.66] {
        hoop(&mut tub.bronze, Y * y, X, Z, 0.86, 0.06, iron())?;
    }
    trap(
        &mut tub.enamel,
        Vec3::new(1.4, 0.32, -0.3),
        Vec3::new(1.7, 0.36, 1.1),
        0.33,
    )?;
    trap(
        &mut tub.enamel,
        Vec3::new(1.62, 0.92, -0.4),
        Vec3::new(1.36, 0.92, 0.95),
        0.31,
    )?;
    tub.stops.push((Y * 0.45, Vec3::new(0.72, 0.45, 0.72)));
    let places = feet
        .iter()
        .step_by(2)
        .take(3)
        .map(|f| f.place(&room))
        .collect();
    k.lay(tub, places)
}

/// A trough of planks 2.7 m wide, its open end 0.7 m past `lip`: five boards
/// for a floor, two a side, a tie across and two struts back to the wall.
fn flume(m: &mut Mesh, lip: Vec3, [side, up, back]: [Vec3; 3], rng: &mut Rng) -> EngineResult<()> {
    let at = |x: f32, y: f32, z: f32| lip + side * x + up * y + back * z;
    let ax = [side, up, back];
    for i in 0..5 {
        let short = rng.range([0., 0.12]);
        let c = at(
            (i as f32 - 2.) * 0.55,
            -0.14 - 0.012 * (i % 2) as f32,
            1.15 + short,
        );
        add_turned_box(
            m,
            c,
            ax,
            Vec3::new(0.262, 0.08, 1.85),
            dimmed(wet(), rng.range([0.8, 1.15])),
        )?;
    }
    for x in BOTH {
        for (i, y) in [0.1, 0.47].into_iter().enumerate() {
            let c = at(
                x * (1.44 + 0.012 * i as f32),
                y,
                1.2 + 0.16 * i as f32 + rng.range([0., 0.08]),
            );
            add_turned_box(
                m,
                c,
                ax,
                Vec3::new(0.07, 0.175, 1.86),
                dimmed(oak(), rng.range([0.75, 1.])),
            )?;
        }
        beam(
            m,
            at(x * 1.6, -0.62, -0.1),
            at(x * 1.6, 0.98, -0.1),
            0.17,
            oak(),
        )?;
        beam(
            m,
            at(x * 1.6, -0.5, 0.02),
            at(x * 1.5, -2.3, 2.4),
            0.2,
            dimmed(wet(), 0.9),
        )?;
    }
    beam(
        m,
        at(-1.85, -0.36, -0.1),
        at(1.85, -0.36, -0.1),
        0.24,
        oak(),
    )?;
    beam(
        m,
        at(-1.8, 0.8, -0.1),
        at(1.8, 0.8, -0.1),
        0.15,
        dimmed(oak(), 0.85),
    )
}

/// The pool under the hill: the race falls in through the wall, and an
/// older wheel lies where it broke.
fn pool(k: &mut Works) -> EngineResult<()> {
    let room = k.room("mill_pool")?;
    let deep = k.room("pool_deep")?;
    let mut m = Casting::default();
    let mid = room
        .place()
        .to_matrix()
        .inverse()
        .transform_point3(deep.mid)
        .with_y(0.);
    let out = mid.normalize();
    if let Some(foot) = foot_along(&room, Y * 5.4, out, 0.) {
        // The end of the race: an oak flume like the wheel's own, out of the
        // wall where the dome leans in over it. The wall is cobbles; stone
        // would not show against it.
        let lip = foot.at + Y * 5.2 + foot.out * 1.5;
        let side = foot.out.cross(Y);
        flume(&mut m.enamel, lip, [side, Y, -foot.out], &mut k.rng)?;
        k.pour(
            &room,
            "race_water",
            [lip + foot.out * 0.72, foot.out],
            2.4,
            1.5,
        )?;
        // Well out in front and to one side: close by it burns the falling
        // water out to plain white.
        m.lamps.push((
            lip + foot.out * 5.6 + side * 2.2 + Y * 0.6,
            rgb(172, 206, 200),
            19.,
            17.,
        ));
    }
    // Half a wheel, leaning where the pool left it.
    let feet = k.feet(&room, 14, 1.7, 4.6);
    if let Some(foot) = feet
        .iter()
        .max_by(|a, b| a.at.distance(mid).total_cmp(&b.at.distance(mid)))
    {
        let mut wreck = Casting::default();
        let lean = Vec3::new(0., 0.94, -0.34);
        let spot = |a: f32, r: f32| X * a.cos() * r + lean * a.sin() * r;
        for i in 0..9 {
            let [a, b] = [i, i + 1].map(|j| PI * (j as f32 - 0.3) / 9.5);
            beam(
                &mut wreck.enamel,
                spot(a, 3.1),
                spot(b, 3.1),
                0.3,
                dimmed(char_black(), 1.2),
            )?;
            if i % 2 == 0 {
                beam(
                    &mut wreck.enamel,
                    Vec3::ZERO,
                    spot(a, 3.05),
                    0.2,
                    dimmed(wet(), 0.8),
                )?;
            }
        }
        wreck
            .stops
            .push((Vec3::new(0., 1.2, -0.3), Vec3::new(3., 1.2, 0.5)));
        millstone(&mut wreck.stone, Vec3::new(1.9, -0.05, 1.3), 1.1, 0.34)?;
        k.lay(wreck, vec![foot.place(&room)])?;
    }
    k.lay(m, vec![room.place()])
}

/// Above ground: what the fire left round the hole over the wheel.
fn burnt(k: &mut Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
    let gap = k.room("burnt_gap")?;
    let mid = gap.mid;
    let mut m = Casting::default();
    let mut tops: Vec<(Vec3, bool)> = vec![];
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        let out = Vec3::new(a.cos() * 7.2, 0., a.sin() * 6.6);
        let ground = land(mid.x + out.x, mid.z + out.z) - mid.y;
        let foot = out.with_y(ground);
        let high = [4.6, 1.3, 3.4, 5.2, 0.9, 2.2, 4.9, 4.4, 1.7, 3.][i];
        let lean = Vec3::new(k.rng.range([-0.3, 0.3]), high, k.rng.range([-0.3, 0.3]));
        beam(
            &mut m.enamel,
            foot - Y * 0.8,
            foot + lean,
            0.42,
            char_black(),
        )?;
        m.stops
            .push((foot + Y * high * 0.5, Vec3::new(0.24, high * 0.5, 0.24)));
        tops.push((foot + lean, high > 3.));
        for j in 0..3 {
            let c = foot
                + Vec3::new(
                    k.rng.range([-0.9, 0.9]),
                    0.1 + 0.1 * j as f32,
                    k.rng.range([-0.9, 0.9]),
                );
            let half = Vec3::new(
                k.rng.range([0.3, 0.6]),
                k.rng.range([0.18, 0.34]),
                k.rng.range([0.24, 0.5]),
            );
            block(
                &mut m.stone,
                c,
                axes(k.rng.range([0., 90.])),
                half,
                dimmed(cobble()[j % 2], 0.6),
                SPLIT,
                &mut k.rng,
            )?;
        }
    }
    for pair in tops.windows(2) {
        let [(a, up), (b, also)] = [pair[0], pair[1]];
        if up && also {
            beam(&mut m.enamel, a - Y * 0.3, b - Y * 0.3, 0.32, char_black())?;
        }
    }
    k.lay(m, vec![Place::new(mid.x, mid.y, mid.z)])
}
