//! Pineward cottages, in metres above the deck. The front gable faces -Z.
//! See calibration/pineward/concept/{approach,porch}.png.

use crate::land::{add_box, add_cylinder, quad};
use crate::towns::DoorSite;
use engine::prelude::*;
use engine::rng::SplitMix64;
use solvane_base::flat;
use std::f32::consts::{FRAC_PI_2, PI};

const WALL: f32 = 2.54;
const HALF: f32 = 2.05;
pub(super) const DEPTH: f32 = 1.6;
const JAMB: f32 = 0.79;
const HEAD: f32 = WALL - 0.18;

/// Local metres from the deck centre. Mutate only via cottage.
pub(super) struct Cottage {
    pub mesh: Mesh,
    pub lining: Mesh,
    pub room: Mesh,
    pub furniture: Mesh,
    /// What counts as indoors, around the middle of the floor.
    pub space: Room,
    pub solids: Vec<(Place, Vec3)>,
    pub lamps: [Vec3; 2],
    pub door: DoorSite,
}

/// Use the wall's local frame and the clear opening below its lintel.
/// The deck and the road carry it into the world with the house.
pub(super) fn sill(front: Mat4, jamb: f32, head: f32) -> DoorSite {
    let into = front.transform_vector3(Vec3::Z);
    DoorSite {
        at: front.transform_point3(Vec3::ZERO),
        yaw_deg: flat::yaw_of(into),
        width: 2. * jamb,
        height: head,
    }
}

type Boxes = Vec<(Place, Vec3)>;

/// A standing timber supplies the exact same box to movement and sight.
/// Wall and door frames turn about Y only.
pub(super) fn timber(
    m: &mut Mesh,
    boxes: &mut Boxes,
    frame: Mat4,
    centre: [f32; 3],
    size: [f32; 3],
    color: Color,
) -> EngineResult<()> {
    let at = frame.transform_point3(centre.into());
    let dir = frame.transform_vector3(Vec3::Z);
    let p = Place::new(at.x, at.y, at.z).with_yaw_deg(flat::yaw_of(dir));
    boxes.push((p, Vec3::from_array(size) * 0.5));
    block(m, frame, centre, size, color)
}

pub(super) fn block(
    m: &mut Mesh,
    frame: Mat4,
    centre: [f32; 3],
    size: [f32; 3],
    color: Color,
) -> EngineResult<()> {
    let size = Vec3::from_array(size);
    let foot = Vec3::from_array(centre) - Vec3::Y * (0.5 * size.y);
    add_box(m, &(frame * Mat4::from_translation(foot)), size, color)
}

/// A cut timber between two marks in the plane of a wall.
fn brace(m: &mut Mesh, frame: Mat4, a: Vec3, b: Vec3, width: f32, wood: Color) -> EngineResult<()> {
    let d = b - a;
    let at = frame * Mat4::from_translation((a + b) * 0.5) * Mat4::from_rotation_z(d.y.atan2(d.x));
    block(m, at, [0.; 3], [d.length(), width, width], wood)
}

