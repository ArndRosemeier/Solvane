//! The steam clock on the market. A copper boiler drives the wheels behind
//! the glass, four faces tell the world's real hour, and on the hour the
//! whistles take what pressure the boiler has saved up. All of it runs by
//! [`Moment`], so everybody hears it strike together.
//!
//! Metres from its foot, the front (the fire door) towards +Z.
use super::super::machines::{
    brass, copper, dyed_metal, embers, facing, hand, iron, radius, steam, swinging, veering,
    verdigris, worn_brass, Bench, Train,
};
use super::super::{Art, Moment, Motion};
use crate::dungeon::landmarks::forms::{beam, boss, hoop, lathe, turned};
use crate::dungeon::landmarks::hewn;
use engine::prelude::*;
use engine::settlement::town::TownPlan;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use std::f32::consts::{PI, TAU};

/// Top of the plinth, of the boiler's table, of the glass case, of the head.
const PLINTH: f32 = 0.86;
const TABLE: f32 = 3.2;
const CASE: f32 = 5.5;
const HEAD: f32 = 7.8;
/// Middle, radius and distance from the axis of the four faces.
const DIAL_Y: f32 = 6.68;
const DIAL_R: f32 = 0.84;
const DIAL_OUT: f32 = 1.04;
/// Half the distance between the case's corner posts.
const POST: f32 = 1.06;
const CORNERS: [(f32, f32); 4] = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
/// The weights that keep it going: balls on an endless chain.
const BALLS: usize = 9;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Its corner of the market, metres from the middle: beside the road, clear
/// of the stalls, the people and the way in from the west.
const CORNER: [f64; 2] = [-7.8, 6.6];

pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    let [x, z] = [plan.centre[0] + CORNER[0], plan.centre[1] + CORNER[1]].map(|v| v as f32);
    let corners = CORNERS.map(|(a, b)| land.drawn_height(x + a * 2., z + b * 2.));
    // The lowest step stands on the high side and reaches down to the low one.
    let y = corners.into_iter().fold(f32::MIN, f32::max) - 0.06;
    // Its fire door faces the road and whoever comes in from the west.
    raise(
        art,
        Place::new(x, y, z).with_yaw_deg(flat::yaw_of(v(-0.45, 0., -0.9))),
    )
}

pub(in crate::towns::landmarks) fn raise(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut b = Bench::new(0xC10C_4B01);
    plinth(&mut b)?;
    boiler(&mut b, art, at)?;
    fire_door(&mut b, art, at)?;
    case(&mut b, art, at)?;
    works(&mut b, art, at)?;
    head(&mut b)?;
    for turn in 0..4 {
        face(&mut b, art, at, turn as f32 * 90.)?;
    }
    dome(&mut b, art, at)?;
    whistles(&mut b, art, at)?;
    stoker(&mut b, art, at)?;
    let world = |p: Vec3| Place {
        position: at.to_matrix().transform_point3(p),
        ..at
    };
    for (half, top) in [(2.1, 0.28), (1.75, 0.56), (1.4, PLINTH)] {
        art.solid(world(v(0., top * 0.5, 0.)), v(half, top * 0.5, half));
    }
    art.solid(world(v(0., HEAD * 0.5, 0.)), v(1.2, HEAD * 0.5, 1.2));
    b.publish(art, at, "forge_basalt", 2.4)
}

/// Three steps of dark stone, laid block by block.
fn plinth(b: &mut Bench) -> EngineResult<()> {
    let mut foot = -0.35;
    for (half, top, n) in [(2.1_f32, 0.28, 5), (1.75, 0.56, 4), (1.4, PLINTH, 3)] {
        let side = 2. * half / n as f32;
        for i in 0..n {
            for k in 0..n {
                let inside = i > 0 && k > 0 && i < n - 1 && k < n - 1;
                if inside && half > 1.5 {
                    continue;
                }
                let at = |i: usize| (i as f32 + 0.5) * side - half;
                let shade = b.rng.range([0.74, 1.]) * 255.;
                let dye = rgb(shade as u8, (shade * 0.96) as u8, (shade * 0.92) as u8);
                let h = v(side * 0.5 - 0.006, (top - foot) * 0.5, side * 0.5 - 0.006);
                let dress = hewn::Dress {
                    chip_m: 0.045,
                    worn: 0.75,
                };
                let c = v(at(i), (top + foot) * 0.5, at(k));
                hewn::block(&mut b.stone, c, hewn::axes(0.), h, dye, dress, &mut b.rng)?;
            }
        }
        foot = top - 0.09;
    }
    Ok(())
}

