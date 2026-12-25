//! The dungeon fittings catalogue (`data/looks/dungeon_props.json`, issue
//! #373): cell door, portcullis, floor grate, wall grille, strongbox, altar
//! and reliquary, each by a stable id, with the separate models of the
//! pieces that move (a lid, a lifting grate) and how they move.
//!
//! This module only says what the models are. Placing them, opening them,
//! door code and collision belong to the dungeon tasks that use them.
//! [`missing_files`] feeds the start-up check; [`Catalogue::check_files`]
//! holds every entry to its file (size, triangles, material slots), so a
//! rebuilt model that changed shape cannot slip in unnoticed.

use serde::Deserialize;
use solvane_base::files::read_json;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// How far a model's measured size may stray from the catalogue, m.
const SIZE_SLACK_M: f32 = 0.002;

/// The catalogue file.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Catalogue {
    #[allow(dead_code)]
    note: String,
    /// Fittings by stable id.
    pub props: BTreeMap<String, Fitting>,
}

/// One model.
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Fitting {
    /// Under `game/assets/props/`.
    pub file: String,
    /// The AssetGenerator spec it is built from.
    pub source: String,
    /// Bounding box (x wide, y tall, z deep), m.
    pub size_m: [f32; 3],
    pub triangles: u32,
    /// Material slots in the file.
    pub slots: Vec<String>,
    pub what: String,
    /// Where the origin is, when not the feet centred on x and z.
    #[serde(default)]
    pub origin: Option<String>,
    /// This model is one moving piece and moves so.
    #[serde(default)]
    pub motion: Option<Motion>,
    /// Separate models of the pieces of this fitting that move.
    #[serde(default)]
    pub parts: BTreeMap<String, Part>,
}

/// A moving piece of a fitting.
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// The part's own fitting id.
    pub id: String,
    /// Where it goes in the whole fitting's frame, m.
    pub at_m: [f32; 3],
    #[serde(default)]
    pub motion: Option<Motion>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MotionKind {
    /// Turns `open_deg` about `axis` through `pivot_m`.
    Hinge,
    /// Moves `travel_m` along `axis` (a portcullis).
    Slide,
    /// Is lifted `travel_m` along `axis` and set aside (a grate).
    Lift,
}

/// How a moving piece moves, in its own model's frame.
#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    pub kind: MotionKind,
    pub axis: [f32; 3],
    #[serde(default)]
    pub pivot_m: Option<[f32; 3]>,
    #[serde(default)]
    pub open_deg: Option<f32>,
    #[serde(default)]
    pub travel_m: Option<f32>,
    #[serde(default)]
    pub note: Option<String>,
}

/// The catalogue's path from the game crate's folder.
pub fn data_path(game_root: &Path) -> PathBuf {
    game_root.join("../data/looks/dungeon_props.json")
}

/// Where the model files live.
pub fn props_dir(game_root: &Path) -> PathBuf {
    game_root.join("assets/props")
}

impl Catalogue {
    /// Read and check the catalogue (not the files: [`Catalogue::check_files`]).
    pub fn load(game_root: &Path) -> Result<Self, String> {
        let cat: Catalogue = read_json(&data_path(game_root))?;
        cat.validate()?;
        Ok(cat)
    }

    /// The catalogue on its own hangs together: sizes are real, motions say
    /// what they need, and every part names a fitting that is not itself
    /// made of parts.
    pub fn validate(&self) -> Result<(), String> {
        for (id, f) in &self.props {
            let at = |what: &str| format!("dungeon props: {id}: {what}");
            if f.size_m.iter().any(|v| !v.is_finite() || *v <= 0.0) {
                return Err(at("size_m must be positive"));
            }
            if f.triangles == 0 || f.slots.is_empty() || f.file.is_empty() {
                return Err(at("needs a file, triangles and slots"));
            }
            if let Some(m) = &f.motion {
                m.validate().map_err(|e| at(&e))?;
            }
            for (name, p) in &f.parts {
                let Some(target) = self.props.get(&p.id) else {
                    return Err(at(&format!("part {name} names unknown fitting {}", p.id)));
                };
                if !target.parts.is_empty() {
                    return Err(at(&format!("part {name} ({}) has parts of its own", p.id)));
                }
                if p.at_m.iter().any(|v| !v.is_finite()) {
                    return Err(at(&format!("part {name}: at_m must be finite")));
                }
                if let Some(m) = &p.motion {
                    m.validate().map_err(|e| at(&format!("part {name}: {e}")))?;
                }
            }
        }
        Ok(())
    }

