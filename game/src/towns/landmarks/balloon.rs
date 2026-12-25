//! The goblin balloon moored outside Wayfarer's Rest: a patched envelope, a
//! wicker basket with a coal burner, and a steam winch that pays out the
//! rope. It goes up and comes down by the world's clock, and whoever stands
//! in the basket goes along. References: `calibration/sights`.
use super::machines::{brass, copper, iron, verdigris, Bench};
use super::{Art, Moment, Motion};
use crate::dungeon::landmarks::forms::{beam, boss, dimmed, hoop, lathe, turned};
use crate::dungeon::landmarks::pale_cloth;
use crate::land::quad;
use engine::ease::s_curve;
use engine::prelude::*;
use engine::texgen::{layer, MedievalLayer};
use solvane_areas::continent::Continent;
use solvane_areas::noise::hash3;
use std::f32::consts::{PI, TAU};

/// Where the rope is made fast, on the map of Veridia.
const SPOT: Vec2 = Vec2::new(1832., -749.);
/// Which way the steps of its stage lie.
const FRONT_YAW: f32 = 222.;
/// One flight, in seconds: waiting at the stage, up, a look round, down.
const FLIGHT_S: f64 = 150.;
const WAIT_S: f32 = 38.;
const CLIMB_S: f32 = 36.;
const LOOK_S: f32 = 40.;
/// How high the basket goes over its stage.
const HIGH: f32 = 26.;

/// The stage the basket lands on.
const STAGE: f32 = 0.56;
const STAGE_HALF: f32 = 3.1;
/// The basket: its floor over the stage, its radius and the height of its rim.
const FLOOR: f32 = 0.12;
const WIDE: f32 = 1.75;
const RIM: f32 = 1.08;
/// The way in: half of its angle, round the front (+Z).
const GAP: f32 = 0.36;
/// The envelope over the basket's floor: its mouth, its middle, its radius.
const MOUTH: f32 = 4.7;
const MOUTH_R: f32 = 1.35;
const HEART: f32 = 12.0;
const ROUND: f32 = 5.9;
const GORES: usize = 16;

fn orange() -> Color {
    rgb(206, 104, 42)
}
fn cream() -> Color {
    rgb(226, 208, 170)
}
fn green() -> Color {
    rgb(74, 116, 96)
}
fn rust() -> Color {
    rgb(150, 62, 38)
}
fn hemp() -> Color {
    rgb(150, 126, 90)
}

/// How high the basket hangs over its stage.
fn height(now: Moment) -> f32 {
    let t = now.cycle(FLIGHT_S) * FLIGHT_S as f32;
    let up = s_curve(((t - WAIT_S) / CLIMB_S).clamp(0., 1.));
    let down = s_curve(((t - WAIT_S - CLIMB_S - LOOK_S) / CLIMB_S).clamp(0., 1.));
    HIGH * (up - down)
}

/// How hard the burner burns: full on the way up, a breath now and then.
fn burning(now: Moment) -> f32 {
    let t = now.cycle(FLIGHT_S) * FLIGHT_S as f32;
    let climb =
        ((t - WAIT_S + 5.) / 2.).clamp(0., 1.) * ((WAIT_S + CLIMB_S - 3. - t) / 3.).clamp(0., 1.);
    let breath = f32::from(now.cycle(11.) < 0.2);
    let lick = 0.86 + 0.14 * (now.cycle(0.37) * TAU).sin() * (now.cycle(0.91) * TAU).sin();
    (0.3 + 0.7 * climb.max(0.7 * breath)) * lick
}

fn aloft(mut at: Place, now: Moment, _: f32) -> Place {
    at.position.y += height(now);
    at
}

/// The rope: a metre of it, drawn out to the basket.
fn paid_out(mut at: Place, now: Moment, _: f32) -> Place {
    at.stretch.y = height(now).max(0.02);
    at
}

/// The drum turns as much as it pays out.
fn winding(mut at: Place, now: Moment, r: f32) -> Place {
    at.pitch_degrees += (height(now) / r).to_degrees() % 360.;
    at
}

fn flame(mut at: Place, now: Moment, _: f32) -> Place {
    at.position.y += height(now);
    let b = burning(now);
    at.stretch = Vec3::new(0.55 + 0.45 * b, b, 0.55 + 0.45 * b);
    at
}

/// The place of a thing that stands at `p` of a machine at `at`.
fn on(at: Place, p: Vec3) -> Place {
    Place {
        position: at.to_matrix().transform_point3(p),
        ..at
    }
}

/// No tree, hedge or tall grass here.
pub(super) fn clears(p: Vec2) -> bool {
    p.distance_squared(SPOT) < 9. * 9.
}

pub(super) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    let half = STAGE_HALF + 1.4;
    let ground = |x: f32, z: f32| land.drawn_height(SPOT.x + x, SPOT.y + z);
    let all = || {
        (0..25).map(|k| {
            ground(
                (k % 5 - 2) as f32 * half * 0.5,
                (k / 5 - 2) as f32 * half * 0.5,
            )
        })
    };
    let (top, low) = (
        all().fold(f32::MIN, f32::max),
        all().fold(f32::MAX, f32::min),
    );
    raise(
        art,
        Place::new(SPOT.x, top, SPOT.y).with_yaw_deg(FRONT_YAW),
        top - low,
    )
}