/// Shiplap boards with slightly raised lower edges. Vary the reveal and
/// split the visible grain along the cut of each board.
fn siding(
    m: &mut Mesh,
    lining: &mut Mesh,
    boxes: &mut Boxes,
    frame: Mat4,
    half: f32,
    rise: f32,
    doorway: bool,
    rng: &mut SplitMix64,
) -> EngineResult<()> {
    let back = rgb(53, 38, 28);
    let pine = rgb(133, 95, 64);
    // Build the two piers separately. Neither backing, grain nor collider
    // can span the threshold. Only the gable above is full width.
    if doorway {
        let pier = (half - JAMB) * 0.5;
        for side in [-1., 1.] {
            let at = frame * Mat4::from_translation(Vec3::X * (side * (JAMB + pier)));
            siding(m, lining, boxes, at, pier, 0., false, rng)?;
        }
        timber(
            m,
            boxes,
            frame,
            [0., (WALL + HEAD) * 0.5, 0.07],
            [JAMB * 2., WALL - HEAD, 0.14],
            back,
        )?;
    } else {
        timber(
            m,
            boxes,
            frame,
            [0., WALL / 2., 0.07],
            [half * 2., WALL, 0.14],
            back,
        )?;
    }
    // The triangular gables are carried on the two end walls only.
    let gable = if rise > 0. { 9 } else { 0 };
    let first = if doorway { 12 } else { 0 };
    for row in first..12 + gable {
        let (y, h, width) = if row < 12 {
            (row as f32 * WALL / 12., WALL / 12., half)
        } else {
            let f = (row - 12) as f32 / 9.;
            (WALL + rise * f, rise / 9., half * (1. - f))
        };
        let z = -rng.range(0.012, 0.026);
        let shade = back.lerp(pine, rng.range(0.34, 0.88));
        let p = |x, t| Vec3::new(x, y + h * t, z * (1. - t) - 0.006);
        let top = if row < 12 {
            width
        } else {
            (width - half / 9.).max(0.035)
        };
        // The inside faces are lighter sawn timber, with a reveal
        // between courses. Close the triangular gables from within too.
        let inside = |x, y| Vec3::new(x, y, 0.142);
        let edge = if row < 12 { y + h - 0.006 } else { y + h };
        quad(
            lining,
            &frame,
            [
                inside(-width, y),
                inside(width, y),
                inside(top, edge),
                inside(-top, edge),
            ],
            Vec3::Z,
            rgb(183, 199, 205).lerp(rgb(246, 244, 230), (z + 0.026) * 70.),
        )?;
        quad(
            m,
            &frame,
            [p(-width, 0.), p(width, 0.), p(top, 1.), p(-top, 1.)],
            -Vec3::Z,
            shade,
        )?;
        quad(
            m,
            &frame,
            [
                p(-width, 0.),
                p(width, 0.),
                Vec3::new(width, y, 0.),
                Vec3::new(-width, y, 0.),
            ],
            -Vec3::Y,
            back,
        )?;
        for _ in 0..3 {
            let x = rng.range(-0.95, 0.45) * top;
            let end = x + rng.range(0.14, 0.54) * top;
            let t = rng.range(0.12, 0.85);
            let line = |x, t| p(x, t) - Vec3::Z * 0.002;
            quad(
                m,
                &frame,
                [
                    line(x, t),
                    line(end, t + 0.035),
                    line(end, t + 0.05),
                    line(x, t + 0.067),
                ],
                -Vec3::Z,
                shade.lerp(back, 0.42),
            )?;
        }
    }
    Ok(())
}

/// The two sides of each frosted sash have opposite lighting schedules.
fn window(
    m: &mut Mesh,
    glass: &mut Mesh,
    day: &mut Mesh,
    frame: Mat4,
    scale: f32,
) -> EngineResult<()> {
    let inward = Mat4::from_translation(Vec3::Z * 0.147) * Mat4::from_rotation_y(PI);
    sash(
        m,
        glass,
        frame,
        scale,
        [rgb(255, 194, 88), rgb(255, 154, 58)],
    )?;
    sash(
        m,
        day,
        frame * inward,
        scale,
        [rgb(63, 104, 121), rgb(125, 170, 195)],
    )
}

fn sash(
    m: &mut Mesh,
    glass: &mut Mesh,
    frame: Mat4,
    scale: f32,
    pane: [Color; 2],
) -> EngineResult<()> {
    let at = frame * Mat4::from_scale(Vec3::splat(scale));
    let frame = rgb(80, 51, 30);
    let trim = rgb(150, 106, 61);

    block(m, at, [0., 0., -0.035], [0.85, 1.01, 0.05], rgb(43, 30, 21))?;
    for s in [-1., 1.] {
        block(m, at, [s * 0.378, 0., -0.09], [0.084, 1.04, 0.12], trim)?;
        block(m, at, [0., s * 0.467, -0.108], [0.97, 0.097, 0.19], trim)?;
        for (row, glow) in [(-1., pane[0]), (1., pane[1])] {
            block(
                glass,
                at,
                [s * 0.166, row * 0.208, -0.073],
                [0.33, 0.415, 0.012],
                glow,
            )?;
        }
    }
    block(m, at, [0., 0., -0.094], [0.045, 0.88, 0.044], frame)?;
    block(m, at, [0., 0., -0.096], [0.71, 0.047, 0.04], frame)?;
    Ok(())
}

