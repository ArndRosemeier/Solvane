//! Great Mill, at the outlet of the Mill-Pond. Reference: the halfling
//! homeland in the mirror and calibration/regions/brambleford/concept.
//! The brook flows towards local -X. The wheel faces the opposite bank
//! (+Z). Everything in the mill is measured from the surface at its axle.

mod bank;
pub(super) mod carousel;
mod garden;

use super::{beam, Art};
use crate::land::{add_box, quad};
use engine::prelude::*;
use engine::settlement::draw::{NIGHT_WINDOW_GLOW, NIGHT_WINDOW_GLOW_CHANNEL};
use engine::settlement::town::TownPlan;
use engine::texgen::{layer, MedievalLayer};
use solvane_areas::continent::Continent;
use solvane_base::flat;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// On Mill-brook's straight reach from the pond to the bend above Shire Road.
/// Upstream runs from (852, -1425) to (820, -1470) in the Veridia map.
const AXLE: Vec2 = Vec2::new(843.04, -1437.6);
const REACH: Vec2 = Vec2::new(-32.0, -45.0);
const RADIUS: f32 = 3.1;
const SPEED: f32 = -14.;
const HUB: f32 = RADIUS - 0.26;
const MILL_X: f32 = 1.5;
const HALF: f32 = 6.3;
const MID_Z: f32 = -5.1;
const DEPTH: f32 = 3.5;
const RACE_EDGE: f32 = 1.25;

fn frame(water: f32) -> Place {
    Place::new(AXLE.x, water, AXLE.y).with_yaw_deg(flat::yaw_along_x(REACH))
}

/// A short towpath following the dry rim of the pond and the opposite
/// bank. Fade it out into the hay meadow. The same strip rejects trees.
pub(crate) fn towpath(x: f32, z: f32) -> f32 {
    use solvane_areas::noise::smoothstep;
    if !(846.0..878.0).contains(&x) || !(-1465.0..-1410.0).contains(&z) {
        return 0.;
    }
    let along = z + 1440.;
    let axis = 857. + 0.53 * along + (along * 0.27).sin() * 1.25;
    let width = 0.85 + (along * 0.41).sin() * 0.14;
    (1. - smoothstep(width, width + 0.7, (x - axis).abs()))
        * smoothstep(-1463., -1456., z)
        * (1. - smoothstep(-1421., -1410., z))
}

/// Reserve the building, wheel race and a narrow walk around the walls.
/// Willows can still frame the view on either side.
pub(crate) fn clears(x: f32, z: f32) -> bool {
    if towpath(x, z) > 0. || carousel::clears(Vec2::new(x, z)) {
        return true;
    }
    let d = Vec2::new(x, z) - AXLE;
    if d.length_squared() > 56.0 * 56.0 {
        return false;
    }
    let along = REACH.normalize();
    let bank = Vec2::new(-along.y, along.x);
    let p = Vec2::new(d.dot(along), d.dot(bank));
    ((p.x - MILL_X).abs() < HALF + 4.0 && (-12.4..RACE_EDGE + 0.7).contains(&p.y))
        // A break in the willow crowns where the towpath passes the
        // wheel. Keep the reed fringe and the two framing trees.
        || ((4.5..17.).contains(&p.y) && p.x.abs() < 7.6 - 0.15 * p.y)
        || bank::clears(p)
}

