//! Road signposts read like the people who put them up: every crossroads
//! signpost takes the style of its nearest settlement's people
//! (`data/signposts.json`, Engine's built-in signpost styles), its boards
//! point down their real roads and carry the place's name and distance.
//! Built on the land's loading thread; the pockets spawn them.

use crate::pockets::format_distance;
use engine::prelude::*;
use engine::settlement::signpost::{signpost, SignArm, SignLight, SignStyle};
use serde::Deserialize;
use solvane_areas::pockets::Signpost;
use std::collections::BTreeMap;
use std::path::Path;

/// One people's signposts.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignKind {
    /// An Engine signpost style ([`SignStyle::preset`]).
    pub style: String,
    /// What the inspect card says it is made of.
    pub made: String,
}

/// `data/signposts.json`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignBook {
    #[allow(dead_code)]
    note: String,
    pub peoples: BTreeMap<String, SignKind>,
}

impl SignBook {
    pub fn load(data: &Path) -> EngineResult<SignBook> {
        let path = data.join("signposts.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))?;
        let book: SignBook = serde_json::from_str(&text)
            .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))?;
        for (people, kind) in &book.peoples {
            SignStyle::preset(&kind.style)
                .map_err(|e| EngineError::InvalidValue(format!("signposts.json {people}: {e}")))?;
        }
        Ok(book)
    }

    /// The kind of signpost a people makes. A signpost whose town names no
    /// people, or a people the book lacks, is an error: no stand-in sign.
    pub fn of(&self, sp: &Signpost) -> EngineResult<&SignKind> {
        let people = sp.people.as_deref().ok_or_else(|| {
            EngineError::InvalidValue(format!(
                "{}: its nearest settlement '{}' names no people in map.json",
                sp.id, sp.town
            ))
        })?;
        self.peoples.get(people).ok_or_else(|| {
            EngineError::InvalidValue(format!(
                "{}: data/signposts.json has no signpost for the {people} of '{}'",
                sp.id, sp.town
            ))
        })
    }
}

/// The boards of a signpost as Engine arms: name, distance, direction.
pub fn arms_of(sp: &Signpost) -> Vec<SignArm> {
    sp.arms
        .iter()
        .map(|a| SignArm::new(a.label.clone(), format_distance(a.distance_m), a.yaw_deg))
        .collect()
}

/// A signpost built off the main thread, waiting to be spawned.
pub struct PreparedSign {
    pub id: String,
    /// What it is made of, for the inspect card.
    pub made: String,
    pub meshes: Vec<PreparedMesh>,
    pub lights: Vec<SignLight>,
    /// Centre and half extents of its solid, relative to its foot.
    pub solid: (Vec3, Vec3),
}

/// Builds every signpost of a plan on the frame workers' sibling pool.
/// Runs on the land's loading thread.
pub fn prepare(signposts: &[Signpost], data: &Path) -> EngineResult<Vec<PreparedSign>> {
    let book = SignBook::load(data)?;
    let jobs: Vec<(&Signpost, SignStyle, String)> = signposts
        .iter()
        .map(|sp| {
            let kind = book.of(sp)?;
            Ok((sp, SignStyle::preset(&kind.style)?, kind.made.clone()))
        })
        .collect::<EngineResult<_>>()?;
    build_all(&jobs, |(sp, style, made)| {
        let seed = sp.id.bytes().fold(17u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
        let sign = signpost(style, &arms_of(sp), seed)?;
        Ok(PreparedSign {
            id: sp.id.clone(),
            made: made.clone(),
            meshes: sign.meshes.into_iter().map(Mesh::prepare).collect(),
            lights: sign.lights,
            solid: sign.solid,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn data() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    /// Every people has a signpost style Engine knows, and every settlement
    /// on the map names a people that has one.
    #[test]
    fn every_settlement_names_a_people_with_a_signpost() {
        let book = SignBook::load(&data()).unwrap();
        let races: Vec<serde_json::Value> =
            serde_json::from_str(&std::fs::read_to_string(data().join("races.json")).unwrap()).unwrap();
        for r in &races {
            let id = r["id"].as_str().unwrap();
            assert!(book.peoples.contains_key(id), "signposts.json lacks the {id}");
        }
        let map: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(data().join("world/veridia/map.json")).unwrap(),
        )
        .unwrap();
        for p in map["places"].as_array().unwrap() {
            if p["kind"] != "settlement" {
                continue;
            }
            let people = p["people"].as_str().unwrap_or_else(|| panic!("{} names no people", p["id"]));
            assert!(book.peoples.contains_key(people), "{}: unknown people {people}", p["id"]);
        }
    }
}
