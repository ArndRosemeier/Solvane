//! The war gong at the edge of Grom-Vash's fighting ground: a bronze disc
//! with an ogre's face, hung between tusks, and a ram on ropes. Whoever pulls
//! the ram strikes it for the whole party ([`Moment::gong`]). References:
//! `calibration/sights`.
use super::super::machines::{embers, facing, iron, Bench};
use super::super::{Art, Moment, Motion};
use crate::dungeon::landmarks::forms::{beam, boss, dimmed, hoop, lathe, turned};
use crate::dungeon::landmarks::hewn::{block, SPLIT};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::noise::hash3;
use std::f32::consts::{PI, TAU};

/// Its middle on the map of Veridia, and the way its face looks.
const SPOT: Vec2 = Vec2::new(4059.5, -2629.);
const FACE_YAW: f32 = 207.;

/// The top of its steps.
const FLOOR: f32 = 0.5;
/// The disc: how high it hangs, its radius, and the axle it swings about.
const HANG: f32 = 2.75;
const ROUND: f32 = 1.72;
const AXLE: f32 = 5.0;
/// The ram: the line it hangs in, its ropes' length, its middle at rest.
const SIDE: f32 = 1.08;
const ROPE: f32 = 2.35;
const REST: f32 = 2.32;
const LOG: f32 = 1.05;
/// When the ram meets the disc, in seconds after it was pulled.
const HIT_S: f32 = 1.55;
const BACK: f32 = 0.42;

fn bronze() -> Color {
    rgb(172, 118, 60)
}
fn ivory() -> Color {
    rgb(222, 204, 168)
}
fn hemp() -> Color {
    rgb(132, 108, 78)
}
fn dark_wood() -> Color {
    rgb(112, 84, 64)
}

/// Where one stands to pull the ram, on the map of Veridia.
pub(in crate::towns) fn handle(land: &Continent) -> [f32; 3] {
    let p = place(land)
        .to_matrix()
        .transform_point3(Vec3::new(SIDE, FLOOR, REST + LOG + 0.35));
    p.to_array()
}

fn place(land: &Continent) -> Place {
    Place::new(SPOT.x, land.drawn_height(SPOT.x, SPOT.y), SPOT.y).with_yaw_deg(FACE_YAW)
}

/// The ram's angle on its ropes, in degrees: drawn back, let go, sent back by
/// the bronze, and slowly still.
fn ram(now: Moment) -> f32 {
    let Some(t) = now.gong else { return 0. };
    // The angle at which its head meets the disc.
    let meet = -((REST - LOG - 0.14) / ROPE).asin().to_degrees();
    let back = BACK.to_degrees();
    if t < 0.75 {
        back * engine::ease::s_curve(t / 0.75)
    } else if t < HIT_S {
        let k = (t - 0.75) / (HIT_S - 0.75);
        meet + (back - meet) * (k * PI * 0.5).cos()
    } else {
        let s = t - HIT_S;
        let fade = (-s / 2.6).exp();
        meet * (TAU * s / 3.).cos() * fade
    }
}

/// How the struck disc swings, in degrees.
fn sway(now: Moment) -> f32 {
    let s = now.gong.map_or(-1., |t| t - HIT_S);
    if s < 0. {
        return 0.;
    }
    // The first instants it shivers, then it swings.
    1.1 * (-s / 0.5).exp() * (TAU * s * 11.).sin() + 7.5 * (-s / 3.2).exp() * (TAU * s / 2.9).sin()
}

fn swayed(mut at: Place, now: Moment, _: f32) -> Place {
    at.pitch_degrees += sway(now);
    at
}

fn roped(mut at: Place, now: Moment, _: f32) -> Place {
    at.pitch_degrees -= ram(now);
    at
}

/// The log stays level between its two ropes.
fn rammed(mut at: Place, now: Moment, _: f32) -> Place {
    let a = ram(now).to_radians();
    let turn = Quat::from_rotation_y(at.yaw_degrees.to_radians());
    at.position += turn * Vec3::new(0., ROPE * (1. - a.cos()), ROPE * a.sin());
    at
}