    /// Each entry against its file: problems found, empty when all agree.
    pub fn check_files(&self, game_root: &Path) -> Vec<String> {
        let dir = props_dir(game_root);
        let mut out = Vec::new();
        for (id, f) in &self.props {
            let facts = match GlbFacts::read(&dir.join(&f.file)) {
                Ok(facts) => facts,
                Err(e) => {
                    out.push(format!("{id}: {e}"));
                    continue;
                }
            };
            let size = facts.size();
            if size
                .iter()
                .zip(f.size_m)
                .any(|(a, b)| (a - b).abs() > SIZE_SLACK_M)
            {
                out.push(format!(
                    "{id}: size {size:?} m, catalogue says {:?}",
                    f.size_m
                ));
            }
            if facts.triangles != f.triangles {
                out.push(format!(
                    "{id}: {} triangles, catalogue says {}",
                    facts.triangles, f.triangles
                ));
            }
            if facts.slots != f.slots {
                out.push(format!(
                    "{id}: slots {:?}, catalogue says {:?}",
                    facts.slots, f.slots
                ));
            }
            if f.origin.is_none() && f.motion.is_none() {
                let centre = [
                    (facts.min[0] + facts.max[0]) / 2.0,
                    (facts.min[2] + facts.max[2]) / 2.0,
                ];
                if facts.min[1].abs() > SIZE_SLACK_M || centre.iter().any(|c| c.abs() > 0.005) {
                    out.push(format!(
                        "{id}: feet not at the origin (min y {}, footprint centre {centre:?})",
                        facts.min[1]
                    ));
                }
            }
        }
        out
    }
}

impl Motion {
    fn validate(&self) -> Result<(), String> {
        let len = self.axis.iter().map(|v| v * v).sum::<f32>().sqrt();
        if (len - 1.0).abs() > 1e-3 {
            return Err("motion axis must be a unit vector".into());
        }
        match self.kind {
            MotionKind::Hinge if self.pivot_m.is_none() || self.open_deg.is_none() => {
                Err("a hinge needs pivot_m and open_deg".into())
            }
            MotionKind::Slide | MotionKind::Lift
                if !self.travel_m.is_some_and(|t| t.is_finite() && t > 0.0) =>
            {
                Err("a slide or lift needs a positive travel_m".into())
            }
            _ => Ok(()),
        }
    }
}

/// What a `.glb` says about itself, read from its JSON chunk only (the
/// buffers are not touched, so this is cheap).
#[derive(Debug)]
pub struct GlbFacts {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub triangles: u32,
    /// Material names in the order the primitives use them.
    pub slots: Vec<String>,
}

impl GlbFacts {
    pub fn read(path: &Path) -> Result<Self, String> {
        let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let mut file = std::fs::File::open(path).map_err(|e| err(&e))?;
        let mut head = [0u8; 20];
        file.read_exact(&mut head).map_err(|e| err(&e))?;
        if &head[0..4] != b"glTF" || &head[16..20] != b"JSON" {
            return Err(err(&"not a binary glTF with a JSON chunk first"));
        }
        let len = u32::from_le_bytes([head[12], head[13], head[14], head[15]]) as usize;
        let mut json = vec![0u8; len];
        file.read_exact(&mut json).map_err(|e| err(&e))?;
        let doc: serde_json::Value = serde_json::from_slice(&json).map_err(|e| err(&e))?;
        Self::from_json(&doc).map_err(|e| err(&e))
    }

