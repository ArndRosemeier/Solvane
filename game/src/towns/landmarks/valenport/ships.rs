//! Merchantmen taking on cargo or anchored out in the roads.
//! The harbour planner owns the waterline, piers and berths.

use super::{beam, gold, quad, Art};
use engine::prelude::*;
use engine::settlement::harbour::{pier_dist, HarbourPlan, Pier};
use engine::settlement::town::{Fixture, TownPlan};
use solvane_areas::continent::Continent;
use solvane_base::flat;

mod quay;

const LENGTH: f32 = 26.;
const BEAM: f32 = 5.6;
const DRAFT: f32 = 1.65;

/// What of a hull stops a swimmer, in its own metres: middles and half
/// extents, each box up to its deck.
pub(crate) const HULL_SOLIDS: [(Vec3, Vec3); 4] = [
    hold(-9., 2., 3.8, 4.2),
    hold(-2.2, 2.7, 3.1, 2.3),
    hold(4., 2.55, 3.2, 2.3),
    hold(9.8, 1.42, 2.7, 3.35),
];

const fn hold(z: f32, w: f32, half_length: f32, deck: f32) -> (Vec3, Vec3) {
    (Vec3::new(0., (deck - DRAFT) * 0.5, z), Vec3::new(w, (deck + DRAFT) * 0.5, half_length))
}

/// Sample every hull section, including the shoulders on either side of
/// the keel. A centre-depth check alone can put a bow through the beach.
fn afloat(pose: Place, depth: impl Fn(f32, f32) -> f32) -> bool {
    let frame = pose.to_matrix();
    (-13..=13).step_by(2).all(|z| {
        [-BEAM / 2., 0., BEAM / 2.].into_iter().all(|x| {
            let at = frame.transform_point3(Vec3::new(x, 0., z as f32));
            depth(at.x, at.z) > (DRAFT + 0.3) * pose.scale
        })
    })
}

fn clear_of_quay(harbour: &HarbourPlan, x: f32, z: f32) -> bool {
    let far = |a: f64, b: f64, m: f64| (a - x as f64).hypot(b - z as f64) > m;
    harbour
        .piers
        .iter()
        .all(|p| pier_dist(p, x as f64, z as f64) > 0.55)
        && harbour.mole.chunks_exact(2).all(|p| far(p[0], p[1], 5.))
        && harbour.light.is_none_or(|p| far(p[0], p[1], 8.))
        && harbour.edge.chunks_exact(2).all(|p| far(p[0], p[1], 6.))
}

/// Include the bowsprit and yards in the separation of two hulls.
fn separated(p: Place, others: &[Place]) -> bool {
    others
        .iter()
        .all(|o| o.position.distance(p.position) > (o.scale + p.scale) * 18.)
}

fn pier_frame(p: &Pier) -> (Vec3, Vec3) {
    let head = Vec3::new(p.x1 as f32, p.deck_y as f32, p.z1 as f32);
    let out = Vec3::new((p.x1 - p.x0) as f32, 0., (p.z1 - p.z0) as f32).normalize_or(Vec3::Z);
    (head, out)
}

/// Start at the pier heads, then follow each approach out in short
/// intervals. A sandbar can separate a sheltered basin from deep water.
/// Test the same hull as for a berth and leave room for the hoist.
fn approaches(
    piers: &[Pier],
    sea: f32,
    ships: &mut Vec<Place>,
    depth: impl Fn(f32, f32) -> f32 + Copy,
) {
    for (i, p) in piers.iter().enumerate() {
        if ships.len() >= 3 {
            return;
        }
        let (head, out) = pier_frame(p);
        let side = Vec3::Y.cross(out);
        let scale = [1.11, 0.93, 1.04][i % 3];
        let turn = [-8., 12., -4.][i % 3];
        'lane: for step in 0..15 {
            let away = step as f32 * 6. - 8.;
            for across in [10., -10.] {
                let at = head + out * away + side * across;
                let pose = Place::new(at.x, sea, at.z)
                    .with_scale(scale)
                    .with_yaw_deg(flat::yaw_of(out) + turn);
                if separated(pose, ships) && afloat(pose, depth) {
                    ships.push(pose);
                    break 'lane;
                }
            }
        }
    }
}