fn boiler(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    let foot = Vec3::Y * PLINTH;
    turned(
        &mut b.alloy,
        foot,
        [
            (-0.02, 1.2, 0.),
            (0.1, 1.2, 0.),
            (0.16, 1.08, 0.),
            (0.2, 1.05, 0.),
        ],
        40,
        iron(),
    )?;
    turned(
        &mut b.alloy,
        foot,
        [
            (0.18, 1.02, 0.),
            (1.5, 1.02, 0.),
            (1.68, 0.985, 0.),
            (1.83, 0.89, 0.),
            (1.94, 0.74, 0.),
            (2.0, 0.55, 0.),
            (2.02, 0.3, 0.),
        ],
        40,
        copper(),
    )?;
    for (h, r) in [(0.3, 1.03), (0.86, 1.03), (1.44, 1.03)] {
        let p = foot + Vec3::Y * h;
        turned(
            &mut b.brass,
            p,
            [
                (-0.06, r - 0.02, 0.),
                (-0.05, r + 0.03, 0.),
                (0.05, r + 0.03, 0.),
                (0.06, r - 0.02, 0.),
            ],
            40,
            brass(),
        )?;
        b.rivets(p, r + 0.03, 30, 0.022)?;
    }
    // Lapped plates between the bands, a seam of rivets up each.
    for i in 0..6 {
        let a = TAU * (i as f32 + 0.5) / 6. + 0.2;
        let out = v(a.cos(), 0., a.sin());
        for k in 0..13 {
            let y = 0.38 + k as f32 * 0.082;
            if (y - 0.86).abs() > 0.08 {
                boss(
                    &mut b.alloy,
                    foot + out * 1.02 + Vec3::Y * y,
                    0.017,
                    copper(),
                )?;
            }
        }
    }
    b.gauge(art, at, v(-0.72, 2.02, 0.735), v(-0.7, 0., 0.714), 0.2)?;
    b.gauge(art, at, v(0.72, 2.02, 0.735), v(0.7, 0., 0.714), 0.2)?;
    b.gauge(art, at, v(0., 1.9, -1.04), -Vec3::Z, 0.26)?;
    // Hand wheels on the feed pipes at both sides.
    for side in [-1., 1.] {
        let out = Vec3::X * side;
        let p = v(side * 1.2, 1.62, 0.);
        b.run(
            &[v(side * 0.98, 1.62, 0.), p, v(side * 1.2, 0.93, 0.)],
            0.055,
            copper(),
        )?;
        beam(&mut b.alloy, p, p + out * 0.16, 0.04, iron())?;
        let hub = p + out * 0.17;
        hoop(&mut b.brass, hub, Vec3::Y, Vec3::Z, 0.17, 0.034, brass())?;
        for i in 0..5 {
            let (s, c) = (TAU * i as f32 / 5.).sin_cos();
            beam(&mut b.brass, hub, hub + v(0., c, s) * 0.17, 0.024, brass())?;
        }
        boss(&mut b.brass, hub, 0.04, brass())?;
    }
    // Steam mains from the dome up through the table.
    for (x, z) in [(-0.5, -0.5), (0.5, -0.5)] {
        b.run(
            &[
                v(x * 0.8, 2.7, z * 0.8),
                v(x * 1.7, 2.92, z * 1.7),
                v(x * 1.7, 3.1, z * 1.7),
            ],
            0.07,
            copper(),
        )?;
    }
    art.emitter(
        steam(
            at.to_matrix().transform_point3(v(1.28, 1.0, 0.1)),
            0.24,
            v(0.3, 0.5, 0.1),
        )
        .with_rate(5.),
    );
    Ok(())
}