/// The mill has no accessible interior. The retaining walls and wheel
/// fill a shell of their own, leaving the other half of the brook open.
pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    let river = land
        .river_at(AXLE.x, AXLE.y)
        .filter(|r| r.distance < 0.25 && !r.in_lake && land.rivers[r.river].id == "millbrook")
        .ok_or_else(|| {
            EngineError::InvalidValue("Brambleford wheel must stand in Mill-brook".into())
        })?;
    let base = frame(river.surface);
    let at = |v: Vec3| Place {
        position: base.to_matrix().transform_point3(v),
        ..base
    };
    let mut shop = Shop::default();
    shop.house()?;
    shop.race()?;
    shop.roofs()?;
    garden::sheaf(&mut shop)?;
    garden::brook(&mut shop.trim, land, base)?;
    bank::build(plan, land, base, &mut shop.stone, &mut shop.trim, art)?;
    for (mesh, finish) in [
        (shop.oak, MedievalLayer::Oak),
        (shop.stone, MedievalLayer::Rubble),
        (shop.shingles, MedievalLayer::Shingle),
        (shop.render, MedievalLayer::Limewash),
    ] {
        let mut mesh = mesh;
        layer(finish).apply_triplanar(&mut mesh)?;
        art.add(mesh, base);
    }
    carousel::build(plan, land, art)?;
    light_panes(&mut shop.glass);
    shop.trim.append_translated(&shop.glass, Vec3::ZERO)?;
    art.add(shop.trim, base);
    let mut wheel = wheel()?;
    layer(MedievalLayer::Oak).apply_triplanar(&mut wheel)?;
    // The bottoms of the paddles travel downstream at ~0.75 m/s.
    art.wheel(wheel, at(Vec3::Y * HUB), SPEED);
    for (p, half) in footprints() {
        art.solid(at(p), half);
    }
    Ok(())
}

fn light_panes(glass: &mut Mesh) {
    glass.set_surface_material(
        SurfaceMaterial {
            roughness: 0.38,
            emission: NIGHT_WINDOW_GLOW,
            ..SurfaceMaterial::DEFAULT
        }
        .on_glow_channel(NIGHT_WINDOW_GLOW_CHANNEL),
    );
}

fn footprints() -> [(Vec3, Vec3); 2] {
    [
        (
            Vec3::new(MILL_X, 3.25, MID_Z),
            Vec3::new(HALF + 0.1, 4.55, DEPTH + 0.1),
        ),
        (
            Vec3::new(0.0, HUB - 0.5, (MID_Z + DEPTH + RACE_EDGE) * 0.5),
            Vec3::new(4.4, RADIUS + 0.55, (RACE_EDGE - MID_Z - DEPTH) * 0.5),
        ),
    ]
}

/// Batches by surface, all built on the town's preparation worker.
#[derive(Default)]
struct Shop {
    oak: Mesh,
    stone: Mesh,
    render: Mesh,
    shingles: Mesh,
    trim: Mesh,
    glass: Mesh,
}

fn drum(
    m: &mut Mesh,
    p: Vec3,
    axis: Vec3,
    radius: f32,
    depth: f32,
    color: Color,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[p - axis * depth * 0.5, p + axis * depth * 0.5], radius);
    m.append_translated(
        &Mesh::cylinder(p, axis, radius, depth, 16, color)?,
        Vec3::ZERO,
    )
}

fn wheel() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let iron = rgb(122, 129, 130);
    let wood = rgb(250, 212, 171);
    let rim = rgb(198, 161, 130);
    // Twin oak rims, twelve pairs of spokes, twenty-four buckets. The
    // rear stars and axle are visible through the gaps between spokes.
    drum(&mut m, Vec3::Z * -0.55, Vec3::Z, 0.26, 3.25, wood)?;
    for side in [-1.0, 1.0] {
        let z = 0.62 * side;
        drum(&mut m, Vec3::Z * z, Vec3::Z, 0.54, 0.36, wood)?;
        drum(
            &mut m,
            Vec3::Z * (z + 0.19 * side),
            Vec3::Z,
            0.39,
            0.08,
            iron,
        )?;
        for i in 0..24 {
            let a = TAU * i as f32 / 24.0;
            let turn = Mat4::from_rotation_z(a);
            let spoke = |r: f32| turn.transform_point3(Vec3::new(0., r, z));
            if i % 2 == 0 {
                beam(&mut m, spoke(0.42), spoke(2.78), 0.19, wood)?;
                drum(
                    &mut m,
                    spoke(2.68) + Vec3::Z * (side * 0.13),
                    Vec3::Z,
                    0.075,
                    0.1,
                    iron,
                )?;
            }
            let arc = |r: f32| Vec3::new(-(a + TAU / 24.).sin() * r, (a + TAU / 24.).cos() * r, z);
            beam(&mut m, spoke(2.7), arc(2.7), 0.265, rim)?;
            beam(&mut m, spoke(2.86), arc(2.86), 0.067, iron)?;
            if side > 0. {
                let t = turn * Mat4::from_translation(Vec3::Y * 2.45);
                let shade = wood.lerp(rim, (i % 5) as f32 * 0.17);
                add_box(&mut m, &t, Vec3::new(0.10, RADIUS - 2.45, 1.45), shade)?;
                add_box(
                    &mut m,
                    &(turn * Mat4::from_translation(Vec3::new(0.13, 2.48, 0.))),
                    Vec3::new(0.31, 0.09, 1.27),
                    rim,
                )?;
            }
        }
    }
    Ok(m)
}