/// A pair of plank doors latched back against the jambs. Keep both leaves
/// inside, out of the way of people crossing the porch to the bridge.
fn entrance(
    m: &mut Mesh,
    glass: &mut Mesh,
    boxes: &mut Boxes,
    front: Mat4,
    paint: Color,
) -> EngineResult<Vec3> {
    let iron = rgb(42, 38, 31);
    let oak = rgb(138, 92, 52);
    for side in [-1., 1.] {
        block(
            m,
            front,
            [side * (JAMB + 0.045), HEAD / 2., -0.07],
            [0.105, HEAD, 0.16],
            oak,
        )?;
        let leaf = front
            * Mat4::from_translation(Vec3::new(side * (JAMB - 0.04), 0., 0.43))
            * Mat4::from_rotation_y(side * FRAC_PI_2);
        timber(
            m,
            boxes,
            leaf,
            [0., HEAD / 2., 0.],
            [0.76, HEAD - 0.09, 0.052],
            paint,
        )?;
        for i in -2..=2 {
            let shade = paint.lerp(oak, if i % 2 == 0 { 0.14 } else { 0.04 });
            block(
                m,
                leaf,
                [i as f32 * 0.15, HEAD / 2., -0.034],
                [0.144, HEAD - 0.12, 0.018],
                shade,
            )?;
        }
        for y in [0.34, HEAD - 0.34] {
            block(m, leaf, [0., y, -0.056], [0.74, 0.055, 0.029], iron)?;
        }
        block(
            m,
            leaf,
            [-side * 0.28, 1.05, -0.071],
            [0.06, 0.21, 0.08],
            rgb(178, 125, 49),
        )?;
    }

    // Split firewood tucked beneath the flower boxes.
    for side in [-1., 1.] {
        for row in 0..3 {
            for i in 0..4 - row {
                let centre = Vec3::new(
                    side * 1.38 + (i as f32 + row as f32 * 0.5 - 1.5) * 0.17,
                    0.089 + row as f32 * 0.144,
                    -DEPTH - 0.22,
                );
                let length = 0.30 + ((row * 3 + i) % 4) as f32 * 0.026;
                let log = Mesh::cylinder(centre, Vec3::Z, 0.088, length, 8, rgb(82, 56, 35))?;
                let cut = Mesh::cylinder(
                    centre - Vec3::Z * (length / 2.),
                    Vec3::Z,
                    0.069,
                    0.01,
                    8,
                    rgb(171, 126, 76),
                )?;
                m.append_translated(&log, Vec3::ZERO)?;
                m.append_translated(&cut, Vec3::ZERO)?;
            }
        }
    }
    block(m, front, [0.86, 2.29, -0.24], [0.079, 0.088, 0.54], oak)?;
    lamp(m, glass, Vec3::new(0.86, 1.96, -DEPTH - 0.41))
}

/// Model and light share one anchor, inside and out.
pub(super) fn lamp(m: &mut Mesh, glass: &mut Mesh, centre: Vec3) -> EngineResult<Vec3> {
    let iron = rgb(42, 38, 31);
    m.add_box(centre + Vec3::Y * 0.21, [0.023, 0.19, 0.023], iron)?;
    glass.add_box(centre, [0.154, 0.238, 0.154], rgb(255, 205, 118))?;
    for s in [-1., 1.] {
        m.add_box(centre + Vec3::Y * (s * 0.131), [0.222, 0.034, 0.222], iron)?;
        for t in [-1., 1.] {
            m.add_box(
                centre + Vec3::new(s * 0.077, 0., t * 0.077),
                [0.014, 0.25, 0.014],
                iron,
            )?;
        }
    }
    Ok(centre)
}

/// Bryn's supper roll in clay. Five green bowls and Kit's pale one
/// separated at the end of the shelf, each with a slipped rim.
fn supper_roll(m: &mut Mesh) -> EngineResult<()> {
    let rim = rgb(218, 192, 132);
    for i in 0..6 {
        let (x, glaze) = if i == 5 {
            (0.826, rgb(195, 207, 204))
        } else {
            (-0.81 + i as f32 * 0.294, rgb(45, 99, 94))
        };
        let at = Mat4::from_translation(Vec3::new(x, 1.952, 1.30));
        let point = |k: i32, r: f32, h: f32| {
            let (s, c) = (k as f32 * PI / 6.).sin_cos();
            Vec3::new(r * c, h, r * s)
        };
        for k in 0..12 {
            let out = point(k, 1., 0.) + point(k + 1, 1., 0.);
            for (r, y, top, h, color, normal) in [
                (0.057, 0., 0.121, 0.088, glaze, out - Vec3::Y),
                (0.121, 0.088, 0.127, 0.104, rim, out),
                (0.127, 0.104, 0.111, 0.104, rim, Vec3::Y),
                (0.111, 0.104, 0.045, 0.013, glaze, Vec3::Y - out),
            ] {
                quad(
                    m,
                    &at,
                    [
                        point(k, r, y),
                        point(k + 1, r, y),
                        point(k + 1, top, h),
                        point(k, top, h),
                    ],
                    normal,
                    color,
                )?;
            }
        }
        add_cylinder(m, &at, Vec3::new(0.113, 0.013, 0.113), glaze)?;
    }
    Ok(())
}

