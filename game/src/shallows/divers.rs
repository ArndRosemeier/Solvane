//! The upturned hard hat on the shed is Pella's calling card. Look for its
//! cross-barred windows again at the submerged refuge under the Free Rent.
use crate::towns::{
    architecture::{panel, rib, sheet},
    landmarks::beam,
};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

fn brass() -> Color {
    rgb(232, 161, 67)
}
fn oak() -> Color {
    rgb(129, 78, 47)
}
fn tar() -> Color {
    rgb(56, 42, 34)
}
fn copper() -> Color {
    rgb(63, 139, 128)
}
fn patina(i: i32) -> Color {
    copper().lerp(rgb(183, 97, 52), 0.53 * (2.34 * i as f32).sin().max(0.))
}

fn round(m: &mut Mesh, p: Vec3, axis: Vec3, r: f32, depth: f32, c: Color) -> EngineResult<()> {
    m.append_translated(&Mesh::cylinder(p, axis, r, depth, 16, c)?, Vec3::ZERO)
}

fn glow(m: &mut Mesh, p: Vec3, r: f32, height: f32, color: Color) -> EngineResult<()> {
    let mut glass = Mesh::cylinder(p, Y, r, height, 10, color)?;
    glass.set_surface_material(SurfaceMaterial {
        emission: 1.55,
        roughness: 0.24,
        ..SurfaceMaterial::DEFAULT
    });
    m.append_translated(&glass, Vec3::ZERO)
}

fn port(m: &mut Mesh, p: Vec3, out: Vec3, r: f32) -> EngineResult<()> {
    let rim = brass();
    round(m, p, out, r, 0.42 * r, rim)?;
    round(
        m,
        p + out * (0.225 * r),
        out,
        0.79 * r,
        0.14 * r,
        rgb(27, 65, 66),
    )?;
    let center = p + out * (0.32 * r);
    for v in [Y, Y.cross(out)] {
        beam(
            m,
            center - v * 0.84 * r,
            center + v * 0.84 * r,
            if v == Y { 0.11 * r } else { 0.14 * r },
            rim,
        )?;
    }
    Ok(())
}

fn helmet(m: &mut Mesh, p: Vec3, r: f32, front: Vec3, up: Vec3) -> EngineResult<()> {
    let mut hat = Mesh::ball(p, r, brass())?;
    for (dy, radius, height) in [
        (-0.88, 0.68, 0.43),
        (-1.11, 0.83, 0.13),
        (-0.71, 0.78, 0.12),
    ] {
        round(
            &mut hat,
            p + up * (dy * r),
            up,
            radius * r,
            height * r,
            brass(),
        )?;
    }
    let right = front.cross(up);
    for dir in [front, right, -right] {
        port(&mut hat, p + dir * r * 0.974, dir, 0.49 * r)?;
    }
    hat.set_surface_material(SurfaceMaterial {
        metallic: 0.69,
        roughness: 0.37,
        ..Default::default()
    });
    m.append_translated(&hat, Vec3::ZERO)
}

// A hanging anchor cut out against the pale sign. Keep the two ropes
// clear of the arch of the entrance.
fn anchor(m: &mut Mesh, center: Vec3) -> EngineResult<()> {
    m.add_box(center, [0.064, 0.58, 0.70], rgb(231, 188, 128))?;
    for s in [-1., 1.] {
        let at = center + Z * s * 0.224;
        rib(
            m,
            [
                (at + Y * 0.27, 0.014),
                (at + Y * 0.58 - Z * s * 0.085, 0.014),
            ],
            tar(),
        )?;
    }
    let p = center + X * 0.048;
    beam(m, p - Y * 0.17, p + Y * 0.18, 0.037, tar())?;
    beam(
        m,
        p + Y * 0.082 - Z * 0.11,
        p + Y * 0.082 + Z * 0.11,
        0.044,
        tar(),
    )?;
    rib(
        m,
        [
            (p - Z * 0.195, 0.023),
            (p - Z * 0.125 - Y * 0.132, 0.022),
            (p - Y * 0.18, 0.026),
            (p + Z * 0.125 - Y * 0.132, 0.022),
            (p + Z * 0.195, 0.023),
        ],
        tar(),
    )?;
    round(m, p + Y * 0.17, X, 0.05, 0.052, tar())
}