pub(in crate::towns::landmarks) fn raise(art: &mut Art, at: Place, drop: f32) -> EngineResult<()> {
    stage(art, at, drop)?;
    winch(art, at, drop)?;
    let deck = Place {
        position: at.position + Vec3::Y * STAGE,
        ..at
    };
    basket(art, deck)?;
    envelope(art, deck)?;
    let mut rope = Mesh::new();
    turned(
        &mut rope,
        Vec3::ZERO,
        [(0., 0.032, 0.), (1., 0.032, 0.)],
        8,
        hemp(),
    )?;
    pale_cloth()?.apply_triplanar(&mut rope)?;
    art.animate(rope, deck, Motion::Timed(paid_out, 0.));
    let mut fire = Mesh::new();
    turned(
        &mut fire,
        Vec3::ZERO,
        [
            (0., 0.1, 0.),
            (0.25, 0.2, 0.),
            (0.7, 0.13, 0.),
            (1.5, 0.012, 0.),
        ],
        12,
        rgb(255, 150, 48),
    )?;
    turned(
        &mut fire,
        Vec3::ZERO,
        [(0., 0.05, 0.3), (0.2, 0.1, 0.3), (0.8, 0.012, 0.3)],
        10,
        rgb(130, 170, 255),
    )?;
    fire.set_surface_material(SurfaceMaterial {
        emission: 5.,
        ..SurfaceMaterial::DEFAULT
    });
    art.animate(
        fire,
        Place {
            position: deck.position + Vec3::Y * 3.02,
            ..deck
        },
        Motion::Timed(flame, 0.),
    );
    Ok(())
}

/// A stage of planks on stout legs, with a stair of three steps.
fn stage(art: &mut Art, at: Place, drop: f32) -> EngineResult<()> {
    let mut b = Bench::new(0xBA_1100);
    let h = STAGE_HALF;
    let boards = 22;
    for i in 0..boards {
        let z = -h + 2. * h * (i as f32 + 0.5) / boards as f32;
        let (x0, x1) = (-h - b.rng.range([0., 0.12]), h + b.rng.range([0., 0.12]));
        let dye = dimmed(rgb(236, 220, 192), b.rng.range([0.7, 1.]));
        let half = Vec3::new((x1 - x0) * 0.5, 0.035, h / boards as f32 - 0.008);
        let y = STAGE - 0.035 - b.rng.range([0., 0.008]);
        plank(&mut b.oak, Vec3::new((x0 + x1) * 0.5, y, z), half, dye)?;
    }
    let grey = rgb(176, 156, 128);
    for x in [-h + 0.25, -h * 0.34, h * 0.34, h - 0.25] {
        b.timber(
            Vec3::new(x, STAGE - 0.17, -h - 0.1),
            Vec3::new(x, STAGE - 0.17, h + 0.1),
            0.2,
            grey,
        )?;
        for z in [-h + 0.2, 0., h - 0.2] {
            b.timber(
                Vec3::new(x, -drop - 0.5, z),
                Vec3::new(x, STAGE - 0.26, z),
                0.22,
                dimmed(grey, 0.85),
            )?;
        }
    }
    for (k, z) in [(0, h + 0.36), (1, h + 0.72)] {
        let y = STAGE - 0.185 * (k + 1) as f32;
        plank(
            &mut b.oak,
            Vec3::new(0., y - 0.04, z),
            Vec3::new(1.1, 0.04, 0.17),
            dimmed(grey, 0.95),
        )?;
        for x in [-0.9, 0.9] {
            b.timber(
                Vec3::new(x, -drop - 0.4, z),
                Vec3::new(x, y - 0.075, z),
                0.12,
                dimmed(grey, 0.8),
            )?;
        }
        let deep = (y + drop + 0.4) * 0.5;
        art.solid(
            on(at, Vec3::new(0., y - deep, z)),
            Vec3::new(1.1, deep, 0.18),
        );
    }
    let deep = (STAGE + drop + 0.5) * 0.5;
    art.solid(on(at, Vec3::Y * (STAGE - deep)), Vec3::new(h, deep, h));
    // Four bollards with a turn of rope, for the days the wind blows.
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = Vec3::new(x * (h - 0.3), STAGE - 0.05, z * (h - 0.3));
        turned(
            &mut b.posts,
            p,
            [
                (0., 0.13, 0.),
                (0.62, 0.12, 0.),
                (0.66, 0.17, 0.),
                (0.76, 0.16, 0.),
                (0.8, 0.05, 0.),
            ],
            12,
            grey,
        )?;
        for k in 0..3 {
            hoop(
                &mut b.rope,
                p + Vec3::Y * (0.22 + 0.065 * k as f32),
                Vec3::X,
                Vec3::Z,
                0.16,
                0.033,
                hemp(),
            )?;
        }
        let foot = on(at, p + Vec3::Y * 0.4);
        art.solid(foot, Vec3::new(0.14, 0.4, 0.14));
    }
    for (x, z) in [(-1., 1.), (1., 1.)] {
        let foot = Vec3::new(x * (h + 0.05), -drop - 0.4, z * (h + 0.35));
        let head = foot.with_y(2.7);
        b.timber(foot, head, 0.13, grey)?;
        b.timber(
            head - Vec3::Y * 0.1,
            head + Vec3::new(-x * 0.55, -0.1, 0.),
            0.07,
            grey,
        )?;
        b.lantern(art, at, head + Vec3::new(-x * 0.45, -0.66, 0.))?;
        beam(
            &mut b.alloy,
            head + Vec3::new(-x * 0.45, -0.24, 0.),
            head + Vec3::new(-x * 0.45, -0.12, 0.),
            0.02,
            iron(),
        )?;
    }
    sacks(&mut b, Vec3::new(h - 0.8, STAGE, -h + 1.1))?;
    b.publish(art, at, "fieldstone_face", 1.2)?;
    board(art, at)
}

