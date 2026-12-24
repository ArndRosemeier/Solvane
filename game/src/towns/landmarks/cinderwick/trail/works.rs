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
    spoil(s)?;
    pier(s, AXLE_X, FRONT, 2.69, center.y - 0.44)?;
    // Vines spread out of the bearing's wet drip ledge. Keep the centre
    // of the facade bare so the lantern reads on the way back down the path.
    for sign in [-1., 1.] {
        let start = v(AXLE_X + sign * 1.26, center.y - 0.49, FRONT + 1.49);
        let mut stem = start;
        for i in 0..7 {
            let t = i as f32 * 1.57 + sign;
            let next = stem + v(0.11 * t.sin(), -0.42, 0.07 * t.cos());
            beam(&mut s.oak, stem, next, 0.061, rgb(118, 112, 54))?;
            roost::bracken(&mut s.oak, next, 0.87 - i as f32 * 0.082)?;
            stem = next;
        }
    }
    let axle = center + Vec3::Z * 0.19;
    drum(&mut s.metal, axle, Vec3::Z, 0.68, 10.22, iron())?;
    for sign in [-1., 1.] {
        let p = axle + Vec3::Z * 4.85 * sign;
        drum(&mut s.metal, p, Vec3::Z, 1.08, 0.56, oxide())?;
        drum(
            &mut s.metal,
            p + Vec3::Z * sign * 0.27,
            Vec3::Z,
            0.72,
            0.33,
            rgb(183, 139, 92),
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
    for (x, dye) in [(-6.3, rgb(142, 85, 58)), (-4.83, rgb(81, 116, 104))] {
        let lip = v(x, center.y - 4.1, -3.46);
        let ground = s.ground(x, 1.4);
        let buried = ground - Vec3::Y * 0.65;
        let back = lip - Vec3::Z * 2.19;
        let top = lip + Vec3::Z * 0.72 - Vec3::Y * 0.42;
        let plinth = s.ground(x, -5.2) - Vec3::Y * 1.4;
        let size = v(1.49, (back.y - plinth.y - 0.28).max(0.27), 1.67);
        block(&mut s.stone, plinth, size, rgb(170, 149, 117))?;
        s.solid(plinth, size);
        // (The last length goes into the end of the one before.)
        for (a, b, r) in [
            (back, lip, 0.56),
            (lip, top, 0.56),
            (top, top.lerp(buried, 0.49), 0.56),
            (top.lerp(buried, 0.49), buried, 0.545),
        ] {
            bazaar::pipe(&mut s.metal, a, b, r, dye)?;
            if a.distance(b) > 1.45 {
                scale(&mut s.metal, a, b, r)?;
            }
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
    for k in -2..2 {
        let start = boiler + Vec3::X * (k as f32 * 0.62);
        scale(&mut s.metal, start, start + Vec3::X * 0.62, 0.82)?;
    }
    s.solid(boiler - Vec3::Y * 0.85, v(2.62, 1.7, 1.68));
    for d in [-1., 1.] {
        let root = s.ground(boiler.x + d * 0.94, boiler.z) - Vec3::Y * 0.78;
        let size = v(0.41, (boiler.y - root.y - 0.36).max(0.3), 1.67);
        block(&mut s.stone, root, size, rgb(184, 155, 132))?;
        s.solid(root, size);
    }
    let elbow = boiler + Vec3::X * 2.45;
    bazaar::pipe(&mut s.metal, boiler, elbow, 0.287, oxide())?;
    let end = s.ground(elbow.x, elbow.z) - Vec3::Y * 0.55;
    bazaar::pipe(&mut s.metal, elbow, end, 0.287, rgb(139, 91, 62))?;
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
    texture_layer(FacadeLayer::MetalPanel).apply_scaled(&mut s.metal, 1.6)?;
    s.lamp(hook, 1.1)
}

fn oxide() -> Color {
    rgb(70, 118, 102)
}

// Fit a rind of mineral scale between the boiler bands. Wear comes down
// in streaks from the wet seam of each pipe, leaving bare copper between.
fn scale(m: &mut Mesh, a: Vec3, b: Vec3, r: f32) -> EngineResult<()> {
    let dir = (b - a).normalize();
    let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(dir);
    let normal = |j: f32| side * (j * TAU / 48.).cos() + up * (j * TAU / 48.).sin();
    for i in 0..48 {
        let t = i as f32;
        let seed = a.x * 9.3 + a.z * 3.1;
        let reach = |k: f32| {
            ((k * 0.47 + seed).sin() * 0.32
                + (k * 1.25).cos() * 0.18
                + (k * 4.27).sin() * 0.13
                + 0.29)
                .clamp(0.01, 0.83)
        };
        if reach(t).max(reach(t + 1.)) < 0.14 {
            continue;
        }
        let vein = |j: f32, u: f32| a.lerp(b, 0.09 + u * reach(j)) + normal(j) * (r + 0.010);
        quad(
            m,
            &Mat4::IDENTITY,
            [vein(t, 0.), vein(t + 1., 0.), vein(t + 1., 1.), vein(t, 1.)],
            normal(t + 0.5),
            oxide().lerp(rgb(122, 98, 69), 0.45 + 0.42 * (seed + t * 0.78).sin()),
        )?;
    }
    Ok(())
}

// The old conduit shed its outer arch. Rocks settle into local ground,
// leaving the Brine Run and Shift Path clear, even under the eastern span.
fn spoil(s: &mut Site<'_>) -> EngineResult<()> {
    for (i, (x, z, size)) in [
        (-25., -9., 1.4),
        (-18., -8., 1.7),
        (-10., -7.9, 1.3),
        (-7.1, 1.1, 0.84),
        (-4.6, 1.8, 0.54),
        (-2.2, -2.5, 0.74),
        (4.5, 1.5, 0.45),
        (7.7, 0.6, 0.79),
        (16.1, -9.6, 1.34),
        (22.5, -8.7, 1.64),
        (30.6, -10., 1.93),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..6 {
            let t = i as f32 * 1.67 + j as f32 * 2.39;
            let r = size / (1. + j as f32 * 0.59);
            let d = if j == 0 { 0. } else { size * 0.93 };
            let p = s.ground(x + t.cos() * d, z + t.sin() * d);
            let h = r * (0.78 + 0.37 * t.sin());
            let base = p - Vec3::Y * r * 0.64;
            roost::crag(
                &mut s.stone,
                base,
                v(r, h + r * 0.64, r * 0.76),
                581 + (i * 6 + j) as u32,
                rgb(93, 92, 95),
            )?;
            if h > 0.38 {
                s.solid(base, v(r * 1.63, h * 0.9 + r * 0.64, r * 1.23));
            }
            if j == 1 || j == 4 {
                roost::bracken(&mut s.oak, p + v(0., -0.09, 0.19), 0.65 + 0.4 * r)?;
            }
        }
    }
    Ok(())
}

// Continuous arcade east and west, a jagged collapse at the western end.
fn aqueduct(s: &mut Site<'_>, spring: f32) -> EngineResult<()> {
    let tint = rgb(193, 187, 172);
    let pitch = 8.36;
    for i in -4..=4 {
        let x = AXLE_X + pitch * i as f32;
        let top = spring + if i == -4 { -2.35 } else { 4.43 };
        pier(s, x, REAR, 2.19, top)?;
        if i == -4 {
            for j in 0..4 {
                let w = 2. - j as f32 * 0.33;
                block(
                    &mut s.stone,
                    v(x + 0.48 - w * 0.22, top + j as f32 * 0.44, REAR),
                    v(w, 0.45, 1.78),
                    tint,
                )?;
            }
            continue;
        }
        // Alternating offsets and capped ledges catch the morning sun.
        if i % 2 != 0 {
            for j in 0..4 {
                let p = v(x - 0.93 + j as f32 * 0.54, spring + 0.38, REAR + 1.13);
                roost::bracken(&mut s.oak, p, 0.72 + j as f32 * 0.14)?;
            }
        }
        let size = v(2.21, 0.44, 2.46);
        block(&mut s.stone, v(x, spring, REAR), size, tint)?;
        if i == 4 || i == -3 {
            // A few bonded courses of the next arch remain at each break.
            let side = if i == 4 { 1. } else { -1. };
            for j in 0..5 {
                let t = j as f32;
                let width = 0.36 + t * 0.24;
                block(
                    &mut s.stone,
                    v(
                        x + side * (1. + width * 0.5),
                        spring + 0.38 + t * 0.46,
                        REAR,
                    ),
                    v(width, 0.47, 1.94 - t * 0.09),
                    tint,
                )?;
            }
            if i == 4 {
                continue;
            }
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
                    // Neighbours overlap at the joints: no two faces level.
                    if j == 8 || j == 9 { 0.64 } else { 0.42 } + (j % 2) as f32 * 0.016,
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
                if (i == -3 && k < 3) || (i == 0 && k > 3) || (k + i * 3) % 11 == 1 {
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
        let tone = rgb(141, 136, 119).lerp(
            rgb(217, 208, 184),
            0.55 + (x * 0.47 + i as f32 * 1.41).sin() * 0.41,
        );
        block(&mut s.stone, p, v(size, h, size), tone)?;
        // Projecting, staggered stones break up the sides and leave dark reveals.
        for sign in [-1., 1.] {
            let w = width * (0.48 + 0.14 * sign * (i as f32 * 3.15).cos());
            let edge = p + v(sign * (size - w) * 0.5, 0.025, size * 0.5);
            block(
                &mut s.stone,
                edge,
                v(w - 0.048, h - 0.049, 0.121 + 0.033 * sign),
                tone.lerp(rgb(84, 101, 64), 0.14 + sign * 0.09),
            )?;
        }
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
        let t = i as f32;
        let tint = rgb(172, 101, 63).lerp(
            oxide(),
            (0.23 + 0.43 * (t * 0.49).sin() + 0.16 * (t * 1.63).sin()).clamp(0., 1.),
        );
        beam(&mut m, point(i, 1., 0.), point(i + 1, 1., 0.), 1.33, iron())?;
        // Plates overlap their neighbours: each end lies past the rim's own,
        // every other one stands prouder.
        let long = |d: f32, z: f32| {
            let (a, b) = (point(i, d, z), point(i + 1, d, z));
            (a.lerp(b, -0.02), a.lerp(b, 1.02))
        };
        let proud = (i % 2) as f32 * 0.014;
        for sign in [-1., 1.] {
            let z = sign * 0.58;
            let (a, b) = long(1., z);
            beam(&mut m, a, b, 0.63 + proud, tint)?;
            beam(
                &mut m,
                point(i, 0.929, z),
                point(i + 1, 0.929, z),
                0.28,
                rgb(174, 123, 78),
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
            beam(&mut m, near, far, 0.63, rgb(143, 86, 57))?;
            for sign in [-1., 1.] {
                let offset = Vec3::Z * 0.31 * sign;
                beam(&mut m, near + offset, far + offset, 0.15, iron())?;
                beam(
                    &mut m,
                    point(i, 0.76, 0.),
                    point((i + if sign > 0. { 1 } else { 59 }) % 60, 0.96, 0.),
                    0.22,
                    rgb(174, 123, 78),
                )?;
            }
            for d in [0.24, 0.41, 0.69, 0.91] {
                drum(&mut m, point(i, d, 0.), Vec3::Z, 0.108, 0.83, brass())?;
            }
        }
    }
    for (r, depth, tint) in [
        (2.1, 1.71, oxide()),
        (1.84, 1.97, copper()),
        (1.29, 2.21, rgb(168, 114, 71)),
    ] {
        drum(&mut m, Vec3::ZERO, Vec3::Z, r, depth, tint)?;
    }
    bazaar::metal(&mut m);
    texture_layer(FacadeLayer::MetalPanel).apply_scaled(&mut m, 2.7)?;
    Ok(m)
}