fn struck(now: Moment) -> bool {
    now.gong.is_some_and(|t| (HIT_S..HIT_S + 0.5).contains(&t))
}

pub(super) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    raise(art, place(land))
}

pub(in crate::towns::landmarks) fn raise(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut b = Bench::new(0x604_6);
    steps(&mut b, art, at)?;
    frame(&mut b)?;
    for x in [-1., 1.] {
        brazier(&mut b, art, at, Vec3::new(x * 3.35, 0., 1.75))?;
        art.solid(
            on(at, Vec3::new(x * 2.45, 2.6, -0.1)),
            Vec3::new(0.5, 2.6, 0.5),
        );
    }
    b.publish(art, at, "basalt_face", 2.4)?;
    trophies(art, at)?;
    disc(art, on(at, Vec3::Y * AXLE))?;
    the_ram(art, at)?;
    let heart = at.to_matrix().transform_point3(Vec3::new(SIDE, HANG, 0.25));
    art.strike("war_gong", heart, struck);
    art.emitter_when(
        ParticleEmitter::dust(heart, 0.7, rgb(196, 150, 110)),
        struck,
    );
    Ok(())
}

fn on(at: Place, p: Vec3) -> Place {
    Place {
        position: at.to_matrix().transform_point3(p),
        ..at
    }
}

/// Two steps of split stone, no block like its neighbour.
fn steps(b: &mut Bench, art: &mut Art, at: Place) -> EngineResult<()> {
    let dark = [
        rgb(255, 214, 196),
        rgb(240, 226, 216),
        rgb(214, 196, 188),
        rgb(255, 180, 146),
    ];
    for (half, y, z) in [
        (Vec2::new(4.1, 3.), FLOOR * 0.25, 0.9),
        (Vec2::new(3.65, 2.55), FLOOR * 0.75, 0.9),
    ] {
        let rows = 5;
        for r in 0..rows {
            let deep = half.y / rows as f32;
            let zc = z - half.y + deep * (2 * r + 1) as f32;
            let mut x = -half.x;
            while x < half.x - 0.05 {
                let mut w = b.rng.range([0.9, 1.7]);
                if half.x - x - w < 0.7 {
                    w = half.x - x;
                }
                let sunk = b.rng.range([0., 0.022]);
                let dye = dark[(b.rng.range([0., 3.99])) as usize];
                let tall = FLOOR * 0.25 + if y < FLOOR * 0.5 { 0.12 } else { 0.02 };
                let c = Vec3::new(x + w * 0.5, y + FLOOR * 0.25 - tall - sunk, zc);
                block(
                    &mut b.stone,
                    c,
                    [Vec3::X, Vec3::Y, Vec3::Z],
                    Vec3::new(w * 0.5 - 0.012, tall, deep - 0.012),
                    dye,
                    SPLIT,
                    &mut b.rng,
                )?;
                x += w;
            }
        }
        art.solid(
            on(at, Vec3::new(0., y - 0.2, z)),
            Vec3::new(half.x, FLOOR * 0.25 + 0.2, half.y),
        );
    }
    Ok(())
}

