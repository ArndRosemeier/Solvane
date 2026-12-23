//! Cross-base styles use one existing groom and a compact spatial binding.
//! Bake once with tools/hair/share.py. Apply once while dressing. The normal
//! skeleton and face sliders handle the result throughout play.
use super::{load_model, missing, Base, HairPiece};
use engine::{anim::SkinMesh, prelude::*};
use std::sync::OnceLock;

pub(super) fn catalogue() -> &'static [HairPiece] {
    static ALL: OnceLock<Vec<HairPiece>> = OnceLock::new();
    ALL.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/looks/shared_hair.json"))
            .expect("shared hair catalogue")
    })
}

impl Base {
    /// Keep authored options first, including local leaves and crests. NPC
    /// rolls still draw from the original local list to keep seeded looks stable.
    pub fn creator_pieces(&self, kind: &str) -> Vec<&HairPiece> {
        // A slot's authored default belongs in that slot even when Actors
        // gives it its own kind (e.g. leaves). Keep the export order.
        let default = self.look.default.get(kind);
        let mut choices: Vec<_> = self
            .look
            .hair
            .iter()
            .filter(|piece| piece.kind == kind || default == Some(&piece.id))
            .collect();
        if kind == "hair" {
            for piece in catalogue() {
                if !choices.iter().any(|local| local.id == piece.id) {
                    choices.push(piece);
                }
            }
        }
        choices
    }

    pub(super) fn load_piece(
        &self,
        model: &AnimatedModel,
        id: &str,
        shift: Option<&super::features::Shift>,
    ) -> EngineResult<AnimatedModel> {
        if let Some(piece) = self.look.hair.iter().find(|h| h.id == id) {
            let path = self.dir.join(&piece.file);
            if !path.is_file() {
                return Err(missing(&path, "a hair piece of a people's base"));
            }
            let mut piece = load_model(&path, &self.dir)?;
            // Made for the base's own head. A shared cut is laid on the head as it now is.
            for mesh in &mut piece.meshes {
                if let Some(shift) = shift {
                    shift.carry(mesh);
                }
            }
            return Ok(piece);
        }
        // Only a catalogue entry can supply a path. Never join a saved id to a directory.
        let piece = catalogue().iter().find(|h| h.id == id).ok_or_else(|| {
            EngineError::InvalidValue(format!("{}: unknown hair piece {id}", self.dir.display()))
        })?;
        let peoples = self.dir.parent().ok_or_else(invalid)?;
        let mut groom = load_model(peoples.join(&piece.file), peoples)?;
        let path = peoples
            .parent()
            .ok_or_else(invalid)?
            .join("hair_fits")
            .join(format!("{}.fit", piece.id));
        let data = std::fs::read(&path).map_err(|_| missing(&path, "a shared hair binding"))?;
        fit(model, &mut groom, &data)?;
        Ok(groom)
    }
}

fn invalid() -> EngineError {
    EngineError::Model(
        "Hair binding does not match the head or groom. Rebuild with tools/hair/share.py".into(),
    )
}

fn layer(model: &mut AnimatedModel, name: &str) -> EngineResult<usize> {
    model
        .meshes
        .iter()
        .position(|m| m.material == name)
        .ok_or_else(invalid)
}

fn u16_at(data: &[u8], i: usize) -> usize {
    u16::from_le_bytes([data[i], data[i + 1]]) as usize
}

// Each entry has four head vertex indices, four quantised barycentric weights
// and a signed XYZ offset. Interpolate the destination cage in bind space.
fn warp(mesh: &mut SkinMesh, head: &SkinMesh, entries: &[u8], scale: f32) -> EngineResult<()> {
    for (p, b) in mesh.positions.iter_mut().zip(entries.chunks_exact(18)) {
        let mut centre = Vec3::ZERO;
        let mut weight = 0.;
        for k in 0..4 {
            let w = b[8 + k] as f32;
            centre += *head.positions.get(u16_at(b, k * 2)).ok_or_else(invalid)? * w;
            weight += w;
        }
        if weight == 0. {
            return Err(invalid());
        }
        let delta = |i| i16::from_le_bytes([b[i], b[i + 1]]) as f32;
        *p = centre / weight + Vec3::new(delta(12), delta(14), delta(16)) * (scale / 50000.);
    }
    for morph in &mut mesh.morphs {
        for delta in &mut morph.positions {
            *delta *= scale;
        }
    }
    Ok(())
}

