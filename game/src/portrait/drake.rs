//! The original drakeborn horns and tail were exported with constant colours.
//! Keep the authored hues and skinning. Wrap the sweep rings
//! with a shared set of relief maps once as the base is loaded.
use super::{AlbedoMap, SkinMesh, Vec3};
use std::f32::consts::TAU;
use std::sync::OnceLock;

struct Relief {
    colour: AlbedoMap,
    normal: AlbedoMap,
    orm: AlbedoMap,
}

static HORN: OnceLock<Relief> = OnceLock::new();
static TAIL: OnceLock<Relief> = OnceLock::new();

pub(super) fn prepare(mesh: &mut SkinMesh) {
    // The unnamed primitive is called "body" by the loader. Match the
    // exported rings as well, and let future authored maps take priority.
    if mesh.albedo.is_some() || mesh.maps.normal.is_some() || mesh.maps.orm.is_some() {
        return;
    }
    let ring = match (mesh.material.as_str(), mesh.positions.len()) {
        ("body", 494) => 13,
        ("skin_part", 527) => 17,
        _ => return,
    };
    if mesh.uvs.len() != mesh.positions.len()
        || !mesh
            .positions
            .chunks_exact(ring)
            .all(|row| row[0].distance_squared(row[ring - 1]) < 1e-10)
    {
        return;
    }
    let surface = if ring == 17 {
        // The entire tail has a single UV. Its 31 rings already have a
        // duplicate seam vertex, so no splitting or new skinning is needed.
        for (i, uv) in mesh.uvs.iter_mut().enumerate() {
            *uv = [(i % ring) as f32 / 16., (i / ring) as f32 / 30.];
        }
        TAIL.get_or_init(|| relief(scales))
    } else {
        sweep(mesh);
        HORN.get_or_init(|| relief(keratin))
    };
    apply(mesh, surface);
}

fn apply(mesh: &mut SkinMesh, surface: &Relief) {
    mesh.albedo = Some(surface.colour.clone());
    mesh.maps.normal = Some(surface.normal.clone());
    mesh.maps.orm = Some(surface.orm.clone());
    mesh.maps.roughness = 1.;
}

/// A swept horn used to dive back through the skull at the temple. Move
/// the first ring fully under the skin, turn the arc outward and keep
/// the original tip. Transform both ring positions and normals.
fn sweep(mesh: &mut SkinMesh) {
    use engine::glam::Quat;
    const ROWS: usize = 19;
    const N: usize = 13;
    for (pos, normal) in mesh
        .positions
        .chunks_exact_mut(ROWS * N)
        .zip(mesh.normals.chunks_exact_mut(ROWS * N))
    {
        let centre: [Vec3; ROWS] = std::array::from_fn(|i| {
            pos[i * N..i * N + N - 1].iter().copied().sum::<Vec3>() / (N - 1) as f32
        });
        let side = centre[0].x.signum();
        let outward = Vec3::new(side * 0.8, 0.6, 0.);
        let swept = (centre[0].z - centre[ROWS - 1].z) > 0.1;
        let guide: [Vec3; ROWS] = std::array::from_fn(|i| {
            let t = i as f32 / (ROWS - 1) as f32;
            let root = (1. - smooth(t * 3.)) * 0.014;
            let arc = if swept { 0.037 } else { 0.011 };
            centre[i] + outward * ((t * std::f32::consts::PI).sin() * arc - root)
        });
        for i in 0..ROWS {
            let tangent = |curve: &[Vec3; ROWS]| {
                (curve[(i + 1).min(ROWS - 1)] - curve[i.saturating_sub(1)]).try_normalize()
            };
            let tilt = match (tangent(&centre), tangent(&guide)) {
                (Some(a), Some(b)) => Quat::from_rotation_arc(a, b),
                _ => Quat::IDENTITY,
            };
            for j in i * N..(i + 1) * N {
                pos[j] = guide[i] + tilt * (pos[j] - centre[i]);
                normal[j] = tilt * normal[j];
            }
        }
    }
}

