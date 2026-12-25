//! Prepare a game export at load time. Lighting, eyes and hair all use the
//! standard Engine surfaces. Each cast member shares its base's maps.
use crate::character::Base;
use actors_core::portrait::{floor_skin_roughness, Complexion, Iris};
use engine::srgb::Srgb;
use engine::{anim::SkinMesh, prelude::*, AlbedoMap};
use serde::Deserialize;
use solvane_rules::save::Body;
use std::collections::BTreeMap;

mod drake;
mod strands;

const IRIS_UV: f32 = 0.151;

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
    stubble: Option<Stubble>,
    /// The body of a people without beards: the scans it wears lose their beard shadow.
    #[serde(default)]
    shaved: Option<Body>,
    #[serde(default)]
    drake_parts: bool,
    #[serde(default)]
    freckles: f32,
    pub tunic: Srgb,
    pub trim: Srgb,
}

/// Two older Actors scans include shaved whiskers in the base colour. Only
/// match the specified body and source texture, so a fresh scan needs no edit.
/// The swatch is local skin from the same head, before any palette changes.
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Stubble {
    body: String,
    texture: String,
    skin: [u8; 3],
    jaw: bool,
}

impl Stubble {
    // Shared head UV layout. Feather the upper lip and chin around the mouth,
    // with an optional wider patch up the jaw. Leave lips and nostrils intact.
    fn weight(&self, u: f32, v: f32) -> f32 {
        let ramp = |t: f32, lo: f32, hi: f32| engine::ease::smoothstep(lo, hi, t);
        let x = (u - 0.5).abs();
        let lips = (x / 0.09).powi(2) + ((v - 0.586) / 0.04).powi(2);
        let surround = ramp(v, 0.516, 0.534);
        let mouth = (1.0 - ramp(x, 0.110, 0.158)) * (1.0 - ramp(v, 0.687, 0.744));
        let jaw = if self.jaw {
            ramp(v, 0.435, 0.630)
                * (1.0 - ramp(x, 0.243, 0.320))
                * (1.0 - ramp(v + x * x, 0.740, 0.825))
        } else {
            0.0
        };
        0.78 * ramp(lips, 1.0, 1.42) * (mouth * surround).max(jaw * ramp(x + v, 0.606, 0.680))
    }