/// Where the ships lie, and how many of them at a pier (those come first).
pub(super) fn moorings(id: &str, plan: &TownPlan, land: &Continent) -> (Vec<Place>, usize) {
    let sea = land.map.frame.sea_level_m;
    let depth = |x, z| {
        // The estuary can be a few centimetres above sea level.
        // Match the drawn surface across the full ship and reject dry
        // samples and shallow riverbanks, even when below sea level.
        let Some(level) = land.water_level(x, z) else {
            return 0.;
        };
        if (level - sea).abs() > 0.07
            || plan
                .harbour
                .as_ref()
                .is_some_and(|h| !clear_of_quay(h, x, z))
        {
            return 0.;
        }
        sea.min(level) - land.height(x, z)
    };
    let mut moorings = Vec::new();
    if let Some(h) = &plan.harbour {
        let mut berths: Vec<_> = h.berths.iter().collect();
        berths.sort_by(|a, b| b.length.total_cmp(&a.length));
        for berth in berths {
            let pose = Place::new(berth.x as f32, sea, berth.z as f32)
                .with_yaw_deg(90. - berth.yaw.to_degrees() as f32)
                .with_scale((berth.length as f32 / LENGTH).min(1.));
            if pose.scale >= 0.64 && separated(pose, &moorings) && afloat(pose, depth) {
                moorings.push(pose);
                if moorings.len() == 2 {
                    break;
                }
            }
        }
    }
    let moored = moorings.len();
    if let Some(h) = &plan.harbour {
        approaches(&h.piers, sea, &mut moorings, depth);
    }
    // Head farther into the bay if the pier approaches are dry.
    if let Some(h) = land
        .map
        .places
        .iter()
        .find(|p| p.id == id)
        .and_then(|p| p.harbour.as_ref())
    {
        let out = Vec3::new(h.out[0], 0., h.out[1]).normalize_or(Vec3::Z);
        let coast = Vec3::new(h.at[0], sea, h.at[1]);
        'bay: for off in [140., 170., 200., 230.] {
            for (side, turn, scale) in [
                (-12., 35., 1.11),
                (35., -62., 0.93),
                (-65., -36., 1.02),
                (75., 63., 1.13),
            ] {
                if moorings.len() >= 3 {
                    break 'bay;
                }
                let at = coast + out * off + Vec3::Y.cross(out) * side;
                let pose = Place::new(at.x, sea, at.z)
                    .with_yaw_deg(flat::yaw_of(out) + turn)
                    .with_scale(scale);
                if separated(pose, &moorings) && afloat(pose, depth) {
                    moorings.push(pose);
                }
            }
        }
    }
    (moorings, moored)
}

pub(super) fn build(id: &str, plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    let (moorings, moored) = moorings(id, plan, land);
    if let Some(h) = &plan.harbour {
        wharf(h, &plan.fixtures, land, art)?;
    }
    for (i, p) in moorings.into_iter().enumerate() {
        let at_pier = i < moored;
        let (planks, canvas) = carrack(i, at_pier)?;
        super::add_oak(art, planks, p)?;
        art.add(canvas, p);
        // Keep the collider pose rigid. Scale the deck and keel once,
        // because art.solid takes half-extents in world metres.
        for (center, half) in HULL_SOLIDS {
            let rigid = Place {
                position: p.to_matrix().transform_point3(center),
                scale: 1.,
                ..p
            };
            art.solid(rigid, half * p.scale);
        }
    }
    Ok(())
}

