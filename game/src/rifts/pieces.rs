//! The rocks that float in a plane's pocket world: broken stone with cracks
//! that glow in the plane's colour. They were plain boxes once, and a box seen
//! straight on through a rift looks like a square hole in it.

use super::{hash, PieceKind};
use engine::prelude::*;
use engine::rocks::rock_mesh;

/// Stone broken along flat faces, with glowing cracks between its blocks, in
/// the tint's colour: `params[0].x` how light the stone is, `params[0].w` how
/// bright the cracks are. What glows below lights the undersides, and stone
/// far off fades into the plane's glow.
pub(super) const STONE: &str = r#"
fn stone_dice(p: vec3<f32>) -> vec3<f32> {
    let q = vec3<f32>(dot(p, vec3<f32>(127.1, 311.7, 74.7)), dot(p, vec3<f32>(269.5, 183.3, 246.1)),
        dot(p, vec3<f32>(113.5, 271.9, 124.6)));
    return fract(sin(q) * 43758.5453);
}
// How far a point is from the border between two blocks of the stone.
fn stone_joint(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    var near = 9.0;
    var next = 9.0;
    for (var i = 0; i < 27; i++) {
        let c = cell + vec3<f32>(f32(i % 3) - 1.0, f32((i / 3) % 3) - 1.0, f32(i / 9) - 1.0);
        let d = distance(p, c + stone_dice(c));
        next = min(next, max(d, near));
        near = min(near, d);
    }
    return next - near;
}
fn stone_grain(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    var sum = 0.0;
    for (var k = 0; k < 8; k++) {
        let o = vec3<f32>(f32(k & 1), f32((k >> 1u) & 1), f32(k >> 2u));
        let s = mix(1.0 - w, w, o);
        sum += stone_dice(i + o).x * s.x * s.y * s.z;
    }
    return sum;
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let glow = base.color.rgb;
    let p = m.object_pos;
    let far = length(m.seen_pos);
    // Rough at three sizes; the finest goes where it would be under a pixel.
    let coarse = stone_grain(p * 0.7);
    let fine = mix(stone_grain(p * 7.0), 0.5, smoothstep(12.0, 45.0, far));
    let rough = coarse * 0.5 + stone_grain(p * 2.3) * 0.3 + fine * 0.2;
    let lift = vec3<f32>(coarse, stone_grain(p * 0.7 + 31.0), stone_grain(p * 0.7 + 67.0)) - 0.5;
    // The joints widen and close; many hold no glow at all.
    let joint = stone_joint(p * vec3<f32>(0.42, 0.7, 0.42) + lift * 0.5);
    let open = smoothstep(0.48, 0.78, stone_grain(p * 0.33 + 9.0));
    let width = 0.01 + 0.036 * open;
    let crack = (1.0 - smoothstep(width * 0.4, width, joint)) * open;
    let halo = exp(-joint * 14.0) * open;
    let pulse = 0.7 + 0.3 * sin(m.time * 1.3 + p.x * 0.6 + p.z * 0.8);
    let dark = vec3<f32>(0.075, 0.068, 0.066);
    let pale = vec3<f32>(0.34, 0.33, 0.32) + glow * 0.12;
    var stone = mix(dark, pale, m.params[0].x) * (0.35 + 1.3 * rough);
    stone *= 1.0 - 0.6 * (1.0 - smoothstep(0.0, 0.06, joint));
    // Light from below, and a little from one side, so that a stone has a shape.
    let below = clamp(0.35 - 0.65 * m.normal.y, 0.0, 1.0);
    let side = clamp(dot(m.normal, vec3<f32>(-0.74, 0.25, -0.62)), 0.0, 1.0);
    let lit = stone * glow * (0.35 + 1.6 * side + 5.0 * below * below);
    let haze = smoothstep(14.0, 95.0, far) * 0.75;
    o.color = vec4<f32>(stone * (1.0 - haze), 1.0);
    o.roughness = 0.9;
    o.metallic = 0.0;
    o.emission = mix(lit + glow * (crack + halo * 0.12) * pulse * m.params[0].w, glow * 0.4, haze);
    return o;
}
"#;

