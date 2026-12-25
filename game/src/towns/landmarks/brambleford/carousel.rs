//! The merry-go-round on the green between the market road and the temple. Six
//! carved animals gallop round a painted drum under a striped canopy, and
//! whoever steps on the deck rides along. It turns by the world's clock, so a
//! party sees the same animal go by. References: `calibration/sights`.
use super::super::machines::{brass, iron, turning_round, Bench};
use super::super::{Art, Moment, Motion};
use crate::dungeon::landmarks::forms::{beam, boss, hoop, turned};
use crate::dungeon::landmarks::pale_cloth;
use crate::land::quad;
use engine::prelude::*;
use engine::settlement::town::TownPlan;
use solvane_areas::continent::Continent;
use solvane_base::flat;
use std::f32::consts::TAU;

/// Its middle on the map of Veridia.
const SPOT: Vec2 = Vec2::new(615.5, -1326.5);
/// One turn, in seconds: a stroll at the deck's edge.
const TURN_S: f64 = 26.;
/// The top of the deck: one step up.
const DECK: f32 = 0.3;
const EDGE: f32 = 4.7;
/// The circle the animals gallop on.
const RING: f32 = 3.45;
const DRUM: f32 = 0.95;
const EAVES: f32 = 3.75;
const PEAK: f32 = 5.9;
const BROAD: f32 = 5.15;
const STRIPES: usize = 24;
/// Each hangs from a rib.
const LAMPS: [Vec3; 4] = [
    Vec3::new(1.9, 3.1, 0.),
    Vec3::new(0., 3.1, 1.9),
    Vec3::new(-1.9, 3.1, 0.),
    Vec3::new(0., 3.1, -1.9),
];
/// Each animal, and how high its middle hangs over the deck.
const HERD: [(&str, f32); 6] = [
    ("goose", 0.12),
    ("pig", 0.42),
    ("snail", 0.16),
    ("hare", 0.5),
    ("trout", 0.62),
    ("pony", 0.34),
];

fn red() -> Color {
    rgb(172, 58, 44)
}
fn cream() -> Color {
    rgb(236, 222, 188)
}
fn green() -> Color {
    rgb(74, 112, 70)
}
fn ochre() -> Color {
    rgb(214, 160, 62)
}
fn oak() -> Color {
    rgb(206, 182, 150)
}

/// No tree, hedge or tall grass here.
pub(super) fn clears(p: Vec2) -> bool {
    p.distance_squared(SPOT) < 7.6 * 7.6
}

pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    let round = |r: f32| (0..16).map(move |i| SPOT + Vec2::from_angle(TAU * i as f32 / 16.) * r);
    let ground = |p: Vec2| land.drawn_height(p.x, p.y);
    let top = round(EDGE)
        .chain([SPOT])
        .map(ground)
        .fold(f32::MIN, f32::max);
    let low = round(EDGE + 0.5).map(ground).fold(f32::MAX, f32::min);
    let market = Vec2::new(plan.centre[0] as f32, plan.centre[1] as f32);
    let at = Place::new(SPOT.x, top + 0.03, SPOT.y).with_yaw_deg(flat::yaw_to(SPOT, market));
    raise(art, at, top - low)
}

/// The whole thing with its foot at `at`, on ground that falls away `drop`
/// metres under its edge.
pub(in crate::towns::landmarks) fn raise(art: &mut Art, at: Place, drop: f32) -> EngineResult<()> {
    footing(art, at, drop)?;
    deck(art, at)?;
    let mut top = Bench::new(0xCA_20_05E1);
    let (mut cloth, mut paint) = (Mesh::new(), Mesh::new());
    drum(&mut top, &mut paint)?;
    rim(&mut paint)?;
    poles(&mut top)?;
    canopy(&mut top, &mut cloth)?;
    suns(&mut top)?;
    garlands(&mut top, &mut cloth)?;
    pale_cloth()?.apply_triplanar(&mut cloth)?;
    engine::texgen::layer(engine::texgen::MedievalLayer::Limewash)
        .apply_scaled(&mut paint, 0.45)?;
    let round = Motion::Timed(turning_round, TURN_S as f32);
    art.animate(cloth, at, round);
    art.animate(paint, at, round);
    top.publish_moving(art, at, round)?;
    herd(art, at)?;
    let ear = at.to_matrix().transform_point3(Vec3::Y * 2.);
    art.voice("merry_go_round", ear);
    art.lanterns
        .extend(LAMPS.map(|p| at.to_matrix().transform_point3(p)));
    Ok(())
}

