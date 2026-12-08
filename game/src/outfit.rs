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
//! Reading the garments and dressing take 100 to 300 ms: a thread does it beside the frames
//! (the main thread stays clear of heavy work), and the player wears the old outfit meanwhile.

use crate::items_look::ItemLooks;
use engine::glam::Vec4;
use engine::prelude::*;
use engine::AlbedoMap;
use serde::Deserialize;
use solvane_rules::inventory::Inventory;
use solvane_rules::Rules;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};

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
    closet: Arc<Mutex<Closet>>,
    /// What the player wears now.
    pub worn: Vec<Wear>,
    /// An outfit a thread is dressing now, and where the model will come.
    dressing: Option<(Vec<Wear>, Receiver<Dressed>)>,
}

/// What a dressing thread sends back.
type Dressed = Result<AnimatedModel, String>;

/// The body and the garments read so far (shared with the dressing thread).
struct Closet {
    dir: PathBuf,
    body: Arc<AnimatedModel>,
    garments: BTreeMap<String, Garment>,
}

impl Wardrobe {
    /// `dir`: the garments folder; `body`: the player's model with its clips.
    pub fn new(dir: &Path, body: Arc<AnimatedModel>) -> Self {
        Wardrobe {
            closet: Arc::new(Mutex::new(Closet {
                dir: dir.to_path_buf(),
                body,
                garments: BTreeMap::new(),
            })),
            worn: vec![],
            dressing: None,
        }
    }

    /// The body dressed in `wear`, here and now (tests; the game dresses beside the frames).
    pub fn dress(&mut self, wear: &[Wear]) -> EngineResult<AnimatedModel> {
        self.closet
            .lock()
            .expect("the wardrobe's closet is not poisoned")
            .dress(wear)
    }

    /// Starts dressing what `inv` wears on a thread when it differs from what is worn and
    /// from what is being dressed. The loading screen calls it early, so the first outfit
    /// is ready when the world shows.
    pub fn begin(&mut self, rules: &Rules, looks: &ItemLooks, inv: &Inventory) -> EngineResult<()> {
        let want = outfit(rules, looks, inv);
        let under_way = self.dressing.as_ref().is_some_and(|(w, _)| *w == want);
        if want == self.worn || under_way {
            return Ok(());
        }
        let (tx, rx) = channel();
        let closet = self.closet.clone();
        let wear = want.clone();
        std::thread::Builder::new()
            .name("wardrobe".into())
            .spawn(move || {
                engine::parallel::background_thread();
                let dressed = closet
                    .lock()
                    .map_err(|_| "a dressing thread panicked".to_string())
                    .and_then(|mut c| c.dress(&wear).map_err(|e| e.to_string()));
                // (A newer outfit may be wanted by now: then nobody takes this one.)
                let _ = tx.send(dressed);
            })?;
        self.dressing = Some((want, rx));
        Ok(())
    }

    /// Whether an outfit is still being dressed.
    pub fn busy(&self) -> bool {
        self.dressing.is_some()
    }

    /// Puts what `inv` wears on `player` once it is dressed; true in the frame it changed.
    /// A verify run dresses at once, so its frames stay the same.
    pub fn sync(
        &mut self,
        world: &mut World,
        player: EntityId,
        rules: &Rules,
        looks: &ItemLooks,
        inv: &Inventory,
    ) -> EngineResult<bool> {
        if std::env::var_os("ENGINE_VERIFY").is_some_and(|v| !v.is_empty()) {
            let want = outfit(rules, looks, inv);
            if want == self.worn {
                return Ok(false);
            }
            let dressed = self.dress(&want)?;
            world.set_animated_model(player, Arc::new(dressed))?;
            self.worn = want;
            return Ok(true);
        }
        self.begin(rules, looks, inv)?;
        let Some((_, rx)) = self.dressing.as_ref() else {
            return Ok(false);
        };
        let dressed = match rx.try_recv() {
            Ok(d) => d,
            Err(TryRecvError::Empty) => return Ok(false),
            Err(TryRecvError::Disconnected) => Err("the dressing thread stopped".to_string()),
        };
        let (want, _) = self.dressing.take().expect("an outfit was being dressed");
        let dressed = dressed
            .map_err(|e| EngineError::InvalidValue(format!("dressing the player failed: {e}")))?;
        world.set_animated_model(player, Arc::new(dressed))?;
        self.worn = want;
        Ok(true)
    }
}

impl Closet {
    /// A garment of this body, loaded once. Missing or broken is an error
    /// that names the file: the game never leaves a garment off quietly.
    fn garment(&mut self, id: &str) -> EngineResult<&Garment> {
        if !self.garments.contains_key(id) {
            let glb = self.dir.join(format!("{id}.glb"));
            let json = self.dir.join(format!("{id}.json"));
            for p in [&glb, &json] {
                if !p.is_file() {
                    return Err(EngineError::InvalidValue(format!(
                        "missing private asset: {} (a garment; see systems/ASSETS.md)",
                        p.display()
                    )));
                }
            }
            let model = AnimatedModel::load_with(&glb, &self.dir, &EngineLimits::default())?;
            let text = std::fs::read_to_string(&json)?;
            let file = serde_json::from_str(&text)
                .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", json.display())))?;
            self.garments
                .insert(id.to_string(), Garment { model, file });
        }
        Ok(&self.garments[id])
    }

    /// The body dressed in `wear`: garments bound and tinted, covered skin dropped.
    pub fn dress(&mut self, wear: &[Wear]) -> EngineResult<AnimatedModel> {
        let mut model = (*self.body).clone();
        let mut hidden: BTreeSet<u32> = BTreeSet::new();
        let mut layered: Vec<(f32, &Wear)> = vec![];
        for w in wear {
            let g = self.garment(&w.id)?;
            layered.push((g.file.layer, w));
        }
        // Inner garments first: Engine draws meshes in order.
        layered.sort_by(|a, b| a.0.total_cmp(&b.0));
        let body_index = model
            .meshes
            .iter()
            .position(|m| m.material.starts_with(BODY_MATERIAL));
        for (_, w) in layered {
            let g = &self.garments[&w.id];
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
        // The shared maps' hashes, here and not on the main thread.
        model.prepare();
        Ok(model)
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
        let dir = crate::bodies::metahumans(&game());
        let body = AnimatedModel::load_with(
            dir.join("actors-player.glb"),
            &dir,
            &EngineLimits::default(),
        )
        .expect("the player body loads");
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
