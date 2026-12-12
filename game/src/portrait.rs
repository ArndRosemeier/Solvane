//! Prepare a game export at load time. Lighting, eyes and hair all use the
//! standard Engine surfaces. Each cast member shares its base's maps.
use crate::character::Base;
use actors_core::portrait::{floor_skin_roughness, Complexion, Iris};
use engine::{anim::SkinMesh, prelude::*, AlbedoMap};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Portrait {
    /// Optional first style per body. Only consulted for a new character.
    #[serde(default)]
    pub hair: BTreeMap<String, String>,
    scatter: [f32; 3],
    through: f32,
    warmth: f32,
    variation: f32,
    roughness: f32,
    detail: f32,
    pub tunic: String,
    pub trim: String,
}

impl Portrait {
    pub fn for_people(people: &str) -> EngineResult<Self> {
        let mut table: BTreeMap<String, Self> =
            serde_json::from_str(include_str!("../../data/looks/portraits.json"))
                .map_err(|e| EngineError::InvalidValue(format!("portraits.json: {e}")))?;
        table
            .remove(people)
            .ok_or_else(|| EngineError::InvalidValue(format!("portraits.json: missing {people}")))
    }
}

/// Do this once, before the wardrobe shares the model. In particular, never
/// copy and re-hash two megapixel maps per member of a crowd.
pub fn prepare(model: &mut AnimatedModel, profile: Option<&Portrait>) {
    for mesh in &mut model.meshes {
        if matches!(mesh.material.as_str(), "skin_body" | "head" | "skin") {
            mesh.maps.look = SurfaceLook::skin();
            if let Some(map) = &mut mesh.maps.orm {
                floor_skin_roughness(&mut map.rgba);
            }
            if let Some(p) = profile {
                mesh.maps.look.scatter = p.scatter;
                mesh.maps.look.through = p.through;
                mesh.maps.normal_scale *= p.detail;
                mesh.maps.roughness *= p.roughness;
            }
        }
    }
    for name in ["eyeL", "eyeR"] {
        if model.meshes.iter().any(|m| m.material == name) {
            model.set_look(
                name,
                SurfaceLook::eye(EyeLook {
                    iris_size: 0.151,
                    wet: 1.28,
                    ..EyeLook::default()
                }),
            );
        }
    }
}

/// The close-up repair divides every eye triangle into sixteen. Reserve it
/// for playable characters and the creator, keeping the crowd meshes small.
pub fn refine_eyes(model: &mut AnimatedModel) -> EngineResult<()> {
    for name in ["eyeL", "eyeR"] {
        if model.meshes.iter().any(|m| m.material == name) {
            model.repair_eyes(name, [0.5; 2])?;
        }
    }
    Ok(())
}

fn centre(m: &SkinMesh) -> Vec3 {
    let (a, b) = m.positions.iter().fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(a, b), &x| (a.min(x), b.max(x)),
    );
    (a + b) * 0.5
}

fn eye_map(colour: [u8; 3], slit: bool) -> AlbedoMap {
    let iris = Iris {
        colour,
        radius: 0.21,
        slit,
    };
    const N: u32 = 256;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            rgba.extend(iris.texel([(x as f32 + 0.5) / N as f32, (y as f32 + 0.5) / N as f32]));
        }
    }
    AlbedoMap {
        width: N,
        height: N,
        rgba: rgba.into(),
    }
}

pub fn srgb(hex: &str) -> Option<[u8; 3]> {
    let digits = hex.strip_prefix('#')?;
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let c = |i| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([c(0)?, c(2)?, c(4)?])
}

/// The exporter duplicates part of the head as a transparent scalp. Merge
/// its shading onto the skin instead of dithering that layer at the hairline.
fn fold_scalp(model: &mut AnimatedModel) {
    let Some(i) = model.meshes.iter().position(|m| m.material == "scalp") else {
        return;
    };
    let cap = &model.meshes[i];
    let Some(j) = model.meshes.iter().position(|m| m.material == "head") else {
        return;
    };
    let Some(shade) = cap.colors.first().map(|c| c.truncate()) else {
        return;
    };
    let Some(coverage) = actors_core::portrait::scalp_coverage(
        model.meshes[j].positions.iter().map(|p| p.to_array()),
        cap.positions
            .iter()
            .zip(&cap.normals)
            .zip(&cap.uvs)
            .map(|((p, n), uv)| (p.to_array(), n.to_array(), uv[0])),
    ) else {
        return;
    };
    let head = &mut model.meshes[j];
    let Some(map) = &head.albedo else {
        return;
    };
    for ((c, uv), amount) in head.colors.iter_mut().zip(&head.uvs).zip(coverage) {
        if amount <= 0.0 {
            continue;
        }
        let texel = |t: f32, n: u32| (t.clamp(0.0, 1.0) * (n - 1) as f32).round() as u32;
        let k = ((texel(uv[1], map.height) * map.width + texel(uv[0], map.width)) * 4) as usize;
        let colour = Vec3::from_array(std::array::from_fn(|i| {
            (map.rgba[k + i] as f32 / 255.0).powf(2.2).max(0.025)
        }));
        *c = c
            .truncate()
            .lerp((shade / colour).min(Vec3::splat(5.0)), amount)
            .extend(c.w);
    }
    model.meshes.remove(i);
}