/// A low ring of field stones under the deck, and the stone step before it.
fn footing(art: &mut Art, at: Place, drop: f32) -> EngineResult<()> {
    let mut b = Bench::new(0xF0_07);
    let r = EDGE - 0.55;
    let courses = ((drop + 0.5) / 0.24).ceil() as usize;
    for course in 0..courses {
        let y = 0.02 - 0.24 * course as f32;
        let n = 40;
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5 * (course % 2) as f32) / n as f32;
            let out = Vec3::new(a.cos(), 0., a.sin());
            let side = Vec3::new(-a.sin(), 0., a.cos());
            let half = Vec3::new(TAU * r / n as f32 * 0.48, 0.118, b.rng.range([0.2, 0.27]));
            let shade = (b.rng.range([0.78, 1.]) * 255.) as u8;
            let dress = crate::dungeon::landmarks::hewn::Dress {
                chip_m: 0.05,
                worn: 0.9,
            };
            crate::dungeon::landmarks::hewn::block(
                &mut b.stone,
                out * r + Vec3::Y * y,
                [side, Vec3::Y, out],
                half,
                rgb(shade, shade, shade),
                dress,
                &mut b.rng,
            )?;
        }
    }
    art.solid(
        Place {
            position: at.position - Vec3::Y * 0.4,
            ..at
        },
        Vec3::new(3.0, 0.5, 3.0),
    );
    b.publish(art, at, "fieldstone_face", 1.6)
}

