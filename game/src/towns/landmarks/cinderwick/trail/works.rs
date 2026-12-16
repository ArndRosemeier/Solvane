//! Last Shift. The dead aqueduct frames a wheel still turning under
//! residual pressure. Both bearings stand on the same pair of stone plinths.
use super::*;
use crate::land::add_arch;

const AXLE_X: f32 = -1.35;
const REAR: f32 = -10.6;
const FRONT: f32 = -4.02;
const R: f32 = 7.72;

pub(super) fn build(s: &mut Site<'_>) -> EngineResult<()> {
    let center = v(
        AXLE_X,
        s.ground(AXLE_X, -7.3).y + R + 1.24,
        (REAR + FRONT) * 0.5,
    );
    aqueduct(s, center.y + 0.93)?;
    pier(s, AXLE_X, FRONT, 2.69, center.y - 0.44)?;
    let axle = center + Vec3::Z * 0.19;
    drum(&mut s.metal, axle, Vec3::Z, 0.68, 10.22, iron())?;
    for sign in [-1., 1.] {
        let p = axle + Vec3::Z * 4.85 * sign;
        drum(&mut s.metal, p, Vec3::Z, 1.08, 0.56, patina())?;
        drum(
            &mut s.metal,
            p + Vec3::Z * sign * 0.27,
            Vec3::Z,
            0.72,
            0.33,
            brass(),
        )?;
        for i in 0..12 {
            let (a, b) = (TAU * i as f32 / 12.).sin_cos();
            drum(
                &mut s.metal,
                p + v(a * 0.9, b * 0.9, 0.),
                Vec3::Z,
                0.071,
                0.71,
                iron(),
            )?;
        }
    }
    s.art.wheel(flywheel()?, s.place(center), -3.5);
    // Keep the entire rim off the ground. A coarse ring of solid chords
    // guards the lower sweep without filling the open space below the axle.
    for i in -3..=3 {
        let x = i as f32 * 1.95;
        let y = -(R * R - x * x).sqrt();
        let p = center + v(x, y, 0.);
        s.solid(p - Vec3::Y * 0.62, v(1.95, 1.24, 1.45));
    }

    // Twin flanged iron arteries sink into the rock west of the path.
    for (x, dye) in [(-6.3, copper()), (-4.83, patina())] {
        let lip = v(x, center.y - 4.1, -3.46);
        let ground = s.ground(x, 1.4);
        let buried = ground - Vec3::Y * 0.65;
        let back = lip - Vec3::Z * 2.19;
        let top = lip + Vec3::Z * 0.72 - Vec3::Y * 0.42;
        let plinth = s.ground(x, -5.2) - Vec3::Y * 1.4;
        let size = v(1.49, (back.y - plinth.y - 0.28).max(0.27), 1.67);
        block(&mut s.stone, plinth, size, rgb(170, 149, 117))?;
        s.solid(plinth, size);
        for (a, b) in [
            (back, lip),
            (lip, top),
            (top, top.lerp(buried, 0.49)),
            (top.lerp(buried, 0.49), buried),
        ] {
            bazaar::pipe(&mut s.metal, a, b, 0.56, dye)?;
        }
        let pose = super::super::super::span(top, buried, 0.);
        s.art.solid(
            Place {
                position: pose.position + s.at.position,
                ..pose
            },
            v(0.56, 0.56, top.distance(buried) * 0.5),
        );
        s.solid(buried - v(0., 0., 0.38), v(1.21, 1.94, 1.91));
    }

    let boiler = s.ground(4.93, 0.53) + Vec3::Y * 1.66;
    bazaar::boiler(&mut s.metal, boiler, true)?;
    s.solid(boiler - Vec3::Y * 0.85, v(2.62, 1.7, 1.68));
    for d in [-1., 1.] {
        let root = s.ground(boiler.x + d * 0.94, boiler.z) - Vec3::Y * 0.78;
        let size = v(0.41, (boiler.y - root.y - 0.36).max(0.3), 1.67);
        block(&mut s.stone, root, size, rgb(184, 155, 132))?;
        s.solid(root, size);
    }
    let elbow = boiler + Vec3::X * 2.45;
    bazaar::pipe(&mut s.metal, boiler, elbow, 0.287, patina())?;
    let end = s.ground(elbow.x, elbow.z) - Vec3::Y * 0.55;
    bazaar::pipe(&mut s.metal, elbow, end, 0.287, copper())?;
    s.solid(end, v(0.63, elbow.y - end.y, 0.63));
    s.art.steam.push(s.at.position + boiler + v(0.6, 1.47, 0.));
    let hook = v(AXLE_X, center.y - 3., FRONT + 2.45);
    beam(
        &mut s.oak,
        hook - Vec3::Z * 1.62,
        hook + Vec3::Z * 0.24,
        0.18,
        rgb(226, 177, 124),
    )?;
    beam(
        &mut s.oak,
        hook,
        hook - v(0., 1.21, 1.52),
        0.14,
        rgb(195, 145, 111),
    )?;
    s.lamp(hook, 1.1)
}