/// A wool runner leads to the keeper's shelves. The other house is a bunk
/// for the night watch. Keep a clear aisle and space to stand by the desk.
fn furnish(
    m: &mut Mesh,
    lining: &mut Mesh,
    glass: &mut Mesh,
    boxes: &mut Boxes,
    variant: u32,
    paint: Color,
) -> EngineResult<Vec3> {
    let oak = rgb(110, 67, 40);
    let honey = rgb(169, 113, 59);
    let flax = rgb(221, 193, 147);
    let green = rgb(65, 93, 73);
    let red = rgb(137, 54, 32);
    let beam = rgb(181, 176, 171);
    let board = rgb(242, 231, 206);
    let room = Mat4::IDENTITY;
    // Shaded beams tie the gables together. A brass lantern hangs
    // above the work surface, off the player's line of sight.
    for z in [-1.22, 0.42, 1.28] {
        lining.add_box([0., WALL - 0.06, z], [3.84, 0.14, 0.155], beam)?;
    }
    m.add_box([0., 0.014, -0.15], [1.32, 0.022, 2.25], paint)?;
    for side in [-1., 1.] {
        for dx in [0.49, 0.60] {
            m.add_box([side * dx, 0.027, -0.15], [0.039, 0.007, 2.22], flax)?;
        }
        for i in 0..17 {
            let x = -0.6 + i as f32 * 0.075;
            m.add_box([x, 0.014, -0.15 + side * 1.15], [0.028, 0.014, 0.096], flax)?;
        }
    }
    // Shelves at the rear hold cloth, books with gilded spines, and jars.
    for s in [-1., 1.] {
        lining.add_box([s * 0.986, 1.20, 1.41], [0.105, 2.4, 0.09], beam)?;
        brace(
            lining,
            room,
            Vec3::new(s * 0.986, 1.98, 1.426),
            Vec3::new(s * 0.55, 2.43, 1.426),
            0.076,
            beam,
        )?;
    }
    for y in [0.88, 1.40, 1.92] {
        lining.add_box([0., y, 1.30], [2.09, 0.064, 0.30], board)?;
        m.add_box([0., y - 0.007, 1.148], [2.09, 0.022, 0.015], paint)?;
        for s in [-1., 1.] {
            m.add_box([s * 0.98, y - 0.105, 1.29], [0.08, 0.16, 0.22], oak)?;
            m.add_box([s * 0.98, y - 0.095, 1.177], [0.033, 0.033, 0.012], flax)?;
        }
    }
    if variant == 1 {
        supper_roll(m)?;
    } else {
        // The watch keeps spare blankets rolled and buckled for the road.
        for s in [-1., 1.] {
            let centre = Vec3::new(s * 0.46, 2.073, 1.30);
            m.append_translated(
                &Mesh::cylinder(centre, Vec3::X, 0.12, 0.80, 12, green)?,
                Vec3::ZERO,
            )?;
            for dx in [-0.275, 0.275] {
                m.append_translated(
                    &Mesh::cylinder(centre + Vec3::X * dx, Vec3::X, 0.125, 0.045, 12, honey)?,
                    Vec3::ZERO,
                )?;
            }
        }
    }
    for i in 0..8 {
        let x = -0.83 + i as f32 * 0.104;
        let h = 0.27 + ((i * 3) % 5) as f32 * 0.026;
        let color = [red, green, oak, paint][i % 4];
        m.add_box([x, 1.432 + h / 2., 1.29], [0.099, h, 0.225], color)?;
        m.add_box([x, 1.495, 1.175], [0.094, 0.015, 0.01], flax)?;
        m.add_box([x, 1.395 + h, 1.175], [0.094, 0.011, 0.01], flax)?;
        m.add_box([x, 1.435 + h, 1.284], [0.078, 0.009, 0.203], flax)?;
    }
    for (x, y, color) in [
        (0.23, 1.432, green),
        (0.52, 1.432, red),
        (-0.74, 0.912, honey),
        (-0.45, 0.912, green),
    ] {
        let at = Mat4::from_translation(Vec3::new(x, y, 1.30));
        add_cylinder(m, &at, Vec3::new(0.21, 0.24, 0.21), color)?;
        block(m, at, [0., 0.124, -0.105], [0.103, 0.085, 0.012], flax)?;
        block(m, at, [0., 0.13, -0.112], [0.068, 0.013, 0.004], oak)?;
        add_cylinder(
            m,
            &(at * Mat4::from_translation(Vec3::Y * 0.204)),
            Vec3::new(0.216, 0.018, 0.216),
            honey,
        )?;
        add_cylinder(
            m,
            &(at * Mat4::from_translation(Vec3::Y * 0.24)),
            Vec3::new(0.14, 0.056, 0.14),
            oak,
        )?;
    }
    for i in 0..3 {
        m.add_box(
            [0.58, 0.96 + i as f32 * 0.089, 1.30],
            [0.49 - i as f32 * 0.035, 0.09, 0.27],
            [green, flax, red][i],
        )?;
    }
    // A low chest and an iron latch beneath the shelves.
    timber(m, boxes, room, [0., 0.29, 1.19], [1.28, 0.58, 0.50], oak)?;
    m.add_box([0., 0.60, 1.19], [1.32, 0.08, 0.52], honey)?;
    m.add_box([0., 0.50, 0.924], [0.125, 0.18, 0.04], rgb(57, 48, 38))?;
    if variant == 1 {
        // A writing desk with an open register, ink and a roll of maps.
        timber(m, boxes, room, [-1.44, 0.4, 0.24], [0.82, 0.80, 1.50], oak)?;
        m.add_box([-1.44, 0.83, 0.24], [0.89, 0.09, 1.55], honey)?;
        for s in [-1., 1.] {
            m.add_box([-1.39, 0.90, 0.23 + s * 0.135], [0.44, 0.045, 0.26], flax)?;
        }
        for i in 0..5 {
            m.add_box(
                [-1.46 + i as f32 * 0.039, 0.925, 0.082],
                [0.008, 0.006, 0.17],
                oak,
            )?;
        }
        m.append_translated(
            &Mesh::cylinder(
                [-1.59, 0.961, 0.76],
                Vec3::Y,
                0.078,
                0.172,
                9,
                rgb(39, 44, 55),
            )?,
            Vec3::ZERO,
        )?;
        m.append_translated(
            &Mesh::cylinder([-1.4, 0.948, -0.26], Vec3::X, 0.073, 0.67, 10, flax)?,
            Vec3::ZERO,
        )?;
    } else {
        timber(
            m,
            boxes,
            room,
            [-1.43, 0.225, 0.33],
            [0.88, 0.45, 2.01],
            oak,
        )?;
        m.add_box([-1.43, 0.51, 0.33], [0.83, 0.14, 1.98], flax)?;
        m.add_box([-1.43, 0.649, 1.05], [0.67, 0.14, 0.40], flax)?;
        m.add_box([-1.43, 0.59, -0.02], [0.86, 0.08, 1.31], green)?;
        for z in [-0.5, -0.42, 0.51] {
            m.add_box([-1.43, 0.633, z], [0.85, 0.01, 0.036], flax)?;
        }
    }
    lamp(m, glass, Vec3::new(-1.06, WALL - 0.43, 0.42))
}