/// How far a gable stands before its cheek walls' front.
const PROUD: f32 = 0.012;

impl Shop {
    /// A glazed porthole between the heavy oak posts. Its sill is a herb
    /// box, with small trailing leaves and a few clumps of flowers.
    fn window(&mut self, p: Vec3, n: Vec3, r: f32, seed: u32) -> EngineResult<()> {
        let oak = rgb(213, 176, 127);
        let x = Vec3::Y.cross(n);
        let v = |a, b, d| p + x * a + Vec3::Y * b + n * d;
        drum(&mut self.oak, p + n * 0.06, n, r + 0.13, 0.18, oak)?;
        drum(
            &mut self.trim,
            p + n * 0.15,
            n,
            r + 0.05,
            0.045,
            rgb(55, 41, 28),
        )?;
        drum(
            &mut self.glass,
            p + n * 0.176,
            n,
            r,
            0.03,
            rgb(251, 177, 82),
        )?;
        for offset in [-0.38, 0.38] {
            let at = offset * r;
            beam(
                &mut self.oak,
                v(at, -r * 0.93, 0.2),
                v(at, r * 0.93, 0.2),
                0.054,
                oak,
            )?;
        }
        beam(&mut self.oak, v(-r, 0., 0.202), v(r, 0., 0.202), 0.055, oak)?;
        let sill = -r - 0.19;
        beam(
            &mut self.oak,
            v(-r - 0.18, sill, 0.17),
            v(r + 0.18, sill, 0.17),
            0.25,
            oak,
        )?;
        let mut rng = engine::rng::SplitMix64::new(u64::from(seed));
        for j in -5..=5 {
            let a = (r + 0.08) * (j as f32 * 0.2);
            let top = v(a, sill + 0.13, 0.24);
            let end = v(
                a + rng.range(-0.09, 0.09),
                sill - rng.range(0.08, 0.48),
                0.38,
            );
            for k in 0..4 {
                let root = top.lerp(end, k as f32 * 0.27);
                let d = if k % 2 == 0 { x } else { -x };
                let leaf = rgb(57, 86, 23).lerp(rgb(134, 153, 55), rng.range(0.0, 1.0));
                quad(
                    &mut self.trim,
                    &Mat4::IDENTITY,
                    [
                        root + Vec3::Y * 0.12,
                        root + d * 0.13 + n * 0.046,
                        root + d * 0.14 - Vec3::Y * 0.09,
                        root - Vec3::Y * 0.042,
                    ],
                    n + Vec3::Y * 0.52,
                    leaf,
                )?;
            }
            if j % 3 != 0 {
                let petals = if seed % 2 == 0 {
                    rgb(255, 200, 119)
                } else {
                    rgb(237, 150, 132)
                };
                garden::flower(
                    &mut self.trim,
                    top + n * 0.03,
                    n + Vec3::Y * 0.42,
                    rng.range(0.078, 0.12),
                    petals,
                )?;
            }
        }
        Ok(())
    }