/// A tusk, a horn, a trunk: thick at its foot, along a bow through `path`.
fn horn(
    m: &mut Mesh,
    path: [Vec3; 4],
    r: f32,
    tip: f32,
    foot: Color,
    end: Color,
) -> EngineResult<()> {
    let (sides, n) = (14, 26);
    let bow = |t: f32| {
        let s = 1. - t;
        path[0] * (s * s * s)
            + path[1] * (3. * s * s * t)
            + path[2] * (3. * s * t * t)
            + path[3] * (t * t * t)
    };
    let mut across = (path[1] - path[0]).any_orthonormal_vector();
    let mut under: Vec<PointId> = vec![];
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let way = (bow((t + 0.01).min(1.)) - bow((t - 0.01).max(0.))).normalize();
        across = (across - way * across.dot(way)).normalize();
        let up = way.cross(across);
        let thick = tip + (r - tip) * (1. - t).powf(0.62);
        let mut ring = vec![];
        for j in 0..sides {
            let a = TAU * j as f32 / sides as f32;
            // Growth rings, and cracks that run along it and hold the dirt.
            let h = hash3(0x7057, j as i64, (k / 5) as i64) % 7;
            let crack = if h == 0 { 0.04 } else { 0. };
            let band = 0.012 * (t * 90.).sin();
            let out = across * a.cos() + up * a.sin();
            let shade = if h == 0 {
                0.55
            } else {
                0.88 + 0.04 * (h % 4) as f32
            };
            let id = m.add_point(bow(t) + out * thick * (1. + band - crack))?;
            m.set_point_color(
                id,
                dimmed(
                    foot.lerp(end, engine::ease::smoothstep(0.02, 0.45, t)),
                    shade,
                ),
            )?;
            ring.push(id);
        }
        for j in 0..if k == 0 { 0 } else { sides } {
            let l = (j + 1) % sides;
            m.add_quad(under[j], under[l], ring[l], ring[j])?;
        }
        under = ring;
    }
    for i in 1..sides - 1 {
        m.add_triangle(under[0], under[i], under[i + 1])?;
    }
    Ok(())
}

/// Two trunks and a beam, lashed, with a tusk before each.
fn frame(b: &mut Bench) -> EngineResult<()> {
    let wood = dark_wood();
    for s in [-1f32, 1.] {
        let x = s * 2.45;
        let lean = Vec3::new(-s * 0.1, 0., 0.);
        for (from, to, r0, r1) in [(-0.4, 5.5, 0.33, 0.25)] {
            let (a, z) = (Vec3::new(x, from, 0.), Vec3::new(x, to, 0.) + lean);
            trunk(&mut b.posts, a, z, r0, r1, wood)?;
        }
        // Struts behind.
        b.timber(
            Vec3::new(x + s * 0.1, 0.2, -1.5),
            Vec3::new(x, 3.6, -0.1),
            0.24,
            dimmed(wood, 0.9),
        )?;
        for (y, w) in [
            (1.05, 0.33),
            (1.13, 0.33),
            (1.21, 0.32),
            (3.3, 0.3),
            (3.38, 0.3),
            (3.46, 0.3),
            (3.54, 0.3),
        ] {
            hoop(
                &mut b.rope,
                Vec3::new(x - s * 0.05, y, 0.),
                Vec3::X,
                Vec3::Z,
                w,
                0.07,
                dimmed(hemp(), 0.8 + (y * 37.).fract() * 0.3),
            )?;
        }
        // The lashing of the beam goes both ways over the crossing.
        let cross = Vec3::new(x - s * 0.09, AXLE + 0.12, 0.);
        for k in 0..4 {
            let o = 0.07 * (k as f32 - 1.5);
            let (u, v) = (Vec3::new(0.72, 0.7, 0.).normalize(), Vec3::Z);
            hoop(
                &mut b.rope,
                cross + Vec3::new(-o * 0.7, o * 0.72, 0.),
                u,
                v,
                0.4,
                0.06,
                dimmed(hemp(), 0.8 + 0.07 * k as f32),
            )?;
            let u = Vec3::new(-0.72, 0.7, 0.).normalize();
            hoop(
                &mut b.rope,
                cross + Vec3::new(o * 0.7, o * 0.72, 0.),
                u,
                v,
                0.44,
                0.06,
                dimmed(hemp(), 0.75 + 0.07 * k as f32),
            )?;
        }
        let foot = Vec3::new(s * 3.2, 0.1, 0.62);
        let path = [
            foot,
            foot + Vec3::new(s * 1.35, 2.2, 0.1),
            Vec3::new(s * 3.7, 5.9, 0.35),
            Vec3::new(s * 0.7, 6.55, 0.3),
        ];
        horn(&mut b.coal, path, 0.34, 0.03, rgb(120, 88, 60), ivory())?;
        for k in 0..5 {
            let t = 0.05 + 0.02 * k as f32;
            let p = path[0].lerp(path[1], 3. * t);
            hoop(
                &mut b.rope,
                p,
                Vec3::X,
                Vec3::Z,
                0.34,
                0.07,
                dimmed(hemp(), 0.8 + 0.05 * k as f32),
            )?;
        }
        // A cap of iron with a spike on each end of the beam.
        let end = Vec3::new(s * 3.42, AXLE + 0.12, 0.);
        lathe(
            &mut b.alloy,
            end - Vec3::X * s * 0.2,
            [Vec3::X * s, Vec3::Y],
            &[
                (0., 0.27, 0.),
                (0.04, 0.29, 0.),
                (0.24, 0.29, 0.),
                (0.27, 0.14, 0.),
                (0.72, 0.012, 0.),
            ],
            14,
            |_| iron(),
        )?;
        // Chains with nothing on them, for now.
        chain(
            &mut b.alloy,
            Vec3::new(s * 3.05, AXLE - 0.14, 0.),
            0.9 + 0.35 * s,
            0.07,
        )?;
    }
    let y = AXLE + 0.12;
    lathe(
        &mut b.oak,
        Vec3::new(-3.4, y, 0.),
        [Vec3::X, Vec3::Y],
        &[
            (0., 0.22, 0.03),
            (1.4, 0.25, 0.02),
            (3.4, 0.24, 0.035),
            (5.2, 0.25, 0.02),
            (6.8, 0.21, 0.03),
        ],
        14,
        |k| dimmed(wood, 0.8 + 0.05 * (k % 5) as f32),
    )?;
    // The arm the ram hangs from, propped from the post beside it.
    let arm = Vec3::new(SIDE, y + 0.34, -0.7);
    b.timber(
        arm,
        Vec3::new(SIDE, y + 0.34, REST + 1.35),
        0.26,
        dimmed(wood, 1.1),
    )?;
    b.timber(
        Vec3::new(2.3, 3.2, 0.15),
        Vec3::new(SIDE + 0.12, y + 0.2, 1.75),
        0.18,
        wood,
    )?;
    for z in [-0.1, 0.1] {
        hoop(
            &mut b.rope,
            Vec3::new(SIDE, y + 0.17, z),
            Vec3::X,
            Vec3::Y,
            0.4,
            0.06,
            hemp(),
        )?;
    }
    for z in [REST - 0.62, REST + 0.62] {
        for o in [-0.05, 0.03] {
            hoop(
                &mut b.rope,
                Vec3::new(SIDE, y + 0.34, z + o),
                Vec3::X,
                Vec3::Y,
                0.2,
                0.06,
                hemp(),
            )?;
        }
    }
    Ok(())
}