/// Keep a clear gangway down the middle. Hoists, braced crates and their
/// colliders all use the same local pier frame (+Z points to the sea).
fn wharf(
    h: &HarbourPlan,
    fixtures: &[Fixture],
    land: &Continent,
    art: &mut Art,
) -> EngineResult<()> {
    let Some(first) = h.piers.first() else {
        return Ok(());
    };
    let origin = Place::new(first.x1 as f32, first.deck_y as f32, first.z1 as f32);
    let mut oak = Mesh::new();
    let mut fittings = Mesh::new();
    // The oak texture supplies the brown. Use lighter stains on the mapped
    // wood, retaining the full paint colours on the untextured bindings.
    let dark = rgb(156, 134, 116);
    let tan = rgb(247, 220, 181);
    let rope = rgb(70, 50, 37);
    let brass = rgb(221, 162, 71);
    quay::dress(h, fixtures, origin.position, &mut oak, &mut fittings)?;
    for (i, p) in h.piers.iter().enumerate() {
        let (head, out) = pier_frame(p);
        // The coastal pad can rise above the deck toward one pier's tip.
        // Never set cargo below terrain or suspend a sling over a bank.
        if land.height(head.x, head.z) >= head.y
            || p.half < 2.
            || (p.x1 - p.x0).hypot(p.z1 - p.z0) < 19.
        {
            continue;
        }
        let side = if i % 2 == 0 { 1. } else { -1. };
        let yaw = out.x.atan2(out.z);
        let edge = Vec3::Y.cross(out) * side;
        let here =
            |x: f32, y: f32, z: f32| head - origin.position + out * z + edge * x + Vec3::Y * y;
        let solid = |x, y, z, half: Vec3| {
            (
                Place {
                    position: origin.position + here(x, y, z),
                    ..Place::default()
                }
                .with_yaw_deg(yaw.to_degrees()),
                half,
            )
        };
        let frame = |x, y, z| Mat4::from_translation(here(x, y, z)) * Mat4::from_rotation_y(yaw);
        if let Some(top) = h.floor((p.x0 + p.x1) * 0.5, (p.z0 + p.z1) * 0.5) {
            quay::seams(&mut fittings, p, frame(0., top as f32 - head.y, 0.))?;
        }
        let deck = p.half as f32 - 0.8;
        let box_at = |wood: &mut Mesh, metal: &mut Mesh, x, y, z, c| -> EngineResult<()> {
            super::add_box(wood, &frame(x, y, z), Vec3::new(0.94, 0.94, 0.94), c)?;
            for d in [-0.39_f32, 0.39] {
                super::add_box(
                    metal,
                    &frame(x + d, y - 0.014, z),
                    Vec3::new(0.08, 0.97, 0.982),
                    rgb(89, 52, 36),
                )?;
                super::add_box(
                    metal,
                    &frame(x, y + d + 0.43, z),
                    Vec3::new(0.996, 0.06, 0.996),
                    rgb(183, 125, 65),
                )?;
                let k = d.signum() * 0.49;
                beam(
                    wood,
                    here(x + k, y + 0.05, z - 0.4),
                    here(x + k, y + 0.89, z + 0.4),
                    0.065,
                    tan,
                )?;
            }
            Ok(())
        };
        for (z, layers) in [(-6.5, 1), (-7.55, 2), (-8.6, 1), (-14., 1)] {
            for j in 0..layers {
                let c = if j == 0 {
                    rgb(212, 181, 154)
                } else {
                    rgb(255, 238, 204)
                };
                box_at(&mut oak, &mut fittings, deck, 0.02 + j as f32 * 0.98, z, c)?;
            }
            let hh = layers as f32 * 0.49;
            let (at, half) = solid(deck, hh, z, Vec3::new(0.5, hh, 0.5));
            art.solid(at, half);
        }
        // A timber gin at the end of the pier, with crossed stays and a
        // brass-bound tackle carrying a sling over the water.
        let post = |x: f32, y: f32, z: f32| here(deck + x, y, -3.6 + z);
        for d in [-0.55, 0.55] {
            beam(&mut oak, post(0., 0., d), post(0., 5.3, d), 0.33, dark)?;
            beam(&mut oak, post(0., 0., d * 3.), post(0., 2.8, d), 0.23, tan)?;
            beam(&mut oak, post(0., 3.1, d), post(2.26, 5.25, 0.), 0.22, dark)?;
            beam(
                &mut fittings,
                post(0., 0.38, d * 3.),
                post(0., 6.4, 0.),
                0.072,
                rope,
            )?;
        }
        beam(&mut oak, post(0., 4.7, 0.), post(0., 6.72, 0.), 0.43, tan)?;
        beam(
            &mut oak,
            post(-0.49, 4.59, 0.),
            post(3.55, 5.63, 0.),
            0.33,
            tan,
        )?;
        beam(
            &mut oak,
            post(0., 4.68, -0.83),
            post(0., 4.68, 0.83),
            0.32,
            dark,
        )?;
        beam(
            &mut fittings,
            post(0., 6.4, 0.),
            post(3.45, 5.63, 0.),
            0.075,
            rope,
        )?;
        for y in [4.23, 5.1, 6.51] {
            super::add_box(
                &mut fittings,
                &frame(deck, y, -3.6),
                Vec3::new(0.5, 0.19, if y > 6. { 0.5 } else { 1.52 }),
                brass,
            )?;
        }
        for d in [-0.1, 0.1] {
            beam(
                &mut fittings,
                post(3.38, 5.63, d),
                post(3.38, 3.54, d),
                0.065,
                rope,
            )?;
            for s in [-0.44, 0.44] {
                beam(
                    &mut fittings,
                    post(3.38, 3.54, d),
                    post(3.38 + s, 2.66, d * 4.4),
                    0.05,
                    rope,
                )?;
            }
        }
        super::add_box(
            &mut fittings,
            &frame(deck + 3.38, 3.33, -3.6),
            Vec3::new(0.31, 0.43, 0.32),
            brass,
        )?;
        box_at(&mut oak, &mut fittings, deck + 3.38, 1.71, -3.6, tan)?;
        let (at, half) = solid(deck, 2.4, -3.6, Vec3::new(0.25, 2.4, 1.76));
        art.solid(at, half);
    }
    super::add_oak(art, oak, origin)?;
    if fittings.point_count() != 0 {
        art.add(fittings, origin);
    }
    Ok(())
}