/// Boards on a ring of joists. What one stands on is the same shape as what is
/// drawn, drum and poles included, all in one body: it carries whoever is on
/// it, and nothing of it stands in a rider's way.
fn deck(art: &mut Art, at: Place) -> EngineResult<()> {
    let mut boards = Mesh::new();
    let mut solid = Mesh::new();
    let sides = 48;
    turned(
        &mut solid,
        Vec3::Y * (DECK - 0.12),
        [(0., EDGE, 0.), (0.12, EDGE, 0.)],
        sides,
        cream(),
    )?;
    turned(
        &mut solid,
        Vec3::Y * DECK,
        [(-0.02, DRUM + 0.12, 0.), (2.6, DRUM + 0.05, 0.)],
        16,
        cream(),
    )?;
    let mut rng = solvane_areas::noise::Rng::new(0xDEC4);
    // Boards run round the drum in three rings, their ends staggered.
    for (ring, (r0, r1, n)) in [
        (DRUM - 0.1, 2.15, 14),
        (2.16, 3.42, 22),
        (3.43, EDGE - 0.02, 34),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..n {
            let (a0, a1) = (
                TAU * (i as f32 + 0.012) / n as f32,
                TAU * (i as f32 + 0.988) / n as f32,
            );
            let shade = rng.range([0.72, 1.]);
            let dye = rgb(
                (250. * shade) as u8,
                (232. * shade) as u8,
                (204. * shade) as u8,
            );
            let y = DECK - rng.range([0., 0.006]) - ring as f32 * 0.001;
            let p = |a: f32, r: f32, y: f32| Vec3::new(a.cos() * r, y, a.sin() * r);
            let steps = if n > 20 { 2 } else { 4 };
            for k in 0..steps {
                let t = |k: usize| a0 + (a1 - a0) * k as f32 / steps as f32;
                let (b0, b1) = (t(k), t(k + 1));
                let m = &Mat4::IDENTITY;
                quad(
                    &mut boards,
                    m,
                    [p(b0, r0, y), p(b1, r0, y), p(b1, r1, y), p(b0, r1, y)],
                    Vec3::Y,
                    dye,
                )?;
                quad(
                    &mut boards,
                    m,
                    [
                        p(b0, r1, y),
                        p(b1, r1, y),
                        p(b1, r1, y - 0.07),
                        p(b0, r1, y - 0.07),
                    ],
                    p((b0 + b1) * 0.5, 1., 0.),
                    dye,
                )?;
                quad(
                    &mut boards,
                    m,
                    [
                        p(b0, r0, y),
                        p(b1, r0, y),
                        p(b1, r0, y - 0.07),
                        p(b0, r0, y - 0.07),
                    ],
                    -p((b0 + b1) * 0.5, 1., 0.),
                    dye,
                )?;
            }
            for (a, side) in [(a0, -1.), (a1, 1.)] {
                let want = Vec3::new(-a.sin(), 0., a.cos()) * side;
                quad(
                    &mut boards,
                    &Mat4::IDENTITY,
                    [
                        p(a, r0, y),
                        p(a, r1, y),
                        p(a, r1, y - 0.07),
                        p(a, r0, y - 0.07),
                    ],
                    want,
                    dye,
                )?;
            }
        }
    }
    for i in 0..12 {
        let (s, c) = (TAU * i as f32 / 12.).sin_cos();
        let d = Vec3::new(c, 0., s);
        beam(
            &mut boards,
            d * 0.6 + Vec3::Y * (DECK - 0.15),
            d * (EDGE - 0.12) + Vec3::Y * (DECK - 0.15),
            0.13,
            rgb(128, 112, 96),
        )?;
    }
    engine::texgen::layer(engine::texgen::MedievalLayer::Oak).apply_triplanar(&mut boards)?;
    art.ride(
        boards,
        solid,
        at,
        Motion::Timed(turning_round, TURN_S as f32),
    )
}

/// Painted boards round the deck's edge, worn where feet go.
fn rim(paint: &mut Mesh) -> EngineResult<()> {
    let n = 96;
    let r = EDGE - 0.008;
    let p = |i: usize, y: f32| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        Vec3::new(c * r, y, s * r)
    };
    for i in 0..n {
        let dye = if i % 8 < 4 { red() } else { cream() };
        let worn = crate::dungeon::landmarks::forms::dimmed(
            dye,
            0.8 + 0.2 * (((i / 2) * 5 % 7) as f32 / 6.),
        );
        let (low, high) = (DECK - 0.2, DECK - 0.014);
        quad(
            paint,
            &Mat4::IDENTITY,
            [p(i, low), p(i + 1, low), p(i + 1, high), p(i, high)],
            p(i, 0.) + p(i + 1, 0.),
            worn,
        )?;
    }
    Ok(())
}