fn plank(m: &mut Mesh, c: Vec3, half: Vec3, dye: Color) -> EngineResult<()> {
    let p = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z) * half;
    for (ring, out) in [
        (
            [
                p(-1., 1., -1.),
                p(1., 1., -1.),
                p(1., 1., 1.),
                p(-1., 1., 1.),
            ],
            Vec3::Y,
        ),
        (
            [
                p(-1., -1., -1.),
                p(1., -1., -1.),
                p(1., -1., 1.),
                p(-1., -1., 1.),
            ],
            -Vec3::Y,
        ),
        (
            [
                p(-1., -1., 1.),
                p(1., -1., 1.),
                p(1., 1., 1.),
                p(-1., 1., 1.),
            ],
            Vec3::Z,
        ),
        (
            [
                p(-1., -1., -1.),
                p(1., -1., -1.),
                p(1., 1., -1.),
                p(-1., 1., -1.),
            ],
            -Vec3::Z,
        ),
        (
            [
                p(1., -1., -1.),
                p(1., 1., -1.),
                p(1., 1., 1.),
                p(1., -1., 1.),
            ],
            Vec3::X,
        ),
        (
            [
                p(-1., -1., -1.),
                p(-1., 1., -1.),
                p(-1., 1., 1.),
                p(-1., -1., 1.),
            ],
            -Vec3::X,
        ),
    ] {
        quad(m, &Mat4::IDENTITY, ring, out, dye)?;
    }
    Ok(())
}

/// Sandbags in a heap that nobody ever straightened.
fn sacks(b: &mut Bench, p: Vec3) -> EngineResult<()> {
    for (k, q) in [(0., 0.), (0.52, 0.1), (0.2, 0.5), (0.3, 0.2)]
        .into_iter()
        .enumerate()
    {
        let c = p + Vec3::new(q.0, if k == 3 { 0.3 } else { 0. }, q.1);
        let dye = dimmed(rgb(178, 156, 116), b.rng.range([0.8, 1.]));
        turned(
            &mut b.rope,
            c,
            [
                (0., 0.2, 0.),
                (0.05, 0.27, 0.),
                (0.2, 0.26, 0.),
                (0.28, 0.12, 0.),
                (0.31, 0.05, 0.),
                (0.39, 0.09, 0.),
            ],
            11,
            dye,
        )?;
        hoop(
            &mut b.rope,
            c + Vec3::Y * 0.31,
            Vec3::X,
            Vec3::Z,
            0.055,
            0.014,
            hemp(),
        )?;
    }
    Ok(())
}

/// What the goblins charge.
fn board(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut b = Bench::new(0xB0A2D);
    let c = Vec3::new(STAGE_HALF + 1.35, 1.75, STAGE_HALF + 0.35);
    for x in [-0.95, 0.95] {
        b.timber(
            c + Vec3::new(x, -2.6, -0.09),
            c + Vec3::new(x, 0.75, -0.09),
            0.11,
            rgb(168, 146, 116),
        )?;
    }
    for k in 0..4 {
        let y = 0.42 - 0.29 * k as f32;
        let off = [0.02, -0.03, 0.04, -0.01][k];
        plank(
            &mut b.oak,
            c + Vec3::new(off, y, 0.),
            Vec3::new(1.12, 0.137, 0.03),
            dimmed(rgb(196, 172, 134), 0.8 + 0.05 * k as f32),
        )?;
    }
    b.publish(art, at, "fieldstone_face", 1.2)?;
    let turn = on(at, c + Vec3::Z * 0.034);
    let name = Inscription::new(SignFont::Noble, 1.95, 0.3).raised(
        "SEE THE WORLD",
        0.012,
        rgb(240, 150, 60),
    )?;
    art.add(name, on(turn, Vec3::Y * 0.42));
    let terms = Inscription::new(SignFont::Noble, 1.7, 0.2).raised(
        "UP: FREE. DOWN: ALSO FREE.",
        0.012,
        rgb(238, 224, 190),
    )?;
    art.add(terms, on(turn, Vec3::Y * 0.13));
    let small = Inscription::new(SignFont::Noble, 1.5, 0.16).raised(
        "No leaning. No sneezing.",
        0.01,
        rgb(214, 200, 168),
    )?;
    art.add(small, on(turn, Vec3::Y * -0.16));
    Ok(())
}