// Lengthwise stations from transom to bow. Each has a half beam and a
// sheer height. They control the planking, deck, wale, rail and stanchions.
const STATIONS: [(f32, f32, f32); 10] = [
    (-13., 1.73, 3.6),
    (-11., 2.16, 3.2),
    (-8., 2.51, 2.8),
    (-5., 2.72, 2.39),
    (0., 2.8, 2.27),
    (4., 2.71, 2.32),
    (7., 2.39, 2.54),
    (9.8, 1.77, 2.94),
    (11.8, 0.93, 3.26),
    (13., 0.09, 3.68),
];

// Keep the same authored, hard face normals as the hull and rigging.
fn block(
    mesh: &mut Mesh,
    center: (f32, f32, f32),
    extent: (f32, f32, f32),
    color: Color,
) -> EngineResult<()> {
    let foot = Vec3::from(center) - Vec3::Y * (0.5 * extent.1);
    super::add_box(
        mesh,
        &Mat4::from_translation(foot),
        Vec3::from(extent),
        color,
    )
}

/// The paint of the travelling merchant ship; the harbours' own come before it.
pub(crate) const FAR_SHORE: usize = 3;

/// A merchantman by herself: her planks, and her rigging and canvas.
pub(crate) fn merchantman(furled: bool) -> EngineResult<(Mesh, Mesh)> {
    let (mut planks, canvas) = carrack(FAR_SHORE, furled)?;
    super::finish_oak(&mut planks, &texture_layer(MedievalLayer::Oak))?;
    Ok((planks, canvas))
}