/// The drum in the middle: twelve painted panels between gilded ribs, and a
/// flower on each.
fn drum(b: &mut Bench, paint: &mut Mesh) -> EngineResult<()> {
    let n = 12;
    let corner = |i: usize, r: f32, y: f32| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        Vec3::new(c * r, y, s * r)
    };
    let (low, high) = (DECK - 0.03, 2.75);
    for i in 0..n {
        let mid = (corner(i, 1., 0.) + corner(i + 1, 1., 0.)).normalize();
        let dye = [red(), cream(), green(), cream()][i % 4];
        let face = [
            corner(i, DRUM, low),
            corner(i + 1, DRUM, low),
            corner(i + 1, DRUM, high),
            corner(i, DRUM, high),
        ];
        quad(paint, &Mat4::IDENTITY, face, mid, dye)?;
        beam(
            &mut b.alloy,
            corner(i, DRUM, low),
            corner(i, DRUM, high),
            0.07,
            ochre(),
        )?;
        let ink = if i % 2 == 0 {
            cream()
        } else {
            [red(), green()][(i / 2) % 2]
        };
        let side = Vec3::Y.cross(mid);
        let heart = mid * (DRUM * (TAU / 2. / n as f32).cos() + 0.012);
        for (y, size) in [(0.95, 0.075), (1.62, 0.1), (2.28, 0.075)] {
            let p = heart + Vec3::Y * y;
            for k in 0..6 {
                let (s, c) = (TAU * k as f32 / 6.).sin_cos();
                boss(
                    paint,
                    p + (side * c + Vec3::Y * s) * size * 0.95,
                    size * 0.5,
                    ink,
                )?;
            }
            boss(&mut b.brass, p + mid * 0.01, size * 0.48, brass())?;
        }
    }
    for (y, r) in [(low, 0.14), (0.62, 0.03), (2.55, 0.03), (2.75, 0.13)] {
        turned(
            &mut b.alloy,
            Vec3::Y * y,
            [
                (0., DRUM + r * 0.6, 0.),
                (0.03, DRUM + r, 0.),
                (0.09, DRUM + r, 0.),
                (0.12, DRUM + r * 0.6, 0.),
            ],
            24,
            ochre(),
        )?;
    }
    // Over the drum the mast goes on, striped like a barber's pole: the
    // strips of its faces wind up it, so the stripes' edges are straight.
    let rows = 14;
    let mast = |k: usize, i: usize| {
        let t = k as f32 / rows as f32;
        let a = TAU * (i as f32 / 16. + 0.75 * t);
        let r = 0.42 - 0.2 * t;
        Vec3::new(
            a.cos() * r,
            high + 0.1 + (PEAK - 0.2 - high) * t,
            a.sin() * r,
        )
    };
    for k in 0..rows {
        for i in 0..16 {
            let p = [
                mast(k, i),
                mast(k, i + 1),
                mast(k + 1, i + 1),
                mast(k + 1, i),
            ];
            let out = (p[0] + p[2]) * Vec3::new(1., 0., 1.);
            quad(
                paint,
                &Mat4::IDENTITY,
                p,
                out,
                if i % 4 < 2 { red() } else { cream() },
            )?;
        }
    }
    Ok(())
}

/// A twisted brass pole through every saddle, and plain ones to hold on to.
fn poles(b: &mut Bench) -> EngineResult<()> {
    for i in 0..HERD.len() * 2 {
        let (s, c) = (TAU * i as f32 / (HERD.len() * 2) as f32).sin_cos();
        let foot =
            Vec3::new(c, 0., s) * if i % 2 == 0 { RING } else { EDGE - 0.32 } + Vec3::Y * DECK;
        let tall = EAVES + 0.12 - DECK;
        if i % 2 == 0 {
            twisted(&mut b.brass, foot, tall)?;
        } else {
            turned(
                &mut b.brass,
                foot,
                [(0., 0.02, 0.), (tall, 0.02, 0.)],
                8,
                brass(),
            )?;
        }
        turned(
            &mut b.brass,
            foot,
            [
                (0., 0.09, 0.),
                (0.02, 0.09, 0.),
                (0.05, 0.045, 0.),
                (0.08, 0.026, 0.),
            ],
            12,
            brass(),
        )?;
        boss(&mut b.brass, foot + Vec3::Y * 1.3, 0.042, brass())?;
    }
    Ok(())
}

/// A brass pole with four rounded strands, wound like a stick of barley sugar.
fn twisted(m: &mut Mesh, foot: Vec3, tall: f32) -> EngineResult<()> {
    let (sides, rows) = (12, (tall / 0.045).ceil() as usize);
    let at = |k: usize, i: usize| {
        let y = tall * k as f32 / rows as f32;
        // One corner in three lies in the groove between two strands.
        let r = if i % 3 == 0 { 0.024 } else { 0.034 };
        let (s, c) = (TAU * i as f32 / sides as f32 + y * TAU / 0.62).sin_cos();
        foot + Vec3::new(c * r, y, s * r)
    };
    for k in 0..rows {
        for i in 0..sides {
            let p = [at(k, i), at(k, i + 1), at(k + 1, i + 1), at(k + 1, i)];
            quad(
                m,
                &Mat4::IDENTITY,
                p,
                (p[0] + p[2]) * 0.5 - foot.with_y((p[0].y + p[2].y) * 0.5),
                brass(),
            )?;
        }
    }
    Ok(())
}