/// Give each of the nine crest blades a curved keel. The exporter
/// supplies three guide pairs per blade, all in the same flat plane.
/// Duplicate their influences so the two flanks follow every face key.
pub(super) fn crest(mesh: &mut SkinMesh) {
    const N: usize = 54;
    if mesh.positions.len() != N
        || mesh.albedo.is_some()
        || mesh.uvs.windows(2).any(|p| p[0] != p[1])
    {
        return;
    }
    mesh.indices.clear();
    mesh.push.extend_from_within(..);
    mesh.joints.extend_from_within(..);
    mesh.weights.extend_from_within(..);
    mesh.colors.extend_from_within(..);
    mesh.uvs.extend_from_within(..);
    mesh.normals.extend_from_within(..);
    mesh.positions.extend_from_within(..);
    for morph in &mut mesh.morphs {
        morph.vertices.extend_from_within(..);
        for id in &mut morph.vertices[morph.positions.len()..] {
            *id += N as u32;
        }
        morph.positions.extend_from_within(..);
        morph.normals.extend_from_within(..);
    }
    for i in (0..N).step_by(6) {
        let root = (mesh.positions[i] + mesh.positions[i + 1]) * 0.5;
        let tip = (mesh.positions[i + 4] + mesh.positions[i + 5]) * 0.5;
        let axis = (tip - root).try_normalize().unwrap_or(Vec3::Y);
        let flank = Vec3::X.cross(axis);
        for row in 0..3 {
            let a = i + row * 2;
            let (left, right) = (mesh.positions[a], mesh.positions[a + 1]);
            let mid = (left + right) * 0.5;
            let centre = mid - (mid - root) * 0.15 - axis * [0.009, 0., 0.][row];
            let spread = left - right;
            let half = Vec3::X * spread.length() * 0.36;
            let ring = [a, N + a, a + 1, N + a + 1];
            let around = [spread * 0.52, half, -spread * 0.52, -half];
            for j in 0..4 {
                let v = ring[j];
                mesh.positions[v] = centre + around[j];
                let radial = around[j].normalize_or_zero();
                mesh.normals[v] = (radial + axis * 0.15).try_normalize().unwrap_or(axis);
                mesh.uvs[v] = [j as f32 * 0.25, row as f32 * 0.45];
                // Even a black crest catches light on its polished leading edges.
                let c = &mut mesh.colors[v];
                *c = (c.truncate().max(Vec3::splat(0.018)) * [0.65, 1., 1.4][row]).extend(c.w);
                if row < 2 {
                    let k = ring[(j + 1) % 4] as u32;
                    let v = v as u32;
                    let edges = if spread.dot(flank) > 0. {
                        [v, k, v + 2, k, k + 2, v + 2]
                    } else {
                        [v, v + 2, k, k, v + 2, k + 2]
                    };
                    mesh.indices.extend(edges);
                } else if j == 0 {
                    let [a, b, c, d] = ring.map(|id| id as u32);
                    mesh.indices.extend(if spread.dot(flank) > 0. {
                        [a, b, c, a, c, d]
                    } else {
                        [a, c, b, a, d, c]
                    });
                }
            }
        }
    }
    let surface = HORN.get_or_init(|| relief(keratin));
    apply(mesh, surface);
    mesh.maps.look = engine::SurfaceLook::default();
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Height, neutral albedo, roughness. The dark, knuckled base wears
/// smooth toward the tip. Axial splits interrupt the growth ridges.
fn keratin(u: f32, v: f32) -> (f32, f32, f32) {
    let a = TAU * u;
    let grain = (a * 23. + v * 5.).sin() + 0.6 * (a * 53. - v * 9.).sin();
    let phase = v * (11. + 4. * v) + 0.24 * (3. * a + v * 7.).sin() + grain * 0.026;
    let groove = (0.5 + 0.5 * (TAU * phase).cos()).powi(4) * (1. - smooth(v));
    let shine = smooth(v);
    let value = 0.68 + 0.30 * shine - 0.21 * groove + 0.047 * grain;
    (
        -0.8 * groove + 0.095 * grain,
        value,
        0.62 - 0.25 * shine + 0.10 * groove,
    )
}

/// Staggered, overlapping scutes. The same scale count follows each
/// ring, so the scales narrow naturally with the taper of the tail.
fn scales(u: f32, v: f32) -> (f32, f32, f32) {
    let row = v * 28.;
    let mut plate: f32 = 0.;
    for y in [row.floor(), row.floor() + 1.] {
        let x = (18. * u + 0.5 * y).fract() - 0.5;
        let d = 3.8 * x * x + 1.65 * (row - y).powi(2);
        plate = plate.max(smooth((1. - d) * 2.3));
    }
    let value = 0.66 + 0.28 * plate + 0.04 * (TAU * (u * 5. + v * 4.)).cos();
    (0.57 * plate, value, 0.68 - 0.21 * plate)
}

fn relief(sample: fn(f32, f32) -> (f32, f32, f32)) -> Relief {
    const N: usize = 256;
    let mut height = Vec::with_capacity(N * N);
    let mut colour = Vec::with_capacity(N * N * 4);
    let mut orm = Vec::with_capacity(N * N * 4);
    let mut normal = Vec::with_capacity(N * N * 4);
    let byte = |v: f32| (v * 255.).round() as u8;
    for y in 0..N {
        for x in 0..N {
            let (h, value, rough) =
                sample((x as f32 + 0.5) / N as f32, (y as f32 + 0.5) / N as f32);
            height.push(h);
            let k = byte(value);
            colour.extend([k, k, k, 255]);
            orm.extend([byte(0.82 + 0.18 * value), byte(rough), 0, 255]);
        }
    }
    for y in 0..N {
        for x in 0..N {
            let dx = height[y * N + (x + N - 1) % N] - height[y * N + (x + 1) % N];
            let dy = height[(y + 1).min(N - 1) * N + x] - height[y.saturating_sub(1) * N + x];
            let n = Vec3::new(dx, dy, 1.25).normalize() * 0.5 + Vec3::splat(0.5);
            normal.extend([byte(n.x), byte(n.y), byte(n.z), 255]);
        }
    }
    let map = |pixels: Vec<u8>| AlbedoMap {
        width: N as u32,
        height: N as u32,
        rgba: pixels.into(),
    };
    Relief {
        colour: map(colour),
        normal: map(normal),
        orm: map(orm),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drake_relief_wraps_and_keeps_matte_grooves() {
        for sample in [keratin, scales] {
            for i in 0..80 {
                let v = i as f32 / 80.;
                let (h, _, r) = sample(0., v);
                assert!((h - sample(1., v).0).abs() < 0.001);
                assert!((0.3..=0.8).contains(&r));
            }
        }
        assert!(keratin(0., 0.).1 < keratin(0., 1.).1);
    }
}