/// An arched iron door with the fire showing through its bars.
fn fire_door(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    let z = 1.0;
    let mid = v(0., 1.42, z);
    // The frame, then the arch over it.
    for side in [-1., 1.] {
        beam(
            &mut b.alloy,
            v(side * 0.37, 1.06, z + 0.03),
            v(side * 0.37, 1.55, z + 0.03),
            0.12,
            iron(),
        )?;
    }
    beam(
        &mut b.alloy,
        v(-0.43, 1.06, z + 0.035),
        v(0.43, 1.06, z + 0.035),
        0.13,
        iron(),
    )?;
    let arch = |a: f32| v(-a.cos() * 0.37, 1.55 + a.sin() * 0.33, z + 0.03);
    for i in 0..8 {
        beam(
            &mut b.alloy,
            arch(PI * i as f32 / 8.),
            arch(PI * (i + 1) as f32 / 8.),
            0.12,
            iron(),
        )?;
    }
    for i in 0..7 {
        boss(
            &mut b.brass,
            arch(PI * (i as f32 + 0.5) / 7.) + Vec3::Z * 0.06,
            0.02,
            brass(),
        )?;
    }
    // The glow behind, and bars before it.
    let glow = rgb(255, 118, 30);
    b.lit
        .add_box([0., 1.42, z + 0.005], [0.66, 0.66, 0.04], glow)?;
    for i in -3..=3 {
        let x = i as f32 * 0.092;
        let top = 1.55 + (0.33_f32.powi(2) - x * x).max(0.).sqrt() * 0.9;
        beam(
            &mut b.alloy,
            v(x, 1.08, z + 0.055),
            v(x, top, z + 0.055),
            0.034,
            iron(),
        )?;
    }
    for y in [1.26, 1.5] {
        beam(
            &mut b.alloy,
            v(-0.33, y, z + 0.07),
            v(0.33, y, z + 0.07),
            0.05,
            iron(),
        )?;
    }
    beam(
        &mut b.brass,
        v(0.2, 1.5, z + 0.1),
        v(0.2, 1.3, z + 0.13),
        0.035,
        brass(),
    )?;
    // The ash lip.
    b.alloy
        .add_box([0., 0.95, z + 0.13], [0.8, 0.06, 0.34], iron())?;
    let fire = at.to_matrix().transform_point3(mid + Vec3::Z * 0.45);
    art.fixtures
        .push((embers(fire), super::super::Exposure::Sheltered));
    Ok(())
}

/// A square plate with a moulded edge, `half` wide, its top at `top`.
fn plate(m: &mut Mesh, half: f32, top: f32, dye: Color) -> EngineResult<()> {
    for (h, under, thick) in [
        (half, 0., 0.09),
        (half - 0.07, 0.082, 0.08),
        (half - 0.15, 0.154, 0.09),
    ] {
        m.add_box(
            [0., top - under - thick * 0.5, 0.],
            [h * 2., thick, h * 2.],
            dye,
        )?;
    }
    for (i, &(x, z)) in CORNERS.iter().enumerate() {
        let (x1, z1) = CORNERS[(i + 1) % 4];
        let y = top - 0.045;
        beam(
            m,
            v(x * half, y, z * half),
            v(x1 * half, y, z1 * half),
            0.075,
            dye,
        )?;
    }
    Ok(())
}

/// Table, corner posts and glass.
fn case(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    plate(&mut b.brass, 1.32, TABLE, brass())?;
    plate(&mut b.brass, 1.3, CASE + 0.2, brass())?;
    for (x, z) in CORNERS {
        let foot = v(x * POST, PLINTH, z * POST);
        turned(
            &mut b.alloy,
            foot,
            [
                (-0.02, 0.15, 0.),
                (0.12, 0.15, 0.),
                (0.18, 0.09, 0.),
                (2.0, 0.08, 0.),
                (2.06, 0.13, 0.),
                (2.16, 0.13, 0.),
            ],
            14,
            iron(),
        )?;
        turned(
            &mut b.brass,
            v(x * POST, TABLE - 0.01, z * POST),
            [
                (0., 0.15, 0.),
                (0.1, 0.15, 0.),
                (0.14, 0.11, 0.),
                (0.24, 0.085, 0.),
                (0.26, 0.09, 0.016),
                (2.0, 0.08, 0.016),
                (2.02, 0.08, 0.),
                (2.08, 0.12, 0.),
                (2.14, 0.14, 0.),
                (2.2, 0.15, 0.),
            ],
            20,
            brass(),
        )?;
        let hook = v(x * 1.3, TABLE - 0.1, z * 1.3);
        let out = hook + v(x * 0.2, 0.14, z * 0.2);
        beam(&mut b.alloy, hook, out, 0.045, iron())?;
        b.lantern(art, at, out - Vec3::Y * 0.52)?;
    }
    for turn in 0..4 {
        let (s, c) = (turn as f32 * PI * 0.5).sin_cos();
        let to = |x: f32, y: f32| v(x * c + POST * s, y, POST * c - x * s);
        // Glazing bars, and a pane in each light.
        for x in [-0.32, 0.32] {
            beam(
                &mut b.brass,
                to(x, TABLE + 0.02),
                to(x, CASE + 0.02),
                0.036,
                brass(),
            )?;
        }
        for y in [TABLE + 0.1, TABLE + 1.62] {
            beam(&mut b.brass, to(-0.98, y), to(0.98, y), 0.04, brass())?;
        }
        let mut pane = Mesh::new();
        let mut corner = |x: f32, y: f32, u: f32| {
            let id = pane.add_point(to(x, y) - v(s, 0., c) * 0.03)?;
            // The town's glass is clear between its edges where u runs from 2 to 3.
            pane.set_point_uv(id, [u, 0.])?;
            pane.set_point_color(id, rgba(196, 224, 220, 10))?;
            Ok::<_, EngineError>(id)
        };
        let ids = [
            corner(-0.98, TABLE, 2.)?,
            corner(0.98, TABLE, 3.)?,
            corner(0.98, CASE, 3.)?,
            corner(-0.98, CASE, 2.)?,
        ];
        pane.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        art.glass(pane, at);
    }
    // A warm light at the wheels.
    let mid = at.to_matrix().transform_point3(v(0., CASE - 0.35, 0.));
    art.lamps.push(mid);
    art.fixtures.push((
        Lamp::point(mid, rgb(255, 196, 120), 2.2, 4.),
        super::super::Exposure::Sheltered,
    ));
    Ok(())
}