/// A tree trunk with its bark off: furrowed and never quite round.
fn trunk(m: &mut Mesh, a: Vec3, z: Vec3, r0: f32, r1: f32, dye: Color) -> EngineResult<()> {
    let tall = (z - a).length();
    let axis = (z - a) / tall;
    let side = axis.any_orthonormal_vector();
    let mut profile = vec![];
    for k in 0..=8 {
        let t = k as f32 / 8.;
        let lump = 1. + 0.05 * (t * 17. + r0 * 40.).sin();
        profile.push((tall * t, (r0 + (r1 - r0) * t) * lump, 0.03));
    }
    lathe(m, a, [axis, side], &profile, 18, |k| {
        dimmed(dye, 0.78 + 0.05 * (k * 7 % 5) as f32)
    })
}

fn chain(m: &mut Mesh, top: Vec3, long: f32, link: f32) -> EngineResult<()> {
    let step = link * 1.55;
    for k in 0..(long / step) as usize {
        let across = if k % 2 == 0 { Vec3::X } else { Vec3::Z };
        hoop(
            m,
            top - Vec3::Y * step * k as f32,
            across,
            Vec3::Y,
            link,
            link * 0.42,
            dimmed(iron(), 0.9 + 0.1 * (k % 3) as f32),
        )?;
    }
    Ok(())
}