fn hull(m: &mut Mesh, trim: &mut Mesh, accent: Color) -> EngineResult<()> {
    let oak = rgb(198, 155, 124);
    let dark = rgb(120, 108, 99);
    let bands = [
        (-DRAFT, 0.06),
        (-0.9, 0.6),
        (-0.25, 0.83),
        (0.14, 0.93),
        (0.33, 0.97),
        (0.56, 1.),
        (0.7, 1.),
        (0.84, 0.98),
        (1., 1.),
    ];
    let point =
        |p: Vec3, (f, w): (f32, f32)| Vec3::new(p.x * w, if f > 0. { f * p.y } else { f }, p.z);
    for stations in STATIONS.windows(2) {
        let [(z0, x0, y0), (z1, x1, y1)] = [stations[0], stations[1]];
        let v = Vec3::new;
        quad(
            m,
            &Mat4::IDENTITY,
            [v(-x0, y0, z0), v(x0, y0, z0), v(x1, y1, z1), v(-x1, y1, z1)],
            Vec3::Y,
            rgb(247, 233, 202),
        )?;
        for s in [-1., 1.] {
            let a = v(x0 * s, y0, z0);
            let b = v(x1 * s, y1, z1);
            // Narrow clinker strakes under the water, broad wales and
            // alternating boards at the bulwark.
            for (i, pair) in bands.windows(2).enumerate() {
                let a0 = point(a, pair[0]);
                let b0 = point(b, pair[0]);
                let a1 = point(a, pair[1]);
                let b1 = point(b, pair[1]);
                let c = match i {
                    0 | 1 | 5 => dark,
                    6 => accent,
                    _ => oak.lerp(rgb(252, 205, 157), (i % 3) as f32 * 0.19),
                };
                let n = (b0 - a0).cross(a1 - a0).normalize_or(Vec3::X);
                quad(
                    m,
                    &Mat4::IDENTITY,
                    [a0, b0, b1, a1],
                    n * n.x.signum() * s,
                    c,
                )?;
                if i == 4 || i == 6 {
                    beam(trim, a1, b1, 0.107, gold())?;
                }
            }
            beam(m, a, b, 0.19, dark)?;
            beam(m, a + Vec3::Y * 0.82, b + Vec3::Y * 0.82, 0.11, oak)?;
            let posts = ((z1 - z0) / 0.88).ceil() as usize;
            for k in 0..posts {
                let p = a.lerp(b, k as f32 / posts as f32);
                beam(m, p, p + Vec3::Y * 0.83, 0.09, dark)?;
            }
        }
    }
    for pair in STATIONS.windows(2) {
        let keel = |j: usize, s: f32| Vec3::new(pair[j].1 * s * 0.06, -DRAFT, pair[j].0);
        quad(
            m,
            &Mat4::IDENTITY,
            [keel(0, -1.), keel(0, 1.), keel(1, 1.), keel(1, -1.)],
            -Vec3::Y,
            dark,
        )?;
    }
    // Stern gallery with a row of gold-framed windows and a projecting
    // cornice. The foredeck carries the bowsprit and stays.
    for &(z, w, h) in &[STATIONS[0], STATIONS[STATIONS.len() - 1]] {
        for pair in bands.windows(2) {
            let at = |s: f32, j: usize| point(Vec3::new(w * s, h, z), pair[j]);
            quad(
                m,
                &Mat4::IDENTITY,
                [at(-1., 0), at(1., 0), at(1., 1), at(-1., 1)],
                Vec3::Z * z.signum(),
                oak,
            )?;
        }
    }
    block(m, (0., 3.68, -10.65), (3.8, 1.89, 4.6), oak)?;
    block(m, (0., 4.69, -10.65), (4.13, 0.2, 4.84), dark)?;
    for i in -2..=2 {
        let x = i as f32 * 0.68;
        block(trim, (x, 4., -13.), (0.59, 0.85, 0.13), gold())?;
        block(trim, (x, 4., -13.08), (0.47, 0.71, 0.06), rgb(53, 76, 80))?;
    }
    for s in [-1., 1.] {
        for j in 0..4 {
            block(
                trim,
                (s * 1.91, 4., -12.31 + j as f32 * 1.14),
                (0.11, 0.64, 0.56),
                rgb(44, 55, 61),
            )?;
        }
    }
    beam(
        m,
        Vec3::new(0., 3., 9.),
        Vec3::new(0., 6.1, 17.4),
        0.24,
        oak,
    )?;
    Ok(())
}