/// The steam winch beside the stage, its rope led under the planks.
fn winch(art: &mut Art, at: Place, drop: f32) -> EngineResult<()> {
    let mut b = Bench::new(0x2718);
    let c = Vec3::new(-STAGE_HALF - 2., 0., -0.4);
    let grey = rgb(170, 150, 122);
    for z in [-0.95, 0.95] {
        b.timber(
            c + Vec3::new(-1.7, 0.1, z),
            c + Vec3::new(1.5, 0.1, z),
            0.24,
            grey,
        )?;
        for x in [-1.5, 1.3] {
            b.timber(
                c + Vec3::new(x, -drop - 0.5, z),
                c + Vec3::new(x, 0., z),
                0.26,
                dimmed(grey, 0.8),
            )?;
        }
        b.timber(
            c + Vec3::new(0.35, 0.2, z),
            c + Vec3::new(0.75, 1.02, z),
            0.15,
            grey,
        )?;
        b.timber(
            c + Vec3::new(1.15, 0.2, z),
            c + Vec3::new(0.75, 1.02, z),
            0.15,
            grey,
        )?;
        boss(
            &mut b.brass,
            c + Vec3::new(0.75, 0.95, z * 1.1),
            0.1,
            brass(),
        )?;
    }
    // The kettle that drives it, on two sleepers.
    for x in [-1.28, -0.72] {
        b.timber(
            c + Vec3::new(x, 0.13, -0.9),
            c + Vec3::new(x, 0.13, 0.9),
            0.17,
            dimmed(grey, 0.9),
        )?;
    }
    let k = c + Vec3::new(-1., 0.2, 0.);
    turned(
        &mut b.alloy,
        k,
        [
            (0., 0.5, 0.),
            (0.08, 0.56, 0.),
            (0.95, 0.56, 0.),
            (1.2, 0.42, 0.),
            (1.34, 0.2, 0.),
        ],
        20,
        copper(),
    )?;
    for y in [0.12, 0.5, 0.88] {
        hoop(
            &mut b.brass,
            k + Vec3::Y * y,
            Vec3::X,
            Vec3::Z,
            0.57,
            0.03,
            brass(),
        )?;
        b.rivets(k + Vec3::Y * (y + 0.09), 0.565, 18, 0.016)?;
    }
    turned(
        &mut b.alloy,
        k + Vec3::Y * 1.3,
        [
            (0., 0.16, 0.),
            (1.05, 0.13, 0.),
            (1.1, 0.2, 0.),
            (1.2, 0.2, 0.),
        ],
        14,
        verdigris(),
    )?;
    b.run(
        &[
            k + Vec3::new(0.3, 1.1, 0.3),
            k + Vec3::new(0.8, 1.1, 0.5),
            k + Vec3::new(1.2, 0.8, 0.6),
        ],
        0.045,
        copper(),
    )?;
    b.gauge(art, at, k + Vec3::new(0., 0.72, 0.6), Vec3::Z, 0.14)?;
    b.heap(
        c + Vec3::new(-2.4, -drop * 0.5 - 0.08, 0.5),
        0.75,
        0.42,
        0.17,
        &[rgb(44, 42, 42), rgb(58, 55, 54), rgb(34, 33, 34)],
    )?;
    // The rope over the edge of the stage, to the block under its middle.
    b.run(
        &[
            c + Vec3::new(0.75, 0.55, 0.),
            Vec3::new(-STAGE_HALF + 0.2, 0.2, 0.),
        ],
        0.032,
        hemp(),
    )?;
    b.publish(art, at, "fieldstone_face", 1.2)?;
    let chimney = at.to_matrix().transform_point3(k + Vec3::Y * 2.6);
    art.emitter(super::machines::steam(
        chimney,
        0.3,
        Vec3::new(0.25, 0.8, 0.1),
    ));
    let r = 0.42;
    let mut d = Bench::new(0xD20);
    let axle = |x: f32| Vec3::X * x;
    for x in [-0.72, 0.72] {
        lathe(
            &mut d.alloy,
            axle(x - 0.03),
            [Vec3::X, Vec3::Y],
            &[
                (0., 0.6, 0.),
                (0.01, 0.62, 0.),
                (0.05, 0.62, 0.),
                (0.06, 0.6, 0.),
            ],
            28,
            |_| iron(),
        )?;
    }
    for i in 0..13 {
        hoop(
            &mut d.rope,
            axle(-0.6 + 0.1 * i as f32),
            Vec3::Y,
            Vec3::Z,
            r,
            0.052,
            dimmed(hemp(), 0.8 + 0.2 * (i % 2) as f32),
        )?;
    }
    beam(&mut d.alloy, axle(-1.1), axle(1.24), 0.09, iron())?;
    for i in 0..4 {
        let (s, co) = (TAU * i as f32 / 4.).sin_cos();
        beam(
            &mut d.alloy,
            axle(1.2),
            axle(1.2) + Vec3::new(0., s, co) * 0.55,
            0.05,
            brass(),
        )?;
        boss(
            &mut d.brass,
            axle(1.2) + Vec3::new(0., s, co) * 0.55,
            0.06,
            brass(),
        )?;
    }
    // Its axle lies along the stage: a quarter turn to the machine's frame.
    let spot = Place {
        position: at
            .to_matrix()
            .transform_point3(c + Vec3::new(0.75, 0.95, 0.)),
        yaw_degrees: at.yaw_degrees + 90.,
        ..at
    };
    d.publish_moving(art, spot, Motion::Timed(winding, r))?;
    art.solid(
        on(at, c + Vec3::new(-0.1, 0.7, 0.)),
        Vec3::new(1.7, 0.75, 1.1),
    );
    Ok(())
}