fn brazier(b: &mut Bench, art: &mut Art, at: Place, foot: Vec3) -> EngineResult<()> {
    for i in 0..3 {
        let (s, c) = (TAU * i as f32 / 3. + 0.5).sin_cos();
        let d = Vec3::new(s, 0., c);
        beam(
            &mut b.alloy,
            foot + d * 0.5 + Vec3::Y * (FLOOR * 0.5 - 0.02),
            foot + d * 0.2 + Vec3::Y * 0.95,
            0.07,
            iron(),
        )?;
        boss(
            &mut b.alloy,
            foot + d * 0.5 + Vec3::Y * (FLOOR * 0.5 + 0.03),
            0.075,
            iron(),
        )?;
    }
    turned(
        &mut b.alloy,
        foot + Vec3::Y * 0.85,
        [
            (0., 0.16, 0.),
            (0.08, 0.32, 0.),
            (0.25, 0.47, 0.),
            (0.4, 0.52, 0.),
            (0.42, 0.57, 0.),
            (0.47, 0.57, 0.),
            (0.471, 0.47, 0.),
            (0.36, 0.42, 0.),
        ],
        18,
        iron(),
    )?;
    let mouth = foot + Vec3::Y * 1.24;
    b.heap(mouth, 0.36, 0.2, 0.1, &[rgb(48, 42, 40), rgb(66, 50, 44)])?;
    for k in 0..7 {
        let (s, c) = (TAU * k as f32 / 7.).sin_cos();
        let p = mouth + Vec3::new(s * 0.22, 0.12, c * 0.22);
        boss(
            &mut b.lit,
            p,
            0.07 + 0.02 * (k % 3) as f32,
            [rgb(255, 120, 36), rgb(255, 172, 66)][k % 2],
        )?;
    }
    let fire = at.to_matrix().transform_point3(mouth + Vec3::Y * 0.12);
    art.emitter(ParticleEmitter::flames(fire, 0.55));
    art.fixtures
        .push((embers(fire + Vec3::Y * 0.4), super::super::Exposure::Open));
    Ok(())
}

/// What the Iron-Tusks brought home.
fn trophies(art: &mut Art, at: Place) -> EngineResult<()> {
    let root = crate::pockets::props_dir();
    let load =
        |name: &str| crate::material_assets::mesh(root.join(format!("litter/{name}.glb")), &root);
    let hung = [
        (Vec3::new(-2.42, 3.95, 0.34), Vec3::Z, 2.),
        (Vec3::new(2.42, 3.95, 0.34), Vec3::Z, 1.8),
        (Vec3::new(-2.45, 1.9, 0.36), Vec3::Z, 1.6),
        (Vec3::new(-1.9, FLOOR, 1.5), Vec3::new(0.5, 0., 1.), 2.2),
        (Vec3::new(2.75, FLOOR, 1.35), Vec3::new(-0.6, 0., 1.), 1.9),
    ];
    for (i, (p, out, size)) in hung.into_iter().enumerate() {
        let mut spot = facing(at, p, out);
        spot.scale = size;
        if i < 3 {
            // Nailed up by the brow, its teeth down.
            spot.pitch_degrees += 60.;
        }
        art.add(load("sculpt_loose_beast_skull")?, spot);
    }
    for i in 0..5 {
        let a = i as f32 * 1.3;
        let p = Vec3::new(-2.55 + 0.22 * a.sin(), FLOOR + 0.01, 1.95 + 0.17 * i as f32);
        let mut spot = facing(at, p, Vec3::new(a.sin(), 0., a.cos()));
        spot.scale = 1.15;
        art.add(load("sculpt_loose_skull")?, spot);
    }
    Ok(())
}