/// Roof planes run along Z. Each shingle covers the next course with
/// a raised, irregular drip edge. The solid underlay closes the gaps.
fn roof(
    m: &mut Mesh,
    boxes: &mut Boxes,
    ridge: f32,
    moss: Color,
    rng: &mut SplitMix64,
) -> EngineResult<()> {
    let bark = rgb(71, 46, 29);
    let wood = rgb(116, 76, 45);
    let angle = ((ridge - WALL) / HALF).atan();
    let slope = 2.41 / angle.cos();
    let run = slope / 9.;
    let start = -2.12;
    let end = 1.74;
    let mid = (start + end) / 2.;
    let width = (end - start) / 11.;
    for s in [-1., 1.] {
        let frame = Mat4::from_translation(Vec3::Y * ridge) * Mat4::from_rotation_z(-s * angle);
        let x = s * slope * 0.5;
        // Use pitched boxes, as for the stairs. The camera's upward ray
        // can now see the ceiling and the combat cover uses the same planes.
        let centre = frame.transform_point3(Vec3::new(x, -0.072, mid));
        let plane = Place::new(centre.x, centre.y, centre.z)
            .with_yaw_deg(90.)
            .with_pitch_deg(s * angle.to_degrees());
        boxes.push((plane, Vec3::new(end - start, 0.144, slope) * 0.5));
        block(
            m,
            frame,
            [x, -0.072, mid],
            [slope, 0.144, end - start],
            bark,
        )?;
        for z in [start, end] {
            block(m, frame, [x, -0.10, z], [slope + 0.14, 0.182, 0.14], wood)?;
        }
        // Exposed rafter tails under the moss, each tied into the top plate.
        for i in 0..7 {
            let z = start + 0.23 + i as f32 * 0.565;
            block(
                m,
                frame,
                [s * (slope - 0.42), -0.19, z],
                [0.89, 0.145, 0.123],
                wood,
            )?;
        }
        for row in 0..9 {
            let begin = row as f32 * run - 0.04;
            let mut z = start - 0.071;
            let mut col = 0;
            while z < end + 0.07 {
                let w = if row % 2 == 0 && col == 0 {
                    width * 0.5
                } else {
                    width
                };
                let remaining = end + 0.07 - z;
                let next = if remaining < w + 0.13 {
                    end + 0.07
                } else {
                    z + w * rng.range(0.9, 1.08)
                };
                let lip = begin + run + rng.range(0.033, 0.079);
                let height = rng.range(0.038, 0.071);
                let point = |along, up, depth| Vec3::new(s * along, up, depth);
                let a = point(lip, height, z);
                let b = point(lip + rng.range(-0.02, 0.02), height, next - 0.006);
                let color = rgb(69, 57, 41).lerp(moss, rng.range(0.15, 0.95));
                quad(
                    m,
                    &frame,
                    [
                        point(begin, 0.004, z),
                        a,
                        b,
                        point(begin, 0.004, next - 0.006),
                    ],
                    Vec3::Y,
                    color,
                )?;
                let edge = |p: Vec3| Vec3::new(p.x, -0.003, p.z);
                quad(
                    m,
                    &frame,
                    [a, edge(a), edge(b), b],
                    s * Vec3::X,
                    color.lerp(bark, 0.65),
                )?;
                if col == 0 || next >= end + 0.07 {
                    let p = if col == 0 { a } else { b };
                    let n = if col == 0 { -Vec3::Z } else { Vec3::Z };
                    quad(
                        m,
                        &frame,
                        [
                            point(begin, 0.004, p.z),
                            p,
                            edge(p),
                            point(begin, -0.003, p.z),
                        ],
                        n,
                        wood,
                    )?;
                }
                // Little torn mats of moss hang down past the eaves.
                if row == 8 && rng.chance(0.65) {
                    let at = a.lerp(b, 0.4) + s * Vec3::X * 0.006;
                    let tip = at - Vec3::Y * rng.range(0.08, 0.21) + s * Vec3::X * 0.042;
                    quad(
                        m,
                        &frame,
                        [
                            at - Vec3::Z * 0.056,
                            at + Vec3::Z * 0.09,
                            tip + Vec3::Z * 0.017,
                            tip,
                        ],
                        s * Vec3::X,
                        moss,
                    )?;
                }
                z = next;
                col += 1;
            }
        }
    }
    block(
        m,
        Mat4::IDENTITY,
        [0., ridge + 0.014, mid - 0.07],
        [0.205, 0.17, 4.35],
        wood,
    )?;
    Ok(())
}