    fn house(&mut self) -> EngineResult<()> {
        let oak = rgb(205, 176, 138);
        let dark = rgb(137, 127, 114);
        let beam_y = 3.74;
        let edge = 7.31;
        let lime = rgb(255, 226, 179);
        let body = Vec3::new(MILL_X, 0., MID_Z);
        let half = HALF + 0.28;
        let depth = DEPTH + 0.3;
        self.climbers(half, depth)?;
        self.stone.add_box(
            body + Vec3::Y * 1.07,
            [HALF * 2., 5.25, DEPTH * 2.],
            rgb(201, 205, 190),
        )?;
        self.render.add_box(
            body + Vec3::Y * ((edge + beam_y) * 0.5),
            [half * 2., edge - beam_y, depth * 2.],
            lime,
        )?;
        for s in [-1., 1.] {
            for y in [beam_y, edge] {
                self.oak.add_box(
                    body + Vec3::new(0., y, s * depth),
                    [half * 2. + 0.42, 0.34, 0.32],
                    dark,
                )?;
                self.oak.add_box(
                    body + Vec3::new(s * half, y, 0.),
                    [0.32, 0.33, depth * 2.],
                    dark,
                )?;
            }
            // Long elevations: alternating bays of timber, limewash and cross braces.
            let wall = |x, y| body + Vec3::new(x, y, s * depth);
            for j in -3..=3 {
                let x = j as f32 * half / 3.;
                beam(&mut self.oak, wall(x, beam_y), wall(x, edge), 0.26, oak)?;
                if j == -3 || j == 3 {
                    let end = x - x.signum() * half / 3.;
                    beam(
                        &mut self.oak,
                        wall(x, beam_y + 0.13),
                        wall(end, edge - 0.12),
                        0.18,
                        dark,
                    )?;
                    beam(
                        &mut self.oak,
                        wall(x, edge - 0.12),
                        wall(end, beam_y + 0.13),
                        0.16,
                        dark,
                    )?;
                }
                // Visible hammer ends and corbels under the oversailing storey.
                self.oak
                    .add_box(wall(x, beam_y - 0.24), [0.26, 0.23, 1.0], oak)?;
                beam(
                    &mut self.oak,
                    wall(x, beam_y - 0.81) - Vec3::Z * s * 0.36,
                    wall(x, beam_y - 0.24) + Vec3::Z * s * 0.29,
                    0.18,
                    oak,
                )?;
            }
            for (j, x) in [-1.5, -0.5, 0.5, 1.5].into_iter().enumerate() {
                self.window(wall(x * half / 3., 5.54), s * Vec3::Z, 0.64, 13 + j as u32)?;
            }
            // The broad loading shutters face the towpath on both gable ends.
            let side = |y, z| body + Vec3::new(s * half, y, z);
            for z in [-2.4, 0., 2.4] {
                beam(&mut self.oak, side(beam_y, z), side(edge, z), 0.26, oak)?;
            }
            for d in [-1., 1.] {
                beam(
                    &mut self.oak,
                    side(beam_y, d * depth),
                    side(edge, d * 2.4),
                    0.17,
                    dark,
                )?;
                self.window(
                    side(5.56, d * 1.2),
                    s * Vec3::X,
                    0.71,
                    if d > 0. { 37 } else { 40 },
                )?;
            }
            let end = side(0., 0.) - Vec3::X * s * (half - HALF);
            self.oak
                .add_box(end + Vec3::Y * 2.09, [0.17, 2.13, 2.68], dark)?;
            for k in -6..=6 {
                let y = if k % 3 == 0 { 2.08 } else { 2.10 };
                self.oak.add_box(
                    end + Vec3::new(s * 0.10, y, k as f32 * 0.19),
                    [0.095, 1.94, 0.18],
                    oak,
                )?;
            }
            for d in [-1., 1.] {
                for y in [1.32, 2.76] {
                    self.trim.add_box(
                        end + Vec3::new(s * 0.16, y, d * 0.89),
                        [0.045, 0.11, 0.93],
                        rgb(55, 47, 38),
                    )?;
                }
                beam(
                    &mut self.oak,
                    end + Vec3::new(s * 0.17, 1.22, 0.),
                    end + Vec3::new(s * 0.17, 2.91, d * 1.16),
                    0.13,
                    dark,
                )?;
            }
            // Split stone quoins and the shadowed plinth take the damp.
            for c in [-1., 1.] {
                for j in 0..9 {
                    let shift = if j % 2 == 0 { 0.14 } else { -0.14 };
                    self.stone.add_box(
                        body + Vec3::new(
                            s * (HALF - 0.16),
                            0.23 + j as f32 * 0.389,
                            c * (DEPTH - 0.20),
                        ),
                        [0.59 + shift, 0.374, 0.71 - shift],
                        rgb(239, 231, 211),
                    )?;
                }
            }
        }
        for x in [-2.7, 0.2, 3.8, 6.6] {
            self.window(
                Vec3::new(x, 2.32, MID_Z - DEPTH),
                -Vec3::Z,
                0.56,
                (x * 10.0 + 30.) as u32,
            )?;
        }
        self.window(Vec3::new(6.41, 2.24, MID_Z + DEPTH), Vec3::Z, 0.55, 49)?;
        Ok(())
    }