// The broken left pier has dropped courses and a stump of the conduit.
fn aqueduct(s: &mut Site<'_>, spring: f32) -> EngineResult<()> {
    let tint = rgb(227, 206, 171);
    let pitch = 8.36;
    for i in -2..=1 {
        let x = AXLE_X + pitch * i as f32;
        let top = spring + if i == -2 { -1.58 } else { 4.43 };
        pier(s, x, REAR, 2.19, top)?;
        if i <= -2 {
            continue;
        }
        let size = v(2.21, 0.44, 2.42);
        block(&mut s.stone, v(x, spring, REAR), size, tint)?;
        if i == 1 {
            continue;
        }
        let p = v(x + pitch * 0.5, spring, REAR);
        let width = pitch - 2.12;
        add_arch(
            &mut s.stone,
            &Mat4::from_translation(p),
            v(width, 4.35, 1.91),
            tint,
        )?;
        s.solid(p + Vec3::Y * 3.06, v(width, 1.31, 1.91));
        for d in [-1., 1.] {
            let face = p + Vec3::Z * d;
            let sample = |j: usize| {
                let (y, x) = (TAU * j as f32 / 36.).sin_cos();
                face + v(x, y, 0.) * (width * 0.5 + 0.18)
            };
            for j in 0..18 {
                beam(
                    &mut s.stone,
                    sample(j),
                    sample(j + 1),
                    if j == 8 || j == 9 { 0.64 } else { 0.42 },
                    if j % 3 == 0 { rgb(204, 186, 154) } else { tint },
                )?;
            }
            block(
                &mut s.stone,
                face + Vec3::Y * 4.06,
                v(pitch, 0.32, 0.36),
                tint,
            )?;
            for k in 0..7 {
                if i == 0 && k > 3 || k == 1 {
                    continue;
                }
                block(
                    &mut s.stone,
                    face + v(k as f32 * 0.92 - 2.76, 4.35, 0.),
                    v(0.9, 0.51, 0.45),
                    tint,
                )?;
            }
        }
    }
    Ok(())
}

fn pier(s: &mut Site<'_>, x: f32, z: f32, width: f32, top: f32) -> EngineResult<()> {
    let root = s.ground(x, z) - Vec3::Y * 2.35;
    let height = (top - root.y).max(0.32);
    let count = (height / 0.93).ceil().max(1.) as usize;
    let h = height / count as f32;
    for i in 0..count {
        let p = root + Vec3::Y * i as f32 * h;
        let size = width + if i % 4 == 0 { 0.13 } else { 0. };
        let tone = if i % 5 == 1 {
            rgb(183, 167, 137)
        } else {
            rgb(222, 207, 181)
        };
        block(&mut s.stone, p, v(size, h, size), tone)?;
    }
    for y in [top - 0.82, top - 0.23] {
        block(
            &mut s.stone,
            v(x, y, z),
            v(width + 0.39, 0.25, width + 0.39),
            rgb(192, 180, 158),
        )?;
    }
    s.solid(root, v(width + 0.06, height, width + 0.06));
    Ok(())
}

fn flywheel() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let point = |i: usize, d: f32, z: f32| {
        let (x, y) = (TAU * i as f32 / 60.).sin_cos();
        v(x * d * R, y * d * R, z)
    };
    for i in 0..60 {
        let tint = if i % 7 < 2 {
            patina()
        } else {
            rgb(203, 100, 51)
        };
        beam(&mut m, point(i, 1., 0.), point(i + 1, 1., 0.), 1.33, iron())?;
        for sign in [-1., 1.] {
            let z = sign * 0.58;
            beam(&mut m, point(i, 1., z), point(i + 1, 1., z), 0.63, tint)?;
            beam(
                &mut m,
                point(i, 0.929, z),
                point(i + 1, 0.929, z),
                0.28,
                brass(),
            )?;
            drum(
                &mut m,
                point(i, 1., sign * 0.905),
                Vec3::Z,
                0.093,
                0.14,
                iron(),
            )?;
        }
        if i % 5 == 0 {
            let near = point(i, 0.21, 0.);
            let far = point(i, 0.95, 0.);
            beam(&mut m, near, far, 0.63, copper())?;
            for sign in [-1., 1.] {
                let offset = Vec3::Z * 0.31 * sign;
                beam(&mut m, near + offset, far + offset, 0.15, iron())?;
                beam(
                    &mut m,
                    point(i, 0.76, 0.),
                    point((i + if sign > 0. { 1 } else { 59 }) % 60, 0.96, 0.),
                    0.22,
                    brass(),
                )?;
            }
            for d in [0.24, 0.41, 0.69, 0.91] {
                drum(&mut m, point(i, d, 0.), Vec3::Z, 0.108, 0.83, brass())?;
            }
        }
    }
    for (r, depth, tint) in [
        (2.1, 1.71, patina()),
        (1.84, 1.97, copper()),
        (1.29, 2.21, brass()),
    ] {
        drum(&mut m, Vec3::ZERO, Vec3::Z, r, depth, tint)?;
    }
    bazaar::metal(&mut m);
    Ok(m)
}