fn works(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    let mut t = Train::new(v(-0.3, 4.52, 0.16), 36, 9.);
    t.drive(0, 20, 18.);
    t.ride(1, 34, -0.16);
    t.drive(2, 18, 232.);
    t.ride(3, 28, -0.16);
    t.drive(4, 16, 150.);
    t.drive(0, 14, 128.);
    t.install(art, at, 0.07)?;
    // Two plates of open brass carry the arbors.
    for z in [-0.3, 0.3] {
        for x in [-0.66, 0.66] {
            beam(&mut b.brass, v(x, TABLE, z), v(x, CASE, z), 0.07, brass())?;
        }
        for y in [3.62, 5.26] {
            beam(&mut b.brass, v(-0.7, y, z), v(0.7, y, z), 0.06, brass())?;
        }
    }
    for &(p, teeth, ..) in &t.wheels {
        beam(
            &mut b.alloy,
            v(p.x, p.y, -0.34),
            v(p.x, p.y, 0.34),
            0.045,
            iron(),
        )?;
        for z in [-0.3, 0.3] {
            // A bearing arm from the nearer upright.
            let x = if p.x < 0. { -0.66 } else { 0.66 };
            beam(&mut b.brass, v(x, p.y, z), v(p.x, p.y, z), 0.05, brass())?;
            boss(
                &mut b.brass,
                v(p.x, p.y, z),
                0.045 + radius(teeth) * 0.02,
                brass(),
            )?;
        }
    }
    // The pendulum hangs before them.
    let mut bob = Mesh::new();
    beam(&mut bob, Vec3::ZERO, -Vec3::Y * 1.32, 0.03, brass())?;
    lathe(
        &mut bob,
        v(0., -1.38, -0.045),
        [Vec3::Z, Vec3::X],
        &[
            (0., 0.02, 0.),
            (0.02, 0.15, 0.),
            (0.05, 0.17, 0.),
            (0.08, 0.15, 0.),
            (0.1, 0.02, 0.),
        ],
        28,
        |_| brass(),
    )?;
    worn_brass(&mut bob)?;
    art.animate(
        bob,
        facing(at, v(0.24, 5.24, 0.52), Vec3::Z),
        Motion::Timed(swinging, 9.),
    );
    beam(
        &mut b.brass,
        v(0.24, 5.26, 0.28),
        v(0.24, 5.26, 0.56),
        0.05,
        brass(),
    )?;
    balls(b, art, at)
}