/// A saved face carries the seed. Local colour stays put across changes of
/// hairstyle and outfit. A blank choice preserves the original painted eyes.
pub fn personalise(
    model: &mut AnimatedModel,
    base: &Base,
    seed: u64,
    eye_colour: &str,
) -> EngineResult<()> {
    fold_scalp(model);
    let eye = |name| model.meshes.iter().find(|m| m.material == name).map(centre);
    let (Some(left), Some(right)) = (eye("eyeL"), eye("eyeR")) else {
        return Err(EngineError::InvalidValue(format!(
            "{}: missing eye pair",
            base.look.people
        )));
    };
    let p = &base.portrait;
    let face = Complexion::new(
        left.to_array(),
        right.to_array(),
        p.warmth,
        p.variation,
        seed,
    )
    .ok_or_else(|| EngineError::InvalidValue("invalid portrait eye spacing".into()))?;
    let iris = if eye_colour.is_empty() {
        None
    } else {
        let colour = srgb(eye_colour).ok_or_else(|| {
            EngineError::InvalidValue(format!("invalid iris colour {eye_colour}"))
        })?;
        Some(eye_map(colour, base.look.spec.eyes.pupil == "slit"))
    };
    for mesh in &mut model.meshes {
        match mesh.material.as_str() {
            "head" => {
                for (pos, c) in mesh.positions.iter().zip(&mut mesh.colors) {
                    *c *= Vec3::from_array(face.tint(pos.to_array())).extend(1.0);
                }
            }
            "eyeL" | "eyeR" => {
                if let Some(map) = &iris {
                    mesh.albedo = Some(map.clone());
                }
            }
            "eyebrows" | "lashes" | "eyelashes" => {
                mesh.maps.look.strands = 0.08;
                mesh.maps.roughness = 0.82;
                if mesh.material == "eyebrows" {
                    for c in &mut mesh.colors {
                        *c *= Vec3::splat(0.42).extend(2.65);
                    }
                }
            }
            "hair" | "beard" | "mustache" => {
                mesh.maps.look.strands = 0.32;
                mesh.maps.roughness = 0.69;
                // Fade from deeper colour at the roots to light on the ends.
                let span = left.distance(right);
                let centre = (left + right) * 0.5 - Vec3::Z * span * 1.25;
                for ((pos, c), normal) in mesh
                    .positions
                    .iter()
                    .zip(&mut mesh.colors)
                    .zip(&mut mesh.normals)
                {
                    let radial = *pos - centre;
                    let k = (0.51 + 0.195 * radial.length() / span).min(1.16);
                    // Extra coverage on the strands, leaving clear texels clear.
                    *c *= Vec3::splat(k).extend(if mesh.material == "hair" { 1.30 } else { 1.48 });
                    // Blend card normals towards the groom envelope. Isolated
                    // ribbons then catch light as a lock instead of glittering.
                    if mesh.material == "hair" {
                        let out = radial.normalize_or_zero();
                        let sign = if normal.dot(out) < 0.0 { -1.0 } else { 1.0 };
                        *normal = normal.lerp(out * sign, 0.42).normalize_or_zero();
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_people_has_a_valid_finish() {
        for name in crate::character::PEOPLES {
            let p = Portrait::for_people(name).unwrap();
            assert!(p
                .scatter
                .iter()
                .chain([&p.through, &p.variation, &p.warmth])
                .all(|x| (0.0..=1.0).contains(x)));
            assert!(p.roughness >= 1.0 && p.detail > 0.0);
            assert!(srgb(&p.tunic).is_some() && srgb(&p.trim).is_some());
        }
    }
}
