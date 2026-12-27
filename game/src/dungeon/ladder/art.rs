//! Metal fittings are prepared with the other salt-weathered cave dressing.
//! A raised grating marks the storm drain. Inside the inn, the planked door
//! carries its brass bolt on the underside where the climber can reach it.
use super::{pose, Prepared, TownEntry, LID_HALF, RAIL_INSET};
use crate::dungeon::{bad, glow, underways, weather, Warren};
use engine::prelude::*;

fn rung_count(drop_m: f32) -> usize {
    (drop_m / 0.31).ceil() as usize
}

/// How far below the lip rung `i` (from the top) sits.
fn rung_depth(drop_m: f32, i: usize) -> f32 {
    (i as f32 + 0.6) * drop_m / rung_count(drop_m) as f32
}

/// How far below the lip the top rung sits: the highest hold.
pub(super) fn first_rung(drop_m: f32) -> f32 {
    rung_depth(drop_m, 0)
}

pub(in crate::dungeon) fn prepare(
    w: &Warren,
    e: &TownEntry,
    surfaces: &mut Vec<(PreparedMesh, Place)>,
    lamps: &mut Vec<Lamp>,
) -> EngineResult<Prepared> {
    if e.pin == "underways_sea_cave" {
        shelf_lights(w, surfaces, lamps)?;
    }
    let v = Vec3::new;
    let (w, d, h) = (e.width_m, e.depth_m, e.drop_m);
    let z = d * 0.5 - RAIL_INSET;
    let iron = rgb(74, 80, 83);
    let copper = rgb(191, 110, 53);
    let brass = rgb(248, 179, 78);
    let mut metal = Mesh::new();
    let mut cover = Mesh::new();
    let steps = rung_count(h);
    for i in 0..steps {
        let y = -rung_depth(h, i);
        let rung = Mesh::cylinder(
            v(0., y, z),
            Vec3::X,
            0.034,
            1.02,
            8,
            if i % 5 == 0 { brass } else { copper },
        )?;
        metal.append_translated(&rung, Vec3::ZERO)?;
    }
    for sign in [-1., 1.] {
        let x = sign * RAIL_X;
        metal.add_box(
            v(x, -h * 0.5, z),
            v(2. * RAIL_HALF.x, h, 2. * RAIL_HALF.z),
            iron,
        )?;
        for i in (0..steps).step_by(5) {
            let at = v(x, -rung_depth(h, i), z);
            metal.add_box(at + Vec3::Z * 0.1, v(0.14, 0.13, 0.33), copper)?;
            metal.add_box(at - Vec3::Z * 0.07, Vec3::splat(0.055), brass)?;
        }
        // The hinge plates and their rivets wrap both faces of the lid.
        metal.add_box(
            v(sign * (0.5 * w + 0.05), -0.035, 0.),
            v(0.12, 0.1, d + 0.2),
            iron,
        )?;
        metal.add_box(
            v(0., -0.035, sign * (0.5 * d + 0.05)),
            v(w, 0.12, 0.12),
            copper,
        )?;
        let strap = sign * 0.34 * d;
        // Stop the straps short of the end grain of the outer planks.
        cover.add_box(v(0., 0., strap), v(w - 0.02, 2. * LID_HALF, 0.14), iron)?;
        for j in -2..=2 {
            cover.add_box(
                v(j as f32 * w * 0.22, 0., strap),
                v(0.053, 0.15, 0.053),
                brass,
            )?;
        }
        let hinge = Mesh::cylinder(v(-0.5 * w, -0.04, strap), Vec3::Z, 0.092, 0.25, 10, copper)?;
        metal.append_translated(&hinge, Vec3::ZERO)?;
    }
    let inn = e.building.is_some();
    let bars = if inn { 8 } else { 14 };
    for i in 0..bars {
        // The grate's two outer bars are copper, with no iron core.
        if !inn && (i == 0 || i == bars - 1) {
            continue;
        }
        let x = ((i as f32 + 0.5) / bars as f32 - 0.5) * w;
        let width = if inn { w / bars as f32 - 0.004 } else { 0.075 };
        let tint = if inn {
            rgb(157 + (i % 3) * 11, 94, 48)
        } else {
            iron
        };
        cover.add_box(v(x, 0., 0.), v(width, 0.115, d), tint)?;
    }
    if inn {
        // A bolt across the bottom and a large pull, visible from below.
        cover.add_box(v(0.29 * w, -0.105, 0.), v(w * 0.42, 0.085, 0.10), brass)?;
        for x in [0.19, 0.37] {
            cover.add_box(v(x * w, -0.115, 0.), v(0.08, 0.13, 0.19), iron)?;
        }
        cover.add_box(v(0.29 * w, -0.19, 0.), v(0.065, 0.19, 0.065), brass)?;
        weather::wood().apply_triplanar(&mut cover)?;
    } else {
        for x in [-0.46, 0., 0.46] {
            cover.add_box(v(x * w, 0., 0.), v(0.12, 0.11, d), copper)?;
        }
        cover.add_box(Vec3::ZERO, v(w, 0.124, 0.11), iron)?;
        weather::metal().apply_triplanar(&mut cover)?;
    }
    // Keep at least one rung lamp visible through the longest climbs.
    let intervals = ((h - 3.65) / 15.).ceil().max(1.) as usize;
    for i in 0..=intervals {
        let y = -1.25 - (h - 3.65) * i as f32 / intervals as f32;
        let [collar, arm, cap, body] = rung_lamp(y, z);
        for (at, size) in [collar, arm, cap] {
            metal.add_box(at, size, iron)?;
        }
        metal.add_box(body.0, body.1, brass)?;
        // The flame shines out of the open front, toward the climber.
        let flame = body.0 - Vec3::Z * (body.1.z * 0.5 + 0.08);
        let p = pose(e, flame.x, flame.y, flame.z).position;
        lamps.push(Lamp::point(p, rung_light(), 11., 9.));
    }
    weather::metal().apply_triplanar(&mut metal)?;
    surfaces.push((metal.prepare(), pose(e, 0., 0., 0.)));
    Ok(Prepared {
        entry: e.clone(),
        cover: cover.prepare(),
        posts: posts(z)?.prepare(),
    })
}

