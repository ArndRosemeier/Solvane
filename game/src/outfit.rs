//! Armour and clothes on the player: the worn items as Actors garments.
//!
//! The wardrobe export (`metahuman/solvane/garments/` in the private assets, made by Actors'
//! `mh-export.mjs` for `actors-player.glb`) has one skinned .glb per garment id, in the player's
//! rest pose, and a .json beside it: `layer`, `tint` (`colour`, `meanLum`) and the body vertices
//! it hides. `data/looks/items.json` says which garments an armour piece puts on (weight, slot)
//! and the colour of its material at its tier. Slots no armour covers wear the base outfit.
//!
//! The dressed model is the player's model (clips baked in) with the garments bound to its
//! joints (Engine `AnimatedModel::attach_meshes`), the hidden skin dropped and each garment
//! tinted; `World::set_animated_model` puts it on the player while the animation goes on.

use crate::items_look::ItemLooks;
use engine::glam::Vec4;
use engine::prelude::*;
use engine::AlbedoMap;
use serde::Deserialize;
use solvane_rules::inventory::Inventory;
use solvane_rules::Rules;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The material name of the body mesh the garments' hide lists index.
const BODY_MATERIAL: &str = "skin_body";

#[derive(Deserialize, Debug, Clone)]
struct Tint {
    colour: String,
    #[serde(rename = "meanLum")]
    mean_lum: f32,
}

#[derive(Deserialize, Debug, Clone)]
struct GarmentFile {
    #[serde(default)]
    layer: f32,
    tint: Tint,
    #[serde(rename = "hidesBodyVertices", default)]
    hides: Vec<u32>,
    #[serde(rename = "bodyVertexCount", default)]
    body_vertices: usize,
}

struct Garment {
    model: AnimatedModel,
    file: GarmentFile,
}

/// One garment to wear and the sRGB colour it takes (None: its own colour).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Wear {
    pub id: String,
    pub colour: Option<String>,
}

/// The garments `inv`'s worn items put on, the base outfit under the parts they leave bare.
pub fn outfit(rules: &Rules, looks: &ItemLooks, inv: &Inventory) -> Vec<Wear> {
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut out: Vec<Wear> = vec![];
    for w in inv.worn() {
        if w.durability <= 0.0 {
            continue;
        }
        let item = w.item;
        let Some(base) = rules.items.bases.iter().find(|b| b.id == item.base) else {
            continue;
        };
        let Some(weight) = base.armor_weight else {
            continue;
        };
        let name = |v: serde_json::Value| v.as_str().unwrap_or_default().to_string();
        let weight = name(serde_json::to_value(weight).unwrap_or_default());
        let slot = name(serde_json::to_value(base.slot).unwrap_or_default());
        let tier = rules.tier_for(item.ilvl).tier;
        if let Some((garments, colour)) = looks.armour(&weight, &slot, tier) {
            covered.insert(slot);
            for g in garments {
                out.push(Wear {
                    id: g.clone(),
                    colour: Some(colour.to_string()),
                });
            }
        }
    }
    // The base outfit: underwear always, the rest where nothing covers that part.
    let part = |g: &str| match g {
        "med-tunic" => Some("chest"),
        "med-hose" => Some("legs"),
        "medieval-boots" => Some("feet"),
        _ => None,
    };
    for g in &looks.armour.base_outfit {
        if part(g).is_none_or(|p| !covered.contains(p)) {
            out.push(Wear {
                id: g.clone(),
                colour: None,
            });
        }
    }
    out.sort();
    out.dedup_by(|a, b| a.id == b.id);
    out
}

fn srgb_hex(hex: &str) -> Option<Vec3> {
    let h = hex.trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).ok()?;
    let c = |s: u32| {
        let x = ((v >> s) & 0xff) as f32 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    Some(Vec3::new(c(16), c(8), c(0)))
}

