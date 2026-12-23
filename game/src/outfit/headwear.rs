//! Closed headwear on the Actors bases. Material names are the tailored garment
//! ids without their folder: `helm`, and `helm_sun` for a higher tier's own shape of it.
//! The player and crowd share the same rule in either dressing order.
use engine::anim::SkinMesh;

pub(crate) fn covers_hair(meshes: &[SkinMesh]) -> bool {
    meshes.iter().any(|m| {
        let kind = m.material.split('_').next().unwrap_or_default();
        !m.indices.is_empty() && matches!(kind, "hood" | "cap" | "coif" | "helm")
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items_look::ItemLooks;
    use engine::glam::Vec3;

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
        let heads = looks.armour.weights.values().flat_map(|weight| {
            let tiers = weight.tier_slots.values();
            std::iter::once(&weight.slots["head"])
                .chain(tiers.filter_map(|slots| slots.get("head")))
        });
        for worn in heads {
            let mut dressed = original.to_vec();
            for id in worn {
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
}