/// A gilded sun on every other stripe of the hem.
fn suns(b: &mut Bench) -> EngineResult<()> {
    for i in 0..STRIPES / 2 {
        let (s, c) = (TAU * (i as f32 + 0.25) / (STRIPES / 2) as f32).sin_cos();
        let out = Vec3::new(c, 0., s);
        let side = Vec3::Y.cross(out);
        let heart = out * (BROAD + 0.06) + Vec3::Y * (EAVES - 0.1);
        for k in 0..12 {
            let (s, c) = (TAU * k as f32 / 12.).sin_cos();
            let ray = side * c + Vec3::Y * s;
            let long = if k % 2 == 0 { 0.25 } else { 0.19 };
            super::super::beam(
                &mut b.alloy,
                heart + ray * 0.09,
                heart + ray * long,
                0.03,
                ochre(),
            )?;
        }
        boss(&mut b.alloy, heart, 0.125, ochre())?;
    }
    Ok(())
}

/// Striped canvas that sags between its ribs, a scalloped hem, and the ribs.
fn canopy(b: &mut Bench, cloth: &mut Mesh) -> EngineResult<()> {
    let rows = 6;
    let around = STRIPES * 2;
    let sheet = |i: usize, k: usize| {
        let t = k as f32 / rows as f32;
        let (s, c) = (TAU * i as f32 / around as f32).sin_cos();
        // Between two ribs the canvas hangs a little lower.
        let slack = if i % 4 == 2 {
            1.
        } else if i % 2 == 1 {
            0.72
        } else {
            0.
        };
        let hang = 0.1 * slack * (t * std::f32::consts::PI).sin().max(0.35 * t);
        let r = 0.24 + (BROAD - 0.24) * t;
        // Steep at the peak, flatter at the eaves.
        let y = EAVES + (PEAK - EAVES) * (1. - t).powf(1.35) - hang;
        Vec3::new(c * r, y, s * r)
    };
    let mut fold = |p: [Vec3; 4], out: Vec3, dye: Color| -> EngineResult<()> {
        quad(cloth, &Mat4::IDENTITY, p, out, dye)?;
        let inside = p.map(|q| q - out.normalize() * 0.012);
        quad(
            cloth,
            &Mat4::IDENTITY,
            inside,
            -out,
            crate::dungeon::landmarks::forms::dimmed(dye, 0.8),
        )
    };
    for i in 0..around {
        let stripe = (i / 2) % 2;
        let worn = 0.86 + 0.14 * ((i * 7 % 11) as f32 / 10.);
        let dye = crate::dungeon::landmarks::forms::dimmed([red(), cream()][stripe], worn);
        for k in 0..rows {
            let p = [
                sheet(i, k),
                sheet(i + 1, k),
                sheet(i + 1, k + 1),
                sheet(i, k + 1),
            ];
            let out = (p[1] - p[0]).cross(p[3] - p[0]);
            // Rain carries the dirt down to the eaves.
            let dirt = 1. - 0.16 * (k as f32 / rows as f32).powi(2);
            fold(
                p,
                if out.y > 0. { out } else { -out },
                crate::dungeon::landmarks::forms::dimmed(dye, dirt),
            )?;
        }
        // The hem, in the other colour: one scallop to a stripe.
        let other = crate::dungeon::landmarks::forms::dimmed([cream(), red()][stripe], worn);
        let (a, z) = (sheet(i, rows), sheet(i + 1, rows));
        let deep = |i: usize| Vec3::Y * if i % 2 == 1 { 0.44 } else { 0.26 };
        let out = (a + z) * Vec3::new(1., 0., 1.);
        let lift = out.normalize() * 0.03;
        fold(
            [
                a + lift,
                z + lift,
                z + lift - deep(i + 1),
                a + lift - deep(i),
            ],
            out,
            other,
        )?;
        super::super::beam(&mut b.alloy, a + lift * 1.6, z + lift * 1.6, 0.05, ochre())?;
    }
    for i in 0..STRIPES / 2 {
        let (s, c) = (TAU * i as f32 / (STRIPES / 2) as f32).sin_cos();
        let d = Vec3::new(c, 0., s);
        b.timber(
            d * 0.3 + Vec3::Y * (EAVES + 0.17),
            d * (BROAD - 0.06) + Vec3::Y * (EAVES - 0.09),
            0.075,
            oak(),
        )?;
        b.timber(
            d * 0.34 + Vec3::Y * (PEAK - 0.72),
            d * 2.5 + Vec3::Y * (EAVES + 0.12),
            0.06,
            oak(),
        )?;
    }
    hoop(
        &mut b.alloy,
        Vec3::Y * (EAVES + 0.08),
        Vec3::X,
        Vec3::Z,
        RING,
        0.05,
        iron(),
    )?;
    let cap = Vec3::Y * (PEAK - 0.06);
    turned(
        &mut b.brass,
        cap,
        [
            (0., 0.3, 0.),
            (0.06, 0.32, 0.),
            (0.14, 0.12, 0.),
            (0.3, 0.08, 0.),
            (0.42, 0.17, 0.),
            (0.54, 0.15, 0.),
            (0.68, 0.03, 0.),
            (0.95, 0.012, 0.),
        ],
        18,
        brass(),
    )?;
    Ok(())
}