pub(super) fn shed() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.set_surface_material(SurfaceMaterial::WOOD.with_variation(13., 3.));
    // Exterior boards end below the slope. A slatted window on each
    // side leaves a view of the road from the chart table.
    for i in -8..=8 {
        let z = i as f32 * 0.245;
        let grain = oak().lerp(rgb(181, 144, 102), 0.55 * (i as f32 * 7.7).cos().abs());
        m.add_box([0.084, 0.038, z], [3.196, 0.14, 0.239], grain)?;
        m.add_box([-1.57, 1.08, z], [0.094, 2.51, 0.24], patina(i))?;
    }
    for side in [-1., 1.] {
        let wall = Z * 1.996 * side;
        for i in -6..=6_i32 {
            let at = wall + X * (i as f32 * 0.239);
            if i.abs() < 3 {
                m.add_box(at + Y * 0.421, [0.23, 1.19, 0.082], patina(i))?;
                m.add_box(at + Y * 2.15, [0.23, 0.341, 0.082], patina(-i))?;
            } else {
                m.add_box(at + Y * 1.076, [0.23, 2.49, 0.082], patina(i))?;
            }
        }
        m.add_box(wall + Y * 1.015, [1.34, 0.072, 0.205], oak())?;
        m.add_box(wall + Y * 1.507, [0.055, 1.043, 0.059], tar())?;
        // A bench and the outer posts at each end of the shed.
        m.add_box(
            wall * 0.782 + Y * 0.543,
            [2.46, 0.095, 0.44],
            rgb(172, 115, 74),
        )?;
        for s in [-1., 1.] {
            m.add_box(
                wall * 0.782 + X * s + Y * 0.315,
                [0.129, 0.393, 0.378],
                oak(),
            )?;
            let post = wall * 0.935 + X * 1.529 * s;
            m.add_box(post + Y * 1.021, [0.208, 2.77, 0.214], oak())?;
            beam(
                &mut m,
                post + Y * 1.58,
                post + Y * 2.307 - Z * side * 0.67,
                0.136,
                tar(),
            )?;
        }
    }
    // Rafters and individually patched, riveted plates.
    for x in [-1.52, 0., 1.52] {
        m.add_box([x, 2.279, 0.], [0.173, 0.193, 4.27], oak())?;
        for s in [-1., 1.] {
            beam(
                &mut m,
                Vec3::new(x, 3.478, 0.),
                Vec3::new(x, 2.306, s * 2.209),
                0.146,
                oak(),
            )?;
        }
    }
    for s in [-1., 1.] {
        let slope = Vec3::new(0., -1.19, 2.23 * s);
        let roof = |i: f32, j: f32| X * (-1.75 + 0.5 * i) + Y * 3.58 + slope * (j / 4.);
        for i in 0..7 {
            for j in 0..4 {
                let (u, v) = (i as f32, j as f32);
                sheet(
                    &mut m,
                    [
                        roof(u, v),
                        roof(u + 1., v),
                        roof(u + 1., v + 1.),
                        roof(u, v + 1.),
                    ],
                    patina(i * 5 + j),
                )?;
                let nail = roof(u + 0.87, v + 0.912);
                round(&mut m, nail, Y, 0.021, 0.044, brass())?;
            }
        }
        m.add_box([0., 2.384, s * 2.21], [3.56, 0.091, 0.083], tar())?;
    }
    m.add_box([0., 3.551, 0.], [3.62, 0.15, 0.19], oak())?;
    // The survey chart and a desk visible through the door.
    m.add_box([-1.501, 1.605, 0.], [0.065, 0.84, 1.12], rgb(228, 202, 151))?;
    for i in 0..3 {
        let p = Vec3::new(-1.456, 1.42 + 0.127 * i as f32, -0.41);
        rib(
            &mut m,
            [
                (p, 0.013),
                (p + Z * 0.26 + Y * 0.063, 0.009),
                (p + Z * 0.54 - Y * 0.024, 0.014),
                (p + Z * 0.82 + Y * 0.085, 0.011),
            ],
            rgb(67, 117, 129),
        )?;
    }
    m.add_box([-1.158, 0.884, 0.], [0.557, 0.105, 1.962], oak())?;
    for z in [-0.77, 0.77] {
        m.add_box([-1.173, 0.481, z], [0.449, 0.725, 0.104], tar())?;
    }
    anchor(&mut m, Vec3::new(1.707, 1.765, -1.689))?;
    helmet(&mut m, Vec3::new(1.766, 2.727, 0.), 0.441, X, -Y)?;
    Ok(m)
}