/// A point of the basket's wall: the angle runs from the way in.
fn wall(a: f32, y: f32, out: f32) -> Vec3 {
    // Bellied a little, as wicker is.
    let r = WIDE + out + 0.1 * (PI * (y / RIM).clamp(0., 1.)).sin() - 0.06;
    Vec3::new(a.sin() * r, FLOOR + y, a.cos() * r)
}

/// The basket is drawn, and stood in: its floor and wall carry who is in it.
fn basket(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut wicker = Mesh::new();
    let mut solid = Mesh::new();
    let n = 40;
    let turn = |i: usize| GAP + (TAU - 2. * GAP) * i as f32 / n as f32;
    let straw = rgb(214, 180, 128);
    for i in 0..n {
        let (a, z) = (turn(i), turn(i + 1));
        for k in 0..4 {
            let (y0, y1) = (RIM * k as f32 / 4., RIM * (k + 1) as f32 / 4.);
            let dye = dimmed(straw, 0.78 + 0.07 * ((i * 5 + k * 3) % 4) as f32);
            let outer = [
                wall(a, y0, 0.),
                wall(z, y0, 0.),
                wall(z, y1, 0.),
                wall(a, y1, 0.),
            ];
            let inner = [
                wall(a, y0, -0.08),
                wall(z, y0, -0.08),
                wall(z, y1, -0.08),
                wall(a, y1, -0.08),
            ];
            let out = wall((a + z) * 0.5, 0., 0.).with_y(0.);
            quad(&mut wicker, &Mat4::IDENTITY, outer, out, dye)?;
            quad(&mut wicker, &Mat4::IDENTITY, inner, -out, dimmed(dye, 0.8))?;
            if k == 0 {
                let tall = [
                    wall(a, 0., 0.),
                    wall(z, 0., 0.),
                    wall(z, RIM, 0.),
                    wall(a, RIM, 0.),
                ];
                let back = [
                    wall(a, 0., -0.1),
                    wall(z, 0., -0.1),
                    wall(z, RIM, -0.1),
                    wall(a, RIM, -0.1),
                ];
                quad(&mut solid, &Mat4::IDENTITY, tall, out, dye)?;
                quad(&mut solid, &Mat4::IDENTITY, back, -out, dye)?;
            }
        }
    }
    for a in [turn(0), turn(n)] {
        let side = [
            wall(a, 0., 0.),
            wall(a, RIM, 0.),
            wall(a, RIM, -0.08),
            wall(a, 0., -0.08),
        ];
        let away = Vec3::new(a.cos(), 0., -a.sin()) * if a < PI { -1. } else { 1. };
        quad(&mut wicker, &Mat4::IDENTITY, side, away, straw)?;
    }
    layer(MedievalLayer::Wicker).apply_triplanar(&mut wicker)?;
    turned(
        &mut solid,
        Vec3::ZERO,
        [(0.01, WIDE, 0.), (FLOOR, WIDE, 0.)],
        24,
        straw,
    )?;
    let ride = Motion::Timed(aloft, 0.);
    art.ride(wicker, solid, at, ride)?;

    let mut b = Bench::new(0x6A5);
    turned(
        &mut b.oak,
        Vec3::ZERO,
        [(0.012, WIDE - 0.07, 0.), (FLOOR, WIDE - 0.07, 0.)],
        24,
        rgb(190, 166, 130),
    )?;
    // Leather round the rim and up the way in, and the ropes it hangs by.
    let hide = rgb(112, 74, 46);
    for i in 0..n {
        beam(
            &mut b.rope,
            wall(turn(i), RIM + 0.02, -0.04),
            wall(turn(i + 1), RIM + 0.02, -0.04),
            0.13,
            dimmed(hide, 0.85 + 0.05 * (i % 4) as f32),
        )?;
        beam(
            &mut b.rope,
            wall(turn(i), 0.03, 0.02),
            wall(turn(i + 1), 0.03, 0.02),
            0.1,
            dimmed(hide, 0.8),
        )?;
    }
    for a in [turn(0), turn(n)] {
        beam(
            &mut b.rope,
            wall(a, 0., -0.04),
            wall(a, RIM + 0.06, -0.04),
            0.12,
            hide,
        )?;
    }
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let foot = wall(a, RIM, -0.04);
        let head = Vec3::new(a.sin() * MOUTH_R, MOUTH, a.cos() * MOUTH_R);
        beam(&mut b.rope, foot, head, 0.035, hemp())?;
        boss(&mut b.brass, foot + Vec3::Y * 0.1, 0.055, brass())?;
    }
    burner(&mut b)?;
    hangings(&mut b)?;
    b.publish_moving(art, at, ride)?;
    Ok(())
}