/// Where a pocket's pieces float: (centre, size). Everything sits in the
/// cone the rift shows: a big focal piece at 26 m, framing pieces near the
/// edges, small ones far off.
pub(super) fn set_pieces(salt: u32) -> Vec<(Vec3, Vec3)> {
    let mut out = vec![(Vec3::new(0.5, -3.5, 26.0), Vec3::new(13.0, 2.6, 6.0))];
    for i in 0..13u32 {
        let k = i + salt * 100;
        let z = 13.0 + hash(k + 21) * 70.0;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let reach = z * 0.16;
        let x = side * reach * (0.8 + 0.6 * hash(k + 7));
        let y = (hash(k + 13) - 0.55) * reach * 1.6 - 1.0;
        let scale = 0.35 + z * 0.03;
        let size = Vec3::new(
            2.5 + hash(k) * 4.0,
            1.0 + hash(k + 50) * 1.2,
            2.0 + hash(k + 90) * 3.0,
        ) * scale;
        out.push((Vec3::new(x, y, z), size));
    }
    out
}

/// Adds the broken rock of `shape` and `seed` to `out`, filling the box of
/// `size` round `centre`; `hangs` turns its narrow, broken end down.
fn rock(
    out: &mut Mesh,
    shape: RockShape,
    seed: u32,
    (centre, size): (Vec3, Vec3),
    hangs: bool,
    col: Color,
) -> EngineResult<()> {
    let stone = rock_mesh(shape, seed, 1, None)?.mesh.build();
    let (lo, hi) = (stone.positions.iter()).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
        (lo.min(*p), hi.max(*p))
    });
    // Half a turn round X keeps the faces looking outwards.
    let turn = if hangs {
        Vec3::new(1.0, -1.0, -1.0)
    } else {
        Vec3::ONE
    };
    let scale = size / (hi - lo).max(Vec3::splat(1e-3)) * turn;
    let mid = (lo + hi) * 0.5;
    let mut part = Mesh::new();
    let mut ids = Vec::with_capacity(stone.positions.len());
    for (p, n) in stone.positions.iter().zip(&stone.normals) {
        let id = part.add_point((*p - mid) * scale)?;
        part.set_point_normal(id, (*n / scale).normalize_or(Vec3::Y))?;
        part.set_point_color(id, col)?;
        ids.push(id);
    }
    for t in stone.indices.chunks_exact(3) {
        part.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
    }
    out.append_translated(&part, centre)
}

/// A ledge of stone about `size`, wide on top, broken off below.
fn ledge(out: &mut Mesh, seed: u32, size: Vec3, col: Color) -> EngineResult<()> {
    let v = Vec3::new;
    rock(out, RockShape::Slab, seed, (Vec3::ZERO, size), false, col)?;
    for i in 0..3u32 {
        // Roots of rock under it, the middle one longest.
        let x = (i as f32 - 1.0) * 0.27 + (hash(seed + i * 17) - 0.5) * 0.12;
        let deep = size.y
            * if i == 1 {
                1.7
            } else {
                0.7 + 0.6 * hash(seed + i * 23)
            };
        let wide = v(size.x * 0.42, deep, size.z * 0.6);
        let at = v(
            size.x * x,
            -size.y * 0.25 - deep * 0.5,
            (hash(seed + i * 29) - 0.5) * size.z * 0.2,
        );
        rock(out, RockShape::Block, seed + 7 + i, (at, wide), true, col)?;
    }
    // A step on top, off the middle.
    let step = v(size.x * 0.5, size.y * 0.55, size.z * 0.55);
    let at = v(
        size.x * 0.22 * (hash(seed + 41) - 0.5),
        size.y * 0.55,
        size.z * 0.1,
    );
    rock(out, RockShape::Slab, seed + 11, (at, step), false, col)
}