    fn roofs(&mut self) -> EngineResult<()> {
        // Long, moss-flecked roof with a low break at each eave. Smaller
        // cross gables lean out over the pond and the uphill approach.
        let oak = rgb(219, 180, 138);
        for (i, (x, y, z, half, deep, rise, yaw)) in [
            (MILL_X, 6.65, MID_Z, 4.65, 7.36, 3.98, FRAC_PI_2),
            (4.72, 6.77, -2.14, 2.13, 1.81, 2.39, 0.),
            (-1.63, 6.77, -8.1, 2.13, 1.81, 2.39, PI),
        ]
        .into_iter()
        .enumerate()
        {
            let frame = Mat4::from_translation(Vec3::new(x, y, z)) * Mat4::from_rotation_y(yaw);
            let at = |a, b, d| frame.transform_point3(Vec3::new(a, b, d));
            let angle = f32::atan2(rise, half);
            let len = f32::hypot(half, rise);
            let rows = if i == 0 { 16 } else { 9 };
            for side in [-1., 1.] {
                // Courses overlap and slightly oversail the courses below.
                let roof = frame
                    * Mat4::from_translation(Vec3::Y * rise)
                    * Mat4::from_rotation_z(-side * angle);
                for j in 0..rows {
                    let step = len / rows as f32;
                    let a = side * (j as f32 + 0.5) * step;
                    let tint = if j == rows - 1 {
                        rgb(178, 197, 122)
                    } else if j % 3 == 0 {
                        rgb(205, 195, 179)
                    } else {
                        rgb(244, 225, 199)
                    };
                    let course = roof
                        * Mat4::from_translation(Vec3::new(a, -0.13, 0.))
                        * Mat4::from_rotation_z(side * 0.095);
                    add_box(
                        &mut self.shingles,
                        &course,
                        Vec3::new(step + 0.069, 0.19, deep * 2. + 0.016 * (j % 2) as f32), // no two end level
                        tint,
                    )?;
                }
                beam(
                    &mut self.oak,
                    at(half * side, -0.105, -deep),
                    at(half * side, -0.105, deep),
                    0.23,
                    oak,
                )?;
                for d in [deep, -deep] {
                    beam(
                        &mut self.oak,
                        at(half * side, -0.045, d),
                        at(0., rise - 0.045, d),
                        0.22,
                        oak,
                    )?;
                }
                // Small uneven rafters visible from below, one every ~0.7 m.
                let count = if i == 0 { 20 } else { 6 };
                for k in 0..count {
                    let c = (2. * k as f32 + 1.) / count as f32 - 1.;
                    beam(
                        &mut self.oak,
                        at(half * side * 1.04, -0.26, c * deep),
                        at((half - 1.42) * side, 1.42 * rise / half - 0.26, c * deep),
                        0.15,
                        oak,
                    )?;
                }
            }
            beam(
                &mut self.oak,
                at(0., rise, -deep - 0.12),
                at(0., rise, deep + 0.12),
                0.23,
                oak,
            )?;
            let depth = deep - 0.72;
            if i != 0 {
                // The dormer cheek walls extend into the parent roof.
                add_box(
                    &mut self.render,
                    &(frame * Mat4::from_translation(-Vec3::Y * 0.52)),
                    Vec3::new(half * 1.64, 1.02, depth * 2.),
                    rgb(247, 223, 174),
                )?;
            }
            for d in [-1., 1.] {
                if i != 0 && d < 0. {
                    continue;
                }
                let span = half * 0.82;
                let start = 0.18 * rise - 0.13;
                let tip = rise - 0.15;
                let normal = Vec3::Z * d;
                quad(
                    &mut self.render,
                    &(frame * Mat4::from_translation(normal * PROUD)),
                    [
                        Vec3::new(-span, start, depth * d),
                        Vec3::new(span, start, depth * d),
                        Vec3::new(0.018, tip, depth * d),
                        Vec3::new(-0.018, tip, depth * d),
                    ],
                    normal,
                    rgb(247, 226, 197),
                )?;
                for side in [-1., 1.] {
                    beam(
                        &mut self.oak,
                        at(0., tip, depth * d),
                        at(span * side, start, depth * d),
                        0.18,
                        oak,
                    )?;
                }
                beam(
                    &mut self.oak,
                    at(-span, start, depth * d),
                    at(span, start, depth * d),
                    0.21,
                    oak,
                )?;
                self.window(
                    at(0., start + (tip - start) * 0.43, depth * d),
                    frame.transform_vector3(normal),
                    if i == 0 { 0.72 } else { 0.46 },
                    2 + i as u32,
                )?;
            }
        }
        // Two stacks, each capped with a different pair of terracotta pots.
        for (x, z, top) in [(-2.87, -5.95, 12.85), (6.16, -5.23, 11.86)] {
            self.stone
                .add_box([x, top - 2.6, z], [1.16, 5.2, 0.93], rgb(241, 172, 140))?;
            for y in [top - 1.83, top - 0.48, top] {
                self.stone
                    .add_box([x, y, z], [1.37, 0.22, 1.13], rgb(198, 180, 160))?;
            }
            for s in [-1., 1.] {
                let p = Vec3::new(x + 0.30 * s, top + 0.42, z);
                let clay = rgb(151, 80, 54);
                drum(&mut self.trim, p, Vec3::Y, 0.196, 0.81, clay)?;
                drum(
                    &mut self.trim,
                    p + Vec3::Y * 0.39,
                    Vec3::Y,
                    0.239,
                    0.125,
                    clay,
                )?;
                drum(
                    &mut self.trim,
                    p + Vec3::Y * 0.46,
                    Vec3::Y,
                    0.16,
                    0.02,
                    rgb(46, 34, 32),
                )?;
            }
        }
        Ok(())
    }