/// The endless chain of weights in the case's left and right sides.
fn balls(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    for (side, turn) in [(-1., 1.), (1., -1.)] {
        let x = side * 0.84;
        for i in 0..BALLS {
            let mut ball = Mesh::new();
            boss(&mut ball, Vec3::ZERO, 0.075, iron())?;
            hoop(
                &mut ball,
                Vec3::ZERO,
                Vec3::X,
                Vec3::Y,
                0.082,
                0.014,
                copper(),
            )?;
            dyed_metal(&mut ball)?;
            let spot = facing(at, v(x, (TABLE + CASE) * 0.5, 0.), Vec3::X * turn);
            art.animate(ball, spot, Motion::Timed(climbing, i as f32 / BALLS as f32));
        }
        for y in [TABLE + 0.45, CASE - 0.45] {
            let hub = v(x, y, 0.);
            hoop(&mut b.brass, hub, Vec3::Y, Vec3::Z, 0.2, 0.035, brass())?;
            for i in 0..6 {
                let (s, c) = (TAU * i as f32 / 6.).sin_cos();
                beam(&mut b.brass, hub, hub + v(0., c, s) * 0.2, 0.022, brass())?;
            }
            beam(
                &mut b.alloy,
                v(side * 0.64, y, 0.),
                v(side * 0.9, y, 0.),
                0.05,
                iron(),
            )?;
        }
        for z in [-0.215, 0.215] {
            beam(
                &mut b.alloy,
                v(x, TABLE + 0.45, z),
                v(x, CASE - 0.45, z),
                0.016,
                iron(),
            )?;
        }
    }
    Ok(())
}

/// Round an endless belt between two wheels, `k` of the way ahead.
fn climbing(mut at: Place, now: Moment, k: f32) -> Place {
    const R: f32 = 0.215;
    const HALF: f32 = (CASE - TABLE) * 0.5 - 0.45;
    let (straight, bend) = (2. * HALF, PI * R);
    let mut s = (now.cycle(23.) + k).fract() * 2. * (straight + bend);
    let down = s >= straight + bend;
    if down {
        s -= straight + bend;
    }
    let p = if s < straight {
        v(R, s - HALF, 0.)
    } else {
        let a = (s - straight) / R;
        v(a.cos() * R, HALF + a.sin() * R, 0.)
    };
    let p = if down { -p } else { p };
    at.position += at.to_matrix().transform_vector3(p);
    at
}

/// The box behind the faces: panelled brass between corner pilasters.
fn head(b: &mut Bench) -> EngineResult<()> {
    let (foot, top) = (CASE + 0.19, HEAD);
    b.alloy.add_box(
        [0., (foot + top) * 0.5, 0.],
        [2.02, top - foot, 2.02],
        verdigris(),
    )?;
    for (x, z) in CORNERS {
        turned(
            &mut b.brass,
            v(x * 1.02, foot, z * 1.02),
            [
                (0., 0.16, 0.),
                (0.12, 0.16, 0.),
                (0.16, 0.12, 0.),
                (0.2, 0.11, 0.018),
                (1.72, 0.11, 0.018),
                (1.76, 0.12, 0.),
                (1.84, 0.16, 0.),
                (2.1, 0.17, 0.),
            ],
            18,
            brass(),
        )?;
    }
    plate(&mut b.brass, 1.4, HEAD + 0.14, brass())
}