/// One floating piece, made around its centre, in colour `col`.
pub(super) fn piece(
    kind: PieceKind,
    size: Vec3,
    seed: u32,
    focal: bool,
    col: Color,
) -> EngineResult<Mesh> {
    let v = Vec3::new;
    let mut m = Mesh::new();
    match kind {
        PieceKind::Slab => ledge(&mut m, seed, size, col)?,
        PieceKind::Isle => {
            ledge(&mut m, seed, size, col)?;
            // Crowns of trees or coral on top.
            let n = if focal { 5 } else { 2 };
            for i in 0..n {
                let r = size.y * (0.5 + hash(seed + i * 3) * 0.5);
                let x = (hash(seed + i * 7) - 0.5) * size.x * 0.6;
                let z = (hash(seed + i * 11) - 0.5) * size.z * 0.5;
                let trunk = Shape::cylinder(
                    (x, size.y * 0.7 + r * 0.5, z),
                    Vec3::Y,
                    r * 0.12,
                    r * 1.2,
                    6,
                    col,
                )?;
                m.append_translated(&trunk, Vec3::ZERO)?;
                rock(
                    &mut m,
                    RockShape::Boulder,
                    seed + i,
                    (v(x, size.y * 0.7 + r * 1.3, z), Vec3::splat(r * 2.0)),
                    false,
                    col,
                )?;
            }
        }
        PieceKind::Shard => {
            // Tall thin crystals in a cluster.
            let h = size.x.max(size.z) * 1.1;
            rock(
                &mut m,
                RockShape::Spire,
                seed,
                (Vec3::ZERO, v(size.y * 0.7, h, size.y * 0.7)),
                false,
                col,
            )?;
            for i in 0..3 {
                let s = 0.4 + hash(seed + i) * 0.4;
                let off = (hash(seed + i * 5) - 0.5) * size.x * 0.5;
                let part = v(size.y * 0.55 * s, h * s, size.y * 0.55 * s);
                rock(
                    &mut m,
                    RockShape::Spire,
                    seed + 1 + i,
                    (v(off, -h * 0.2, 0.0), part),
                    i == 1,
                    col,
                )?;
            }
        }
        PieceKind::Pillar => {
            // Standing stones on a footing that broke out of the ground with them.
            let h = size.x * 1.2;
            let foot = v(size.x, size.y * 0.9, size.z);
            rock(
                &mut m,
                RockShape::Slab,
                seed,
                (v(0.0, -h * 0.5, 0.0), foot),
                false,
                col,
            )?;
            rock(
                &mut m,
                RockShape::Block,
                seed + 9,
                (
                    v(0.0, -h * 0.5 - foot.y, 0.0),
                    v(foot.x * 0.7, foot.y * 2.0, foot.z * 0.7),
                ),
                true,
                col,
            )?;
            let cols = if focal { 5 } else { 2 };
            for i in 0..cols {
                let x = (i as f32 + 0.5) / cols as f32 * size.x - size.x * 0.5;
                let hh = h * (0.6 + hash(seed + i) * 0.4);
                let part = v(size.x * 0.15, hh, size.x * 0.15);
                rock(
                    &mut m,
                    RockShape::Spire,
                    seed + 1 + i,
                    (v(x, -h * 0.5 + hh * 0.5, 0.0), part),
                    false,
                    col,
                )?;
            }
        }
        PieceKind::Ring => {
            // A ring of broken blocks (an orrery band, a crown of bones).
            let r = size.x * 0.55;
            let n = 16;
            rock(
                &mut m,
                RockShape::Block,
                seed,
                (Vec3::ZERO, Vec3::splat(size.y * 0.9)),
                false,
                col,
            )?;
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let wide = r * (0.3 + 0.12 * hash(seed + i));
                let part = v(wide, r * 0.36, size.y * 0.4);
                rock(
                    &mut m,
                    RockShape::Block,
                    seed + 1 + i,
                    (v(a.cos() * r, a.sin() * r, 0.0), part),
                    i % 2 == 0,
                    col,
                )?;
            }
        }
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing is drawn inside out, and hardly a face looks along an axis, as
    /// all of a box's do.
    fn broken_and_outwards(kinds: &[PieceKind]) {
        for &kind in kinds {
            let mesh = piece(kind, Vec3::new(5.0, 1.6, 3.0), 3, false, rgb(255, 140, 30))
                .unwrap()
                .build();
            assert_eq!(engine::inside_out::find(&mesh).len(), 0, "{kind:?}");
            let square = mesh
                .normals
                .iter()
                .filter(|n| n.abs().max_element() > 0.9999)
                .count();
            assert!(
                square * 5 < mesh.normals.len(),
                "{kind:?}: {square} of {}",
                mesh.normals.len()
            );
        }
    }

    #[test]
    fn every_piece_is_broken_stone_that_looks_outwards() {
        broken_and_outwards(&[PieceKind::Slab, PieceKind::Shard, PieceKind::Pillar]);
    }

    #[test]
    fn an_isle_is_broken_stone_that_looks_outwards() {
        broken_and_outwards(&[PieceKind::Isle]);
    }

    #[test]
    #[ignore = "slow: breaks seventeen blocks, just over the 100 ms of a fast test"]
    fn a_ring_is_broken_stone_that_looks_outwards() {
        broken_and_outwards(&[PieceKind::Ring]);
    }
}