/// How far the bronze stands out at `p` of its middle: the beaten field, the
/// ring round it, and the face an ogre smith gave it.
fn relief(p: Vec2) -> f32 {
    let r = p.length();
    let bump = |c: Vec2, w: Vec2, h: f32| {
        let d = (p - c) / w;
        h * (-d.length_squared()).exp()
    };
    let both = |x: f32, y: f32, w: Vec2, h: f32| {
        bump(Vec2::new(x, y), w, h) + bump(Vec2::new(-x, y), w, h)
    };
    let v = Vec2::new;
    // A dish, turned back at its rim, with a ring on it.
    let dish = 0.1 * (1. - (r / ROUND).powi(2));
    let rim = -0.16 * engine::ease::smoothstep(ROUND * 0.9, ROUND, r);
    let ring =
        0.045 * (-((r - 1.02) / 0.05).powi(2)).exp() + 0.03 * (-((r - 1.18) / 0.03).powi(2)).exp();
    // Hammer marks.
    let cell = (p * 6.5).floor();
    let h = hash3(0x4A44E4, cell.x as i64, cell.y as i64);
    let c = (cell + Vec2::new((h % 97) as f32, (h / 97 % 97) as f32) / 97.) / 6.5;
    let dent = -0.012 * (-((p - c) / 0.05).length_squared()).exp();
    if r > 0.97 {
        return dish + rim + ring + dent;
    }
    // Broad in the jaw, low in the brow.
    let wide = 0.62 + 0.1 * engine::ease::smoothstep(0.1, -0.35, p.y);
    let round = 1. - (p / v(wide, 0.8)).length_squared();
    let skull = 0.2 * engine::ease::smoothstep(-0.05, 0.75, round);
    let x = p.x.abs();
    let brow = both(0.22, 0.15 + 0.55 * (x - 0.22), v(0.2, 0.065), 0.17);
    let eyes = both(0.24, 0.02 + 0.3 * (x - 0.24), v(0.115, 0.06), -0.2);
    let pupil = both(0.23, 0.0, v(0.03, 0.03), 0.07);
    let nose = bump(v(0., -0.1), v(0.12, 0.11), 0.12) + both(0.07, -0.16, v(0.04, 0.035), -0.09);
    let cheeks = both(0.42, -0.14, v(0.11, 0.09), 0.09);
    let mouth = bump(v(0., -0.42), v(0.36, 0.1), -0.17);
    let teeth = if (p.y + 0.42).abs() < 0.13 && x < 0.2 {
        0.07 * (p.x * 30.).cos().max(0.)
    } else {
        0.
    };
    // Two great tusks from the under jaw, up over the lip and outwards.
    let tusks = both(
        0.33 + 0.25 * (p.y + 0.4),
        -0.3,
        v(0.055 - 0.05 * (p.y + 0.3).clamp(-0.2, 0.7), 0.24),
        0.26,
    );
    let chin = bump(v(0., -0.63), v(0.26, 0.07), 0.08);
    let horns = both(0.5 + 0.35 * (p.y - 0.45), 0.62, v(0.07, 0.2), 0.16);
    let frown = 0.05
        * (p.x * 46.).cos().max(0.)
        * (-((p - v(0., 0.3)) / v(0.12, 0.1)).length_squared()).exp();
    dish + ring
        + dent
        + skull
        + brow
        + eyes
        + pupil
        + nose
        + cheeks
        + mouth
        + teeth
        + tusks
        + chin
        + horns
        + frown
}