/// One face with its numerals, its hands on the hour.
fn face(b: &mut Bench, art: &mut Art, at: Place, turn: f32) -> EngineResult<()> {
    let q = Quat::from_rotation_y(turn.to_radians());
    let (out, right) = (q * Vec3::Z, q * Vec3::X);
    let mid = Vec3::Y * DIAL_Y + out * DIAL_OUT;
    let to =
        |r: f32, a: f32, lift: f32| mid + (right * a.sin() + Vec3::Y * a.cos()) * r + out * lift;
    // Bezel, rope ring and the enamel. The faces are lit from behind.
    lathe(
        &mut b.brass,
        mid,
        [out, right],
        &[
            (-0.06, DIAL_R + 0.1, 0.),
            (0.05, DIAL_R + 0.1, 0.),
            (0.11, DIAL_R + 0.06, 0.),
            (0.11, DIAL_R + 0.02, 0.),
            (0.03, DIAL_R - 0.02, 0.),
        ],
        56,
        |_| brass(),
    )?;
    let mut enamel = Mesh::new();
    lathe(
        &mut enamel,
        mid,
        [out, right],
        &[(0., DIAL_R, 0.), (0.042, DIAL_R - 0.004, 0.)],
        56,
        |_| rgb(250, 236, 200),
    )?;
    enamel.set_surface_material(SurfaceMaterial {
        roughness: 0.35,
        emission: 0.22,
        ..SurfaceMaterial::DEFAULT
    });
    art.add(enamel, at);
    let ink = rgb(30, 24, 24);
    for i in 0..60 {
        let a = TAU * i as f32 / 60.;
        let (long, wide) = if i % 5 == 0 {
            (0.075, 0.026)
        } else {
            (0.04, 0.012)
        };
        beam(
            &mut b.alloy,
            to(DIAL_R - 0.03, a, 0.046),
            to(DIAL_R - 0.03 - long, a, 0.046),
            wide,
            ink,
        )?;
    }
    hoop(
        &mut b.alloy,
        mid + out * 0.045,
        right,
        Vec3::Y,
        DIAL_R * 0.60,
        0.014,
        ink,
    )?;
    for (i, numeral) in [
        "XII", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI",
    ]
    .iter()
    .enumerate()
    {
        let a = TAU * i as f32 / 12.;
        roman(&mut b.alloy, numeral, |x, y| {
            // Upright on the spoke of its hour.
            to(DIAL_R * 0.75 + y, a, 0.046) + (right * a.cos() - Vec3::Y * a.sin()) * x
        })?;
    }
    // A sunburst of brass in the middle.
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        let r = if i % 2 == 0 { 0.42 } else { 0.3 };
        beam(
            &mut b.brass,
            to(0.08, a, 0.043),
            to(DIAL_R * r, a, 0.043),
            0.016,
            brass(),
        )?;
    }
    for (hours, long, wide, lift) in [(12., 0.5, 0.05, 0.075), (1., 0.74, 0.034, 0.1)] {
        let mut m = Mesh::new();
        let blue = rgb(26, 34, 58);
        beam(
            &mut m,
            -Vec3::Y * 0.17,
            Vec3::Y * (long - 0.12),
            wide * 0.6,
            blue,
        )?;
        beam(
            &mut m,
            Vec3::Y * (long - 0.05),
            Vec3::Y * long,
            wide * 0.45,
            blue,
        )?;
        hoop(
            &mut m,
            Vec3::Y * (long - 0.1),
            Vec3::X,
            Vec3::Y,
            0.05,
            wide * 0.5,
            blue,
        )?;
        beam(&mut m, -Vec3::Y * 0.2, -Vec3::Y * 0.12, wide * 1.5, blue)?;
        boss(&mut m, Vec3::ZERO, 0.045, blue)?;
        dyed_metal(&mut m)?;
        art.animate(
            m,
            facing(at, mid + out * lift, out),
            Motion::Timed(hand, hours),
        );
    }
    Ok(())
}

/// A numeral of raised strokes about the origin, 0.17 m high.
fn roman(m: &mut Mesh, text: &str, to: impl Fn(f32, f32) -> Vec3) -> EngineResult<()> {
    const HIGH: f32 = 0.085;
    let ink = rgb(30, 24, 24);
    let wide = |c: char| if c == 'I' { 0.036 } else { 0.092 };
    let mut x = -text.chars().map(wide).sum::<f32>() * 0.5;
    for c in text.chars() {
        let w = wide(c);
        let mid = x + w * 0.5;
        let arm = w * 0.36;
        match c {
            'I' => beam(m, to(mid, -HIGH), to(mid, HIGH), 0.02, ink)?,
            'V' => {
                beam(m, to(mid - arm, HIGH), to(mid, -HIGH), 0.022, ink)?;
                beam(m, to(mid + arm, HIGH), to(mid, -HIGH), 0.012, ink)?;
            }
            _ => {
                beam(m, to(mid - arm, HIGH), to(mid + arm, -HIGH), 0.022, ink)?;
                beam(m, to(mid + arm, HIGH), to(mid - arm, -HIGH), 0.012, ink)?;
            }
        }
        x += w;
    }
    Ok(())
}