/// Each course billows between its head and clews. The extra sampling
/// across the cloth catches the lighter seams and the curve in the hem.
fn sail(
    m: &mut Mesh,
    yard: Vec3,
    span: f32,
    drop: f32,
    furled: bool,
    dyes: [Color; 10],
) -> EngineResult<()> {
    let v = Vec3::new;
    let point = |u: f32, t: f32| {
        let billow = (std::f32::consts::PI * t).sin();
        let arch = 1. - u * u;
        let width = span * (0.89 + 0.11 * t);
        let y = if furled {
            -0.5 * t * (1. + 0.26 * (u * 11.).cos())
        } else {
            -drop * t + 0.13 * drop * arch * t * t
        };
        let z = if furled {
            0.24 * billow
        } else {
            drop * billow * (0.15 + 0.16 * arch) + 0.27 * arch * t
        };
        yard + v(u * width, y, z + 0.072)
    };
    let rows = if furled { 2 } else { 5 };
    for i in 0..10 {
        let a = i as f32 * 0.2 - 1.;
        for j in 0..rows {
            let b = j as f32 / rows as f32;
            let c = (j + 1) as f32 / rows as f32;
            let p = [
                point(a, b),
                point(a + 0.2, b),
                point(a + 0.2, c),
                point(a, c),
            ];
            let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Z);
            for normal in [n, -n] {
                quad(m, &Mat4::IDENTITY, p, normal, dyes[i])?;
            }
        }
    }
    Ok(())
}

/// The breadths of a sail from one side to the other: white with the owner's
/// colour at the edges, or the broad stripes of the far shore, sun-bleached
/// and patched.
fn breadths(i: usize, accent: Color) -> [Color; 10] {
    if i == FAR_SHORE {
        let (teal, ochre) = (rgb(38, 108, 106), rgb(204, 146, 64));
        let old = |c: Color, t| c.lerp(rgb(206, 188, 150), t);
        return [
            old(ochre, 0.1), old(teal, 0.05), old(teal, 0.16), old(ochre, 0.), rgb(158, 104, 56),
            old(teal, 0.1), old(teal, 0.), old(ochre, 0.18), old(ochre, 0.05), old(teal, 0.12),
        ];
    }
    let (sand, pale, white) = (rgb(227, 195, 132), rgb(243, 224, 182), rgb(255, 244, 215));
    [accent, sand, pale, white, pale, white, pale, white, sand, accent]
}