// Storm damage peeled the strakes back on both sides. The split between
// the two halves runs all the way through. No deck crosses the dive lane.
fn gunwale(m: &mut Mesh, side: f32) -> EngineResult<()> {
    let point = |u: f32, t: f32| {
        let reach = 1.36 + 1.04 * (2. * t - t * t) - 0.58 * u * u;
        let y = -0.5 + 2.42 * t + 0.57 * u * u + side * u * 0.22;
        Vec3::new(side * reach, y, u * (4.08 + 0.29 * t))
    };
    let plank = rgb(118, 87, 56);
    let weed = rgb(80, 107, 55);
    for station in -6..=6_i32 {
        let u = station as f32 / 6.;
        let broken = (station + if side < 0. { 1 } else { 0 }).rem_euclid(5) == 2;
        let end = if broken { 0.64 } else { 1.035 };
        let at = |q| point(u, q) - X * side * 0.083;
        rib(
            m,
            [
                (at(0.), 0.152),
                (at(0.255), 0.139),
                (at(0.53), 0.126),
                (at(end), 0.119),
            ],
            tar(),
        )?;
        if !broken {
            let top = at(1.);
            // Green strands drape from the old rail into the gap below.
            for j in -2..=2 {
                let origin = top + Z * 0.065 * j as f32 + Y * 0.112;
                let down = origin + X * side * 0.247 - Y * (0.16 + 0.05 * j as f32);
                rib(
                    m,
                    [
                        (origin, 0.038),
                        (down, 0.029),
                        (down - Y * 0.27 + Z * 0.075, 0.003),
                    ],
                    weed,
                )?;
            }
        }
        if station == 6 {
            continue;
        }
        let v = u + 1. / 6.;
        let phase = (station + if side > 0. { 0 } else { 3 }).rem_euclid(5);
        for course in 0..8 {
            if (phase == 2 && course >= 4)
                || (phase == 1 && course > 5)
                || ((station + course).rem_euclid(5) == 1 && course > 1 && course < 7)
            {
                continue;
            }
            let t = course as f32 / 8.;
            let s = t + 0.118;
            let tint = match course {
                1 | 6 => patina(station),
                7 => rgb(167, 135, 81),
                _ => plank.lerp(tar(), 0.18 * (1. + (13. * u + 7. * t).sin())),
            };
            sheet(
                m,
                [point(u, t), point(v, t), point(v, s), point(u, s)],
                tint,
            )?;
            if course == 6 || course == 1 {
                let p = point(u + 0.028, t + 0.052);
                round(m, p, X, 0.029, 0.113, brass())?;
            }
        }
        if phase == 0 || phase == 4 {
            beam(m, point(u, 1.), point(v, 1.), 0.126, oak())?;
            let mid = point((u + v) * 0.5, 0.563);
            port(m, mid, X * side, 0.168)?;
        }
    }
    Ok(())
}