/// A ribbed copper dome gone green, a lantern on it, and the crab that
/// shows the harbour which way the wind blows.
fn dome(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    let foot = Vec3::Y * (HEAD + 0.13);
    let curve = |t: f32| {
        (
            1.05 * (t * PI * 0.5).sin(),
            1.12 * (t * PI * 0.5).cos().powf(0.8) + 0.02,
        )
    };
    let mut profile = vec![(0., 1.22, 0.), (0.09, 1.22, 0.), (0.12, 1.14, 0.)];
    profile.extend((0..=10).map(|i| {
        let (h, r) = curve(i as f32 / 10. * 0.9);
        (h + 0.13, r, 0.)
    }));
    lathe(&mut b.alloy, foot, [Vec3::Y, Vec3::X], &profile, 40, |_| {
        verdigris()
    })?;
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let to = |t: f32| {
            let (h, r) = curve(t);
            foot + v(a.cos() * (r + 0.01), h + 0.13, a.sin() * (r + 0.01))
        };
        for k in 0..6 {
            beam(
                &mut b.alloy,
                to(k as f32 / 6. * 0.9),
                to((k + 1) as f32 / 6. * 0.9),
                0.05,
                copper(),
            )?;
        }
    }
    let crown = foot + Vec3::Y * 1.14;
    turned(
        &mut b.brass,
        crown,
        [(0., 0.24, 0.), (0.06, 0.27, 0.), (0.1, 0.2, 0.)],
        20,
        brass(),
    )?;
    for i in 0..6 {
        let (s, c) = (TAU * i as f32 / 6.).sin_cos();
        let p = crown + v(c, 0., s) * 0.17;
        beam(
            &mut b.brass,
            p + Vec3::Y * 0.08,
            p + Vec3::Y * 0.46,
            0.035,
            brass(),
        )?;
    }
    turned(
        &mut b.alloy,
        crown + Vec3::Y * 0.44,
        [
            (0., 0.24, 0.),
            (0.04, 0.25, 0.),
            (0.14, 0.15, 0.),
            (0.26, 0.05, 0.),
            (0.3, 0.03, 0.),
        ],
        20,
        verdigris(),
    )?;
    turned(
        &mut b.lit,
        crown + Vec3::Y * 0.12,
        [(0., 0.06, 0.), (0.1, 0.1, 0.), (0.24, 0.04, 0.)],
        12,
        rgb(255, 190, 96),
    )?;
    let rod = crown + Vec3::Y * 0.7;
    beam(&mut b.alloy, rod, rod + Vec3::Y * 0.62, 0.035, iron())?;
    boss(&mut b.brass, rod + Vec3::Y * 0.12, 0.075, brass())?;
    for (d, long) in [(Vec3::X, 0.3), (Vec3::Z, 0.3)] {
        beam(
            &mut b.alloy,
            rod + Vec3::Y * 0.26 - d * long,
            rod + Vec3::Y * 0.26 + d * long,
            0.022,
            iron(),
        )?;
        for side in [-1., 1.] {
            boss(
                &mut b.brass,
                rod + Vec3::Y * 0.26 + d * long * side,
                0.032,
                brass(),
            )?;
        }
    }
    let mut crab = crab()?;
    worn_brass(&mut crab)?;
    art.animate(
        crab,
        facing(at, rod + Vec3::Y * 0.62, Vec3::Z),
        Motion::Timed(veering, 0.),
    );
    Ok(())
}

/// A crab of beaten brass that rides sideways to the wind, its claws first.
fn crab() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let dye = brass();
    let shell = v(0., 0.2, 0.);
    lathe(
        &mut m,
        shell - Vec3::Z * 0.05,
        [Vec3::Z, Vec3::X],
        &[
            (0., 0.12, 0.),
            (0.03, 0.2, 0.),
            (0.07, 0.2, 0.),
            (0.1, 0.12, 0.),
        ],
        18,
        |_| dye,
    )?;
    beam(&mut m, Vec3::ZERO, v(0., 0.1, 0.), 0.04, dye)?;
    for side in [-1., 1.] {
        for k in 0..4 {
            let a = 0.35 - k as f32 * 0.42;
            let knee = shell + v(side * (0.3 + 0.02 * k as f32), 0.09 + a * 0.13, 0.);
            beam(
                &mut m,
                shell + v(side * 0.15, a * 0.15, 0.),
                knee,
                0.03,
                dye,
            )?;
            beam(&mut m, knee, knee + v(side * 0.09, -0.13, 0.), 0.024, dye)?;
        }
        let wrist = shell + v(side * 0.3, 0.27, 0.);
        beam(&mut m, shell + v(side * 0.12, 0.13, 0.), wrist, 0.042, dye)?;
        beam(&mut m, wrist, wrist + v(side * 0.1, 0.14, 0.), 0.07, dye)?;
        beam(&mut m, wrist, wrist + v(-side * 0.05, 0.15, 0.), 0.045, dye)?;
        beam(
            &mut m,
            shell + v(side * 0.05, 0.17, 0.),
            shell + v(side * 0.06, 0.27, 0.),
            0.022,
            dye,
        )?;
        boss(&mut m, shell + v(side * 0.06, 0.28, 0.), 0.024, dye)?;
    }
    Ok(m)
}

