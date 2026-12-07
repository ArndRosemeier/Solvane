//! Where the mobs stand and what they look like: `data/encounters.json`
//! (camps per map) and `data/looks/creatures.json` (models and clips).
//!
//! Engine-free: the host spawns from [`Encounters`], the Engine side loads
//! the models [`CreatureLooks`] names.

use serde::Deserialize;
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct EncountersFile {
    #[serde(default)]
    pub note: String,
    pub maps: BTreeMap<String, MapEncounters>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct MapEncounters {
    pub camps: Vec<Camp>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Camp {
    pub id: String,
    pub name: String,
    /// Metres in the map's frame (x, z).
    pub at: [f32; 2],
    /// A camp under the ground (a dungeon's): the height of the floor it
    /// stands on, roughly; each mob stands on the floor found under it.
    #[serde(default)]
    pub y: Option<f32>,
    pub mobs: Vec<CampMob>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CampMob {
    /// `bestiary.json` creature id, or a boss id (`bosses`; its level is
    /// the boss's own).
    pub creature: String,
    pub level: u32,
    /// Relative to the camp.
    pub at: [f32; 2],
    #[serde(default)]
    pub yaw_deg: f32,
}

#[derive(Debug)]
pub struct EncounterError(pub String);

impl std::fmt::Display for EncounterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EncounterError {}

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, EncounterError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| EncounterError(format!("{}: {e}", path.display())))?;
    serde_json::from_str(&text).map_err(|e| EncounterError(format!("{}: {e}", path.display())))
}

impl EncountersFile {
    pub fn load(path: &Path) -> Result<Self, EncounterError> {
        read(path)
    }

    /// The camps of `map`, checked against the bestiary (creature known,
    /// level in its range) and the looks (every creature has a model).
    pub fn camps(
        &self,
        map: &str,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        let Some(m) = self.maps.get(map) else {
            return Ok(vec![]);
        };
        for c in &m.camps {
            for mob in &c.mobs {
                if let Ok(b) = rules.boss(&mob.creature) {
                    if mob.level != b.level {
                        return Err(EncounterError(format!(
                            "camp {}: boss {} is level {}, not {}",
                            c.id, mob.creature, b.level, mob.level
                        )));
                    }
                } else {
                    let def = rules
                        .creature(&mob.creature)
                        .map_err(|e| EncounterError(format!("camp {}: {e}", c.id)))?;
                    if mob.level < def.levels[0] || mob.level > def.levels[1] {
                        return Err(EncounterError(format!(
                            "camp {}: {} at level {} is outside its range {:?}",
                            c.id, mob.creature, mob.level, def.levels
                        )));
                    }
                }
                looks.models_of(&mob.creature)?;
            }
        }
        Ok(m.camps.clone())
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModelLook {
    pub walk_mps: f32,
    pub run_mps: f32,
    #[serde(default = "one")]
    pub scale: f32,
    /// This model's own clip names, where they are not the file's `clips`
    /// (an ooze that has no run uses its walk faster).
    #[serde(default)]
    pub clips: Option<CreatureClips>,
    /// Its file under the repository's `assets/` when it is a licensed
    /// model kept there (`wildmesh3d/hyena.glb`); otherwise it is
    /// `game/assets/creatures/<id>.glb`.
    #[serde(default)]
    pub file: Option<String>,
    /// How tall it stands (m, before `scale`), for a model whose mesh does
    /// not say (a licensed animal's mesh is stored in its own packed units);
    /// otherwise the mesh is measured.
    #[serde(default)]
    pub height_m: Option<f32>,
}

impl ModelLook {
    /// Where model `id`'s file is: `creatures` is game/assets/creatures,
    /// `licensed` the repository's `assets/`.
    pub fn path(&self, id: &str, creatures: &Path, licensed: &Path) -> std::path::PathBuf {
        match &self.file {
            Some(f) => licensed.join(f),
            None => creatures.join(format!("{id}.glb")),
        }
    }
}

fn one() -> f32 {
    1.0
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreatureLook {
    /// Models it is drawn with, varied by spawn (the n-th mob takes the n-th).
    pub models: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreatureClips {
    pub idle: String,
    pub walk: String,
    pub run: String,
    pub attack: String,
    pub death: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CreatureLooks {
    #[serde(default)]
    pub note: String,
    pub models: BTreeMap<String, ModelLook>,
    pub creatures: BTreeMap<String, CreatureLook>,
    pub clips: CreatureClips,
    /// Share of the attack clip where the blow lands.
    pub hit_at: f32,
}

impl CreatureLooks {
    pub fn load(path: &Path) -> Result<Self, EncounterError> {
        let looks: CreatureLooks = read(path)?;
        for (id, c) in &looks.creatures {
            if c.models.is_empty() {
                return Err(EncounterError(format!("creature look {id} has no model")));
            }
            for m in &c.models {
                if !looks.models.contains_key(m) {
                    return Err(EncounterError(format!(
                        "creature look {id}: unknown model {m}"
                    )));
                }
            }
        }
        Ok(looks)
    }

    pub fn models_of(&self, creature: &str) -> Result<&[String], EncounterError> {
        self.creatures
            .get(creature)
            .map(|c| c.models.as_slice())
            .ok_or_else(|| {
                EncounterError(format!(
                    "no look for creature {creature} in looks/creatures.json"
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn data() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    #[test]
    fn every_camp_is_valid_and_every_model_is_in_the_game() {
        let rules = Rules::load(data()).unwrap();
        let looks = CreatureLooks::load(&data().join("looks/creatures.json")).unwrap();
        let file = EncountersFile::load(&data().join("encounters.json")).unwrap();
        for map in file.maps.keys() {
            let camps = file.camps(map, &rules, &looks).unwrap();
            assert!(!camps.is_empty());
        }
        let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/creatures");
        let licensed = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets");
        for (m, look) in &looks.models {
            let file = look.path(m, &assets, &licensed);
            assert!(file.exists(), "{} is missing", file.display());
        }
    }
}