    fn from_json(doc: &serde_json::Value) -> Result<Self, String> {
        let accessor = |i: &serde_json::Value| -> Result<&serde_json::Value, String> {
            let i = i.as_u64().ok_or("accessor index")? as usize;
            doc["accessors"]
                .get(i)
                .ok_or_else(|| format!("no accessor {i}"))
        };
        let vec3 = |v: &serde_json::Value| -> Result<[f32; 3], String> {
            let a = v
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or("bounds need 3 numbers")?;
            let n = |k: usize| a[k].as_f64().map(|x| x as f32).ok_or("bound not a number");
            Ok([n(0)?, n(1)?, n(2)?])
        };
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        let mut triangles = 0u32;
        let mut slots = Vec::new();
        let meshes = doc["meshes"].as_array().ok_or("no meshes")?;
        for prim in meshes
            .iter()
            .flat_map(|m| m["primitives"].as_array().into_iter().flatten())
        {
            let pos = accessor(&prim["attributes"]["POSITION"])?;
            let (lo, hi) = (vec3(&pos["min"])?, vec3(&pos["max"])?);
            for k in 0..3 {
                min[k] = min[k].min(lo[k]);
                max[k] = max[k].max(hi[k]);
            }
            let count = accessor(&prim["indices"])?["count"]
                .as_u64()
                .ok_or("index count")?;
            triangles += (count / 3) as u32;
            let mat = prim["material"]
                .as_u64()
                .ok_or("primitive without a material")? as usize;
            let name = doc["materials"][mat]["name"]
                .as_str()
                .ok_or("material without a name")?;
            slots.push(name.to_string());
        }
        if triangles == 0 {
            return Err("no triangles".into());
        }
        Ok(Self {
            min,
            max,
            triangles,
            slots,
        })
    }

    pub fn size(&self) -> [f32; 3] {
        [0, 1, 2].map(|k| self.max[k] - self.min[k])
    }
}

/// Model files the catalogue names that are not there (and the catalogue
/// itself when it cannot be read or does not hang together).
pub fn missing_files(game_root: &Path) -> Vec<PathBuf> {
    let Ok(cat) = Catalogue::load(game_root) else {
        return vec![data_path(game_root)];
    };
    let dir = props_dir(game_root);
    cat.props
        .values()
        .map(|f| dir.join(&f.file))
        .filter(|p| !p.is_file())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dungeon_props_match_their_files() {
        let cat = Catalogue::load(solvane_base::repo::game()).expect("catalogue");
        for id in [
            "cell_door",
            "portcullis",
            "floor_grate",
            "wall_grille",
            "strongbox",
            "altar",
            "reliquary",
        ] {
            assert!(
                cat.props.contains_key(id),
                "{id} missing from the catalogue"
            );
        }
        assert_eq!(
            missing_files(solvane_base::repo::game()),
            Vec::<PathBuf>::new()
        );
        assert_eq!(
            cat.check_files(solvane_base::repo::game()),
            Vec::<String>::new()
        );
        // Every lid and the grate move apart from what holds them.
        for (id, part) in [
            ("strongbox", "lid"),
            ("reliquary", "lid"),
            ("floor_grate", "grate"),
        ] {
            let p = &cat.props[id].parts[part];
            assert!(p.motion.is_some(), "{id}.{part} needs a motion");
        }
        assert!(cat.props["cell_door"].motion.is_some());
        assert!(cat.props["portcullis"].motion.is_some());
    }

    #[test]
    fn dungeon_prop_catalogue_rejects_broken_parts() {
        let text = r#"{"note": "", "props": {
            "box": {"file": "a.glb", "source": "a", "size_m": [1, 1, 1], "triangles": 1,
                    "slots": ["oak"], "what": "",
                    "parts": {"lid": {"id": "nope", "at_m": [0, 0, 0]}}}}}"#;
        let cat: Catalogue = serde_json::from_str(text).unwrap();
        assert!(cat.validate().unwrap_err().contains("unknown fitting nope"));
        let hinge = r#"{"note": "", "props": {
            "door": {"file": "a.glb", "source": "a", "size_m": [1, 1, 1], "triangles": 1,
                     "slots": ["oak"], "what": "",
                     "motion": {"kind": "hinge", "axis": [0, 1, 0]}}}}"#;
        let cat: Catalogue = serde_json::from_str(hinge).unwrap();
        assert!(cat.validate().unwrap_err().contains("pivot_m and open_deg"));
    }
}