pub(super) fn wreck() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.set_surface_material(SurfaceMaterial::WOOD.with_variation(31., 3.));
    for side in [-1., 1.] {
        gunwale(&mut m, side)?;
    }
    // Shattered spar. The brass register plate faces the incoming swimmer.
    let pole = |h: f32| Vec3::new(-0.16 * h, h, 0.46 + 0.073 * h);
    let axis = (pole(1.) - pole(0.)).normalize();
    rib(
        &mut m,
        [(pole(-0.4), 0.197), (pole(2.4), 0.16), (pole(6.5), 0.083)],
        oak(),
    )?;
    for (h, r) in [
        (0.51, 0.213),
        (1.2, 0.201),
        (4.36, 0.145),
        (4.77, 0.142),
        (6.37, 0.102),
    ] {
        round(&mut m, pole(h), axis, r, 0.1, brass())?;
    }
    m.add_box([-0.07, 0.85, 0.303], [0.94, 0.456, 0.182], tar())?;
    m.add_box([-0.07, 0.85, 0.209], [0.843, 0.385, 0.037], brass())?;
    for j in 0..3 {
        m.add_box(
            [-0.07, 0.937 - j as f32 * 0.088, 0.184],
            [0.54 - 0.085 * j as f32, 0.022, 0.016],
            tar(),
        )?;
    }
    for side in [-1., 1.] {
        round(
            &mut m,
            Vec3::new(-0.07 + side * 0.351, 0.85, 0.185),
            Z,
            0.028,
            0.023,
            tar(),
        )?;
        let yard = pole(4.55) + X * side * 1.52 + Y * side * 0.169;
        rib(&mut m, [(pole(4.55), 0.088), (yard, 0.055)], tar())?;
        let rail = Vec3::new(2.27 * side, 1.87, 1.453);
        rib(
            &mut m,
            [(rail, 0.024), (yard, 0.019), (pole(5.83), 0.014)],
            rgb(167, 125, 75),
        )?;
    }
    // Bent, split swallowtail, visible in profile from the inlet.
    let cloth = |u: f32, v: f32| {
        pole(6.31 - v * 0.805)
            + Vec3::new(
                u * 2.39,
                0.137 * (u * 5.).sin() - 0.425 * u,
                0.19 * (8. * u).sin(),
            )
    };
    for i in 0..7 {
        let u = i as f32 * 0.1;
        sheet(
            &mut m,
            [
                cloth(u, 0.),
                cloth(u + 0.1, 0.),
                cloth(u + 0.1, 1.),
                cloth(u, 1.),
            ],
            if i == 0 { brass() } else { rgb(211, 43, 33) },
        )?;
    }
    for tip in [0., 1.] {
        panel(
            &mut m,
            [cloth(0.7, tip), cloth(1., tip), cloth(0.7, 0.5)],
            rgb(197, 34, 32),
        )?;
    }
    Ok(m)
}

fn tenant(m: &mut Mesh) -> EngineResult<()> {
    // Pella is writing out her lease at the back, facing the door.
    let p = Vec3::new(0., 0., 1.23);
    let oilskin = rgb(162, 68, 31);
    m.add_box(p + Y * 0.628, [0.58, 1.22, 0.406], oilskin)?;
    m.add_box(p + Y * 0.938, [0.61, 0.126, 0.426], tar())?;
    helmet(m, p + Y * 1.428, 0.263, -Z, Y)?;
    for side in [-1., 1.] {
        let at = p + X * side * 0.308;
        let hand = at - Z * 0.504 + Y * 0.833;
        rib(
            m,
            [
                (at + Y * 1.111, 0.132),
                (at + X * side * 0.11 + Y * 0.864 - Z * 0.213, 0.114),
                (hand, 0.077),
            ],
            oilskin,
        )?;
        round(m, hand, Y, 0.094, 0.118, brass())?;
        m.add_box([side * 0.554, 0.304, 0.708], [0.107, 0.807, 0.453], tar())?;
    }
    m.add_box([0., 0.699, 0.726], [1.55, 0.121, 0.613], oak())?;
    m.add_box(
        [0., 0.769, 0.671],
        [0.517, 0.035, 0.351],
        rgb(248, 218, 162),
    )?;
    let pen = Vec3::new(0.194, 0.789, 0.707);
    rib(
        m,
        [(pen, 0.009), (pen + X * 0.29 + Y * 0.264, 0.023)],
        tar(),
    )?;
    glow(
        m,
        Vec3::new(-0.649, 0.981, 0.619),
        0.089,
        0.281,
        rgb(255, 191, 82),
    )?;
    for h in [0.813, 1.124] {
        round(m, Vec3::new(-0.649, h, 0.619), Y, 0.114, 0.09, brass())?;
    }
    Ok(())
}

fn shell_window(m: &mut Mesh, p: Vec3, dir: Vec3) -> EngineResult<()> {
    let right = Y.cross(dir);
    let fan = |i: f32| {
        let a = i * 0.252;
        p + right * (0.494 * a.sin()) + Y * (0.118 + 0.448 * a.cos())
    };
    let mut shell = Mesh::new();
    for i in -5..5 {
        let u = i as f32;
        let edge = fan(u + 0.5) + dir * 0.038 + Y * 0.018;
        let tint = rgb(255, 206, 132).lerp(rgb(191, 244, 249), u.abs() / 5.);
        panel(&mut shell, [p, fan(u), edge], tint)?;
        panel(&mut shell, [p, edge, fan(u + 1.)], tint)?;
        rib(
            m,
            [(fan(u), 0.024), (edge, 0.026), (fan(u + 1.), 0.024)],
            brass(),
        )?;
    }
    shell.set_surface_material(SurfaceMaterial {
        emission: 0.87,
        ..Default::default()
    });
    m.append_translated(&shell, Vec3::ZERO)
}