fn fit(model: &AnimatedModel, piece: &mut AnimatedModel, data: &[u8]) -> EngineResult<()> {
    if data.len() < 24
        || &data[..4] != b"FIT1"
        || piece.skeleton.joint_names != model.skeleton.joint_names
    {
        return Err(invalid());
    }
    let head = model
        .meshes
        .iter()
        .find(|m| m.material == "head")
        .ok_or_else(invalid)?;
    let cards = layer(piece, "hair")?;
    let cap = layer(piece, "scalp")?;
    let core = layer(piece, "hair_core")?;
    let count = |i: usize| u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) as usize;
    let n = piece.meshes[cards].positions.len();
    let roots = piece.meshes[cap].positions.len();
    let inner = piece.meshes[core].positions.len();
    if [count(8), count(12), count(16), count(20)] != [head.positions.len(), n, roots, inner]
        || data.len() != 24 + roots * 2 + (n + inner) * 18
        || head.normals.len() != head.positions.len()
    {
        return Err(invalid());
    }
    let (lo, hi) = head
        .positions
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.y), hi.max(p.y))
        });
    let scale = (hi - lo) / f32::from_le_bytes(data[4..8].try_into().unwrap());
    if !scale.is_finite() || !(0.1..=10.).contains(&scale) {
        return Err(invalid());
    }
    // Place roots exactly on the new skin for the indexed scalp tint.
    let scalp = &mut piece.meshes[cap];
    for i in 0..roots {
        let j = u16_at(data, 24 + i * 2);
        let normal = *head.normals.get(j).ok_or_else(invalid)?;
        scalp.positions[i] = head.positions[j] + normal * 0.0004;
        scalp.normals[i] = normal;
    }
    let (outer, inner) = data[24 + roots * 2..].split_at(n * 18);
    warp(&mut piece.meshes[cards], head, outer, scale)?;
    warp(&mut piece.meshes[core], head, inner, scale)?;
    // Every joint index was checked above. The geometry is now in the
    // receiving rig's rest pose. Keep its bind matrices for attach_meshes.
    piece.skeleton.clone_from(&model.skeleton);
    piece.bind_local.clone_from(&model.bind_local);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_hair_can_be_reselected_after_switching_cuts() {
        // Fast CI omits the large MetaHuman export. Exercise the same
        // invariant against real exports in every_shared_cut_attaches_to_every_head.
        let base = Base {
            dir: Default::default(),
            file: String::new(),
            look: serde_json::from_str(
                r#"{
                "hair": [{"id":"leaves", "kind":"leaves", "file":"hair/leaves.glb"}],
                "default": {"hair":"leaves"}
            }"#,
            )
            .unwrap(),
            portrait: crate::portrait::Portrait::for_people("sylvan").unwrap(),
        };
        let choices = base.creator_pieces("hair");
        assert_eq!(choices[0].id, "leaves");
        assert_eq!(choices.len(), catalogue().len() + 1);
        assert!(base.creator_pieces("beard").is_empty());
        assert_eq!(base.pieces("hair").count(), 0);
    }

    #[test]
    fn shared_catalogue_contains_only_unique_hair_assets() {
        let mut ids = std::collections::BTreeSet::new();
        for p in catalogue() {
            assert!(ids.insert(&p.id));
            assert_eq!(p.kind, "hair");
            assert!(p.id.starts_with("Hair_") && !p.file.contains(".."));
            assert!(p.file.ends_with(&format!("/hair/{}.glb", p.id)));
        }
        assert!(ids.len() >= 27);
    }

    #[test]
    #[ignore = "slow: load all heads and attach every new cross-base combination"]
    fn every_shared_cut_attaches_to_every_head() {
        let root = solvane_base::repo::game();
        let bases = Base::all(root).unwrap();
        let mh = crate::bodies::metahumans(root);
        let mut heads = vec![];
        for (name, base) in &bases {
            let choices = base.creator_pieces("hair");
            let native = &base.look.default["hair"];
            assert_eq!(
                choices.iter().filter(|p| &p.id == native).count(),
                1,
                "{name}"
            );
            for cut in catalogue() {
                assert_eq!(
                    choices.iter().filter(|h| h.id == cut.id).count(),
                    1,
                    "{name}/{}",
                    cut.id
                );
            }
            assert_eq!(
                base.creator_pieces("beard"),
                base.pieces("beard").collect::<Vec<_>>()
            );
            let mut model = base.crowd_model().unwrap();
            model
                .meshes
                .retain(|m| matches!(m.material.as_str(), "head" | "eyeL" | "eyeR"));
            heads.push((name, base, model));
        }
        let mut tested = 0;
        for cut in catalogue() {
            let peoples = mh.join("peoples");
            let source = load_model(peoples.join(&cut.file), &peoples).unwrap();
            let data = std::fs::read(mh.join("hair_fits").join(format!("{}.fit", cut.id))).unwrap();
            assert!(fit(&heads[0].2, &mut source.clone(), &data[..data.len() - 1]).is_err());
            for (name, base, head) in &heads {
                if base.pieces("hair").any(|h| h.id == cut.id) {
                    continue;
                }
                let mut piece = source.clone();
                fit(head, &mut piece, &data).unwrap_or_else(|e| panic!("{name}/{}: {e}", cut.id));
                let mut dressed = head.clone();
                dressed.attach_meshes(&piece).unwrap();
                crate::portrait::personalise(&mut dressed, base, 1, None).unwrap();
                assert!(
                    !dressed.meshes.iter().any(|m| m.material == "scalp"),
                    "{name}/{}",
                    cut.id
                );
                for mesh in &dressed.meshes {
                    assert!(mesh.positions.iter().all(|p| p.is_finite()));
                }
                tested += 1;
            }
        }
        eprintln!("{tested} shared fits");
        assert!(tested >= 436);
    }
}
