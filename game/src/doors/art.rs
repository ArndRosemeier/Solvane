//! Door artwork baked at load. Unit leaves are stretched by the controller.
//! Exterior is -Z. Hardware on both faces keeps the return trip convincing.
use super::Kind;
use crate::dungeon::add_turned_box;
use engine::prelude::*;
use solvane_areas::noise::Rng;
use std::sync::OnceLock;

// A single local-space grain and relief bake, shared by all leaves. Mapping
// the moving boards in world space would slide their grain as they swing.
fn grain() -> &'static (Vec<u8>, engine::MaterialMaps) {
    static MAPS: OnceLock<(Vec<u8>, engine::MaterialMaps)> = OnceLock::new();
    MAPS.get_or_init(|| {
        let n = GRAIN_W * GRAIN_H;
        let mut rng = Rng::new(0x5ca7_19);
        let mut heights = vec![0.; n];
        let mut color = vec![255; n * 4];
        // White margin for the untextured hardware, whose UVs are zero.
        for j in 4..GRAIN_H - 4 {
            let y = j as f32 / GRAIN_H as f32;
            for i in 4..GRAIN_W - 4 {
                let x = i as f32 / GRAIN_W as f32;
                let mut u =
                    x + 0.004 * (y * 12. + x * 23.).sin() + 0.0016 * (y * 31. + x * 14.).cos();
                let mut stain = 0.;
                for (a, b) in [(0.23, 0.42), (0.57, 0.78), (0.81, 0.19)] {
                    let dx = x - a;
                    let r = dx * dx + (y - b) * (y - b) * 1.6;
                    let knot = (1. - r * 145.).max(0.);
                    u -= dx * knot * knot;
                    stain += (1. - r * 3100.).max(0.);
                }
                let fibre = (u * 531. + 2.4 * (u * 68.).cos()).sin();
                let groove = (u * 209. + 0.7 * (y * 5.).sin()).cos().max(0.).powi(8);
                let tone = (0.65 + 0.12 * fibre - 0.31 * groove - 0.61 * stain
                    + rng.range([-0.15, 0.15]))
                .clamp(0., 1.);
                let index = j * GRAIN_W + i;
                heights[index] = tone;
                color[index * 4..index * 4 + 3].fill((136. + 119. * tone) as u8);
            }
        }
        let mut normal = Vec::with_capacity(n * 4);
        for k in 0..n {
            let slope = |i: usize| (128. + 85. * (heights[k] - heights[i])) as u8;
            normal.extend([slope((k + 1) % n), slope((k + GRAIN_W) % n), 255, 255]);
        }
        let maps = engine::MaterialMaps {
            normal: Some(engine::AlbedoMap {
                width: GRAIN_W as u32,
                height: GRAIN_H as u32,
                rgba: normal.into(),
            }),
            ..Default::default()
        };
        (color, maps)
    })
}
const GRAIN_W: usize = 256;
const GRAIN_H: usize = 384;

fn point(m: &mut Mesh, p: Vec3, color: Color) -> EngineResult<PointId> {
    let id = m.add_point(p)?;
    m.set_point_color(id, color)?;
    Ok(id)
}

// Chisel both ends of a solid plank or block, bringing the two faces
// slightly forward of their seams. Damp feet and worn bevels catch light.
fn block(m: &mut Mesh, c: Vec3, size: Vec3, bevel: f32, tone: Color) -> EngineResult<()> {
    let h = size * 0.5;
    let mut rings = vec![];
    for (dz, inset, shade) in [
        (-h.z, bevel, 0.0),
        (-h.z + bevel, 0., 0.39),
        (h.z - bevel, 0., 0.39),
        (h.z, bevel, 0.0),
    ] {
        let mut ring = Vec::new();
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let p = c + Vec3::new(x * (h.x - inset), y * (h.y - inset), dz);
            let id = point(
                m,
                p,
                tone.lerp(rgb(30, 22, 17), shade + if y < 0. { 0.17 } else { 0. }),
            )?;
            m.set_point_uv(id, [0.5 + 0.90 * p.x, 0.5 - 0.90 * p.y])?;
            ring.push(id);
        }
        rings.push(ring);
    }
    for pair in rings.windows(2) {
        for i in 0..4 {
            let j = (i + 1) % 4;
            m.add_quad(pair[0][i], pair[0][j], pair[1][j], pair[1][i])?;
        }
    }
    let a = &rings[0];
    m.add_quad(a[0], a[3], a[2], a[1])?;
    m.add_face(&rings[3])
}

