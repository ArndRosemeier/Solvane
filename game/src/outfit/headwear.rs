//! Closed headwear on the Actors bases. Material names are the exported garment
//! ids. The player and crowd share the same rule in either dressing order.
use engine::anim::SkinMesh;
use engine::glam::Vec3;

pub(crate) fn covers_hair(meshes: &[SkinMesh]) -> bool {
    meshes.iter().any(|m| {
        !m.indices.is_empty()
            && matches!(
                m.material.as_str(),
                "monk-hood"
                    | "leather-helmet"
                    | "med-coif"
                    | "knight-helmet"
                    | "hood"
                    | "cap"
                    | "coif"
                    | "helm"
            )
    })
}

/// Only on the newly dressed copy. Keep mesh indices stable for the cloth rig
/// and leave the wardrobe's original hairstyle intact for taking the hood off.
pub(super) fn tuck(meshes: &mut [SkinMesh]) {
    if !covers_hair(meshes) {
        return;
    }
    for m in meshes {
        // The single-body export uses names such as hair:Hair_S_Messy.
        let kind = m.material.split(':').next().unwrap_or_default();
        if matches!(kind, "hair" | "hair_core" | "scalp" | "leaves" | "crest") {
            m.indices.clear();
        }
    }
}

/// Stock brims cross the eyes. Shape each export in garment coordinates
/// so the collar, cheek guards and rear fit stay put.
pub(super) fn fit(mesh: &mut SkinMesh) {
    let helmet_lift = match mesh.material.as_str() {
        "leather-helmet" => Some(0.18),
        "knight-helmet" => Some(0.115),
        "monk-hood" => None,
        _ => return,
    };
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for &index in &mesh.indices {
        let p = mesh.positions[index as usize];
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let span = hi - lo;
    if span.y <= 0.0 || span.z <= 0.0 {
        return;
    }
    let shape = |p: Vec3| {
        let smooth = engine::ease::smoothstep::<f32>;
        let h = (p.y - lo.y) / span.y;
        let front = (p.z - lo.z) / span.z;
        if let Some(lift) = helmet_lift {
            // A smooth ramp leaves the bottom of the chin pieces fixed
            // and fades out before the crown. Its falloff is shallow
            // enough to preserve vertex order up the forehead.
            let band = smooth(0.13, 0.41, h) * (1.0 - smooth(0.60, 1.0, h));
            return p + Vec3::Y * span.y * lift * band * smooth(0.48, 0.82, front);
        }
        let free = smooth(0.16, 0.47, h);
        let width = 1.0 + 0.28 * free * (1.0 - 0.5 * smooth(0.65, 0.94, h));
        let crown = 0.055 * smooth(0.45, 0.94, h);
        let brim = 0.16 * smooth(0.41, 0.84, front);
        Vec3::new(
            p.x * width,
            p.y + span.y * free * (crown + brim),
            p.z - span.z * free * 0.06 * smooth(0.70, 1.0, front),
        )
    };
    // Transport the authored normals by the local inverse transpose, keeping
    // smooth shading across UV seams. The common scale drops out on normalizing.
    let step = span.y * 0.001;
    if mesh.normals.len() != mesh.positions.len() {
        mesh.normals = mesh.sound_normals().into_owned().into();
    }
    for (p, n) in mesh.positions.iter_mut().zip(&mut mesh.normals) {
        let along = |axis: Vec3| shape(*p + axis * step) - shape(*p - axis * step);
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(along);
        *n = (y.cross(z) * n.x + z.cross(x) * n.y + x.cross(y) * n.z)
            .try_normalize()
            .unwrap_or(*n);
        *p = shape(*p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items_look::ItemLooks;

    fn mesh(material: &str) -> SkinMesh {
        SkinMesh {
            material: material.into(),
            positions: vec![
                Vec3::ZERO,
                Vec3::new(0.07, 0.19, 0.28),
                Vec3::new(0.0, 0.3, 0.12),
            ]
            .into(),
            normals: vec![Vec3::Y; 3].into(),
            indices: vec![0, 1, 2].into(),
            colors: vec![].into(),
            uvs: vec![].into(),
            joints: vec![].into(),
            weights: vec![].into(),
            double_sided: true,
            albedo: None,
            maps: Default::default(),
            morphs: vec![],
            push: vec![].into(),
        }
    }

    #[test]
    fn headwear_tucks_hair_without_losing_the_face_or_original_style() {
        let original = [
            "head",
            "eyebrows",
            "beard",
            "beard_cards",
            "beard_clasp",
            "lashes",
            "hair",
            "hair_core",
            "scalp",
            "leaves",
            "crest",
            "hair:Hair_S_Messy",
        ]
        .map(mesh);
        let looks: ItemLooks =
            serde_json::from_str(include_str!("../../../data/looks/items.json")).unwrap();
        for weight in looks.armour.weights.values() {
            let mut dressed = original.to_vec();
            for id in &weight.slots["head"] {
                dressed.push(mesh(id.trim_start_matches("tailored/")));
            }
            assert!(covers_hair(&dressed));
            tuck(&mut dressed);
            assert!(dressed[..6].iter().all(|m| !m.indices.is_empty()));
            assert!(dressed[6..original.len()]
                .iter()
                .all(|m| m.indices.is_empty()));
            assert!(dressed[original.len()..]
                .iter()
                .all(|m| !m.indices.is_empty()));
        }
        let mut bare = original;
        tuck(&mut bare);
        assert!(bare.iter().all(|m| !m.indices.is_empty()));
    }

    #[test]
    fn the_hood_frames_the_eyes_and_keeps_its_collar() {
        let mut hood = mesh("monk-hood");
        fit(&mut hood);
        assert_eq!(hood.positions[0], Vec3::ZERO);
        let brim = hood.positions[1];
        assert!(brim.y > 0.23 && brim.x > 0.08 && brim.z < 0.28);
        assert!(hood.positions[2].y > 0.31);
        assert!(hood.normals.iter().all(|n| n.is_normalized()));
        let mut shirt = mesh("med-tunic");
        fit(&mut shirt);
        assert_eq!(shirt.positions[1], Vec3::new(0.07, 0.19, 0.28));
    }
}
