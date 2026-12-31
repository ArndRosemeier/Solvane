//! Large generated props seen from close by. One baked picture of 512 texels round a
//! tree of eleven metres is a blur at arm's length. Here such a prop keeps the colours
//! of its picture, one to a point, and takes a grey texture set for what is fine:
//! cracks, grain and relief at the set's own scale.

use engine::prelude::*;
use engine::{AlbedoMap, BuiltMesh};

/// The prop's key, its set in `calibration/assets/textures` (a grey one, so that the
/// prop's colours tint it), how many metres one tile covers, and how far wood or bone has
/// gone grey (0: the picture's own colours, 1: no colour left).
const CLOSE: &[(&str, &str, f32, f32)] = &[
    ("letter_tree", "silver_snag", 1.7, 0.6),
    ("mammoth_bones", "old_bone", 1.1, 0.3),
    ("mammoth_skull", "old_bone", 1.1, 0.0),
    ("organ_trunk", "silver_snag", 1.4, 0.55),
    ("stone_spoon", "limestone", 2.0, 0.0),
];

/// The mean of the grey sets, linear: a set as bright as this leaves the prop's colour alone.
const MIDDLE: f32 = 0.28;

/// The mesh with its set, or as it came when the prop is not in the list.
pub(crate) fn skin(mesh: Mesh, key: &str) -> EngineResult<Mesh> {
    let Some((_, set, tile_m, grey)) = CLOSE.iter().find(|(k, ..)| *k == key) else { return Ok(mesh) };
    let picture = mesh.albedo().cloned().ok_or_else(|| EngineError::InvalidMesh(format!("{key}: no picture to take colours from")))?;
    let mut out = own_colours(&mesh.build(), &picture, *grey)?;
    let dir = crate::land::textures_dir().join(set);
    crate::material_assets::layer(dir, *tile_m)?.apply_triplanar(&mut out)?;
    Ok(out)
}

/// The same faces with the picture's colour at each point instead of the picture.
fn own_colours(from: &BuiltMesh, picture: &AlbedoMap, grey: f32) -> EngineResult<Mesh> {
    let texels = picture.rgba.texels();
    let (w, h) = (picture.width as usize, picture.height as usize);
    // Nine texels round the place, so that no single dark one speaks for a whole face.
    let colour = |uv: [f32; 2]| {
        let at = |v: f32, n: usize, d: i32| ((v * n as f32) as i32 + d * 2).rem_euclid(n as i32) as usize;
        let mut sum = Vec3::ZERO;
        for (dx, dy) in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))) {
            let i = (at(uv[1], h, dy) * w + at(uv[0], w, dx)) * 4;
            sum += rgb(texels[i], texels[i + 1], texels[i + 2]).to_vec4().truncate();
        }
        let own = sum / (9.0 * MIDDLE);
        // Wood that goes grey goes pale as well.
        let c = own.lerp(Vec3::splat(own.element_sum() / 3.0 * 1.5), grey).min(Vec3::splat(1.6));
        Color::rgb01_unchecked(c.x, c.y, c.z)
    };
    let mut out = Mesh::new();
    let mut ids = Vec::with_capacity(from.positions.len());
    for (i, p) in from.positions.iter().enumerate() {
        let id = out.add_point(*p)?;
        out.set_point_normal(id, from.normals[i])?;
        out.set_point_color(id, colour(from.uvs[i]))?;
        ids.push(id);
    }
    for t in from.indices.chunks_exact(3) {
        out.add_triangle(ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize])?;
    }
    Ok(out)
}

#[test]
fn a_close_prop_keeps_its_colours_and_takes_a_set() {
    let mut m = Mesh::new();
    let ids = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]].map(|p| m.add_point(p).unwrap());
    m.add_triangle(ids[0], ids[1], ids[2]).unwrap();
    for id in ids {
        m.set_point_normal(id, Vec3::Z).unwrap();
        m.set_point_uv(id, [0.5, 0.5]).unwrap();
    }
    let green = AlbedoMap { width: 4, height: 4, rgba: [40u8, 90, 40, 255].repeat(16).into() };
    let out = own_colours(&m.build(), &green, 0.0).unwrap().build();
    assert_eq!(out.indices.len(), 3);
    assert!(out.colors.iter().all(|c| c.y > 2.0 * c.x && c.w == 1.0), "{:?}", out.colors[0]);
}