/// Five whistles on the cornice: a great one before and one at each corner.
fn whistles(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    let y = HEAD + 0.13;
    let mut mouths = vec![];
    for (i, (x, z)) in CORNERS.into_iter().enumerate() {
        let tall = [0.62, 0.74, 0.9, 0.54][i];
        mouths.push((b.whistle(v(x * 1.2, y, z * 1.2), tall)?, v(x, 0., z) * 0.4));
    }
    // The pipes that feed them climb the head's back corners.
    for x in [-1., 1.] {
        let line = [
            v(x * 0.85, 3.1, -0.86),
            v(x * 1.26, 3.32, -1.26),
            v(x * 1.26, HEAD + 0.02, -1.26),
        ];
        b.run(&line, 0.055, copper())?;
    }
    let world = at.to_matrix();
    for (p, out) in mouths {
        let up = world.transform_vector3(out + Vec3::Y * 4.4);
        let jet = steam(world.transform_point3(p), 0.85, up)
            .with_rate(34.)
            .with_lifetime(3.2);
        art.emitter_when(jet, Moment::striking);
    }
    let heard = |y: f32| world.transform_point3(v(0., y, 0.));
    art.strike("steam_whistle", heard(HEAD), Moment::striking);
    art.voice("steam_clock", heard(4.2));
    // What it leaks the rest of the time.
    let valve = world.transform_point3(v(-1.2, y + 0.28, -1.2));
    art.emitter(steam(valve, 0.3, world.transform_vector3(v(-0.2, 1.3, -0.1))).with_rate(7.));
    Ok(())
}

/// Coal in its bunker, a shovel, and the water butt.
fn stoker(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    let bunker = v(-2.62, 0., -1.35);
    let oak = rgb(205, 170, 132);
    let (hx, hz) = (0.62, 0.8);
    for side in [-1., 1.] {
        for k in 0..3 {
            let y = 0.13 + k as f32 * 0.235;
            let lean = b.rng.range([-0.012, 0.012]);
            b.oak.add_box(
                [bunker.x + side * hx + lean, y, bunker.z],
                [0.06, 0.225, hz * 2.],
                oak,
            )?;
            if side < 0. || k < 2 {
                b.oak.add_box(
                    [bunker.x + lean, y, bunker.z + side * -hz],
                    [hx * 2. - 0.07, 0.222, 0.06],
                    oak,
                )?;
            }
        }
        for z in [-1., 1.] {
            b.timber(
                bunker + v(side * (hx - 0.08), 0., z * (hz - 0.08)),
                bunker + v(side * (hx - 0.08), 0.82, z * (hz - 0.08)),
                0.09,
                oak,
            )?;
        }
    }
    let coal = [rgb(34, 33, 37), rgb(44, 42, 46), rgb(26, 25, 29)];
    b.heap(bunker, 0.58, 0.72, 0.15, &coal)?;
    b.heap(bunker + v(0.35, -0.03, 1.25), 0.34, 0.12, 0.1, &coal)?;
    // The shovel leans on the bunker.
    let (grip, blade) = (bunker + v(0.86, 1.12, 0.3), bunker + v(1.12, 0.16, 0.42));
    b.timber(grip, blade, 0.04, oak)?;
    b.timber(grip - Vec3::Z * 0.09, grip + Vec3::Z * 0.09, 0.035, oak)?;
    let down = (blade - grip).normalize();
    beam(
        &mut b.alloy,
        blade - down * 0.06,
        blade + down * 0.14,
        0.17,
        iron(),
    )?;
    let butt = v(2.6, 0., -1.3);
    turned(
        &mut b.oak,
        butt,
        [
            (0., 0.36, 0.012),
            (0.3, 0.43, 0.012),
            (0.55, 0.45, 0.012),
            (0.8, 0.43, 0.012),
            (1.08, 0.37, 0.012),
        ],
        28,
        oak,
    )?;
    for (y, r) in [(0.12, 0.395), (0.36, 0.445), (0.76, 0.445), (0.98, 0.4)] {
        turned(
            &mut b.alloy,
            butt + Vec3::Y * y,
            [(-0.03, r, 0.), (0.03, r, 0.)],
            28,
            iron(),
        )?;
    }
    b.run(
        &[
            butt + v(-0.3, 0.2, 0.),
            v(1.9, 0.2, -1.3),
            v(1.9, 0.62, -1.05),
            v(1.2, 0.93, -0.4),
        ],
        0.04,
        copper(),
    )?;
    let world = |p: Vec3| Place {
        position: at.to_matrix().transform_point3(p),
        ..at
    };
    art.solid(world(bunker + Vec3::Y * 0.4), v(hx + 0.05, 0.42, hz + 0.05));
    art.solid(world(butt + Vec3::Y * 0.55), v(0.42, 0.55, 0.42));
    Ok(())
}