fn carrack(i: usize, at_pier: bool) -> EngineResult<(Mesh, Mesh)> {
    let mut m = Mesh::new();
    let mut trim = Mesh::new();
    let accent = [rgb(39, 81, 120), rgb(155, 52, 36), rgb(38, 99, 96), rgb(44, 78, 82)][i];
    hull(&mut m, &mut trim, accent)?;
    let v = Vec3::new;
    let dark = rgb(67, 49, 32);
    let wood = rgb(227, 188, 143);
    let mut previous = v(0., 4.7, -12.7);
    for (z, h, w) in [(-7.3, 13.2, 3.3), (-1.6, 22., 5.6), (6., 17.3, 4.)] {
        let top = v(0., h, z);
        beam(&mut m, v(0., 1.9, z), top, 0.28, wood)?;
        let head = top - Vec3::Y * 0.52;
        beam(&mut trim, previous, head, 0.067, dark)?;
        previous = head;
        block(&mut m, (0., h * 0.68, z), (1.4, 0.68, 1.42), dark)?;
        block(
            &mut trim,
            (0., h * 0.68 + 0.33, z),
            (1.56, 0.16, 1.53),
            gold(),
        )?;
        for s in [-1., 1.] {
            for j in [-1., 0., 1.] {
                beam(
                    &mut trim,
                    v(s * 2.39, 2.52, z + j),
                    v(s * 0.27, h * 0.68, z),
                    0.052,
                    dark,
                )?;
            }
        }
        for (height, span, drop) in [(0.65, w, h * 0.31), (0.89, w * 0.77, h * 0.19)] {
            let yard = v(0., h * height, z + 0.14);
            beam(
                &mut m,
                yard - Vec3::X * (span + 0.2),
                yard + Vec3::X * (span + 0.2),
                0.19,
                wood,
            )?;
            for s in [-1., 1.] {
                let tip = yard + Vec3::X * (span * s);
                beam(&mut trim, tip, yard + Vec3::Y * 2.1, 0.048, dark)?;
                if !at_pier {
                    beam(
                        &mut trim,
                        tip - Vec3::Y * drop,
                        v(s * 2., 2.55, z - 1.6),
                        0.052,
                        dark,
                    )?;
                }
            }
            sail(&mut trim, yard, span, drop, at_pier, breadths(i, accent))?;
        }
        // Long, forked city pennants. A shared breeze across all masts.
        block(&mut trim, (0., h - 0.18, z), (0.39, 0.26, 0.39), gold())?;
        let pennant = |u: f32, s: f32| {
            top + v(
                (u * 6.).sin() * 0.32,
                -0.83 + (1. - 0.5 * u) * s * 0.46 + 0.14 * (u * 7.).sin(),
                3.4 * u,
            )
        };
        for s in [-1., 1.] {
            for j in 0..5 {
                let u = j as f32 / 5.;
                let end = if j == 4 { 0.84 } else { u + 0.2 };
                let p = [
                    pennant(u, 0.),
                    pennant(u, s),
                    pennant(u + 0.2, s),
                    pennant(end, 0.),
                ];
                for n in [Vec3::X, -Vec3::X] {
                    quad(
                        &mut trim,
                        &Mat4::IDENTITY,
                        p,
                        n,
                        if j == 0 { gold() } else { accent },
                    )?;
                }
            }
        }
    }
    beam(&mut trim, previous, v(0., 6.1, 17.4), 0.068, dark)?;
    Ok((m, trim))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_search_reaches_depth_beyond_the_sandbar() {
        let piers = [0., 65., 130.].map(|x| Pier {
            x0: x,
            z0: -72.,
            x1: x,
            z1: 0.,
            half: 2.2,
            deck_y: 1.55,
        });
        let mut ships = Vec::new();
        let depth = |_: f32, z: f32| if z > 21. { 6. } else { 1. };
        approaches(&piers, 0., &mut ships, depth);
        assert_eq!(ships.len(), 3);
        for (i, p) in ships.iter().enumerate() {
            assert!(p.position.z > 21.);
            assert!(afloat(*p, depth));
            assert!(separated(*p, &ships[..i]));
        }
        let mut shallow = Vec::new();
        approaches(&piers, 0., &mut shallow, |_, _| 0.6);
        assert!(shallow.is_empty());
    }

    #[test]
    fn shoals_at_the_beam_and_crowded_berths_keep_a_ship_out() {
        let pose = Place::new(0., 0., 0.).with_yaw_deg(90.).with_scale(0.75);
        assert!(afloat(pose, |_, _| 1.5));
        assert!(!afloat(pose, |x, z| if x > 8.9 && z > 2. {
            0.5
        } else {
            10.
        }));
        assert!(!separated(pose, &[Place::new(0., 0., 30.)]));
        assert!(separated(pose, &[Place::new(0., 0., 32.)]));
    }
}