/// The disc, both its sides, with the chains it hangs by: it swings about the
/// beam as one.
fn disc(art: &mut Art, axle: Place) -> EngineResult<()> {
    let mut m = Mesh::new();
    let (sides, rings) = (132, 74);
    let down = HANG - AXLE;
    let at = |p: Vec2, z: f32| Vec3::new(p.x, p.y + down, z);
    let mut edge: Vec<Vec3> = vec![];
    for (face, thick) in [(1f32, 0.0), (-1., 0.06)] {
        let height = |p: Vec2| relief(p) - thick;
        let mut under: Vec<PointId> = vec![];
        for k in 0..=rings {
            let r = ROUND * (0.003 + 0.997 * k as f32 / rings as f32);
            let mut ring = Vec::with_capacity(sides);
            for j in 0..sides {
                let p = Vec2::from_angle(TAU * j as f32 / sides as f32) * r;
                let e = 0.006;
                let dx = (relief(p + Vec2::X * e) - relief(p - Vec2::X * e)) / (2. * e);
                let dy = (relief(p + Vec2::Y * e) - relief(p - Vec2::Y * e)) / (2. * e);
                let id = m.add_point(at(p, height(p)))?;
                m.set_point_normal(id, Vec3::new(-dx, -dy, 1.).normalize() * face)?;
                m.set_point_color(id, patina(p))?;
                ring.push(id);
                if k == rings {
                    edge.push(at(p, height(p)));
                }
            }
            for j in 0..if k == 0 { 0 } else { sides } {
                let l = (j + 1) % sides;
                let q = [under[j], ring[j], ring[l], under[l]];
                if face > 0. {
                    m.add_quad(q[0], q[1], q[2], q[3])?;
                } else {
                    m.add_quad(q[0], q[3], q[2], q[1])?;
                }
            }
            under = ring;
        }
    }
    // The edge between them, bright from every hand that steadied it.
    for j in 0..sides {
        let l = (j + 1) % sides;
        let q = [edge[j], edge[l], edge[l + sides], edge[j + sides]];
        crate::land::quad(
            &mut m,
            &Mat4::IDENTITY,
            q,
            (q[0] - Vec3::Y * down).with_z(0.),
            rgb(222, 164, 88),
        )?;
    }
    m.set_surface_material(SurfaceMaterial {
        metallic: 0.75,
        roughness: 0.36,
        ..SurfaceMaterial::DEFAULT
    });
    let swing = Motion::Timed(swayed, 0.);
    art.animate(m, axle, swing);
    let mut b = Bench::new(0x604_7);
    for x in [-0.72, 0.72] {
        let ear = Vec3::new(x, down + (ROUND * ROUND - x * x).sqrt(), -0.19);
        hoop(
            &mut b.alloy,
            ear + Vec3::Y * 0.06,
            Vec3::Z,
            Vec3::Y,
            0.12,
            0.05,
            iron(),
        )?;
        chain(
            &mut b.alloy,
            Vec3::new(x, -0.16, -0.19 * 0.5),
            -0.16 - ear.y - 0.1,
            0.075,
        )?;
        for o in [-0.06, 0.06] {
            hoop(
                &mut b.alloy,
                Vec3::new(x + o, 0.12, 0.),
                Vec3::Z,
                Vec3::Y,
                0.3,
                0.05,
                iron(),
            )?;
        }
    }
    b.publish_moving(art, axle, swing)
}

/// Bright where hands and the ram rub it, green and black in the hollows.
fn patina(p: Vec2) -> Color {
    let around = [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y]
        .iter()
        .map(|d| relief(p + *d * 0.05))
        .sum::<f32>()
        * 0.25;
    let proud = ((relief(p) - around) * 26.).clamp(-1., 1.);
    let stain = hash3(0x57A1, (p.x * 5.).floor() as i64, (p.y * 3.).floor() as i64) % 100;
    let streak = 0.9 + 0.1 * (p.y * 31. + p.x * 7.).sin() * (p.x * 23.).cos();
    let worn = (-((p - Vec2::new(SIDE, REST_ON_DISC)) / 0.2).length_squared()).exp();
    let hollow = rgb(74, 74, 52);
    let base = if proud < 0. {
        bronze().lerp(hollow, -proud * 0.85)
    } else {
        bronze().lerp(rgb(232, 178, 98), proud * 0.8)
    };
    let base = dimmed(base, streak * if stain < 9 { 0.86 } else { 1. });
    base.lerp(rgb(246, 200, 122), 0.8 * worn)
}

/// Where the ram's head meets the disc, over its middle.
const REST_ON_DISC: f32 = 0.18;