/// An oil flame as the eye takes it, not the deep orange of a fire: a lamp
/// alone in a cave gives everything in it its colour.
fn rung_light() -> Color {
    rgb(255, 196, 128)
}

/// How far the grab posts slide: from under a shut lid to [`POST_TOP_M`].
pub(super) const POST_SLIDE_M: f32 = 1.4;
/// How high the posts stand over the deck: the hand of the tallest climber
/// takes hold just under it.
const POST_TOP_M: f32 = 1.16;

/// Two posts that stand up out of the ladder's rails, for the hands of who
/// steps off it. Built as they stand, open.
fn posts(rail_z: f32) -> EngineResult<Mesh> {
    let v = Vec3::new;
    let (iron, copper, brass) = (rgb(74, 80, 83), rgb(191, 110, 53), rgb(248, 179, 78));
    let mut mesh = Mesh::new();
    for x in [-RAIL_X, RAIL_X] {
        let foot = -0.2;
        let shaft = Mesh::cylinder(v(x, (POST_TOP_M + foot) * 0.5, rail_z), Vec3::Y, 0.03, POST_TOP_M - foot, 10, iron)?;
        mesh.append_translated(&shaft, Vec3::ZERO)?;
        // Worn bright where the hands take hold, between two collars.
        for (y, r, tall, tint) in [(0.05, 0.04, 0.05, copper), (POST_TOP_M - 0.02, 0.041, 0.07, brass)] {
            let ring = Mesh::cylinder(v(x, y, rail_z), Vec3::Y, r, tall, 10, tint)?;
            mesh.append_translated(&ring, Vec3::ZERO)?;
        }
    }
    weather::metal().apply_triplanar(&mut mesh)?;
    Ok(mesh)
}

/// Half the size of each rail of the ladder.
pub(super) const RAIL_HALF: Vec3 = Vec3::new(0.0475, 0.0, 0.0525);
/// How far each rail stands from the middle of the ladder.
pub(super) const RAIL_X: f32 = 0.47;

/// A rung lamp clamped to the right-hand rail: collar round the rail, arm,
/// cap and brass body, as centre and size. The rail holds it wherever the
/// shaft opens into a chamber and no wall is near (Arnd, 2026-12-21: the
/// lamp at the foot of the market grate hung in mid-air beside the ladder).
pub(super) fn rung_lamp(y: f32, rail_z: f32) -> [(Vec3, Vec3); 4] {
    let v = Vec3::new;
    let body_size = v(0.23, 0.36, 0.24);
    let outside = RAIL_X + RAIL_HALF.x;
    let body = v(outside + 0.07 + body_size.x * 0.5, y, rail_z);
    let top = y + body_size.y * 0.5;
    // Stand proud of the 14 cm copper rung bracket where the two meet
    // on a long climb (e.g. the well). Their sides must not share a plane.
    let collar = (v(RAIL_X, top, rail_z), v(0.16, 0.1, 0.15));
    let arm_from = RAIL_X;
    let arm = (
        v((arm_from + body.x) * 0.5, top, rail_z),
        v(body.x - arm_from, 0.06, 0.07),
    );
    let cap = (v(body.x, top + 0.02, rail_z), v(0.32, 0.07, 0.32));
    [collar, arm, cap, (body, body_size)]
}

/// Two turquoise beacons frame the dry shelf opposite the warm light
/// of the ladder. Anchor each chain in the actual arch over the water.
fn shelf_lights(
    w: &Warren,
    surfaces: &mut Vec<(PreparedMesh, Place)>,
    lamps: &mut Vec<Lamp>,
) -> EngineResult<()> {
    let teal = rgb(99, 231, 213);
    let brass = rgb(201, 140, 62);
    for side in [-1., 1.] {
        let (floor, _) = w
            .chamber_spot("tide_shelf", [side * 0.34, 0.25])
            .map_err(bad)?;
        let at = Vec3::from_array(floor) + Vec3::Y * 3.1;
        let roof = underways::anchor(w, at, at + Vec3::Y * 10.)?;
        let chain = roof.y - at.y;
        let mut frame = Mesh::cylinder(Vec3::Y * (chain * 0.5), Vec3::Y, 0.025, chain, 7, brass)?;
        for sign in [-1., 1.] {
            let ring = Mesh::cylinder(Vec3::Y * (sign * 0.22), Vec3::Y, 0.22, 0.07, 12, brass)?;
            frame.append_translated(&ring, Vec3::ZERO)?;
            frame.add_box(
                Vec3::X * (sign * 0.17),
                Vec3::new(0.034, 0.44, 0.034),
                brass,
            )?;
        }
        let mut glass = Mesh::cylinder(Vec3::ZERO, Vec3::Y, 0.158, 0.41, 12, teal)?;
        glass.set_surface_material(glow(2.2));
        weather::metal().apply_triplanar(&mut frame)?;
        let place = Place::new(at.x, at.y, at.z);
        surfaces.push((frame.prepare(), place));
        surfaces.push((glass.prepare(), place));
        lamps.push(Lamp::point(at, teal, 14., 10.));
    }
    Ok(())
}