    /// Paints the whiskers over with `skin`, in rows `w` texels wide of
    /// `N` bytes a texel.
    fn soften<const N: usize>(&self, texels: &mut [u8], w: usize, skin: [u8; 3]) {
        let h = texels.len() / (w * N);
        for y in h * 43 / 100..h * 83 / 100 {
            let row = &mut texels[y * w * N..(y + 1) * w * N];
            for (x, pixel) in row.chunks_exact_mut(N).enumerate() {
                let weight = self.weight((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
                if weight > 0.0 {
                    for (c, target) in pixel.iter_mut().zip(skin) {
                        *c = (*c as f32 + weight * (target as f32 - *c as f32)).round() as u8;
                    }
                }
            }
        }
    }
}

impl Portrait {
    /// Whether scales cover the skin.
    pub(crate) fn scaled(&self) -> bool {
        self.drake_parts
    }

    /// Does to the bare scan a head was baked from (rgb, `w` wide, its cheeks
    /// in `tone`) what [`prepare`] did to the head, so the two still match.
    pub(crate) fn soften_scan(&self, rgb: &mut [u8], w: usize, tone: [u8; 3]) {
        if let Some(s) = &self.stubble {
            s.soften::<3>(rgb, w, tone);
        }
    }

    /// Takes the beard shadow off a scan (as in [`Self::soften_scan`]) that a
    /// people without beards wears.
    pub(crate) fn shave_scan(&self, rgb: &mut [u8], w: usize, tone: [u8; 3]) {
        if self.shaved.is_some() {
            let whiskers = Stubble {
                body: String::new(),
                texture: String::new(),
                skin: tone,
                jaw: true,
            };
            whiskers.soften::<3>(rgb, w, tone);
        }
    }

    pub fn for_people(people: &str) -> EngineResult<Self> {
        Self::for_export(people, "", "")
    }

    pub(crate) fn for_export(people: &str, body: &str, texture: &str) -> EngineResult<Self> {
        let mut table: BTreeMap<String, Self> =
            serde_json::from_str(include_str!("../../data/looks/portraits.json"))
                .map_err(|e| EngineError::InvalidValue(format!("portraits.json: {e}")))?;
        let mut p = table.remove(people).ok_or_else(|| {
            EngineError::InvalidValue(format!("portraits.json: missing {people}"))
        })?;
        p.stubble = p.stubble.filter(|s| s.body == body && s.texture == texture);
        p.shaved = p.shaved.filter(|b| b.id() == body);
        Ok(p)
    }
}

/// Do this once, before the wardrobe shares the model. In particular, never
/// copy and re-hash two megapixel maps per member of a crowd.
pub fn prepare(model: &mut AnimatedModel, profile: Option<&Portrait>) {
    for mesh in &mut model.meshes {
        if profile.is_some_and(|p| p.drake_parts) {
            drake::prepare(mesh);
        }
        if matches!(mesh.material.as_str(), "skin_body" | "head" | "skin") {
            mesh.maps.look = SurfaceLook::skin();
            if let Some(map) = &mut mesh.maps.orm {
                floor_skin_roughness(&mut map.rgba);
                if mesh.material == "head" {
                    soften_lids(map);
                }
            }
            if let Some(p) = profile {
                mesh.maps.look.scatter = p.scatter;
                mesh.maps.look.through = p.through;
                mesh.maps.normal_scale *= p.detail;
                mesh.maps.roughness *= p.roughness;
                if mesh.material == "head" {
                    if let Some(map) = &mut mesh.albedo {
                        if let Some(s) = &p.stubble {
                            s.soften::<4>(&mut map.rgba, map.width as usize, s.skin);
                        }
                        if p.freckles > 0. {
                            freckles(map, p.freckles);
                        }
                    }
                }
            }
        }
    }
    for name in ["eyeL", "eyeR"] {
        if let Some(eye) = model.meshes.iter().find(|m| m.material == name) {
            // The same 2.5 mm of corneal refraction is too much on a
            // goblin's small eye and barely shows on a giantkin's.
            let radius = eye
                .positions
                .iter()
                .map(|p| p.y)
                .fold(f32::NEG_INFINITY, f32::max)
                - centre(eye).y;
            let scale = (radius / 0.012).clamp(0.55, 1.65);
            model.set_look(
                name,
                SurfaceLook::eye(EyeLook {
                    iris_size: IRIS_UV,
                    depth_m: EyeLook::default().depth_m * scale,
                    wet: 0.55,
                    limbus: 0.55,
                    lid_shade: 0.75,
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
    fit_blink(model);
    Ok(())
}

/// The eye is rounded during subdivision. Give the moving lid clearance
/// over its crown without shrinking the eye or changing the open pose.
/// Work in the nearly closed pose so neighbouring folds move together.
fn fit_blink(model: &mut AnimatedModel) {
    let Some(blink) = model.morph_targets.iter().position(|name| name == "blink") else {
        return;
    };
    for name in ["eyeL", "eyeR"] {
        let Some(eye) = model.meshes.iter().find(|m| m.material == name) else {
            continue;
        };
        let center = centre(eye);
        let radius = eye
            .positions
            .iter()
            .map(|p| p.z - center.z)
            .fold(0.0, f32::max);
        if radius <= 0. {
            continue;
        }
        for mesh in &mut model.meshes {
            if !matches!(mesh.material.as_str(), "head" | "lashes" | "eyelashes") {
                continue;
            }
            let Some(lid) = mesh.morphs.iter_mut().find(|m| m.target == blink) else {
                continue;
            };
            for (&vertex, delta) in lid.vertices.iter().zip(&mut lid.positions) {
                let p = (mesh.positions[vertex as usize] + *delta * 0.90 - center) / radius;
                let t = engine::ease::ease(1.0 - (p.x * p.x + p.y * p.y) / 1.35);
                let front = (4.0 * p.z - 1.0).clamp(0., 1.);
                delta.z += 0.085 * radius * t * front;
            }
        }
    }
}

/// A sparse, sun-exposed band on the shared head UV island. Work only
/// at base load so changing clothes never duplicates a face texture.
fn freckles(map: &mut AlbedoMap, density: f32) {
    let (w, h) = (map.width as usize, map.height as usize);
    let mut state = 0x7d13_5915u32;
    let mut unit = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.
    };
    let pixels = &mut map.rgba[..];
    for _ in 0..(density.clamp(0., 1.) * 280.) as usize {
        let u = (unit() - 0.5) * 0.44;
        let v = 0.44 + unit() * 0.08 - 0.023 * (1. - (u / 0.06).abs()).max(0.);
        let cx = (0.5 + u) * w as f32;
        let cy = v * h as f32;
        let radius = 0.7 + unit().powi(2) * 1.5;
        let pigment = (0.10 + unit() * 0.20) * (1. - (u / 0.22).powi(4));
        for y in (cy as usize).saturating_sub(2)..h.min(cy as usize + 3) {
            for x in (cx as usize).saturating_sub(2)..w.min(cx as usize + 3) {
                let d2 = (cx - x as f32).powi(2) + (cy - y as f32).powi(2);
                let shade = pigment * (1. - d2 / (radius * radius)).max(0.);
                let i = (w * y + x) * 4;
                for (c, absorb) in pixels[i..i + 3].iter_mut().zip([0.6, 0.9, 1.]) {
                    *c = (*c as f32 * (1. - shade * absorb)).round() as u8;
                }
            }
        }
    }
}

/// The shared head UVs place both upper lids in this strip. Soften their
/// wet highlights as the skin unfolds during a blink. Leave the eye maps,
/// nose, lips and the rest of the skin's roughness detail alone.
fn soften_lids(map: &mut AlbedoMap) {
    let (w, h) = (map.width as usize, map.height as usize);
    if w == 0 || h == 0 {
        return;
    }
    let pixels = &mut map.rgba[..];
    for y in h * 32 / 100..h * 42 / 100 {
        let v = (y as f32 + 0.5) / h as f32;
        for x in w * 30 / 100..w * 70 / 100 {
            let u = (x as f32 + 0.5) / w as f32;
            let dx = ((u - 0.5).abs() - 0.12) / 0.075;
            let dy = (v - 0.37) / 0.05;
            let t = (2.0 - 2.0 * (dx * dx + dy * dy)).clamp(0., 1.);
            let roughness = &mut pixels[4 * (y * w + x) + 1];
            *roughness = (*roughness).max((184. * t) as u8);
        }
    }
}

#[test]
fn the_lid_mask_is_local_and_changes_only_gloss() {
    let mut map = AlbedoMap {
        width: 100,
        height: 100,
        rgba: [211, 115, 0, 255].repeat(10_000).into(),
    };
    soften_lids(&mut map);
    let at = |x: usize, y: usize| {
        let start = 4 * (y * 100 + x);
        &map.rgba[start..start + 4]
    };
    for x in [38, 62] {
        assert_eq!(at(x, 37), [211, 184, 0, 255]);
    }
    for (x, y) in [(50, 37), (50, 58), (38, 22)] {
        assert_eq!(at(x, y), [211, 115, 0, 255]);
    }
}

fn centre(m: &SkinMesh) -> Vec3 {
    let (a, b) = m.positions.iter().fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(a, b), &x| (a.min(x), b.max(x)),
    );
    (a + b) * 0.5
}

/// Emission uses the mesh UV, unlike refracted eye colour. Keep a dark
/// margin around the pupil and limbus. Only the coloured band glows.
/// One small mask per pupil shape is shared by all eye colours and races.
fn iris_fibres(slit: bool) -> AlbedoMap {
    use std::sync::OnceLock;
    static ROUND: OnceLock<AlbedoMap> = OnceLock::new();
    static SLIT: OnceLock<AlbedoMap> = OnceLock::new();
    let mask = if slit { &SLIT } else { &ROUND };
    mask.get_or_init(|| {
        const N: u32 = 128;
        let mut rgba = Vec::with_capacity((N * N * 4) as usize);
        let coord = |v: u32| ((v as f32 + 0.5) / N as f32 - 0.5) / IRIS_UV;
        for y in 0..N {
            for x in 0..N {
                let (u, v) = (coord(x), coord(y));
                let r = u.hypot(v);
                let pupil = if slit { (u * 3.2).hypot(v * 0.63) } else { r };
                let k = ((pupil - 0.40) * 5.).clamp(0., 1.) * ((0.91 - r) * 5.).clamp(0., 1.);
                let value = (k * (227. + 25. * (v.atan2(u) * 37. + r * 4.).sin())) as u8;
                rgba.extend([value, value, value, 255]);
            }
        }
        AlbedoMap {
            width: N,
            height: N,
            rgba: rgba.into(),
        }
    })
    .clone()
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
    // Exported caps can share their attributes with thousands of unrelated
    // card vertices. Only referenced roots may participate in the fit.
    let mut roots = cap.indices.clone();
    roots.sort_unstable();
    roots.dedup();
    let Some(&first) = roots.first() else {
        return;
    };
    let Some(shade) = cap.colors.get(first as usize).map(|c| c.truncate()) else {
        return;
    };
    let Some(coverage) = actors_core::portrait::scalp_coverage(
        model.meshes[j].positions.iter().map(|p| p.to_array()),
        roots.into_iter().map(|index| {
            let k = index as usize;
            (
                cap.positions[k].to_array(),
                cap.normals[k].to_array(),
                cap.uvs[k][0],
            )
        }),
    ) else {
        return;
    };
    let head = &mut model.meshes[j];
    let Some(map) = &head.albedo else {
        return;
    };
    let texels = map.rgba.texels();
    for ((c, uv), amount) in head.colors.iter_mut().zip(&head.uvs).zip(coverage) {
        if amount <= 0.0 {
            continue;
        }
        // Actors caps scalp_coverage at 0.80; lift covered crown vertices up to 0.92
        // so sparse crowns and buzz cuts do not bleed bright skin beneath the roots.
        let amount = (amount * (0.92 / 0.80)).min(0.92);
        let texel = |t: f32, n: u32| (t.clamp(0.0, 1.0) * (n - 1) as f32).round() as u32;
        let k = ((texel(uv[1], map.height) * map.width + texel(uv[0], map.width)) * 4) as usize;
        let colour = Vec3::from_array(std::array::from_fn(|i| {
            (texels[k + i] as f32 / 255.0).powf(2.2).max(0.025)
        }));
        *c = c
            .truncate()
            .lerp((shade / colour).min(Vec3::splat(5.0)), amount)
            .extend(c.w);
    }
    model.meshes.remove(i);
}

/// The lids and brow shade an eye, most at its top, finer than a shadow map
/// can. Without it an iris seems to shine.
fn shade_eye(mesh: &mut SkinMesh) {
    let middle = centre(mesh);
    let radius = mesh
        .positions
        .iter()
        .map(|p| p.y - middle.y)
        .fold(1e-6, f32::max);
    if mesh.colors.len() != mesh.positions.len() {
        mesh.colors = vec![engine::glam::Vec4::ONE; mesh.positions.len()].into();
    }
    for (p, c) in mesh.positions.iter().zip(&mut mesh.colors) {
        let up = (p.y - middle.y) / radius;
        let lit = 0.66 - 0.32 * engine::ease::smoothstep(0.02, 0.50, up);
        *c *= Vec3::splat(lit).extend(1.0);
    }
}

/// The scans were made with painted lips, and a dye on the skin turns their
/// red to violet. Takes the lips `share` of the way to the skin's own hue,
/// keeping them darker than it.
pub(crate) fn settle_lips(map: &mut AlbedoMap, share: f32) {
    let (w, h) = (map.width as usize, map.height as usize);
    let at = |u: f32, v: f32| ((v * h as f32) as usize * w + (u * w as f32) as usize) * 4;
    // The cheeks, clear of the nose and a beard.
    let mut skin = Vec3::ZERO;
    for i in 0..64 {
        let u = if i % 2 == 0 { 0.32 } else { 0.62 } + (i / 2 % 8) as f32 * 0.008;
        let k = at(u, 0.46 + (i / 16) as f32 * 0.01);
        skin += Vec3::from_array(std::array::from_fn(|c| map.rgba[k + c] as f32)) / 64.0;
    }
    let light = |c: Vec3| c.dot(Vec3::new(0.30, 0.59, 0.11)).max(1.0);
    for y in h * 50 / 100..h * 68 / 100 {
        for x in w * 33 / 100..w * 67 / 100 {
            let (u, v) = (
                (x as f32 + 0.5) / w as f32 - 0.5,
                (y as f32 + 0.5) / h as f32 - 0.586,
            );
            let near = (u / 0.098).powi(2) + (v / 0.045).powi(2);
            // Fades out over the flushed skin round them: an edge there reads as a rash.
            let amount = share * (1.0 - engine::ease::smoothstep(0.8, 2.8, near));
            let texel = &mut map.rgba[(y * w + x) * 4..][..3];
            let lip = Vec3::from_array(std::array::from_fn(|c| texel[c] as f32));
            let plain = skin * (light(lip) / light(skin)) * 0.97;
            for (c, value) in texel.iter_mut().zip(lip.lerp(plain, amount).to_array()) {
                *c = value.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// A saved face carries the seed. Local colour stays put across changes of
/// hairstyle and outfit. A blank choice preserves the original painted eyes.
pub fn personalise(
    model: &mut AnimatedModel,
    base: &Base,
    seed: u64,
    eye_colour: Option<Srgb>,
) -> EngineResult<()> {
    fold_scalp(model);
    model.meshes.iter_mut().for_each(strands::comb);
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
    let iris = eye_colour.map(|c| eye_map(c.0, base.look.spec.eyes.pupil == "slit"));
    for mesh in &mut model.meshes {
        match mesh.material.as_str() {
            "head" => {
                for (pos, c) in mesh.positions.iter().zip(&mut mesh.colors) {
                    *c *= Vec3::from_array(face.tint(pos.to_array())).extend(1.0);
                }
            }
            "crest" if p.drake_parts => drake::crest(mesh),
            "teeth" => {
                // A face-sized shadow map cannot see the lip overhang. Bake
                // the falloff into vertex colour once, deepest at the molars.
                // Measure only this primitive, since glTF can share vertices.
                let front = mesh
                    .indices
                    .iter()
                    .map(|&i| mesh.positions[i as usize].z)
                    .fold(f32::NEG_INFINITY, f32::max);
                let reach = (left.distance(right) * 0.28).max(0.001);
                for (pos, c) in mesh.positions.iter().zip(&mut mesh.colors) {
                    let light = (1.0 - (front - pos.z) / reach).clamp(0.0, 1.0);
                    *c *= Vec3::splat(0.12 + 0.36 * light * light).extend(1.0);
                }
                mesh.maps.roughness = 0.48;
            }
            "eyeL" | "eyeR" => {
                shade_eye(mesh);
                if let Some(map) = &iris {
                    mesh.albedo = Some(map.clone());
                    let glow = base.look.spec.eyes.glow.clamp(0., 1.);
                    if glow > 0. {
                        if let Some(dye) = eye_colour.map(|c| Vec3::from(c.linear())) {
                            mesh.maps.emissive =
                                Some(iris_fibres(base.look.spec.eyes.pupil == "slit"));
                            mesh.maps.emissive_factor = (dye * (0.65 * glow)).to_array();
                        }
                    }
                }
            }
            "eyebrows" | "lashes" | "eyelashes" => {
                mesh.maps.look.strands = 0.08;
                mesh.maps.roughness = 0.82;
                if mesh.material == "eyebrows" {
                    for c in &mut mesh.colors {
                        // Pale dyes otherwise erase the brow against fair skin.
                        let shade = 0.42 / (1. + 0.75 * c.truncate().max_element());
                        *c *= Vec3::splat(shade).extend(1.8);
                    }
                }
            }
            "hair" | "hair_core" | "beard" | "beard_cards" | "mustache" => {
                mesh.maps.look.strands = 0.68;
                let has_orm = mesh.maps.orm.is_some();
                if !has_orm {
                    mesh.maps.roughness = 0.69;
                }
                // Preserve the authored core/fringe boundary on clump atlases.
                let authored =
                    matches!(mesh.material.as_str(), "hair_core" | "hair" | "beard") && has_orm;
                let is_cards = mesh.material == "hair" || mesh.material == "beard_cards";
                let alpha_boost = if authored {
                    1.0
                } else if is_cards {
                    1.30
                } else {
                    1.48
                };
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
                    *c *= Vec3::splat(k).extend(alpha_boost);
                    // Blend card normals towards the groom envelope. Isolated
                    // ribbons then catch light as a lock instead of glittering.
                    if is_cards {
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
    fn only_elf_men_have_the_beard_shadow_taken_off_the_skins_they_wear() {
        let tone = [157, 104, 79];
        for (people, body, shaved) in [
            ("elf", "m", true),
            ("elf", "f", false),
            ("human", "m", false),
        ] {
            let mut scan = [70, 60, 50].repeat(10_000);
            Portrait::for_export(people, body, "082")
                .unwrap()
                .shave_scan(&mut scan, 100, tone);
            let at = |u: usize, v: usize| scan[(v * 100 + u) * 3];
            for (u, v) in [(50, 53), (50, 68), (28, 65)] {
                assert_eq!(at(u, v) > 110, shaved, "{people}-{body} lip, chin and jaw");
            }
            assert_eq!([at(50, 58), at(34, 40)], [70, 70], "lips and eyes stay");
        }
    }

    #[test]
    fn only_the_affected_export_gets_its_local_stubble_repair() {
        for (people, texture) in [("human", "134"), ("giantkin", "031")] {
            for (body, id) in [("m", texture), ("f", "999"), ("f", "")] {
                assert!(Portrait::for_export(people, body, id)
                    .unwrap()
                    .stubble
                    .is_none());
            }
            let s = Portrait::for_export(people, "f", texture)
                .unwrap()
                .stubble
                .unwrap();
            assert!(s.weight(0.5, 0.54) > 0.5);
            assert!(s.weight(0.5, 0.68) > 0.5);
            assert_eq!(s.weight(0.28, 0.65) > 0.5, people == "human");
            for (u, v) in [(0.5, 0.586), (0.46, 0.50), (0.34, 0.40), (0.5, 0.86)] {
                assert_eq!(s.weight(u, v), 0.0);
            }
            let mut map = AlbedoMap {
                width: 100,
                height: 100,
                rgba: [50, 36, 22, 127].repeat(10_000).into(),
            };
            let source = map.clone();
            s.soften::<4>(&mut map.rgba, map.width as usize, s.skin);
            assert_eq!(
                &map.rgba[58 * 400 + 200..58 * 400 + 204],
                &[50, 36, 22, 127]
            );
            let chin = 68 * 400 + 200;
            assert!(map.rgba[chin] > source.rgba[chin] && map.rgba[chin] < s.skin[0]);
            assert_eq!(source.rgba[chin], 50);
            assert!(map.rgba.chunks_exact(4).all(|p| p[3] == 127));
        }
    }

    #[test]
    fn freckles_are_local_and_leave_alpha_alone() {
        let mut map = AlbedoMap {
            width: 128,
            height: 128,
            rgba: [190, 160, 130, 77].repeat(128 * 128).into(),
        };
        let original = map.clone();
        freckles(&mut map, 0.8);
        assert!(map.rgba[..] != original.rgba[..]);
        for (i, p) in map.rgba.chunks_exact(4).enumerate() {
            assert_eq!(p[3], 77);
            if !(48..70).contains(&(i / 128)) {
                assert_eq!(p, [190, 160, 130, 77]);
            }
        }
    }

    #[test]
    fn lit_iris_keeps_sclera_and_pupils_dark() {
        for slit in [false, true] {
            let map = iris_fibres(slit);
            let sample = |x: usize, y: usize| map.rgba[4 * (128 * y + x)];
            assert_eq!(sample(64, 64), 0);
            assert_eq!(sample(84, 64), 0);
            assert!(sample(76, 64) > 160);
            assert_eq!(sample(64, 75) == 0, slit);
        }
    }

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
        }
    }

    #[test]
    fn hair_personalise_sets_strands_preserves_orm_and_boosts_scalp() {
        use engine::glam::Vec4;
        use engine::MaterialMaps;
        let make_mesh =
            |material: &str, pos: Vec3, nrm: Vec3, uv: [f32; 2], color: Vec4| SkinMesh {
                positions: vec![pos].into(),
                normals: vec![nrm].into(),
                colors: vec![color].into(),
                uvs: vec![uv].into(),
                joints: vec![[0; 4]].into(),
                weights: vec![[1.0, 0.0, 0.0, 0.0]].into(),
                indices: vec![].into(),
                double_sided: false,
                albedo: None,
                maps: MaterialMaps::default(),
                morphs: vec![],
                material: material.into(),
                push: vec![].into(),
            };
        let mut head = make_mesh(
            "head",
            Vec3::new(0.0, 1.7, 0.0),
            Vec3::Y,
            [0.5, 0.5],
            Vec4::ONE,
        );
        head.albedo = Some(AlbedoMap {
            width: 1,
            height: 1,
            rgba: vec![255, 255, 255, 255].into(),
        });
        let mut scalp = make_mesh(
            "scalp",
            Vec3::new(0.0, 1.7004, 0.0),
            Vec3::Y,
            [1.0, 0.5],
            Vec4::new(0.0, 0.0, 0.0, 1.0),
        );
        // A floating, differently coloured card shares the same attributes.
        scalp.positions.insert(0, Vec3::new(0.0, 1.74, 0.0));
        scalp.normals.insert(0, Vec3::Z);
        scalp.uvs.insert(0, [0.5, 0.5]);
        scalp.colors.insert(0, Vec4::ONE);
        scalp.indices = vec![1, 1, 1].into();
        let eye_l = make_mesh(
            "eyeL",
            Vec3::new(-0.03, 1.65, 0.08),
            Vec3::Z,
            [0.5, 0.5],
            Vec4::ONE,
        );
        let eye_r = make_mesh(
            "eyeR",
            Vec3::new(0.03, 1.65, 0.08),
            Vec3::Z,
            [0.5, 0.5],
            Vec4::ONE,
        );
        let mut hair_orm = make_mesh(
            "hair",
            Vec3::new(0.0, 1.72, 0.0),
            Vec3::Y,
            [0.5, 0.5],
            Vec4::ONE,
        );
        hair_orm.maps.roughness = 1.0;
        hair_orm.maps.orm = Some(AlbedoMap {
            width: 1,
            height: 1,
            rgba: vec![200, 150, 0, 255].into(),
        });
        let mut hair_plain = make_mesh(
            "hair",
            Vec3::new(0.0, 1.72, 0.0),
            Vec3::Y,
            [0.5, 0.5],
            Vec4::ONE,
        );
        hair_plain.maps.roughness = 1.0;

        let mut model = AnimatedModel {
            skeleton: engine::anim::Skeleton {
                joint_names: vec![],
                parents: vec![],
                inverse_bind: vec![],
                joint_node_indices: vec![],
                root_transforms: vec![],
            },
            meshes: vec![head, scalp, eye_l, eye_r, hair_orm, hair_plain],
            clips: vec![],
            bind_local: vec![],
            morph_targets: vec![],
            colliders: vec![],
            cloth: None,
        };
        let base = Base {
            dir: std::path::PathBuf::new(),
            file: String::new(),
            look: crate::character::BaseLook {
                people: "human".into(),
                ..Default::default()
            },
            portrait: Portrait::for_people("human").unwrap(),
        };
        personalise(&mut model, &base, 7, None).unwrap();
        assert!(model.meshes.iter().all(|m| m.material != "scalp"));
        // Covered scalp vertex darkened by 0.92 (leaving <= 0.12 before complexion tint).
        let head_c = model
            .meshes
            .iter()
            .find(|m| m.material == "head")
            .unwrap()
            .colors[0];
        assert!(
            head_c.x < 0.12 && head_c.y < 0.12 && head_c.z < 0.12,
            "head_c={head_c:?}"
        );
        let hairs: Vec<_> = model
            .meshes
            .iter()
            .filter(|m| m.material == "hair")
            .collect();
        assert_eq!(hairs.len(), 2);
        assert!((hairs[0].maps.look.strands - 0.68).abs() < 1e-6);
        assert!(
            (hairs[0].maps.roughness - 1.0).abs() < 1e-6,
            "ORM roughness factor must be preserved"
        );
        assert!(
            (hairs[1].maps.roughness - 0.69).abs() < 1e-6,
            "fallback roughness must stay 0.69"
        );
    }

    #[test]
    #[ignore = "slow: load every exported hair piece and its base through Engine"]
    fn all_hair_caps_fold_and_keep_opaque_cores() {
        use crate::character::{load_model, Base};
        let root = solvane_base::repo::game();
        let mut count = 0;
        let mut styles = std::collections::BTreeSet::new();
        for (name, base) in Base::all(root).unwrap() {
            for id in base
                .look
                .default
                .get("hair")
                .into_iter()
                .chain(base.portrait.hair.values())
            {
                assert!(!id.contains("Afro"), "{name} defaults to {id}");
            }
            let model = base.crowd_model().unwrap();
            let head = model.meshes.iter().find(|m| m.material == "head").unwrap();
            for hair in base.pieces("hair").filter(|h| h.id.starts_with("Hair_")) {
                let mut piece = load_model(base.dir.join(&hair.file), &base.dir).unwrap();
                let label = format!("{name}/{}", hair.id);
                assert!(
                    piece.meshes.iter().any(|m| m.material == "scalp"),
                    "{label}"
                );
                piece.meshes.push(head.clone());
                fold_scalp(&mut piece);
                assert!(
                    !piece.meshes.iter().any(|m| m.material == "scalp"),
                    "{label}"
                );
                for material in ["hair", "hair_core"] {
                    let mesh = piece
                        .meshes
                        .iter()
                        .find(|m| m.material == material)
                        .unwrap_or_else(|| panic!("{label} missing {material}"));
                    assert!(!mesh.indices.is_empty(), "{label}");
                    let map = mesh.albedo.as_ref().unwrap();
                    assert!(map.width <= 512 && map.height <= 512, "{label}");
                    let solid = map.rgba.chunks_exact(4).filter(|p| p[3] == 255).count();
                    let pixels = map.rgba.len() / 4;
                    assert!(solid * 100 >= 65 * pixels, "{label}");
                    assert_eq!(solid == pixels, material == "hair_core", "{label}");
                    let normal = mesh.maps.normal.as_ref().unwrap();
                    let orm = mesh.maps.orm.as_ref().unwrap();
                    assert_eq!((normal.width, normal.height), (512, 512), "{label}");
                    assert_eq!((orm.width, orm.height), (256, 256), "{label}");
                }
                count += 1;
                styles.insert(hair.id.clone());
            }
        }
        eprintln!("{count} hair pieces, {} styles", styles.len());
        assert!(count >= 104 && styles.len() >= 27);
    }
}
