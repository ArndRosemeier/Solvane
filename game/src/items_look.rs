//! What items look like: `data/looks/items.json`.
//!
//! A held item (weapon, shield, torch, bard instrument) is an AssetGenerator model per item
//! base and material tier, `assets/items/<model>_t<tier>.glb` (`weapon_*`, `instrument_*`),
//! carrying the grip marks Actors' grip system attaches it by (`grip`, `grip2`, `sheath`,
//! `tip`, `nock`, `strap`; instruments also `mouth` or `chin`, the player's head frame while
//! playing). `props` are held things with no item base (the inn bards' lyre and fiddle). Armour is Actors
//! garments per armour weight and slot, coloured by the tier's material. Every item base and
//! every ability has an icon under `game/ui/icons/`.
//!
//! Engine-free: the game asks for file names and garment lists.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// One immutable catalogue shared by the HUD, inventories, remote players
/// and dressing workers. Cloning the handle never copies its lookup tables.
#[derive(Deserialize, Clone, Debug)]
#[serde(from = "ItemLookData")]
pub struct ItemLooks(Arc<ItemLookData>);

impl From<ItemLookData> for ItemLooks {
    fn from(data: ItemLookData) -> Self {
        Self(Arc::new(data))
    }
}

impl std::ops::Deref for ItemLooks {
    type Target = ItemLookData;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ItemLookData {
    pub about: String,
    pub held: Held,
    pub armour: Armour,
    pub icons: Icons,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Held {
    /// Folder of the models, relative to `game/`.
    pub dir: String,
    /// File name with `{model}` and `{tier}`.
    pub file: String,
    /// Tiers that have their own model; others use the nearest of these.
    pub tiers_built: Vec<u32>,
    pub bases: BTreeMap<String, HeldBase>,
    /// Held things with no item base (townsfolk props), by name.
    #[serde(default)]
    pub props: BTreeMap<String, HeldBase>,
    #[serde(default)]
    pub props_note: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct HeldBase {
    pub model: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Armour {
    /// Garments worn when no armour covers a part of the body.
    pub base_outfit: Vec<String>,
    /// cloth, leather, chain, plate.
    pub weights: BTreeMap<String, Weight>,
    /// Tier ("1", "2") -> material (metal, hide, cloth) -> sRGB hex.
    pub tier_colours: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default)]
    pub tier_colours_note: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Weight {
    /// The material whose tier colour the garments take.
    pub finish: String,
    /// Slot (head, shoulders, ...) -> Actors garment ids, inner first.
    pub slots: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Icons {
    /// `{base}`.
    pub items: String,
    /// `{class}` and `{id}`.
    pub abilities: String,
}

impl ItemLooks {
    pub fn load(path: impl AsRef<Path>) -> Result<ItemLooks, String> {
        // Thin generic shell, so the parsing is compiled once (see Rules::load).
        Self::load_path(path.as_ref())
    }

    fn load_path(path: &Path) -> Result<ItemLooks, String> {
        crate::data_file::read_json(path)
    }

    /// The model file of a held item base at a material tier (the nearest built tier), relative
    /// to `game/`; None for a base that is not held.
    pub fn held_model(&self, base: &str, tier: u32) -> Option<String> {
        self.model_file(&self.held.bases.get(base)?.model, tier)
    }

    /// The model file of a held prop (`props`: an inn bard's lyre or fiddle) at a tier.
    pub fn prop_model(&self, name: &str, tier: u32) -> Option<String> {
        self.model_file(&self.held.props.get(name)?.model, tier)
    }

    fn model_file(&self, model: &str, tier: u32) -> Option<String> {
        let built = self
            .held
            .tiers_built
            .iter()
            .copied()
            .min_by_key(|t| (t.abs_diff(tier), *t))?;
        let file = self
            .held
            .file
            .replace("{model}", model)
            .replace("{tier}", &built.to_string());
        Some(format!("{}/{}", self.held.dir, file))
    }

    /// The garments an armour piece puts on, and the sRGB colour they take at a tier.
    pub fn armour(&self, weight: &str, slot: &str, tier: u32) -> Option<(&[String], &str)> {
        let w = self.armour.weights.get(weight)?;
        let garments = w.slots.get(slot)?;
        let colours = self
            .armour
            .tier_colours
            .get(&tier.to_string())
            .or_else(|| self.armour.tier_colours.values().last())?;
        Some((garments, colours.get(&w.finish)?.as_str()))
    }

    pub fn item_icon(&self, base: &str) -> String {
        self.icons.items.replace("{base}", base)
    }

    pub fn ability_icon(&self, class: &str, id: &str) -> String {
        self.icons
            .abilities
            .replace("{class}", class)
            .replace("{id}", id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::items::Slot;
    use solvane_rules::load::Rules;
    use std::path::PathBuf;

    fn game() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn looks() -> ItemLooks {
        ItemLooks::load(game().join("../data/looks/items.json")).unwrap()
    }

    #[test]
    fn every_held_base_has_a_model_and_every_armour_piece_garments() {
        let looks = looks();
        let rules = Rules::load(game().join("../data")).unwrap();
        let mut missing = Vec::new();
        for b in &rules.items.bases {
            let held = matches!(
                b.slot,
                Slot::MainHand | Slot::OffHand | Slot::TwoHand | Slot::Ranged
            );
            if held && looks.held_model(&b.id, 1).is_none() {
                missing.push(format!("{}: no held model", b.id));
            }
            if let Some(w) = b.armor_weight {
                let weight = serde_json::to_value(w)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_string();
                let slot = serde_json::to_value(b.slot)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_string();
                if looks.armour(&weight, &slot, 1).is_none()
                    || looks.armour(&weight, &slot, 2).is_none()
                {
                    missing.push(format!("{}: no armour look for {weight} {slot}", b.id));
                }
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
        assert_eq!(
            looks.held_model("sword_1h", 5).unwrap(),
            "assets/items/weapon_short_sword_t2.glb"
        );
        assert_eq!(
            looks.held_model("lute", 1).unwrap(),
            "assets/items/instrument_lute_t1.glb"
        );
        assert_eq!(
            looks.prop_model("fiddle", 2).unwrap(),
            "assets/items/instrument_fiddle_t2.glb"
        );
    }

    #[test]
    fn every_item_base_and_ability_has_an_icon() {
        let looks = looks();
        let rules = Rules::load(game().join("../data")).unwrap();
        let mut missing = Vec::new();
        for b in &rules.items.bases {
            let f = looks.item_icon(&b.id);
            if !game().join(&f).is_file() {
                missing.push(f);
            }
        }
        for class in rules.classes.values() {
            for a in &class.abilities {
                let f = looks.ability_icon(&class.id, &a.id);
                if !game().join(&f).is_file() {
                    missing.push(f);
                }
            }
            // Class utilities a player casts sit on the bars too.
            for u in class.utilities.iter().filter(|u| crate::host::utility_works(u)) {
                let f = looks.ability_icon(&class.id, &u.id);
                if !game().join(&f).is_file() {
                    missing.push(f);
                }
            }
        }
        // The GM's powers (data/gm.json): one folder for every class.
        for a in &rules.gm.abilities {
            let f = looks.ability_icon("gm", &a.id);
            if !game().join(&f).is_file() {
                missing.push(f);
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }

    /// Every bard instrument base has a model with a grip, wind instruments a mouth frame, the
    /// two-handed ones a second grip, and the parts a hand takes away (the drum's beater, the
    /// fiddle's bow) are their own node.
    #[test]
    fn bard_instruments_have_models_with_hands_and_mouths() {
        let looks = looks();
        let rules = Rules::load(game().join("../data")).unwrap();
        let read = |rel: String| {
            String::from_utf8_lossy(&std::fs::read(game().join(&rel)).unwrap_or_default())
                .into_owned()
        };
        for b in rules.items.bases.iter().filter(|b| b.kind == "instrument") {
            let text = read(
                looks
                    .held_model(&b.id, 1)
                    .unwrap_or_else(|| panic!("{}: no model", b.id)),
            );
            assert!(
                text.contains("\"grip\"") && text.contains("\"sheath\""),
                "{}: no grip and sheath",
                b.id
            );
        }
        for (base, node) in [
            ("wind_flute", "mouth"),
            ("brass_horn", "mouth"),
            ("drum", "beater"),
            ("lute", "grip2"),
        ] {
            assert!(
                read(looks.held_model(base, 2).unwrap()).contains(&format!("\"{node}\"")),
                "{base}: no {node}"
            );
        }
        assert!(read(looks.prop_model("fiddle", 1).unwrap()).contains("\"bow\""));
    }

    /// Every weapon file carries a grip node, and one loads through Engine's own glTF loader
    /// (JPEG textures, not WebP). The slow test below loads them all.
    #[test]
    #[ignore = "slow: 298 ms here, over the 100 ms fast-test limit"]
    fn weapon_files_have_grips_and_load_in_engine() {
        check_weapons(1);
    }

    #[test]
    #[ignore = "slow"]
    fn every_weapon_file_loads_in_engine() {
        check_weapons(usize::MAX);
    }

    fn check_weapons(load: usize) {
        let looks = looks();
        let mut models: Vec<&str> = looks
            .held
            .bases
            .values()
            .chain(looks.held.props.values())
            .map(|b| b.model.as_str())
            .collect();
        models.sort_unstable();
        models.dedup();
        let mut bad = Vec::new();
        let mut loaded = 0;
        for model in models {
            for tier in &looks.held.tiers_built {
                let file = looks
                    .held
                    .file
                    .replace("{model}", model)
                    .replace("{tier}", &tier.to_string());
                let rel = format!("{}/{}", looks.held.dir, file);
                let bytes = std::fs::read(game().join(&rel)).unwrap_or_default();
                if !String::from_utf8_lossy(&bytes).contains("\"grip\"") {
                    bad.push(format!("{rel}: missing, or no grip node"));
                } else if loaded < load {
                    loaded += 1;
                    if let Err(e) =
                        engine::prelude::Model::load_scene_with(&rel, game(), &Default::default())
                    {
                        bad.push(format!("{rel}: {e}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