/// A deep wooden trough hung below one of the windows, with strap iron
/// on both ends and long leaves turning out towards the light.
pub(super) fn herb_box(m: &mut Mesh, frame: Mat4, rng: &mut SplitMix64) -> EngineResult<()> {
    let oak = rgb(134, 88, 45);

    block(m, frame, [0., 0., -0.178], [0.86, 0.204, 0.31], oak)?;
    block(
        m,
        frame,
        [0., 0.083, -0.18],
        [0.91, 0.054, 0.343],
        rgb(166, 114, 64),
    )?;
    block(
        m,
        frame,
        [0., 0.11, -0.18],
        [0.79, 0.032, 0.256],
        rgb(55, 40, 26),
    )?;
    for s in [-1., 1.] {
        block(
            m,
            frame,
            [0.326 * s, -0.018, -0.336],
            [0.038, 0.205, 0.02],
            rgb(53, 45, 34),
        )?;
    }
    for _ in 0..25 {
        let root = Vec3::new(rng.range(-0.36, 0.36), 0.108, rng.range(-0.29, -0.13));
        let bend = root
            + Vec3::new(
                rng.range(-0.12, 0.12),
                rng.range(0.09, 0.24),
                rng.range(-0.10, 0.02),
            );
        let tip = bend + Vec3::new(rng.range(-0.115, 0.115), rng.range(-0.15, 0.08), -0.115);
        let leaf = rgb(42, 78, 38).lerp(rgb(147, 171, 68), rng.unit());
        let across = Vec3::X * rng.range(0.021, 0.049);
        let points = [root, bend - across, tip, bend + across];
        for normal in [-Vec3::Z, Vec3::Z] {
            quad(m, &frame, points, normal, leaf)?;
        }
    }
    Ok(())
}