fn strap(m: &mut Mesh, a: Vec3, b: Vec3, width: f32, depth: f32, tone: Color) -> EngineResult<()> {
    let u = (b - a).normalize();
    add_turned_box(
        m,
        (a + b) * 0.5,
        [u, Vec3::Z.cross(u), Vec3::Z],
        Vec3::new(a.distance(b), width, depth) * 0.5,
        tone,
    )
}

// Four hammered facets, deliberately broader along the narrower leaf axis.
fn stud(m: &mut Mesh, c: Vec3, r: Vec3, tone: Color) -> EngineResult<()> {
    let tip = point(m, c + Vec3::Z * r.z, tone.lerp(rgb(255, 215, 146), 0.29))?;
    let x = Vec3::X * r.x;
    let y = Vec3::Y * r.y * r.z.signum();
    let mut prev = point(m, c + x, tone)?;
    for v in [y, -x, -y, x] {
        let next = point(m, c + v, tone)?;
        m.add_triangle(prev, next, tip)?;
        prev = next;
    }
    Ok(())
}

fn pull(m: &mut Mesh, c: Vec3, tone: Color) -> EngineResult<()> {
    // The local Y dimensions account for the leaf's near 1:2 aspect.
    const N: usize = 14;
    const SIDES: usize = 5;
    let mut rings = Vec::new();
    for i in 0..N {
        let (s, t) = (std::f32::consts::TAU * i as f32 / N as f32).sin_cos();
        let mut ring = Vec::new();
        for j in 0..SIDES {
            let (z, q) = (std::f32::consts::TAU * j as f32 / SIDES as f32).sin_cos();
            let r = 0.052 + q * 0.009;
            ring.push(point(
                m,
                c + Vec3::new(t * r, s * r * 0.55, z * 0.009),
                tone,
            )?);
        }
        rings.push(ring);
    }
    for i in 0..N {
        let (a, b) = (&rings[i], &rings[(i + 1) % N]);
        for j in 0..SIDES {
            let k = (j + 1) % SIDES;
            m.add_quad(a[j], b[j], b[k], a[k])?;
        }
    }
    Ok(())
}

fn metal() -> Mesh {
    let mut m = Mesh::new();
    m.set_surface_material(SurfaceMaterial {
        metallic: 0.58,
        roughness: 0.46,
        ..SurfaceMaterial::METAL
    });
    m
}

fn leaf_geometry(kind: Kind, left: bool) -> EngineResult<Mesh> {
    let (planks, wood, iron, brass) = match kind {
        Kind::Town => (5, rgb(177, 111, 63), rgb(75, 68, 61), rgb(219, 165, 83)),
        Kind::Mine => (8, rgb(156, 96, 55), rgb(79, 66, 59), rgb(195, 126, 69)),
        Kind::Barrow => (7, rgb(98, 113, 110), rgb(69, 83, 81), rgb(210, 172, 90)),
    };
    let mut m = Mesh::new();
    let mut rng = Rng::new(if left { 44 } else { 761 });
    let mut hardware = metal();
    let hand = if left { 1. } else { -1. };
    let grip = if kind == Kind::Town { -0.02 } else { -0.166 };
    // A continuous tongue behind the seams keeps the closed door opaque. Its
    // edges lie inside the planks'.
    m.add_box(Vec3::ZERO, (0.986, 0.986, 0.025), rgb(45, 28, 21))?;
    let pitch = 1. / planks as f32;
    for i in 0..planks {
        // A seam between boards; the outer ones reach the leaf's edge.
        let seam = |outer: bool| if outer { 0. } else { 0.002 };
        let from = -0.5 + pitch * i as f32 + seam(i == 0);
        let to = -0.5 + pitch * (i + 1) as f32 - seam(i + 1 == planks);
        let tone = wood.lerp(rgb(59, 38, 26), rng.range([0., 0.30]));
        block(
            &mut m,
            Vec3::X * ((from + to) * 0.5),
            Vec3::new(to - from, 1., 0.035),
            0.005,
            tone,
        )?;
    }
    for face in [-1., 1.] {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x * hand, y, z * face);
        let nail = Vec3::new(0.017, 0.0095, 0.009 * face);
        // Long riveted hinge straps and raised seam stiles.
        for y in [-0.443, grip + 0.035, 0.328] {
            let end = if kind == Kind::Town { 0.25 } else { 0.452 };
            strap(
                &mut hardware,
                v(-0.49, y, 0.024),
                v(end, y, 0.024),
                0.049,
                0.016,
                iron,
            )?;
            for x in [-0.447, -0.239, -0.035, 0.177, 0.381] {
                if x < end {
                    stud(&mut hardware, v(x, y, 0.032), nail, brass)?;
                }
            }
        }
        for x in [-0.463, 0.463] {
            strap(
                &mut hardware,
                v(x, -0.498, 0.020),
                v(x, 0.498, 0.020),
                0.066,
                0.010,
                iron,
            )?;
            for y in [-0.295, 0.162, 0.445] {
                stud(&mut hardware, v(x, y, 0.025), nail, brass)?;
            }
        }
        match kind {
            Kind::Mine => {
                // Clear of the iron straps' faces (0.016 and 0.032) it crosses.
                let a = v(-0.408, 0.303, 0.0245);
                let b = v(0.288, grip + 0.061, 0.0245);
                strap(&mut hardware, a, b, 0.071, 0.010, rgb(117, 74, 46))?;
                for t in [0.12, 0.5, 0.88] {
                    stud(&mut hardware, a.lerp(b, t) + v(0., 0., 0.004), nail, brass)?;
                }
            }
            Kind::Barrow => {
                let rim = [
                    v(0., 0.298, 0.024),
                    v(0.32, 0.092, 0.024),
                    v(0., -0.098, 0.024),
                    v(-0.32, 0.092, 0.024),
                ];
                for i in 0..4 {
                    strap(&mut hardware, rim[i], rim[(i + 1) % 4], 0.021, 0.012, brass)?;
                }
                stud(
                    &mut hardware,
                    v(0., 0.092, 0.017),
                    Vec3::new(0.11, 0.12, face * 0.023),
                    brass,
                )?;
            }
            Kind::Town => {
                for y in [-0.443, grip + 0.035, 0.328] {
                    stud(
                        &mut hardware,
                        v(0.245, y, 0.032),
                        Vec3::new(0.048, 0.038, 0.008 * face),
                        brass,
                    )?;
                }
            }
        }
        let x = 0.348;
        // Its back ends inside the strap, not beside the strap's own back: they flickered.
        hardware.add_box(v(x, grip + 0.035, 0.0395), (0.057, 0.045, 0.034), brass)?;
        stud(&mut hardware, v(x, grip + 0.035, 0.0565), nail, iron)?;
        pull(&mut hardware, v(x, grip, 0.048), brass)?;
    }
    m.append_translated(&hardware, Vec3::ZERO)?;
    Ok(m)
}