/// The burner on its four legs, over everybody's heads.
fn burner(b: &mut Bench) -> EngineResult<()> {
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.;
        let foot = wall(a, RIM, -0.05);
        b.run(
            &[
                foot,
                Vec3::new(a.sin() * 0.5, 2.5, a.cos() * 0.5),
                Vec3::new(a.sin() * 0.24, 2.62, a.cos() * 0.24),
            ],
            0.035,
            iron(),
        )?;
    }
    turned(
        &mut b.alloy,
        Vec3::Y * 2.42,
        [
            (0., 0.12, 0.),
            (0.06, 0.32, 0.),
            (0.3, 0.34, 0.),
            (0.38, 0.22, 0.),
            (0.6, 0.2, 0.),
            (0.66, 0.27, 0.),
            (0.7, 0.18, 0.),
        ],
        18,
        copper(),
    )?;
    hoop(
        &mut b.brass,
        Vec3::Y * 2.6,
        Vec3::X,
        Vec3::Z,
        0.35,
        0.03,
        brass(),
    )?;
    b.rivets(Vec3::Y * 2.69, 0.345, 14, 0.018)?;
    // The chain one pulls for more fire.
    for k in 0..13 {
        let p = Vec3::new(0.3, 2.4 - 0.044 * k as f32, 0.);
        let (u, v) = if k % 2 == 0 {
            (Vec3::X, Vec3::Y)
        } else {
            (Vec3::Z, Vec3::Y)
        };
        hoop(&mut b.alloy, p, u, v, 0.03, 0.009, iron())?;
    }
    boss(&mut b.brass, Vec3::new(0.3, 1.8, 0.), 0.05, brass())
}

/// What hangs outside: ballast, a kettle, an anchor, and a screw that has
/// never once moved the thing.
fn hangings(b: &mut Bench) -> EngineResult<()> {
    for (i, a) in [0.75f32, 1.25, 1.75, 4.4, 4.9, 5.4].into_iter().enumerate() {
        let p = wall(a, 0.32 - 0.05 * (i % 3) as f32, 0.17);
        beam(
            &mut b.rope,
            wall(a, RIM, 0.03),
            p + Vec3::Y * 0.3,
            0.022,
            hemp(),
        )?;
        let dye = dimmed(rgb(170, 146, 106), 0.8 + 0.06 * (i % 4) as f32);
        turned(
            &mut b.rope,
            p,
            [
                (0., 0.07, 0.),
                (0.04, 0.13, 0.),
                (0.2, 0.125, 0.),
                (0.28, 0.05, 0.),
                (0.33, 0.07, 0.),
            ],
            10,
            dye,
        )?;
    }
    let hub = wall(PI, 0.62, 0.5);
    beam(&mut b.alloy, wall(PI, 0.62, -0.02), hub, 0.07, iron())?;
    boss(&mut b.brass, hub, 0.13, brass())?;
    for i in 0..3 {
        let (s, c) = (TAU * i as f32 / 3. + 0.4).sin_cos();
        let d = Vec3::new(c, s, 0.);
        let side = Vec3::new(-s, c, 0.) * 0.13 + Vec3::Z * 0.06;
        for (q, out) in [(0., -Vec3::Z), (0.018, Vec3::Z)] {
            let o = hub + Vec3::Z * q;
            quad(
                &mut b.oak,
                &Mat4::IDENTITY,
                [
                    o + d * 0.1 - side * 0.5,
                    o + d * 0.1 + side * 0.5,
                    o + d * 0.72 + side,
                    o + d * 0.72 - side,
                ],
                out,
                rust(),
            )?;
        }
    }
    // A spyglass on the rim: the world is what one paid for.
    let eye = wall(5.2, RIM + 0.28, -0.04);
    beam(&mut b.alloy, wall(5.2, RIM, -0.04), eye, 0.05, iron())?;
    let far = Vec3::new(eye.x, -0.35, eye.z).normalize();
    let tube = [
        (0., 0.03, 0.),
        (0.02, 0.045, 0.),
        (0.2, 0.045, 0.),
        (0.21, 0.06, 0.),
        (0.42, 0.06, 0.),
        (0.43, 0.075, 0.),
        (0.66, 0.08, 0.),
        (0.67, 0.06, 0.),
    ];
    lathe(
        &mut b.brass,
        eye - far * 0.3,
        [far, far.any_orthonormal_vector()],
        &tube,
        14,
        |_| brass(),
    )?;
    // An anchor, in case of water.
    let a = wall(2.4, 0.3, 0.12);
    beam(
        &mut b.alloy,
        wall(2.4, RIM, 0.03),
        a + Vec3::Y * 0.4,
        0.02,
        hemp(),
    )?;
    beam(
        &mut b.alloy,
        a + Vec3::Y * 0.42,
        a - Vec3::Y * 0.12,
        0.04,
        iron(),
    )?;
    let along = Vec3::new(2.4f32.cos(), 0., -(2.4f32.sin()));
    for s in [-1., 1.] {
        beam(
            &mut b.alloy,
            a - Vec3::Y * 0.12,
            a + along * 0.2 * s + Vec3::Y * 0.02,
            0.035,
            iron(),
        )?;
        beam(
            &mut b.alloy,
            a + Vec3::Y * 0.33,
            a + along * 0.13 * s + Vec3::Y * 0.33,
            0.028,
            iron(),
        )?;
    }
    Ok(())
}