/// A rough corner post with long, chipped strips of the bark still on it.
fn post(m: &mut Mesh, centre: Vec3, rng: &mut SplitMix64) -> EngineResult<()> {
    let bark = rgb(82, 55, 37);
    block(
        m,
        Mat4::IDENTITY,
        centre.to_array(),
        [0.183, WALL, 0.183],
        bark,
    )?;
    let outward = centre.signum();
    let turn = if outward.x > 0. {
        -FRAC_PI_2
    } else {
        FRAC_PI_2
    };
    let end = if outward.z < 0. { 0. } else { PI };
    for angle in [turn, end] {
        let frame = Mat4::from_translation(centre) * Mat4::from_rotation_y(angle);
        for i in -1..=1 {
            let x = i as f32 * 0.051;
            let y = rng.range(-0.15, 0.15);
            let low = rng.range(-1.07, -0.65);
            let high = rng.range(0.52, 1.08);
            let a = Vec3::new(x - 0.017, low, -0.092);
            let b = Vec3::new(x + 0.013, y, -0.109);
            let c = Vec3::new(x + 0.019, high, -0.094);
            let d = Vec3::new(x - 0.024, y, -0.101);
            quad(
                m,
                &frame,
                [a, b, c, d],
                -Vec3::Z,
                bark.lerp(rgb(166, 127, 83), rng.range(0.16, 0.64)),
            )?;
        }
    }
    Ok(())
}

pub(super) fn glow(room: &mut Mesh, glass: &mut Mesh, day: &mut Mesh) -> EngineResult<()> {
    // Appending carries per-point surfaces into the same draw. Keep the
    // window frames and timber dark while the glass glows at dusk.
    glass.set_surface_material(
        SurfaceMaterial {
            roughness: 0.34,
            emission: engine::settlement::draw::NIGHT_WINDOW_GLOW,
            ..SurfaceMaterial::DEFAULT
        }
        .on_glow_channel(engine::settlement::draw::NIGHT_WINDOW_GLOW_CHANNEL),
    );
    room.append_translated(glass, Vec3::ZERO)?;
    day.set_surface_material(
        SurfaceMaterial {
            roughness: 0.36,
            emission: engine::settlement::draw::INSIDE_PANE_GLOW * 0.55,
            ..SurfaceMaterial::DEFAULT
        }
        .on_glow_channel(engine::settlement::draw::DAYLIGHT_GLOW_CHANNEL),
    );
    room.append_translated(day, Vec3::ZERO)?;
    Ok(())
}

// A recurved bargeboard lifts each end of the front eave. Pegged
// gilt leaves around the gable window echo the high bower's fan.
fn gable(m: &mut Mesh, ridge: f32, variant: u32) -> EngineResult<()> {
    use super::bower::{leaf, rib};
    let frame = Mat4::from_translation(-Vec3::Z * 2.235);
    let gold = rgb(219, 160, 79);
    for side in [-1., 1.] {
        let p = |x: f32, y: f32| Vec3::new(side * x, y, 0.);
        let edge = ridge - (ridge - WALL) * 2.41 / HALF;
        let up = 0.46 + 0.12 * side * if variant == 0 { 1. } else { -1. };
        let path = [
            p(0., ridge + 0.06),
            p(0.1, ridge),
            p(1.9, WALL + 0.1),
            p(2.21, edge + 0.12),
            p(2.46, edge + 0.05),
            p(2.73, edge + 0.12),
            p(2.95, edge + up),
            p(2.94, edge + up + 0.19),
        ];
        rib(m, frame, &path, 0.134, 0.04, rgb(126, 65, 33))?;
        let trim = path.map(|v| v - Vec3::Z * (0.133 - v.x.abs() * 0.023));
        rib(m, frame, &trim, 0.034, 0.017, gold)?;
        let base = Mat4::from_translation(-Vec3::Z * (DEPTH + 0.16));
        rib(
            m,
            base,
            &[
                p(0., WALL + 0.1),
                p(0.55, WALL + 0.17),
                p(1.08, WALL + 0.12),
                p(1.83, WALL - 0.18),
                p(2.02, WALL - 0.71),
            ],
            0.086,
            0.047,
            rgb(150, 90, 52),
        )?;
        for j in 0..4 {
            let t = j as f32 * 0.17;
            let root = p(0.44 + t, WALL + 0.16) - Vec3::Z * 0.105;
            leaf(
                m,
                base,
                root,
                root + p(0.082 + t * 0.32, 0.49 - t * 0.57),
                0.065,
                gold,
            )?;
        }
        let root = p(2.53, edge + 0.06) - Vec3::Z * 0.076;
        leaf(m, frame, root, root + p(0.27, 0.52), 0.091, gold)?;
        leaf(m, frame, root, root + p(0.062, 0.37), 0.065, gold)?;
    }
    Ok(())
}