fn the_ram(art: &mut Art, at: Place) -> EngineResult<()> {
    let high = AXLE + 0.46;
    let y = high - ROPE;
    let mut b = Bench::new(0x604_8);
    let wood = dark_wood();
    let mut shape = |z0: f32, profile: &[(f32, f32, f32)], alloy: bool, dye: Color| {
        let m = if alloy { &mut b.alloy } else { &mut b.oak };
        lathe(m, Vec3::Z * z0, [Vec3::NEG_Z, Vec3::X], profile, 16, |k| {
            dimmed(dye, 0.85 + 0.05 * (k % 4) as f32)
        })
    };
    shape(
        LOG,
        &[
            (0., 0.17, 0.),
            (0.03, 0.2, 0.012),
            (0.9, 0.215, 0.02),
            (1.7, 0.2, 0.012),
        ],
        false,
        dimmed(wood, 1.15),
    )?;
    // A head of iron, blunted by use.
    shape(
        -LOG + 0.42,
        &[
            (0., 0.235, 0.),
            (0.07, 0.25, 0.),
            (0.3, 0.245, 0.),
            (0.38, 0.2, 0.),
            (0.42, 0.12, 0.),
        ],
        true,
        iron(),
    )?;
    for z in [0.75, -0.3] {
        shape(
            z,
            &[
                (0., 0.222, 0.),
                (0.01, 0.235, 0.),
                (0.09, 0.235, 0.),
                (0.1, 0.222, 0.),
            ],
            true,
            iron(),
        )?;
    }
    for i in 0..8 {
        let (s, c) = (TAU * i as f32 / 8.).sin_cos();
        boss(
            &mut b.alloy,
            Vec3::new(s * 0.25, c * 0.25, -LOG + 0.28),
            0.03,
            iron(),
        )?;
    }
    for z in [-0.62f32, 0.62] {
        for o in [-0.045, 0.025] {
            hoop(
                &mut b.rope,
                Vec3::new(0., 0., z + o),
                Vec3::X,
                Vec3::Y,
                0.235,
                0.055,
                hemp(),
            )?;
        }
    }
    // The loop one pulls it by.
    beam(
        &mut b.rope,
        Vec3::new(0., -0.1, LOG - 0.02),
        Vec3::new(0., -0.42, LOG + 0.12),
        0.045,
        hemp(),
    )?;
    hoop(
        &mut b.rope,
        Vec3::new(0., -0.55, LOG + 0.15),
        Vec3::X,
        Vec3::Y,
        0.13,
        0.045,
        hemp(),
    )?;
    b.publish_moving(
        art,
        on(at, Vec3::new(SIDE, y, REST)),
        Motion::Timed(rammed, 0.),
    )?;
    for z in [-0.62, 0.62] {
        let mut b = Bench::new(0x604_9);
        for x in [-0.2, 0.2] {
            beam(
                &mut b.rope,
                Vec3::new(x * 0.8, 0., 0.),
                Vec3::new(x, -ROPE, 0.),
                0.05,
                hemp(),
            )?;
        }
        b.publish_moving(
            art,
            on(at, Vec3::new(SIDE, high, REST + z)),
            Motion::Timed(roped, 0.),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(t: f32) -> Moment {
        Moment {
            gong: Some(t),
            ..Moment::default()
        }
    }

    #[test]
    fn the_ram_is_drawn_back_meets_the_disc_once_and_comes_to_rest() {
        assert_eq!((ram(Moment::default()), sway(Moment::default())), (0., 0.));
        assert!(ram(after(0.75)) > 20., "drawn back");
        // Its head touches the bronze when the gong sounds, and never enters it.
        let head = |t: f32| rammed(Place::new(0., 0., REST), after(t), 0.).position.z - LOG;
        assert!((head(HIT_S) - 0.14).abs() < 0.02, "{}", head(HIT_S));
        assert!((0..300).all(|k| head(k as f32 * 0.04) > 0.12));
        assert!(struck(after(HIT_S)) && !struck(after(HIT_S - 0.05)) && !struck(Moment::default()));
        // By the time it can be struck again both are nearly still.
        let end = after(crate::host::GONG_RINGS_S);
        assert!(
            ram(end).abs() < 1. && sway(end).abs() < 0.6,
            "{} {}",
            ram(end),
            sway(end)
        );
    }

    #[test]
    fn its_ropes_end_at_the_log() {
        for t in [0., 0.5, 1.2, HIT_S, 3.] {
            let top = Place::new(0., ROPE, 0.);
            let end = roped(top, after(t), 0.)
                .to_matrix()
                .transform_point3(Vec3::NEG_Y * ROPE);
            let log = rammed(Place::default(), after(t), 0.).position;
            assert!(end.distance(log) < 0.01, "{t}: {end} {log}");
        }
    }
}