/// Bunting from rib to rib, and four lanterns round the drum.
fn garlands(b: &mut Bench, cloth: &mut Mesh) -> EngineResult<()> {
    let dyes = [ochre(), green(), rgb(70, 104, 140), cream(), red()];
    let n = 12;
    for i in 0..n {
        let end = |i: usize| {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            Vec3::new(c * (EDGE - 0.32), EAVES - 0.32, s * (EDGE - 0.32))
        };
        let (a, z) = (end(i), end(i + 1));
        let hang = |t: f32| a.lerp(z, t) - Vec3::Y * 0.34 * (1. - (2. * t - 1.).powi(2));
        let flags = 7;
        for k in 0..flags {
            let (p, q) = (
                hang(k as f32 / flags as f32),
                hang((k + 1) as f32 / flags as f32),
            );
            super::super::beam(&mut b.coal, p, q, 0.012, rgb(120, 104, 84))?;
            let (l, r) = (p.lerp(q, 0.12), p.lerp(q, 0.88));
            let tip = (l + r) * 0.5 - Vec3::Y * 0.27 + p.normalize() * 0.03;
            let out = p * Vec3::new(1., 0., 1.);
            let dye = dyes[(i * 3 + k) % dyes.len()];
            for (side, off) in [(1., 0.004), (-1., -0.004)] {
                let o = out.normalize() * off;
                let points = [l + o, r + o, tip + o];
                let turned = (points[1] - points[0])
                    .cross(points[2] - points[0])
                    .dot(out)
                    * side
                    < 0.;
                let order = if turned { [0, 2, 1] } else { [0, 1, 2] };
                let mut ids = Vec::with_capacity(3);
                for j in order {
                    let id = cloth.add_point(points[j])?;
                    cloth.set_point_color(id, dye)?;
                    ids.push(id);
                }
                cloth.add_triangle(ids[0], ids[1], ids[2])?;
            }
        }
    }
    for p in LAMPS {
        b.lantern_shape(p)?;
        super::super::beam(
            &mut b.alloy,
            p + Vec3::Y * 0.47,
            p + Vec3::Y * 0.74,
            0.018,
            iron(),
        )?;
    }
    Ok(())
}