/// How finely a dome's body is read off its shell.
pub(super) const DOME_CELL_M: f32 = 0.32;

/// A riveted bell with a wide, permanently open north door, high enough for
/// a swimmer: a body of 1.8 m stands upright in the water however it swims.
/// The skylight shines blue even when the occupant is away. It is low for
/// its width: over Pella's cabin the sea is 3.6 m deep.
pub(super) fn dome(occupied: bool) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.set_surface_material(
        SurfaceMaterial {
            metallic: 0.39,
            roughness: 0.41,
            ..Default::default()
        }
        .with_variation(43., 2.),
    );
    let out = |angle: f32| X * angle.sin() - Z * angle.cos();
    let curve = [
        (2.705, -0.533),
        (2.751, 0.16),
        (2.65, 1.65),
        (2.44, 2.28),
        (1.91, 2.53),
        (1.22, 2.67),
        (0.616, 2.72),
    ];
    // The door reaches up into the roof, to this ring of the curve.
    const DOOR: usize = 4;
    let step = TAU / 24.;
    for i in -12..12_i32 {
        let (a, b) = (i as f32 * step, (i + 1) as f32 * step);
        let frame = |theta: f32| curve.map(|(r, h)| out(theta) * r + Y * h);
        let (left, right) = (frame(a), frame(b));
        let door = (-2..2).contains(&i);
        for j in 0..curve.len() - 1 {
            if door && j < DOOR {
                continue;
            }
            sheet(
                &mut m,
                [left[j], right[j], right[j + 1], left[j + 1]],
                patina(i * 5 + j as i32),
            )?;
        }
        for j in [1, 3, DOOR, 6] {
            if if door { j >= DOOR } else { j != DOOR } {
                beam(&mut m, left[j], right[j], 0.081, brass())?;
            }
        }
        if i % 3 == 0 || i.abs() == 2 {
            let stations = left.map(|p| (p, 0.053));
            if i == 0 {
                rib(
                    &mut m,
                    [stations[4], stations[5], stations[6]],
                    brass(),
                )?;
            } else {
                rib(&mut m, stations, brass())?;
            }
            for j in [2, 3, 4] {
                if i == 0 && j < DOOR {
                    continue;
                }
                round(
                    &mut m,
                    left[j] + out(a) * 0.057,
                    out(a),
                    0.052,
                    0.057,
                    rgb(255, 207, 96),
                )?;
            }
        }
        if i.abs() == 4 || i.abs() == 8 {
            let dir = out(a);
            shell_window(&mut m, dir * 2.757 + Y * 0.82, dir)?;
        }
    }
    round(&mut m, Y * 2.71, Y, 0.675, 0.13, brass())?;
    glow(&mut m, Y * 2.86, 0.467, 0.22, rgb(91, 246, 254))?;
    round(&mut m, Y * 2.99, Y, 0.545, 0.1, brass())?;
    for i in 0..6 {
        let p = out(i as f32 * PI / 3.) * 0.472;
        round(&mut m, p + Y * 2.867, Y, 0.036, 0.2, brass())?;
    }
    if occupied {
        // The desk stands well back: whoever comes in has room before it.
        let mut home = Mesh::new();
        tenant(&mut home)?;
        m.append_translated(&home, Z * 0.45)?;
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::super::{Batch, Touch};
    use super::*;

    /// Everybody swam through the air dome, for it had no body. It stops a
    /// swimmer on every side and lets one in by its door, up to the lamp.
    #[test]
    fn the_air_dome_stops_a_swimmer_except_at_its_door() {
        stops_except_at_the_door(false);
    }

    #[test]
    fn the_tenants_dome_stops_a_swimmer_except_at_its_door() {
        stops_except_at_the_door(true);
    }

    fn stops_except_at_the_door(occupied: bool) {
        let body = engine::solids::fit::fit(&dome(occupied).unwrap().build(), DOME_CELL_M);
        assert!(body.len() < 450, "{}", body.len());
        let near = |p: Vec3| {
            let gap = |b: &engine::solids::fit::FittedBox| {
                ((p - b.center).abs() - b.half).max(Vec3::ZERO).length()
            };
            body.iter().map(gap).fold(f32::INFINITY, f32::min)
        };
        for k in 0..=20 {
            let p = -Z * (3.4 - 0.15 * k as f32) + Y * 0.95;
            assert!(near(p) > 0.4, "the way in at {p}, {occupied}: {}", near(p));
        }
        for deg in (50..=310).step_by(10) {
            let a = (deg as f32).to_radians();
            for y in [0.4, 1.3, 2.1] {
                let p = (X * a.sin() - Z * a.cos()) * 2.67 + Y * y;
                assert!(near(p) < 0.15, "the wall at {deg} degrees, {y} m up");
            }
        }
        assert!(near(Y * 2.7) < 0.1, "the roof");
    }

    /// The cabin was solid and its door too low for a swimmer, who is 1.8 m
    /// tall whichever way they swim: nobody could reach the tenant (Arnd,
    /// 2026-12-28). A body of the player's own size swims in from the north,
    /// along the bottom, a little above it, off the middle and over a sloping
    /// bed, gets close enough to knock and to breathe, and out again.
    #[test]
    #[ignore = "slow: swims in and out of every kind of door, about 90 ms"]
    fn a_swimmer_goes_in_by_the_door_and_out_again() {
        use solvane_rules::quests::dives;
        for (occupied, x, up, tilt) in [
            (true, 0.45, 0., 0.12),
            (false, -0.45, 0.45, 0.),
        ] {
            let what = format!("{occupied}, {x} aside, {up} up, bed {tilt}");
            let mut world = World::new();
            world.set_water_level(Some(WaterLevel::new(|_, _| Some(8.))));
            // The bed, at 1 m so that the world's own floor stays below it.
            let bed = Vec3::Y;
            let ground = Place::new(0., 1. - 0.25, 0.).with_pitch_deg(f32::atan(tilt).to_degrees());
            world.add_collider_box(ground, Vec3::new(8., 0.25, 8.)).unwrap();
            let cabin = Batch::new(dome(occupied).unwrap(), Touch::Firm(DOME_CELL_M), vec![Place::new(0., 1., 0.)]);
            cabin.spawn(&mut world, 68.).unwrap();
            let me = world.spawn_pivot(Place::new(x, 1. + up + 0.6, -5.));
            world.add_character(me, Character::default().swims()).unwrap();
            let mut swim = |to: Vec3| {
                for _ in 0..240 {
                    let away = to - world.character(me).unwrap().feet;
                    if away.length() < 0.2 {
                        break;
                    }
                    // Never quite level: one who stops swimming floats up.
                    let v = (away * 4.).clamp_length_max(2.4);
                    world.walk(me, v.with_y(if v.y.abs() < 0.01 { 0.011 } else { v.y })).unwrap();
                    world.tick_physics(1. / 60.);
                }
                world.character(me).unwrap()
            };
            let inside = swim(bed + Vec3::new(x, up, -0.4));
            let handle = (bed + Y * dives::HANDLE_Y).to_array();
            assert!(inside.feet.z > -0.8, "{what}: stopped at {}", inside.feet);
            assert!(dives::in_dome(inside.feet.to_array(), handle), "{what}: no air at {}", inside.feet);
            let out = swim(bed + Vec3::new(x, up + 0.6, -5.));
            assert!(out.feet.z < -4.5, "{what}: kept in at {}", out.feet);
        }
    }

    #[test]
    #[ignore = "slow: scans all four society structures for coplanar faces"]
    fn diving_society_landmarks() {
        for (name, model, top) in [
            ("shed", shed(), 3.62),
            ("wreck", wreck(), 6.48),
            ("tenant", dome(true), 3.03),
            ("refuge", dome(false), 3.03),
        ] {
            let mesh = model.unwrap();
            let (lo, hi) = mesh.bounds().unwrap();
            assert!(
                lo.y < 0. && hi.y >= top && hi.y < top + 0.17,
                "{name}: {lo:?} .. {hi:?}"
            );
            let report = engine::zfight::ZFightCheck::new().with(name, &mesh).run();
            println!("{name}: {}", report.summary(3));
            report.assert_clean();
        }
    }
}