/// A point of the envelope: `u` gores round, `t` from the mouth to the crown.
fn skin(u: f32, t: f32) -> Vec3 {
    // From the mouth a cone runs into the ball where it touches it.
    let from = 0.72f32;
    let (r, y) = if t < 0.34 {
        let k = t / 0.34;
        let (r1, y1) = (ROUND * from.cos(), HEART - ROUND * from.sin());
        let bow = 0.22 * (PI * k).sin();
        (MOUTH_R + (r1 - MOUTH_R) * k + bow, MOUTH + (y1 - MOUTH) * k)
    } else {
        let a = -from + (PI * 0.5 + from) * (t - 0.34) / 0.66;
        (
            ROUND * a.cos(),
            HEART + ROUND * a.sin() * if a > 0. { 0.94 } else { 1. },
        )
    };
    // Between two tapes the cloth swells.
    let swell = 1. + 0.03 * (PI * u.fract()).sin() * (PI * t).sin().max(0.);
    let a = TAU * u / GORES as f32;
    Vec3::new(a.sin() * r * swell, y, a.cos() * r * swell)
}

/// Sewn from whatever cloth there was, inside a net of rope.
fn envelope(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut cloth = Mesh::new();
    let (fine, rows) = (4, 28);
    let mut fold = |p: [Vec3; 4], out: Vec3, dye: Color, lift: f32| -> EngineResult<()> {
        let n = out.normalize();
        quad(
            &mut cloth,
            &Mat4::IDENTITY,
            p.map(|q| q + n * lift),
            out,
            dye,
        )?;
        if lift == 0. {
            // From the basket one looks up into it.
            quad(
                &mut cloth,
                &Mat4::IDENTITY,
                p.map(|q| q - n * 0.02),
                -out,
                dimmed(dye, 0.82),
            )?;
        }
        Ok(())
    };
    let dye_of = |g: usize, band: usize| {
        let h = hash3(0x60B1, g as i64, band as i64);
        let main = if (g + band) % 2 == 0 {
            orange()
        } else {
            cream()
        };
        let dye = match h % 9 {
            0 | 1 => green(),
            2 => rust(),
            _ => main,
        };
        dimmed(dye, 0.8 + 0.2 * (h / 16 % 8) as f32 / 7.)
    };
    for g in 0..GORES {
        for k in 0..rows {
            // The crown's cap covers the last hand's breadth.
            let t = |k: usize| 0.985 * k as f32 / rows as f32;
            let (t0, t1) = (t(k), t(k + 1));
            // Soot at the mouth, sun and rain at the crown.
            let soot = 0.55 + 0.45 * (t0 / 0.22).min(1.);
            let dye = dimmed(dye_of(g, k / 4), soot);
            for f in 0..fine {
                let (u0, u1) = (
                    g as f32 + f as f32 / fine as f32,
                    g as f32 + (f + 1) as f32 / fine as f32 - 1e-5,
                );
                let p = [skin(u0, t0), skin(u1, t0), skin(u1, t1), skin(u0, t1)];
                // Rain has drawn the dirt down in streaks from the tapes.
                let h = hash3(0xD127, (g * fine + f) as i64, (k / 3) as i64) % 8;
                let dye = dimmed(dye, [0.8, 0.93, 1., 1., 0.96, 1., 0.87, 1.][h as usize]);
                let mid = p[0].lerp(p[2], 0.5);
                let out = mid - Vec3::Y * (HEART - 1.).min(mid.y + 0.3);
                fold(p, out, dye, 0.)?;
            }
        }
    }
    // Patches, askew, a finger over the cloth they mend.
    for i in 0..26u64 {
        let h = hash3(0x9A7C, i as i64, 3);
        let u = (h % 1600) as f32 / 100.;
        let t = 0.3 + 0.5 * (h / 1600 % 100) as f32 / 100.;
        let u = u.floor() + 0.5;
        let (du, dt) = (
            0.2 + 0.12 * (h / 7 % 3) as f32 / 2.,
            0.03 + 0.014 * (h / 11 % 3) as f32,
        );
        let corners = if i % 2 == 0 {
            [(0., -1.), (1., 0.), (0., 1.), (-1., 0.)]
        } else {
            [(-0.8, -0.8), (0.8, -0.7), (0.75, 0.8), (-0.8, 0.7)]
        };
        let p = corners.map(|(a, b)| skin(u + a * du, t + b * dt));
        let mid = p[0].lerp(p[2], 0.5);
        let dye = [green(), cream(), rust(), orange(), rgb(92, 84, 116)][(h / 13 % 5) as usize];
        fold(
            p,
            mid - Vec3::Y * (HEART - 0.5).min(mid.y),
            dimmed(dye, 0.92),
            0.075,
        )?;
    }
    pale_cloth()?.apply_triplanar(&mut cloth)?;
    let ride = Motion::Timed(aloft, 0.);
    art.animate(cloth, at, ride);

    let mut b = Bench::new(0x9E7);
    let net = |u: f32, t: f32| {
        let p = skin(u, t);
        p + (p - Vec3::Y * HEART).normalize() * 0.045
    };
    for g in 0..GORES {
        let t = |k: usize| 0.98 * k as f32 / 14.;
        for k in 0..14 {
            beam(
                &mut b.rope,
                net(g as f32, t(k)),
                net(g as f32, t(k + 1)),
                0.05,
                hemp(),
            )?;
        }
        // The net runs slantwise both ways, knotted at every tape.
        let rows = [0.3, 0.42, 0.54, 0.66, 0.78, 0.9];
        for (i, w) in rows.windows(2).enumerate() {
            let dye = dimmed(hemp(), 0.82 + 0.06 * ((g + i) % 3) as f32);
            for half in [0., 0.5] {
                let (u0, u1) = (g as f32 + half, g as f32 + half + 0.49999);
                let up = (i % 2 == 0) == (half == 0.);
                let (t0, t1) = if up { (w[0], w[1]) } else { (w[1], w[0]) };
                let mid = |k: f32| net(u0 + (u1 - u0) * k, t0 + (t1 - t0) * k);
                beam(&mut b.rope, mid(0.), mid(0.5), 0.042, dye)?;
                beam(&mut b.rope, mid(0.5), mid(1.), 0.042, dye)?;
            }
        }
        for f in 0..3 {
            let u = |f: usize| g as f32 + f as f32 / 3. * 0.99999;
            beam(
                &mut b.rope,
                net(u(f), 0.3),
                net(u(f + 1), 0.3),
                0.055,
                hemp(),
            )?;
        }
        // Pennants under the widest ring; some have blown away.
        if g % 3 != 1 {
            let p = net(g as f32, 0.42);
            let side = net(g as f32 + 0.26, 0.42) - p;
            let dye = [rust(), green(), cream()][g % 3];
            for s in [1., -1.] {
                let out = Vec3::new(p.x, 0., p.z) * s;
                quad(
                    &mut b.rope,
                    &Mat4::IDENTITY,
                    [
                        p,
                        p + side,
                        p + side * 0.66 - Vec3::Y * 1.15,
                        p + side * 0.44 - Vec3::Y * 1.25,
                    ],
                    out,
                    dye,
                )?;
            }
        }
    }
    hoop(
        &mut b.brass,
        Vec3::Y * MOUTH,
        Vec3::X,
        Vec3::Z,
        MOUTH_R + 0.03,
        0.05,
        brass(),
    )?;
    let crown = Vec3::Y * (HEART + ROUND * 0.94 - 0.03);
    turned(
        &mut b.alloy,
        crown,
        [
            (0., 0.55, 0.),
            (0.06, 0.5, 0.),
            (0.12, 0.2, 0.),
            (0.2, 0.08, 0.),
            (0.9, 0.03, 0.),
        ],
        16,
        verdigris(),
    )?;
    b.publish_moving(art, at, ride)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_base::flat;

    fn at(seconds: f64) -> Moment {
        Moment {
            hours: 9.,
            seconds,
            ..Moment::default()
        }
    }

    #[test]
    fn it_waits_goes_up_looks_round_and_comes_down() {
        assert_eq!(height(at(10.)), 0.);
        assert_eq!(height(at(f64::from(WAIT_S + CLIMB_S) + 20.)), HIGH);
        assert_eq!(height(at(FLIGHT_S + 1.)), 0.);
        // Nobody is thrown: under two metres a second.
        for k in 0..3000 {
            let t = f64::from(k) * 0.05;
            let v = (height(at(t + 0.05)) - height(at(t))).abs() / 0.05;
            assert!(v < 2., "{v} m/s at {t}");
        }
    }

    #[test]
    fn the_rope_always_ends_at_the_basket() {
        let foot = Place::new(3., 7., 2.);
        for t in [0., 50., 70., 90., 130.] {
            let end = paid_out(foot, at(t), 0.)
                .to_matrix()
                .transform_point3(Vec3::Y);
            let hook = aloft(foot, at(t), 0.).position;
            assert!(end.distance(hook) < 0.03, "{end} and {hook} after {t} s");
        }
    }

    /// Whoever steps in goes up, looks round and comes down with it.
    #[test]
    #[ignore = "slow: flies for two and a half minutes"]
    fn a_passenger_goes_up_and_comes_down_in_the_basket() {
        let mut world = World::new();
        let mut ride = crate::towns::Sight::spawn(&mut world, "balloon", Place::default()).unwrap();
        let start = Vec3::new(0.4, STAGE + FLOOR + 0.05, 0.3);
        let rider = world.spawn_pivot(Place::new(start.x, start.y, start.z));
        world.add_character(rider, Character::default()).unwrap();
        let mut top: f32 = 0.;
        for tick in 0..60 * 150 {
            let seconds = f64::from(tick) / 60.;
            ride.tick(&mut world, 1. / 60., 1., at(seconds)).unwrap();
            world.tick_physics(1. / 60.);
            let feet = world.world_transform(rider).unwrap().w_axis.truncate();
            top = top.max(feet.y);
            assert!(
                flat::dist(feet, start) < 0.6,
                "still in the basket after {seconds} s: {feet}"
            );
            assert!(
                (feet.y - STAGE - FLOOR - height(at(seconds))).abs() < 0.35,
                "on its floor after {seconds} s: {feet}"
            );
        }
        assert!(top > HIGH, "it went up: {top}");
    }
}