pub(super) fn leaf(kind: Kind, left: bool) -> EngineResult<PreparedMesh> {
    let mut m = leaf_geometry(kind, left)?;
    let (timber, maps) = grain();
    m.set_albedo_rgba(GRAIN_W as u32, GRAIN_H as u32, timber.clone())?;
    m.set_material_maps(maps.clone())?;
    Ok(m.prepare())
}

/// A solid shoulder each side of the opening plus a stepped course above
/// the cap. The backing meets the crag even where a bevel leaves a joint.
fn frame_geometry(kind: Kind) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(0xb10c);
    m.set_surface_material(SurfaceMaterial::STONE.with_variation(126., 3.2));
    let mine = kind == Kind::Mine;
    let ashlar = if mine {
        rgb(112, 98, 84)
    } else {
        rgb(123, 128, 116)
    };
    let mortar = rgb(52, 48, 42);
    let mut posts = Mesh::new();
    posts.set_surface_material(if mine {
        SurfaceMaterial::WOOD.with_variation(63., 12.)
    } else {
        SurfaceMaterial::STONE.with_variation(17., 6.)
    });
    let mut trim = metal();
    let iron = if mine {
        rgb(71, 63, 59)
    } else {
        rgb(73, 93, 94)
    };
    let gold = if mine {
        rgb(193, 127, 74)
    } else {
        rgb(202, 168, 96)
    };
    let timbers = if mine {
        rgb(144, 90, 49)
    } else {
        rgb(155, 153, 131)
    };
    for side in [-1., 1.] {
        // Outer stonework overlaps rock. The innermost face of each post
        // is exactly at 2.4 m, including the projecting bronze collars.
        m.add_box((side * 3.65, 2.38, 0.), (2.40, 5.48, 0.44), mortar)?;
        let mut y = -0.35;
        for i in 0..8 {
            let height = rng.range([0.63, 0.79]);
            let split = if i % 2 == 0 { 3.71 } else { 4.11 };
            for (a, b) in [(2.86, split), (split, 4.87)] {
                let tone = ashlar.lerp(mortar, rng.range([0., 0.44]));
                block(
                    &mut m,
                    Vec3::new(side * (a + b) * 0.5, y + height * 0.5, 0.),
                    Vec3::new(b - a - 0.017, height - 0.016, rng.range([0.55, 0.79])),
                    rng.range([0.032, 0.076]),
                    tone,
                )?;
            }
            y += height;
        }
        let x = side * 2.755;
        block(
            &mut posts,
            Vec3::new(x, 2.01, 0.),
            Vec3::new(0.71, 4.58, 0.90),
            0.048,
            timbers,
        )?;
        for y in [0.26, 1.08, 3.83, 4.66] {
            let h = if y > 4. { 0.76 } else { 0.25 };
            trim.add_box((side * 2.78, y, 0.), (0.75, h, 0.965), iron)?;
            for face in [-1., 1.] {
                for dx in [-0.235, 0.235] {
                    let r = Vec3::new(0.067, 0.067, 0.056 * face);
                    stud(&mut trim, Vec3::new(x + dx, y, 0.483 * face), r, gold)?;
                }
            }
        }
        if !mine {
            // Recessed gold lozenge between the bands, on both jambs.
            for face in [-1., 1.] {
                let z = 0.46 * face;
                let top = Vec3::new(x, 3.51, z);
                let base = Vec3::new(x, 1.4, z);
                for dx in [-0.20, 0.20] {
                    let corner = Vec3::new(x + dx, 2.45, z);
                    strap(&mut trim, top, corner, 0.042, 0.047, gold)?;
                    strap(&mut trim, base, corner, 0.042, 0.047, gold)?;
                }
                stud(
                    &mut trim,
                    Vec3::new(x, 2.45, z),
                    Vec3::new(0.11, 0.32, face * 0.052),
                    gold,
                )?;
            }
        }
    }
    // The full-width lintel and two stone courses die into the rounded roof.
    m.add_box((0., 5.42, 0.), (6.6, 2.18, 0.45), mortar)?;
    for (row, width) in [(0, 8.35), (1, 6.64)] {
        let n = 7 - row;
        let span = width / n as f32;
        for j in 0..n {
            let x = (j as f32 + 0.5) * span - width * 0.5;
            let tone = ashlar.lerp(mortar, rng.range([0.03, 0.46]));
            block(
                &mut m,
                Vec3::new(x, 5.45 + row as f32 * 0.77, 0.),
                Vec3::new(span - 0.024, 0.746, rng.range([0.57, 0.71])),
                0.06,
                tone,
            )?;
        }
    }
    let mut cap = Mesh::new();
    cap.set_surface_material(posts.surface_material().with_orientation([0., 1., 0.]));
    block(
        &mut cap,
        Vec3::new(0., 4.69, 0.),
        Vec3::new(7.14, 0.78, 0.94),
        0.062,
        timbers,
    )?;
    for side in [-1., 1.] {
        for x in [-1.23, 1.23] {
            trim.add_box((x, 4.69, side * 0.48), (0.37, 0.74, 0.095), iron)?;
            for y in [4.49, 4.89] {
                stud(
                    &mut trim,
                    Vec3::new(x, y, 0.528 * side),
                    Vec3::new(0.072, 0.072, 0.044 * side),
                    gold,
                )?;
            }
        }
        if !mine {
            stud(
                &mut trim,
                Vec3::new(0., 4.69, side * 0.47),
                Vec3::new(0.44, 0.32, side * 0.1),
                gold,
            )?;
        }
    }
    for part in [&posts, &trim, &cap] {
        m.append_translated(part, Vec3::ZERO)?;
    }
    Ok(m)
}