fn herd(art: &mut Art, at: Place) -> EngineResult<()> {
    let root = crate::pockets::props_dir();
    for (i, (name, up)) in HERD.into_iter().enumerate() {
        let mesh = crate::material_assets::mesh(
            root.join(format!("carousel/prop_carousel_{name}.glb")),
            &root,
        )?;
        let a = TAU * i as f32 / HERD.len() as f32;
        let out = Vec3::new(a.cos(), 0., a.sin());
        // It faces the way the deck turns.
        let ahead = Vec3::Y.cross(out);
        let mut spot =
            super::super::machines::facing(at, out * RING + Vec3::Y * (DECK + up), ahead);
        spot.scale = 1.;
        art.animate(mesh, spot, Motion::Timed(galloping, i as f32 * 0.37));
    }
    Ok(())
}

/// An animal goes round with the deck and up and down on its pole. It stands
/// square to the line from the middle, so its own heading says where that is.
fn galloping(mut at: Place, now: Moment, beat: f32) -> Place {
    let outward = |yaw: f32| Quat::from_rotation_y(yaw.to_radians()) * -Vec3::X;
    let middle = at.position - outward(at.yaw_degrees) * RING;
    at.yaw_degrees += 360. * now.cycle(TURN_S);
    at.position = middle + outward(at.yaw_degrees) * RING;
    let t = TAU * (now.cycle(TURN_S / 7.) + beat);
    at.position.y += 0.17 * t.sin();
    at.pitch_degrees += 4. * t.cos();
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_animal_keeps_to_its_pole_all_the_way_round() {
        let middle = Place::new(615., 20., -1326.).with_yaw_deg(31.);
        let ahead = Vec3::Y.cross(Vec3::X);
        let spot = super::super::super::machines::facing(middle, Vec3::X * RING, ahead);
        for s in [0., 3.1, 11., 25.9] {
            let now = Moment {
                hours: 12.,
                seconds: s,
                ..Moment::default()
            };
            let deck = turning_round(middle, now, TURN_S as f32);
            let pole = deck.to_matrix().transform_point3(Vec3::X * RING);
            let animal = galloping(spot, now, 0.4).position;
            assert!(
                flat::dist(pole, animal) < 0.01,
                "after {s} s: {pole} and {animal}"
            );
            assert!((pole.y - animal.y).abs() < 0.2);
        }
    }

    /// Whoever steps on the deck goes round with it, and nothing on it stops it.
    #[test]
    #[ignore = "slow: loads six animals and rides half a turn"]
    fn a_rider_goes_round_with_the_deck() {
        let mut world = World::new();
        let mut ride =
            crate::towns::Sight::spawn(&mut world, "merry_go_round", Place::default()).unwrap();
        let start = Vec3::new(2.3, DECK + 0.1, 0.);
        let rider = world.spawn_pivot(Place::new(start.x, start.y, start.z));
        world.add_character(rider, Character::default()).unwrap();
        let mut feet = vec![];
        for tick in 0..60 * 14 {
            let seconds = f64::from(tick) / 60.;
            ride.tick(
                &mut world,
                1. / 60.,
                1.,
                Moment {
                    hours: 12.,
                    seconds,
                    ..Moment::default()
                },
            )
            .unwrap();
            world.tick_physics(1. / 60.);
            feet.push(world.world_transform(rider).unwrap().w_axis.truncate());
        }
        let last = feet[feet.len() - 1];
        assert!((last.y - DECK).abs() < 0.05, "still on the deck: {last}");
        let r = |p: Vec3| p.x.hypot(p.z);
        assert!(
            (r(last) - r(feet[60])).abs() < 0.12,
            "no slipping off: {} to {}",
            feet[60],
            last
        );
        // Fourteen seconds are a little over half a turn.
        assert!(last.x < -1.9, "carried to the other side: {last}");
    }
}
