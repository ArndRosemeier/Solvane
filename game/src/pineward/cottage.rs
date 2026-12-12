//! Pineward cottages, in metres above the deck. The front gable faces -Z.
//! See calibration/pineward/concept/{approach,porch}.png.

use crate::land::{add_box, quad};
use engine::prelude::*;
use engine::rng::SplitMix64;
use std::f32::consts::{FRAC_PI_2, PI};

const WALL: f32 = 2.28;

fn block(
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
    frame: Mat4,
    half: f32,
    rise: f32,
    rng: &mut SplitMix64,
) -> EngineResult<()> {
    let back = rgb(53, 38, 28);
    let pine = rgb(133, 95, 64);
    block(
        m,
        frame,
        [0., WALL / 2., 0.07],
        [half * 2., WALL, 0.14],
        back,
    )?;
    // The triangular gables are carried on the two end walls only.
    let gable = if rise > 0. { 9 } else { 0 };
    for row in 0..12 + gable {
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

fn window(m: &mut Mesh, glass: &mut Mesh, frame: Mat4, scale: f32) -> EngineResult<()> {
    let at = frame * Mat4::from_scale(Vec3::splat(scale));
    let frame = rgb(80, 51, 30);
    let trim = rgb(150, 106, 61);

    block(m, at, [0., 0., -0.035], [0.85, 1.01, 0.05], rgb(43, 30, 21))?;
    for s in [-1., 1.] {
        block(m, at, [s * 0.378, 0., -0.09], [0.084, 1.04, 0.12], trim)?;
        block(m, at, [0., s * 0.467, -0.108], [0.97, 0.097, 0.19], trim)?;
        for row in [-1., 1.] {
            let glow = if row > 0. {
                rgb(255, 154, 58)
            } else {
                rgb(255, 194, 88)
            };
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

fn entrance(m: &mut Mesh, glass: &mut Mesh, front: Mat4, paint: Color) -> EngineResult<()> {
    let iron = rgb(42, 38, 31);
    let oak = rgb(138, 92, 52);

    block(
        m,
        front,
        [0., 1.02, -0.040],
        [1.11, 2.04, 0.05],
        rgb(44, 30, 18),
    )?;
    for i in -3..=3 {
        let tint = paint.lerp(oak, if i % 2 == 0 { 0.14 } else { 0.04 });
        block(
            m,
            front,
            [i as f32 * 0.144, 1.03, -0.078],
            [0.138, 1.98, 0.045],
            tint,
        )?;
    }
    for s in [-1., 1.] {
        block(m, front, [s * 0.56, 1.06, -0.09], [0.105, 2.12, 0.19], oak)?;
        block(
            m,
            front,
            [0., 1.04 + s * 1.01, -0.115],
            [1.32, 0.118, 0.198],
            oak,
        )?;
        block(
            m,
            front,
            [-0.343, 1.04 + s * 0.67, -0.121],
            [0.38, 0.058, 0.04],
            iron,
        )?;
        block(
            m,
            front,
            [-0.46, 1.04 + s * 0.67, -0.134],
            [0.049, 0.14, 0.037],
            iron,
        )?;
    }
    block(m, front, [0.361, 1.01, -0.12], [0.08, 0.26, 0.058], iron)?;
    block(
        m,
        front,
        [0.342, 1.01, -0.176],
        [0.115, 0.045, 0.077],
        rgb(190, 130, 54),
    )?;
    // A lantern hanging clear of the lintel from an oak peg.
    block(m, front, [0.73, 2.147, -0.254], [0.079, 0.088, 0.57], oak)?;
    block(m, front, [0.73, 2.024, -0.415], [0.023, 0.19, 0.023], iron)?;
    block(
        glass,
        front,
        [0.73, 1.81, -0.415],
        [0.154, 0.238, 0.154],
        rgb(255, 205, 118),
    )?;
    for s in [-1., 1.] {
        block(
            m,
            front,
            [0.73, 1.81 + s * 0.131, -0.415],
            [0.222, 0.034, 0.222],
            iron,
        )?;
        for t in [-1., 1.] {
            block(
                m,
                front,
                [0.73 + s * 0.077, 1.81, -0.415 + t * 0.077],
                [0.014, 0.25, 0.014],
                iron,
            )?;
        }
    }
    Ok(())
}

/// Roof planes run along Z. Each shingle covers the next course with
/// a raised, irregular drip edge. The solid underlay closes the gaps.
fn roof(m: &mut Mesh, ridge: f32, moss: Color, rng: &mut SplitMix64) -> EngineResult<()> {
    let bark = rgb(71, 46, 29);
    let wood = rgb(116, 76, 45);
    let angle = ((ridge - WALL) / 2.05).atan();
    let slope = 2.41 / angle.cos();
    let run = slope / 9.;
    let start = -2.12;
    let end = 1.74;
    let mid = (start + end) / 2.;
    let width = (end - start) / 11.;
    for s in [-1., 1.] {
        let frame = Mat4::from_translation(Vec3::Y * ridge) * Mat4::from_rotation_z(-s * angle);
        let x = s * slope * 0.5;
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
fn herb_box(m: &mut Mesh, frame: Mat4, rng: &mut SplitMix64) -> EngineResult<()> {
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

pub(super) fn cottage(variant: u32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut glass = Mesh::new();
    let mut rng = SplitMix64::new(u64::from(variant));
    let (ridge, paint, moss) = match variant % 3 {
        0 => (4.11, rgb(117, 64, 33), rgb(111, 123, 55)),
        1 => (3.89, rgb(49, 92, 84), rgb(80, 113, 60)),
        _ => (4.19, rgb(143, 83, 44), rgb(132, 137, 68)),
    };
    let oak = rgb(102, 68, 43);
    let front = Mat4::from_translation(-Vec3::Z * 1.6);
    let back = Mat4::from_translation(Vec3::Z * 1.6) * Mat4::from_rotation_y(PI);
    for wall in [front, back] {
        siding(&mut m, wall, 2.05, ridge - WALL, &mut rng)?;
        block(&mut m, wall, [0., 2.26, -0.092], [4.34, 0.18, 0.18], oak)?;
        for s in [-1., 1.] {
            brace(
                &mut m,
                wall,
                Vec3::new(s * 1.45, 2.31, -0.088),
                Vec3::new(s * 0.50, ridge - 0.53, -0.088),
                0.112,
                oak,
            )?;
        }
    }
    for s in [-1., 1.] {
        let side =
            Mat4::from_translation(Vec3::X * (s * 2.045)) * Mat4::from_rotation_y(-s * FRAC_PI_2);
        siding(&mut m, side, 1.6, 0., &mut rng)?;
        block(&mut m, side, [0., 2.136, -0.08], [3.92, 0.17, 0.15], oak)?;
        for t in [-1., 1.] {
            post(&mut m, Vec3::new(2.013 * s, WALL * 0.5, t * 1.54), &mut rng)?;
            brace(
                &mut m,
                side,
                Vec3::new(1.54 * t, 1.54, -0.07),
                Vec3::new(1.09 * t, 2.11, -0.07),
                0.104,
                oak,
            )?;
        }
        let side_light = side * Mat4::from_translation(Vec3::new(-s * 0.25, 1.27, 0.));
        window(&mut m, &mut glass, side_light, 1.06)?;
        let pane = front * Mat4::from_translation(Vec3::new(s * 1.34, 1.32, 0.));
        window(&mut m, &mut glass, pane, 0.89)?;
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
            Vec3::new(0.48, 2.144, 0.),
            0.104,
            oak,
        )?;
    }
    window(
        &mut m,
        &mut glass,
        front * Mat4::from_translation(Vec3::new(0., 2.81, 0.)),
        0.72,
    )?;
    entrance(&mut m, &mut glass, front, paint)?;
    roof(&mut m, ridge, moss, &mut rng)?;
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.87,
        ..SurfaceMaterial::DEFAULT
    });
    m.set_growth(Growth {
        moss: 0.22,
        lichen: 0.09,
        stains: 0.24,
    })?;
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
    m.append_translated(&glass, Vec3::ZERO)?;
    Ok(m)
}