    /// The two small stone arches belong to the wheel race. Shire Road
    /// downstream remains the actual river crossing.
    fn race(&mut self) -> EngineResult<()> {
        let stone = rgb(202, 202, 175);
        let moss = rgb(137, 160, 103);
        let oak = rgb(197, 167, 128);
        self.stone
            .add_box([0., -0.64, 1.04], [8.61, 2.1, 0.44], stone)?;
        for j in -6..=6 {
            let shade = if j % 3 == 0 { moss } else { stone };
            self.stone
                .add_box([0.657 * j as f32, 0.51, 1.04], [0.643, 0.24, 0.51], shade)?;
        }
        for end in [-1., 1.] {
            let x = end * 3.94;
            let root = Vec3::new(x, 0.32, -0.23);
            let joints = 13;
            for k in 0..joints {
                let key = k == joints / 2;
                let arch = Mat4::from_translation(root)
                    * Mat4::from_rotation_x(PI * ((k as f32 + 0.5) / joints as f32 - 0.5));
                let depth = if key { 0.52 } else { 0.39 };
                let tint = if k % 4 == 0 {
                    rgb(242, 236, 205)
                } else {
                    stone
                };
                add_box(
                    &mut self.stone,
                    &(arch * Mat4::from_translation(Vec3::Y * 1.04)),
                    // (Neighbours overlap inside the arch, so they are never equally wide.)
                    Vec3::new(
                        if key {
                            0.83
                        } else {
                            0.68 + 0.016 * (k % 2) as f32
                        },
                        depth,
                        0.32,
                    ),
                    tint,
                )?;
            }
            self.stone
                .add_box([x, -0.35, -1.47], [0.71, 1.65, 0.47], stone)?;
            self.stone
                .add_box([x, 0.08, 1.01], [0.73, 1.33, 0.51], stone)?;
            // Iron ties across the side of each buttress.
            for x1 in [x, x - 0.79 * end] {
                self.trim
                    .add_box([x1, 0.06, 1.307], [0.094, 1.05, 0.06], rgb(78, 72, 61))?;
            }
            beam(
                &mut self.oak,
                Vec3::new(end * 2.15, 0.58, 1.046),
                Vec3::new(end * 0.16, HUB - 0.37, 1.046),
                0.17,
                oak,
            )?;
        }
        let bearing = Vec3::new(0., HUB, 1.06);
        self.stone
            .add_box([0., 0.87, 1.06], [0.84, 0.67, 0.56], stone)?;
        self.oak
            .add_box([0., 1.95, 1.06], [0.52, 1.61, 0.34], oak)?;
        self.oak
            .add_box(bearing - Vec3::Y * 0.26, [0.95, 0.23, 0.42], oak)?;
        drum(&mut self.oak, bearing, Vec3::Z, 0.37, 0.34, oak)?;
        drum(
            &mut self.trim,
            bearing + Vec3::Z * 0.16,
            Vec3::Z,
            0.27,
            0.11,
            rgb(90, 80, 68),
        )?;
        drum(
            &mut self.trim,
            bearing + Vec3::Z * 0.26,
            Vec3::Z,
            0.13,
            0.12,
            rgb(159, 119, 63),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mill_wheel_dips_and_turns_downstream_inside_its_race() {
        let base = frame(0.0).to_matrix();
        let lower = Vec3::NEG_Y * RADIUS;
        let next = Mat4::from_rotation_z(SPEED.to_radians()).transform_vector3(lower);
        let travel = base.transform_vector3(next - lower);
        assert!(Vec2::new(travel.x, travel.z).dot(REACH.normalize()) < -0.5);
        assert!((-0.4..-0.1).contains(&(HUB - RADIUS)));
        let (center, half) = footprints()[1];
        for i in 0..24 {
            let turn = Mat4::from_rotation_z(TAU * i as f32 / 24.);
            let tip = turn.transform_vector3(lower) + Vec3::Y * HUB;
            for z in [-0.73, 0.73] {
                assert!((tip + Vec3::Z * z - center).abs().cmple(half).all());
            }
        }
        assert!(wheel().unwrap().face_count() > 500);
    }

    #[test]
    fn mill_clearing_shelters_both_solids_and_spares_the_far_bank() {
        let base = frame(0.0).to_matrix();
        for (center, half) in footprints() {
            for dx in [-half.x, half.x] {
                for dz in [-half.z, half.z] {
                    let p = base.transform_point3(center + Vec3::new(dx, 0., dz));
                    assert!(clears(p.x, p.z));
                }
            }
        }
        let opposite = base.transform_point3(Vec3::Z * 4.);
        assert!(!clears(opposite.x, opposite.z));
        let gap = base.transform_point3(Vec3::Z * 10.);
        let flank = base.transform_point3(Vec3::Z * 10. + Vec3::X * 12.);
        assert!(clears(gap.x, gap.z));
        assert!(!clears(flank.x, flank.z));
    }
}