pub(super) fn cottage(variant: u32) -> EngineResult<Cottage> {
    let mut m = Mesh::new();
    let mut lining = Mesh::new();
    let mut room = Mesh::new();
    let mut solids = Vec::new();
    let mut glass = Mesh::new();
    let mut day = Mesh::new();
    let mut rng = SplitMix64::new(u64::from(variant));
    let (ridge, paint, moss) = match variant % 3 {
        0 => (4.11, rgb(117, 64, 33), rgb(111, 123, 55)),
        1 => (3.89, rgb(49, 92, 84), rgb(80, 113, 60)),
        _ => (4.19, rgb(143, 83, 44), rgb(132, 137, 68)),
    };
    let oak = rgb(102, 68, 43);
    let front = Mat4::from_translation(-Vec3::Z * DEPTH);
    let back = Mat4::from_translation(Vec3::Z * DEPTH) * Mat4::from_rotation_y(PI);
    for (wall, doorway) in [(front, true), (back, false)] {
        siding(
            &mut m,
            &mut lining,
            &mut solids,
            wall,
            HALF,
            ridge - WALL,
            doorway,
            &mut rng,
        )?;
        block(
            &mut m,
            wall,
            [0., WALL - 0.09, -0.092],
            [4.34, 0.18, 0.18],
            oak,
        )?;
        for s in [-1., 1.] {
            brace(
                &mut m,
                wall,
                Vec3::new(s * 1.45, WALL, -0.088),
                Vec3::new(s * 0.50, ridge - 0.53, -0.088),
                0.112,
                oak,
            )?;
        }
    }
    for s in [-1., 1.] {
        let side =
            Mat4::from_translation(Vec3::X * (s * 2.045)) * Mat4::from_rotation_y(-s * FRAC_PI_2);
        siding(
            &mut m,
            &mut lining,
            &mut solids,
            side,
            DEPTH,
            0.,
            false,
            &mut rng,
        )?;
        block(
            &mut m,
            side,
            [0., WALL - 0.14, -0.08],
            [3.92, 0.17, 0.15],
            oak,
        )?;
        for t in [-1., 1.] {
            post(&mut m, Vec3::new(2.013 * s, WALL * 0.5, t * 1.54), &mut rng)?;
            brace(
                &mut m,
                side,
                Vec3::new(1.54 * t, 1.54, -0.07),
                Vec3::new(1.09 * t, WALL - 0.15, -0.07),
                0.104,
                oak,
            )?;
        }
        let side_light = side * Mat4::from_translation(Vec3::new(-s * 0.25, 1.27, 0.));
        window(&mut room, &mut glass, &mut day, side_light, 1.06)?;
        let pane = front * Mat4::from_translation(Vec3::new(s * 1.34, 1.32, 0.));
        window(&mut room, &mut glass, &mut day, pane, 0.89)?;
        // The pine is directly behind the shelves. Look out on either side.
        let rear = back * Mat4::from_translation(Vec3::new(s * 1.46, 1.57, 0.));
        window(&mut room, &mut glass, &mut day, rear, 0.8)?;
        if s < 0. || variant % 3 == 1 {
            herb_box(
                &mut m,
                pane * Mat4::from_translation(Vec3::new(0., -0.57, 0.)),
                &mut rng,
            )?;
        }
        // Bracket and pegged end of the tie beam under the projecting gable.
        let bracket = front
            * Mat4::from_translation(Vec3::new(s * 1.945, 0., 0.))
            * Mat4::from_rotation_y(FRAC_PI_2);
        brace(
            &mut m,
            bracket,
            Vec3::new(0., 1.61, 0.),
            Vec3::new(0.48, WALL - 0.14, 0.),
            0.104,
            oak,
        )?;
    }
    window(
        &mut room,
        &mut glass,
        &mut day,
        front * Mat4::from_translation(Vec3::new(0., WALL + 0.45, 0.)),
        0.64,
    )?;
    let porch = entrance(&mut m, &mut glass, &mut solids, front, paint)?;
    let mut furniture = Mesh::new();
    let inside = furnish(
        &mut furniture,
        &mut lining,
        &mut glass,
        &mut solids,
        variant,
        paint,
    )?;
    roof(&mut m, &mut solids, ridge, moss, &mut rng)?;
    gable(&mut m, ridge, variant)?;
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.87,
        ..SurfaceMaterial::DEFAULT
    });
    m.set_growth(Growth {
        moss: 0.22,
        lichen: 0.09,
        stains: 0.24,
    })?;
    glow(&mut room, &mut glass, &mut day)?;
    Ok(Cottage {
        mesh: m,
        lining,
        room,
        furniture,
        // Open to the rafters: the camera looks down from under the ridge.
        space: Room::new(Vec3::Y * ridge * 0.5, Vec3::new(HALF, ridge * 0.5, DEPTH))
            .roomier_than_it_looks()
            .walled(),
        solids,
        lamps: [porch, inside],
        door: sill(front, JAMB, HEAD),
    })
}