fn luminance(c: Vec3) -> f32 {
    c.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

/// An sRGB texture turned to its own luminance (alpha kept), stretched so its brightest
/// texel is white; returns that brightest linear luminance.
fn grey(a: &mut AlbedoMap) -> f32 {
    let to_lin = |v: u8| {
        let x = v as f32 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    let to_srgb = |x: f32| {
        let v = if x <= 0.003_130_8 {
            x * 12.92
        } else {
            1.055 * x.powf(1.0 / 2.4) - 0.055
        };
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    let mut px = a.rgba.to_vec();
    let lum = |p: &[u8]| luminance(Vec3::new(to_lin(p[0]), to_lin(p[1]), to_lin(p[2])));
    let peak = px.chunks_exact(4).map(lum).fold(0.0f32, f32::max).max(1e-4);
    for p in px.chunks_exact_mut(4) {
        let l = to_srgb(lum(p) / peak);
        p[0] = l;
        p[1] = l;
        p[2] = l;
    }
    a.rgba = px.into();
    peak
}

/// The player's body and the garments it can wear.
pub struct Wardrobe {
    dir: PathBuf,
    body: Arc<AnimatedModel>,
    garments: BTreeMap<String, Option<Garment>>,
    /// What the player wears now.
    pub worn: Vec<Wear>,
}

impl Wardrobe {
    /// `dir`: the garments folder; `body`: the player's model with its clips.
    pub fn new(dir: &Path, body: Arc<AnimatedModel>) -> Self {
        Wardrobe {
            dir: dir.to_path_buf(),
            body,
            garments: BTreeMap::new(),
            worn: vec![],
        }
    }

    fn garment(&mut self, id: &str) -> Option<&Garment> {
        let dir = self.dir.clone();
        self.garments
            .entry(id.to_string())
            .or_insert_with(|| {
                let load = || -> Result<Garment, String> {
                    let model = AnimatedModel::load_with(
                        dir.join(format!("{id}.glb")),
                        &dir,
                        &EngineLimits::default(),
                    )
                    .map_err(|e| e.to_string())?;
                    let text = std::fs::read_to_string(dir.join(format!("{id}.json")))
                        .map_err(|e| e.to_string())?;
                    let file = serde_json::from_str(&text).map_err(|e| e.to_string())?;
                    Ok(Garment { model, file })
                };
                load()
                    .map_err(|e| eprintln!("solvane: garment {id}: {e}"))
                    .ok()
            })
            .as_ref()
    }

    /// The body dressed in `wear`: garments bound and tinted, covered skin dropped.
    pub fn dress(&mut self, wear: &[Wear]) -> EngineResult<AnimatedModel> {
        let mut model = (*self.body).clone();
        let mut hidden: BTreeSet<u32> = BTreeSet::new();
        let mut layered: Vec<(f32, &Wear)> = vec![];
        for w in wear {
            if let Some(g) = self.garment(&w.id) {
                layered.push((g.file.layer, w));
            }
        }
        // Inner garments first: Engine draws meshes in order.
        layered.sort_by(|a, b| a.0.total_cmp(&b.0));
        let body_index = model
            .meshes
            .iter()
            .position(|m| m.material.starts_with(BODY_MATERIAL));
        for (_, w) in layered {
            let Some(g) = self.garments.get(&w.id).and_then(|g| g.as_ref()) else {
                continue;
            };
            let first = model.meshes.len();
            model.attach_meshes(&g.model)?;
            let tint = w
                .colour
                .as_deref()
                .and_then(srgb_hex)
                .or_else(|| srgb_hex(&g.file.tint.colour));
            if let Some(t) = tint {
                // Actors' recolour: the texture's brightness pattern in the tier's colour,
                // rgb = tint * lum(texel) / meanLum (the texture goes grey, the vertex colour
                // carries the tint), with a soft cap.
                let mean = g.file.tint.mean_lum.max(0.02);
                for m in &mut model.meshes[first..] {
                    // The grey texture is stored stretched to its brightest texel (8 bits
                    // keep the pattern); the vertex colour carries that scale back.
                    let peak = m.albedo.as_mut().map_or(1.0, grey);
                    for c in &mut m.colors {
                        let k = luminance(Vec3::new(c.x, c.y, c.z)) * peak / mean;
                        let rgb = (t * k).min(Vec3::splat(4.0));
                        *c = Vec4::new(rgb.x, rgb.y, rgb.z, c.w);
                    }
                }
            }
            if let Some(b) = body_index {
                if g.file.body_vertices <= model.meshes[b].positions.len() {
                    hidden.extend(g.file.hides.iter().copied());
                }
            }
        }
        if let (Some(b), false) = (body_index, hidden.is_empty()) {
            let body = &mut model.meshes[b];
            let kept: Vec<u32> = body
                .indices
                .chunks_exact(3)
                .filter(|t| !t.iter().all(|v| hidden.contains(v)))
                .flatten()
                .copied()
                .collect();
            body.indices = kept;
        }
        Ok(model)
    }

    /// Puts what `inv` wears on `player` when it changed; true when it did.
    pub fn sync(
        &mut self,
        world: &mut World,
        player: EntityId,
        rules: &Rules,
        looks: &ItemLooks,
        inv: &Inventory,
    ) -> EngineResult<bool> {
        let want = outfit(rules, looks, inv);
        if want == self.worn {
            return Ok(false);
        }
        let dressed = self.dress(&want)?;
        world.set_animated_model(player, Arc::new(dressed))?;
        self.worn = want;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::starting_inventory;
    use crate::intent::PlayerId;

    fn game() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn a_plate_kit_wears_plate_and_the_base_outfit_fills_the_rest() {
        let rules = Box::leak(Box::new(Rules::load(game().join("../data")).unwrap()));
        let looks = ItemLooks::load(game().join("../data/looks/items.json")).unwrap();
        let inv = starting_inventory(rules, "paladin", 10, PlayerId(0), 1).unwrap();
        let ids: Vec<String> = outfit(rules, &looks, &inv)
            .into_iter()
            .map(|w| w.id)
            .collect();
        for g in [
            "briefs",
            "med-cuirass",
            "med-hauberk",
            "med-hose",
            "med-greaves",
            "knight-helmet",
        ] {
            assert!(ids.iter().any(|i| i == g), "{g} missing from {ids:?}");
        }
        assert!(
            !ids.iter().any(|i| i == "med-tunic"),
            "the cuirass covers the chest: {ids:?}"
        );
        // Without the private wardrobe export the rest is checked on a machine that has it.
        let dir = crate::bodies::private_assets(&game()).join("metahuman/solvane");
        if !dir.join("actors-player.glb").exists() {
            return;
        }
        // The game falls back to Lorenzo while the export is not one Engine loads.
        let Ok(body) = AnimatedModel::load_with(
            dir.join("actors-player.glb"),
            &dir,
            &EngineLimits::default(),
        ) else {
            return;
        };
        let bare = body
            .meshes
            .iter()
            .find(|m| m.material.starts_with(BODY_MATERIAL))
            .unwrap()
            .indices
            .len();
        let mut w = Wardrobe::new(&dir.join("garments"), Arc::new(body));
        let dressed = w.dress(&outfit(rules, &looks, &inv)).unwrap();
        let kept = dressed
            .meshes
            .iter()
            .find(|m| m.material.starts_with(BODY_MATERIAL))
            .unwrap()
            .indices
            .len();
        assert!(dressed.meshes.len() > 9, "garments attached");
        assert!(
            kept < bare / 2,
            "armour hides most of the skin: {kept} of {bare}"
        );
    }
}