pub(super) fn surround(kind: Kind) -> EngineResult<PreparedMesh> {
    Ok(frame_geometry(kind)?.prepare())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn door_art_fits_the_controller_and_clears_the_opening() {
        for kind in [Kind::Town, Kind::Mine, Kind::Barrow] {
            for left in [false, true] {
                let panel = leaf_geometry(kind, left).unwrap();
                let (lo, hi) = panel.bounds().unwrap();
                assert_eq!((lo.x, lo.y, hi.x, hi.y), (-0.5, -0.5, 0.5, 0.5));
                assert!(lo.z >= -0.07 && hi.z <= 0.07);
                assert!(panel.face_count() < 1000);
            }
            if kind != Kind::Town {
                let surround = frame_geometry(kind).unwrap();
                let (lo, hi) = surround.bounds().unwrap();
                assert!(lo.x < -4.5 && hi.x > 4.5 && hi.y > 6.35 && lo.y < 0.);
                assert!(surround.face_count() < 1500);
                let b = surround.build();
                for tri in b.indices.chunks_exact(3) {
                    let points: Vec<_> = tri.iter().map(|&i| b.positions[i as usize]).collect();
                    assert!(
                        points.iter().all(|p| p.y >= 4.299)
                            || points.iter().all(|p| p.x >= 2.399)
                            || points.iter().all(|p| p.x <= -2.399),
                        "frame crosses doorway at {points:?}"
                    );
                }
            }
        }
    }
}
