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

mod gauntlet;
pub(crate) mod headwear;
pub(crate) mod long_hair;
pub(crate) mod tailored;

use crate::items_look::ItemLooks;
use engine::AlbedoMap;
use engine::dress::{DressStyle, Dresser, Layered};
use engine::glam::Vec4;
use engine::prelude::*;
use engine::srgb::{self, Srgb};
use serde::Deserialize;
use solvane_rules::inventory::Inventory;
use solvane_rules::items::Slot;
use solvane_rules::save::Look;
use solvane_rules::Rules;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};

/// The material name of the body mesh the garments' hide lists index.
const BODY_MATERIAL: &str = "skin_body";
/// The skin meshes garments follow and cover (the people bases and the player).
const SKIN_MATERIALS: &[&str] = &["skin_body", "head"];

#[derive(Deserialize, Debug, Clone)]
struct Tint {
    colour: Srgb,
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
    /// What hangs from its belt as cloth of its own, on players (a robe).
    skirt: Option<AnimatedModel>,
    /// Where a tailored garment takes its dyes (None: an Actors export).
    dyes: Option<tailored::Dyes>,
}

/// One garment to wear and the sRGB colour it takes (None: its own colour).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Wear {
    pub id: String,
    pub colour: Option<Srgb>,
    pub trim: Option<Srgb>,
    /// Shows its borders and emblems in the trim's colour.
    pub ornate: bool,
}

impl Wear {
    pub fn plain(id: String, colour: Option<Srgb>) -> Self {
        Self {
            id,
            colour,
            trim: None,
            ornate: false,
        }
    }
}

// A seed or aspect can change both dyes even at the same item level.
// Borrow on unchanged frames. Cache only the small keys on a change.
#[derive(PartialEq, Eq)]
struct LookKey<S> {
    base: S,
    level: u32,
    seed: u64,
    rarity: solvane_rules::data::Rarity,
    aspect: Option<S>,
}

impl<S> LookKey<S> {
    fn map<T>(self, f: impl Fn(S) -> T) -> LookKey<T> {
        LookKey {
            base: f(self.base),
            level: self.level,
            seed: self.seed,
            rarity: self.rarity,
            aspect: self.aspect.map(f),
        }
    }
}

fn wearable(inv: &Inventory, broken_at: f32) -> impl Iterator<Item = &solvane_rules::Item> {
    inv.worn_iter()
        .filter(move |w| w.durability > broken_at)
        .map(|w| w.item)
}

#[derive(Default)]
struct OutfitRequest {
    gear: Option<Vec<LookKey<String>>>,
    want: Vec<Wear>,
}

impl OutfitRequest {
    fn update(&mut self, rules: &Rules, looks: &ItemLooks, inv: &Inventory) {
        let keys = || {
            wearable(inv, rules.items.durability.broken_at).map(|it| LookKey {
                base: it.base.as_str(),
                level: it.ilvl,
                seed: it.seed,
                rarity: it.rarity,
                aspect: it.aspect.as_deref(),
            })
        };
        if self.gear.as_ref().is_some_and(|gear| {
            keys().eq(gear.iter().map(|k| LookKey {
                base: k.base.as_str(),
                level: k.level,
                seed: k.seed,
                rarity: k.rarity,
                aspect: k.aspect.as_deref(),
            }))
        }) {
            return;
        }
        self.gear = Some(keys().map(|k| k.map(str::to_owned)).collect());
        self.want = outfit(rules, looks, inv);
    }
}

fn dyes<'a>(
    rules: &Rules,
    looks: &'a ItemLooks,
    item: &solvane_rules::Item,
) -> Option<&'a [Srgb; 2]> {
    if item.rarity <= solvane_rules::data::Rarity::Common && item.aspect.is_none() {
        return None;
    }
    let palette = &looks.enchantments;
    rules
        .aspect_tags(item)
        .find_map(|tag| palette.by_tag.get(tag))
        .or_else(|| {
            palette
                .dyes
                .get((item.seed % palette.dyes.len().max(1) as u64) as usize)
        })
}

/// How much of a dye the older garments take over their material's colour:
/// they have no mask, so a whole boot would turn blue, sole and all.
const OLDER_DYED: f32 = 0.3;

/// The garments of one armour piece, inner first; they share its dyes. A
/// `fine` piece is gilded at any tier.
fn add_armour(
    out: &mut Vec<Wear>,
    looks: &ItemLooks,
    weight: &str,
    slot: Slot,
    tier: u32,
    enchantment: Option<&[Srgb; 2]>,
    fine: bool,
) -> Option<String> {
    let key = serde_json::to_value(slot).ok()?.as_str()?.to_owned();
    let (garments, material) = looks.armour(weight, &key, tier)?;
    let dyes = &looks.armour.weights.get(weight)?.tier_dyes;
    let pair = enchantment.or_else(|| dyes.range(..=tier).next_back().map(|(_, p)| p));
    out.extend(garments.iter().map(|id| {
        // A tailored garment has its own colours: plain, it keeps them, and a
        // dye only goes where its mask says.
        let tailored = id.starts_with(tailored::PREFIX);
        let colour = match pair {
            Some([dye, _]) if tailored => Some(*dye),
            Some([dye, _]) => Some(mixed(material, *dye, OLDER_DYED)),
            None => Some(material).filter(|_| !tailored),
        };
        Wear {
            id: id.clone(),
            colour,
            trim: pair.filter(|_| tailored).map(|d| d[1]),
            ornate: tailored && (fine || tier >= looks.armour.ornate.tier),
        }
    }));
    Some(key)
}

fn mixed(a: Srgb, b: Srgb, share: f32) -> Srgb {
    let (a, b) = (Vec3::from(a.linear()), Vec3::from(b.linear()));
    let c = a.lerp(b, share).to_array();
    Srgb(c.map(|c| (srgb::from_linear(c).clamp(0.0, 1.0) * 255.0).round() as u8))
}

/// The garments `inv`'s worn items put on, the base outfit under the parts they leave bare.
pub fn outfit(rules: &Rules, looks: &ItemLooks, inv: &Inventory) -> Vec<Wear> {
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut out: Vec<Wear> = vec![];
    for item in wearable(inv, rules.items.durability.broken_at) {
        let (id, ilvl) = (&item.base, item.ilvl);
        let base = match rules.base(id) {
            Ok(base) => base,
            Err(e) => {
                crate::glog!("solvane: a worn {id} cannot be shown: {e}");
                continue;
            }
        };
        let Some(weight) = base.armor_weight else {
            continue;
        };
        let name = |v: serde_json::Value| v.as_str().unwrap_or_default().to_string();
        let weight = name(serde_json::to_value(weight).unwrap_or_default());
        let tier = rules.tier_for(ilvl).tier;
        if let Some(slot) = add_armour(
            &mut out,
            looks,
            &weight,
            base.slot,
            tier,
            dyes(rules, looks, item),
            item.rarity >= looks.armour.ornate.rarity,
        ) {
            covered.insert(slot);
        }
    }
    // The base outfit: underwear always, the rest where nothing covers that part.
    let part = |g: &str| match g {
        "tailored/tunic" => Some("chest"),
        "tailored/hose" => Some("legs"),
        "tailored/shoe" => Some("feet"),
        _ => None,
    };
    for g in &looks.armour.base_outfit {
        if part(g).is_none_or(|p| !covered.contains(p)) {
            out.push(Wear::plain(g.clone(), None));
        }
    }
    out.sort();
    out.dedup_by(|a, b| a.id == b.id);
    out
}

/// A whole set of one armour weight at a tier, or `base`, the clothes under
/// it: what the clipping gate dresses and the `wardrobe` scene shows.
pub fn kit(looks: &ItemLooks, weight: &str, tier: u32) -> EngineResult<Vec<Wear>> {
    let plain = |g: &str| Wear::plain(g.to_owned(), None);
    if weight == "base" {
        return Ok(looks.armour.base_outfit.iter().map(|g| plain(g)).collect());
    }
    let unknown = || EngineError::InvalidValue(format!("no {weight} armour of tier {tier}"));
    let set = looks.armour.weights.get(weight).ok_or_else(unknown)?;
    let mut wear = vec![plain("briefs")];
    for slot in set.slots.keys() {
        let slot = serde_json::from_value(serde_json::Value::String(slot.clone()))
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
        add_armour(&mut wear, looks, weight, slot, tier, None, false).ok_or_else(unknown)?;
    }
    wear.sort();
    wear.dedup();
    Ok(wear)
}

fn luminance(c: Vec3) -> f32 {
    c.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

/// An sRGB texture turned to its own luminance (alpha kept), stretched so its brightest
/// texel is white; returns that brightest linear luminance.
fn grey(a: &mut AlbedoMap) -> f32 {
    let to_lin = |v: u8| srgb::to_linear(v as f32 / 255.0);
    let to_srgb = |x: f32| (srgb::from_linear(x).clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut px = a.rgba.texels().into_owned();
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
    request: OutfitRequest,
    /// An outfit a thread is dressing now, and where the model will come.
    dressing: Option<(Vec<Wear>, Receiver<Dressed>)>,
    /// The dressed model last put on the body (None: none yet, it wears the bare model).
    on: Option<Arc<AnimatedModel>>,
}

/// What a dressing thread sends back.
type Dressed = Result<AnimatedModel, String>;

/// The body and the garments read so far (shared with the dressing thread).
struct Closet {
    /// See [`Wardrobe::fitted`].
    of: Option<engine_shelf::Print>,
    /// A player's own: skirts swing as cloth and the big pieces' maps are whole.
    /// (Crowds do without, whatever players wear.)
    player: bool,
    /// The clips the clothes are checked in (none: [`CHECK_CLIPS`]).
    plays: BTreeSet<String>,
    fit: Option<crate::physique::Fit>,
    dir: PathBuf,
    body: Arc<AnimatedModel>,
    /// A crowd's body before anybody's build went into it.
    natural: Option<Arc<AnimatedModel>>,
    garments: BTreeMap<String, Garment>,
    /// Engine's dresser for this body (made on first use; it keeps what it
    /// worked out per garment and pair, so later outfits are quick).
    dresser: Option<Dresser>,
    /// Carries tailored garments to this body (made on first use).
    carrier: Option<tailored::Carrier>,
}

impl Wardrobe {
    /// `dir`: the garments folder; `body`: the player's model with its clips.
    pub fn new(dir: &Path, body: Arc<AnimatedModel>) -> Self {
        Self::fitted(dir, body, None, None)
    }
    /// `of`: what `body` and its clips were made from. The clothes put on
    /// it last then come from the disk on the next start.
    pub(crate) fn fitted(
        dir: &Path,
        body: Arc<AnimatedModel>,
        fit: Option<crate::physique::Fit>,
        of: Option<engine_shelf::Print>,
    ) -> Self {
        Self::make(dir, body, fit, true, of)
    }

    /// Keep crowd simulation costs independent of player wardrobe choices.
    pub(crate) fn crowd(dir: &Path, body: Arc<AnimatedModel>) -> Self {
        Self::make(dir, body, None, false, None)
    }

    /// From now on dresses a crowd's body in the build of `look`
    /// ([`crate::physique`]). Clothes are fitted to the body they go on, so
    /// what was carried to another build goes; its clips stay. Dress those of
    /// one build one after the other.
    pub(crate) fn build_as(&mut self, look: &Look) -> EngineResult<()> {
        let mut closet = self.closet.lock().expect("the wardrobe's closet is not poisoned");
        let Some(natural) = closet.natural.clone() else {
            return Err(EngineError::InvalidValue("a player's wardrobe has one build".into()));
        };
        let fit = crate::physique::Fit::for_player(&natural, look)?;
        if crate::physique::Fit::same(fit, closet.fit) {
            return Ok(());
        }
        closet.body = match fit {
            Some(fit) => {
                let mut body = (*natural).clone();
                fit.apply(&mut body, false);
                Arc::new(body)
            }
            None => natural,
        };
        closet.fit = fit;
        closet.garments.clear();
        closet.dresser = None;
        closet.carrier = None;
        Ok(())
    }

    /// From now on checks clothes in these clips of the body, those the next
    /// one to dress really plays (a mob's fighting stance), and not in the
    /// usual idle, walk and jog. Garments stay loaded, but what was worked out
    /// for other clips goes: dress those who move alike one after the other.
    pub(crate) fn check_in(&mut self, clips: BTreeSet<String>) {
        let mut closet = self
            .closet
            .lock()
            .expect("the wardrobe's closet is not poisoned");
        if closet.plays != clips {
            closet.plays = clips;
            closet.dresser = None;
        }
    }

    /// Checks clothes in these clips of the body too, beside the usual
    /// [`CHECK_CLIPS`]: a player's runs and strokes, which bend the waist and
    /// the shoulders far more than a walk does.
    pub fn strained_by(mut self, clips: impl IntoIterator<Item = String>) -> Self {
        let body = self.body();
        let usual = CHECK_CLIPS.iter().map(|c| c.to_string());
        let all = usual.filter(|c| body.find_clip(c).is_some()).chain(clips).collect();
        self.check_in(all);
        self
    }

    fn body(&self) -> Arc<AnimatedModel> {
        let closet = self.closet.lock().expect("the wardrobe's closet is not poisoned");
        closet.body.clone()
    }

    fn make(
        dir: &Path,
        body: Arc<AnimatedModel>,
        fit: Option<crate::physique::Fit>,
        player: bool,
        of: Option<engine_shelf::Print>,
    ) -> Self {
        Wardrobe {
            closet: Arc::new(Mutex::new(Closet {
                of,
                player,
                plays: BTreeSet::new(),
                fit,
                dir: dir.to_path_buf(),
                natural: (!player).then(|| body.clone()),
                body,
                garments: BTreeMap::new(),
                dresser: None,
                carrier: None,
            })),
            worn: vec![],
            request: OutfitRequest::default(),
            dressing: None,
            on: None,
        }
    }

    /// The dressed model the body wears now (None: not dressed yet).
    pub fn dressed(&self) -> Option<Arc<AnimatedModel>> {
        self.on.clone()
    }

    /// A wardrobe for a second body of the same player (the ability
    /// dialog's dojo copy): the same closet (garments and dresser already
    /// read), wearing what this one wears, so the copy is not dressed again
    /// unless its own inventory asks for something else.
    pub fn share(&self) -> Wardrobe {
        Wardrobe {
            closet: self.closet.clone(),
            worn: self.worn.clone(),
            request: OutfitRequest::default(),
            dressing: None,
            on: self.on.clone(),
        }
    }

    /// The body dressed in `wear`, here and now (tests; the game dresses beside the frames).
    pub fn dress(&mut self, wear: &[Wear]) -> EngineResult<AnimatedModel> {
        self.closet
            .lock()
            .expect("the wardrobe's closet is not poisoned")
            .dress(wear)
    }

    /// [`Wardrobe::dress`] with the meshes' layers, for Engine's clipping meter.
    pub fn dress_layered(&mut self, wear: &[Wear]) -> EngineResult<(AnimatedModel, Vec<Layered>)> {
        self.closet
            .lock()
            .expect("the wardrobe's closet is not poisoned")
            .dress_layered(wear)
    }

    /// One worker per wardrobe at most. While it fits an outfit, keep only
    /// the newest request. A swap back to the current clothes cancels the change.
    pub fn begin(&mut self, rules: &Rules, looks: &ItemLooks, inv: &Inventory) -> EngineResult<()> {
        self.request.update(rules, looks, inv);
        self.start_requested()
    }

    fn start_requested(&mut self) -> EngineResult<()> {
        if self.dressing.is_some() || self.request.want == self.worn {
            return Ok(());
        }
        let want = self.request.want.clone();
        let (tx, rx) = channel();
        let closet = self.closet.clone();
        let wear = want.clone();
        engine::parallel::spawn_background("wardrobe", move || {
            let _timed = crate::loading::timeline::span("outfit");
            let dressed = closet
                .lock()
                .map_err(|_| "a dressing thread panicked".to_string())
                .and_then(|mut c| c.dress_kept(&wear).map_err(|e| e.to_string()));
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
        // A fit already started behind the loading screen must be polled,
        // even in verification. The loading screen waits for busy() to clear.
        if engine::env::verify_run() && !self.busy() {
            self.request.update(rules, looks, inv);
            if self.request.want == self.worn {
                return Ok(false);
            }
            let want = self.request.want.clone();
            let dressed = Arc::new(self.dress(&want)?);
            world.set_animated_model(player, dressed.clone())?;
            self.on = Some(dressed);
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
        if want != self.request.want {
            self.start_requested()?;
            return Ok(false);
        }
        let dressed = dressed
            .map_err(|e| EngineError::InvalidValue(format!("dressing the player failed: {e}")))?;
        let dressed = Arc::new(dressed);
        world.set_animated_model(player, dressed.clone())?;
        self.on = Some(dressed);
        self.worn = want;
        Ok(true)
    }
}

/// The body's clips the dressing checks for cloth coming through (those it has).
const CHECK_CLIPS: &[&str] = &["idle", "walk", "jog", "run"];
/// At how many moments of each clip a mob's clothes are checked: fewer than a
/// player's, for a faction has up to 20 looks to dress when one comes near.
const CROWD_STEPS: usize = 6;

/// Which of the garments worn together leave their skirt off: those with one
/// that hangs at least as low over it (a shirt's under a jerkin's or a robe's).
/// It would only come through, or peep out below in a stride.
fn skirts_under(worn: &[&Garment]) -> Vec<bool> {
    let hem = |g: &&Garment| {
        let skirt = g.skirt.as_ref()?;
        let points = skirt.meshes.iter().flat_map(|m| m.positions.iter());
        Some((g.file.layer, points.map(|p| p.y).fold(f32::MAX, f32::min)))
    };
    let hems: Vec<Option<(f32, f32)>> = worn.iter().map(hem).collect();
    let over = |&(layer, low): &(f32, f32)| {
        hems.iter().flatten().any(|&(l, y)| l > layer && y <= low)
    };
    hems.iter().map(|h| h.as_ref().is_some_and(over)).collect()
}

/// At how many moments of each of `clips` clips a player's clothes are
/// checked: about [`PLAYER_POSES`] poses in all, but no clip only here and there.
fn player_steps(clips: usize) -> usize {
    (PLAYER_POSES / clips.max(1)).clamp(10, 24)
}
const PLAYER_POSES: usize = 100;

/// How near (metres, at rest) a drawn point of a garment must be to a skin
/// point for the garment's mask to still cover it.
const MASK_REACH: f32 = 0.04;

/// The vertices of `mask` (skin the garment's export says it covers) that a
/// drawn face of the garment (`meshes`: points and the faces dressing left
/// in) still lies over at rest.
fn still_covered<'a>(
    mask: &[u32],
    skin: &[Vec3],
    meshes: impl Iterator<Item = (&'a [Vec3], &'a [u32])>,
) -> Vec<u32> {
    let cell = |p: Vec3| (p / MASK_REACH).floor().as_ivec3();
    let mut grid: std::collections::HashMap<engine::glam::IVec3, Vec<Vec3>> = Default::default();
    for (points, faces) in meshes {
        for &v in faces {
            let p = points[v as usize];
            grid.entry(cell(p)).or_default().push(p);
        }
    }
    mask.iter()
        .copied()
        .filter(|&v| {
            let p = skin[v as usize];
            let c = cell(p);
            (-1..=1).any(|x| {
                (-1..=1).any(|y| {
                    (-1..=1).any(|z| {
                        grid.get(&(c + engine::glam::IVec3::new(x, y, z)))
                            .is_some_and(|q| q.iter().any(|q| q.distance(p) <= MASK_REACH))
                    })
                })
            })
        })
        .collect()
}

/// The exporter sees the resting body. Its masks may supplement the
/// animated fit only where two garments independently cover a whole face
/// and at least one extends beyond its neighbouring triangles. In particular,
/// never join a boot's corners with the corners marked by trousers.
fn trim_overlaps(indices: &mut Vec<u32>, original: &[u32], vertices: usize, masks: &[&[u32]]) {
    if masks.len() < 2 {
        return;
    }
    let mut stamp = vec![0usize; vertices];
    let mut edge = vec![0usize; vertices];
    let mut covered = vec![false; indices.len() / 3];
    let mut interior = vec![false; covered.len()];
    let mut cut = vec![false; covered.len()];
    for (g, mask) in masks.iter().enumerate() {
        let id = g + 1;
        for &v in *mask {
            stamp[v as usize] = id;
        }
        for tri in original.chunks_exact(3) {
            if tri.iter().any(|&v| stamp[v as usize] != id) {
                for &v in tri {
                    edge[v as usize] = id;
                }
            }
        }
        for (f, tri) in indices.chunks_exact(3).enumerate() {
            if tri.iter().all(|&v| stamp[v as usize] == id) {
                interior[f] |= tri.iter().all(|&v| edge[v as usize] != id);
                cut[f] = covered[f] && interior[f];
                covered[f] = true;
            }
        }
    }
    let mut i = 0;
    indices.retain(|_| {
        let keep = !cut[i / 3];
        i += 1;
        keep
    });
}

/// The gloves that enclose the hand, fingers and all.
const GLOVES: [&str; 2] = ["tailored/gl_leather", "tailored/gl_plate"];

/// The folder of all MetaHuman files, from a base's garments folder in it.
fn metahuman_folder(garments: &Path) -> EngineResult<&Path> {
    garments
        .ancestors()
        .find(|p| p.join("tailored").is_dir())
        .ok_or_else(|| {
            EngineError::InvalidValue(format!(
                "missing asset folder: no `tailored` above {}",
                garments.display()
            ))
        })
}

impl Closet {
    /// The clips to check the clothes in: the ones it was told it plays, or
    /// those of [`CHECK_CLIPS`] the body has; none is an error (a body with no
    /// idle cannot be checked, and is not one the game can use).
    fn check_clips(&self) -> EngineResult<Vec<&str>> {
        if !self.plays.is_empty() {
            return Ok(self.plays.iter().map(String::as_str).collect());
        }
        let have: Vec<&str> = CHECK_CLIPS
            .iter()
            .copied()
            .filter(|c| self.body.find_clip(c).is_some())
            .collect();
        if have.is_empty() {
            return Err(EngineError::InvalidValue(format!(
                "the body to dress has none of the clips {CHECK_CLIPS:?}"
            )));
        }
        Ok(have)
    }

    /// A garment of this body, loaded once. Missing or broken is an error
    /// that names the file: the game never leaves a garment off quietly.
    fn garment(&mut self, id: &str) -> EngineResult<&Garment> {
        if !self.garments.contains_key(id) {
            let garment = if id.starts_with(tailored::PREFIX) {
                self.tailored(id)?
            } else {
                self.exported(id)?
            };
            self.garments.insert(id.to_string(), garment);
        }
        Ok(&self.garments[id])
    }

    /// A garment made once and carried to this body.
    fn tailored(&mut self, id: &str) -> EngineResult<Garment> {
        let metahuman = metahuman_folder(&self.dir)?;
        if self.carrier.is_none() {
            self.carrier = Some(tailored::Carrier::new(metahuman, &self.body)?);
        }
        let carrier = self.carrier.as_ref().expect("made above");
        carrier.garment(metahuman, id, &self.body, self.player)
    }

    /// A garment Actors fitted to this very base (the briefs).
    fn exported(&self, id: &str) -> EngineResult<Garment> {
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
        let mut model = crate::character::load_model(&glb, &self.dir)?;
        if let Some(fit) = self.fit {
            fit.apply(&mut model, true);
        }
        let file = solvane_base::files::read_json(&json).map_err(EngineError::InvalidValue)?;
        Ok(Garment {
            model,
            skirt: None,
            file,
            dyes: None,
        })
    }

    fn cover_skin(
        &self,
        model: &mut AnimatedModel,
        layers: &[Layered],
        b: usize,
        masks: &[(usize, &[u32])],
        wear: &[Wear],
    ) {
        let gloves = masks.iter().position(|&(gi, _)| GLOVES.contains(&wear[gi].id.as_str()));
        let mut worn = Vec::with_capacity(masks.len());
        let body = &self.body.meshes[b];
        for &(gi, mask) in masks {
            let pieces = layers.iter().filter(|l| l.garment == Some(gi));
            // Only count a mask where its garment is still drawn. Hose
            // left out under a gambeson no longer covers the skin there.
            let drawn = pieces.map(|l| {
                let m = &model.meshes[l.mesh];
                (m.positions.as_slice(), m.indices.as_slice())
            });
            worn.push(still_covered(mask, &body.positions, drawn));
        }
        let worn: Vec<&[u32]> = worn.iter().map(Vec::as_slice).collect();
        let skin = &mut model.meshes[b];
        if let Some(k) = gloves {
            gauntlet::cover(skin, &model.skeleton, worn[k]);
        }
        trim_overlaps(
            &mut skin.indices,
            &body.indices,
            skin.positions.len(),
            &worn,
        );
    }

    /// The body dressed in `wear`: garments bound and tinted, covered skin dropped.
    pub fn dress(&mut self, wear: &[Wear]) -> EngineResult<AnimatedModel> {
        Ok(self.dress_layered(wear)?.0)
    }

    /// [`Closet::dress`], from the disk where this body wore the same last.
    /// One piece for each body: other clothes take its place.
    fn dress_kept(&mut self, wear: &[Wear]) -> EngineResult<AnimatedModel> {
        let Some(of) = self.of else { return self.dress(wear) };
        let name = format!("clothes {:016x}", of.value());
        let body = self.body.clone();
        let mut model = crate::shelf::fetch_always(&name, of.and(format!("{wear:?}").as_bytes()), || {
            let mut model = self.dress(wear)?;
            // (The body's own, which are there anyway.)
            model.clips.clear();
            EngineResult::Ok(model)
        })?;
        model.clips = body.clips.clone();
        Ok(model)
    }

    /// [`Closet::dress`], with the skin and garment meshes and their layers
    /// (for Engine's clipping meter).
    ///
    /// Engine's `AnimatedModel::dress` puts the garments on: cloth on the skin
    /// takes the skin's own joint weights (so the two move as one), loose cloth
    /// blends smoothly between them, and skin or inner garments an outer one
    /// covers are left out away from its openings. That is what keeps skin and
    /// hose inside a tunic in every pose (a garment skinned with its own weights
    /// only fits in the rest pose).
    pub fn dress_layered(&mut self, wear: &[Wear]) -> EngineResult<(AnimatedModel, Vec<Layered>)> {
        for w in wear {
            self.garment(&w.id)?;
        }
        if self.dresser.is_none() {
            let clips = self.check_clips()?;
            let steps = if self.player { player_steps(clips.len()) } else { CROWD_STEPS };
            let style = DressStyle::skin(SKIN_MATERIALS).checked_in(&clips, steps);
            // A crowd's skirts do not swing out of the way of the legs.
            let style = if self.player { style.drawn_in() } else { style.tucked() };
            self.dresser = Some(Dresser::new(self.body.clone(), style)?);
        }
        let body_index = self
            .body
            .meshes
            .iter()
            .position(|m| m.material.starts_with(BODY_MATERIAL));
        // Keep the masks separate. A union can bridge an opening between garments.
        let mut masks: Vec<(usize, &[u32])> = Vec::new();
        let skirts: Vec<String> = wear.iter().map(|w| format!("{} skirt", w.id)).collect();
        let under = skirts_under(&wear.iter().map(|w| &self.garments[&w.id]).collect::<Vec<_>>());
        // Which worn thing each part belongs to: a robe comes in two.
        let mut owner = Vec::with_capacity(wear.len());
        let mut parts = Vec::with_capacity(wear.len());
        for (gi, w) in wear.iter().enumerate() {
            let g = &self.garments[&w.id];
            if let Some(b) = body_index {
                let have = self.body.meshes[b].positions.len();
                if g.file.body_vertices != have {
                    return Err(EngineError::InvalidValue(format!(
                        "garment {} was fitted to a body of {} vertices, this one has {have}: it belongs to another base",
                        w.id, g.file.body_vertices
                    )));
                }
                if g.file.hides.iter().any(|&v| v as usize >= have) {
                    return Err(EngineError::InvalidValue(format!(
                        "garment {} references skin outside its body",
                        w.id
                    )));
                }
                if !g.file.hides.is_empty() && !masks.iter().any(|m| m.1 == g.file.hides.as_slice())
                {
                    masks.push((gi, g.file.hides.as_slice()));
                }
            }
            let mut item = engine::dress::Garment::new(&w.id, &g.model, g.file.layer);
            // A skirt fitted to the thigh stands stiff and the leg comes
            // through it in a stride: on players it swings as cloth.
            if self.player && g.dyes.as_ref().is_some_and(|d| d.swing) {
                item = item.cloth(true);
            }
            if g.dyes.as_ref().is_some_and(|d| d.strap) {
                item = item.strap();
            }
            // Horns and crystals are no cloth, however far off the skin they stand.
            if g.skirt.is_some() || g.dyes.as_ref().is_some_and(|d| d.stands.is_some()) {
                item = item.rigid();
            }
            parts.push(item);
            owner.push(gi);
            // A robe's skirt swings by itself. As one cloth with its top, the
            // wide sleeves would swing too and catch in the skirt.
            if let Some(skirt) = g.skirt.as_ref().filter(|_| !under[gi]) {
                let hung = engine::dress::Garment::new(&skirts[gi], skirt, g.file.layer);
                parts.push(hung.cloth(true));
                owner.push(gi);
            }
        }
        let dresser = self.dresser.as_mut().expect("made above");
        let (mut model, mut layers) = dresser.dress_garments(&parts)?;
        for l in &mut layers {
            l.garment = l.garment.map(|part| owner[part]);
        }
        for l in &layers {
            let Some(g) = l.garment.map(|gi| &self.garments[&wear[gi].id]) else {
                continue;
            };
            if let Some(standing) = g.dyes.as_ref().and_then(|d| d.stands.as_ref()) {
                standing.put_back(&mut model.meshes[l.mesh], &g.model.meshes[0])?;
            }
        }
        headwear::tuck(&mut model.meshes);
        long_hair::lay(&mut model.meshes);
        let over_ears = |w: &Wear| {
            self.garments[&w.id]
                .dyes
                .as_ref()
                .is_some_and(|d| d.over_ears)
        };
        if let (Some(carrier), true) = (&self.carrier, wear.iter().any(over_ears)) {
            model
                .meshes
                .iter_mut()
                .filter(|m| m.material == "head")
                .for_each(|m| carrier.tuck_ears(m));
        }
        if let Some(b) = body_index {
            self.cover_skin(&mut model, &layers, b, &masks, wear);
        }
        for l in &layers {
            let Some(gi) = l.garment else { continue };
            let w = &wear[gi];
            let g = &self.garments[&w.id];
            if let Some(dyes) = &g.dyes {
                let (dye, trim) = tailored::house(w, &self.dir)?;
                dyes.apply(&mut model.meshes[l.mesh], dye, trim, w.ornate);
                continue;
            }
            let t = Vec3::from(w.colour.unwrap_or(g.file.tint.colour).linear());
            {
                // Actors' recolour: the texture's brightness pattern in the tier's colour,
                // rgb = tint * lum(texel) / meanLum (the texture goes grey, the vertex colour
                // carries the tint), with a soft cap.
                let mean = g.file.tint.mean_lum.max(0.02);
                let m = &mut model.meshes[l.mesh];
                // The grey texture is stored stretched to its brightest texel (8 bits
                // keep the pattern); the vertex colour carries that scale back.
                let peak = m.albedo.as_mut().map_or(1.0, grey);
                for c in m.colors.iter_mut() {
                    let k = luminance(Vec3::new(c.x, c.y, c.z)) * peak / mean;
                    let rgb = (t * k).min(Vec3::splat(4.0));
                    *c = Vec4::new(rgb.x, rgb.y, rgb.z, c.w);
                }
            }
        }
        // The shared maps' hashes, here and not on the main thread.
        model.pack();
        model.prepare();
        Ok((model, layers))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::starting_inventory;
    use crate::intent::PlayerId;

    #[test]
    fn a_mask_only_covers_skin_where_its_garment_is_still_drawn() {
        let skin = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let points = [
            Vec3::new(0.0, 0.0, 0.01),
            Vec3::new(1.0, 0.0, 0.01),
            Vec3::Y,
        ];
        // Dressing left in only the face over the first skin point.
        let faces = [0, 0, 0];
        let kept = still_covered(&[0, 1, 2], &skin, [(&points[..], &faces[..])].into_iter());
        assert_eq!(kept, [0]);
        assert!(still_covered(&[0, 1], &skin, std::iter::empty()).is_empty());
    }

    #[test]
    fn only_overlapping_garment_interiors_supplement_the_animated_cut() {
        let original = [0, 1, 2, 1, 2, 3, 2, 3, 4];
        let mut faces = original.to_vec();
        trim_overlaps(&mut faces, &original, 5, &[&[0, 1], &[1, 2], &[0, 2]]);
        assert_eq!(faces, original);
        // Even the first face touches an opening on both short masks.
        trim_overlaps(&mut faces, &original, 5, &[&[0, 1, 2], &[0, 1, 2, 3]]);
        assert_eq!(faces, original);
        let short = &[0, 1, 2][..];
        let long = &[0, 1, 2, 3, 4][..];
        for masks in [[short, long], [long, short]] {
            let mut faces = original.to_vec();
            trim_overlaps(&mut faces, &original, 5, &masks);
            assert_eq!(faces, [1, 2, 3, 2, 3, 4]);
        }
    }

    /// The closed-hand exception is specific to the exported full gauntlet.
    /// Check the source topology as well as the hand cut. A future open or
    /// fingerless replacement must go back to the ordinary coverage rules.
    #[test]
    #[ignore = "slow: load every character, glove shell and mail skirt"]
    fn armour_fit_on_exported_bodies() {
        for (id, base) in crate::character::Base::all(solvane_base::repo::game()).unwrap() {
            let body = Arc::new(base.model().unwrap());
            let wardrobe = Wardrobe::new(&base.garments(), body.clone());
            let mut closet = wardrobe.closet.lock().unwrap();
            let glove = closet.garment("tailored/gl_leather").unwrap();
            let shell = &glove.model.meshes[0];
            // Weld UV seams. An edge of one face lies at an opening: the
            // cuff has one, the hand and its fingers must have none.
            let mut edges = BTreeMap::new();
            for tri in shell.indices.chunks_exact(3) {
                let corner = |i: u32| {
                    let at = shell.positions[i as usize];
                    at.to_array().map(|v| (v * 1e5).round() as i32)
                };
                for (u, v) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
                    let (a, b) = (corner(u), corner(v));
                    edges.entry((a.min(b), a.max(b))).or_insert((0, u)).0 += 1;
                }
            }
            assert!(!edges.is_empty());
            for (_, i) in edges.values().filter(|(n, _)| n % 2 == 1) {
                let i = *i as usize;
                let most =
                    (0..4).max_by(|&a, &b| shell.weights[i][a].total_cmp(&shell.weights[i][b]));
                let joint = shell.joints[i][most.unwrap()] as usize;
                let name = &glove.model.skeleton.joint_names[joint];
                assert!(name.starts_with("lowerarm"), "{id} glove open at {name}");
            }
            let mut skin = body
                .meshes
                .iter()
                .find(|m| m.material == BODY_MATERIAL)
                .unwrap()
                .clone();
            let before = skin.indices.len();
            gauntlet::cover(&mut skin, &body.skeleton, &glove.file.hides);
            assert!(skin.indices.len() < before, "{id} hand untrimmed");
            let frame = crate::physique::frame(&body).unwrap();
            for name in ["tailored/gambeson", "tailored/hauberk"] {
                let garment = closet.garment(name).unwrap();
                let mail = &garment.model;
                for side in ["thigh_l", "thigh_r"] {
                    let j = mail.skeleton.joint_index(side).unwrap();
                    let x = mail.skeleton.inverse_bind[j].inverse().w_axis.x;
                    let leg: Vec<bool> = mail
                        .skeleton
                        .joint_names
                        .iter()
                        .map(|n| n.starts_with("thigh") && n.ends_with(&side[5..]))
                        .collect();
                    // The skirt is a model of its own where the piece has one.
                    let most = garment
                        .skirt
                        .iter()
                        .chain([mail])
                        .flat_map(|m| m.meshes.iter())
                        .flat_map(|mesh| (0..mesh.positions.len()).map(move |i| (mesh, i)))
                        .filter(|(mesh, i)| {
                            let p = mesh.positions[*i];
                            p.x * x > 0. && p.y < (frame.hip_y + frame.knee_y) * 0.5
                        })
                        // The leg's own share: a thigh has twist joints too.
                        .map(|(mesh, i)| {
                            (0..4)
                                .filter(|&k| leg[mesh.joints[i][k] as usize])
                                .map(|k| mesh.weights[i][k])
                                .sum::<f32>()
                        })
                        .fold(0., f32::max);
                    println!("{id} {name} {side} {most:.2}");
                    assert!(most > 0.8, "{id} {name} has no stride on {side}: {most:.2}");
                }
            }
        }
    }

    #[test]
    #[ignore = "loads the rules and starter kit"]
    fn same_tier_swaps_refresh_the_dye_and_trim() {
        use solvane_rules::{data::Rarity, inventory::Thing, ItemOp, ItemSpec};
        let rules = solvane_rules::test_rules();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let mut inv = starting_inventory(&rules, "wizard", 1, PlayerId(0), 1).unwrap();
        let mut request = OutfitRequest::default();
        let spec = ItemSpec {
            base: "cloth_chest".into(),
            rarity: Rarity::Uncommon,
            ilvl: 1,
            region: None,
            lineage: None,
            quality: None,
            crafted: false,
            class: None,
        };
        for seed in [0, 1, 0] {
            let mut item = rules
                .loot(&solvane_rules::LootSource::Exact(&spec), seed)
                .and_then(|d| d.one())
                .unwrap();
            item.aspect = None;
            let take = ItemOp::Take {
                thing: Thing::Gear(Box::new(item)),
                count: 1,
            };
            let id = inv.apply(&rules, take).unwrap().added.unwrap();
            let from = inv.find(id).unwrap();
            inv.apply(&rules, ItemOp::Equip { from }).unwrap();
            request.update(&rules, &looks, &inv);
            let [colour, trim] = &looks.enchantments.dyes[seed as usize];
            assert!(request
                .want
                .iter()
                .any(|g| g.colour.as_ref() == Some(colour) && g.trim.as_ref() == Some(trim)));
        }
    }

    #[test]
    #[ignore = "loads the rules and starter kit"]
    fn wardrobe_reuses_unchanged_gear_and_tracks_breaks_and_repairs() {
        use solvane_rules::inventory::{paperdoll_index, Loc};
        use solvane_rules::items::Slot;
        let rules = solvane_rules::test_rules();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let mut inv = starting_inventory(&rules, "paladin", 10, PlayerId(0), 1).unwrap();
        let mut request = OutfitRequest::default();
        request.update(&rules, &looks, &inv);
        let full = request.want.clone();
        let original = request.want.as_ptr();
        let chest = Loc::Worn(paperdoll_index(Slot::Chest));
        inv.set_durability(chest, 1.);
        request.update(&rules, &looks, &inv);
        assert_eq!(request.want.as_ptr(), original);
        inv.set_durability(chest, 0.);
        request.update(&rules, &looks, &inv);
        assert_ne!(request.want, full);
        assert_eq!(request.want, outfit(&rules, &looks, &inv));
        inv.set_durability(chest, 1.);
        request.update(&rules, &looks, &inv);
        assert_eq!(request.want, full);

        // Simulate a fitting still in progress when the chest is repaired.
        // The old receiver must remain the only one, and its reply is stale.
        let dir = crate::bodies::metahumans(solvane_base::repo::game());
        let body = Arc::new(
            AnimatedModel::load_with(
                dir.join("actors-player.glb"),
                &dir,
                &EngineLimits::default(),
            )
            .unwrap(),
        );
        let mut world = World::new();
        let id = world
            .spawn_animated_shared(body.clone(), Place::new(0., 0., 0.))
            .unwrap();
        let mut wardrobe = Wardrobe::new(&dir.join("garments"), body);
        wardrobe.worn = full.clone();
        inv.set_durability(chest, 0.);
        let (send, receive) = channel();
        wardrobe.dressing = Some((outfit(&rules, &looks, &inv), receive));
        inv.set_durability(chest, 1.);
        wardrobe.begin(&rules, &looks, &inv).unwrap();
        send.send(Err("obsolete fitting".into())).unwrap();
        assert!(!wardrobe.sync(&mut world, id, &rules, &looks, &inv).unwrap());
        assert_eq!(wardrobe.worn, full);
        assert!(!wardrobe.busy());
    }

    #[test]
    #[ignore = "slow: 7000 ms here, over the 100 ms fast-test limit"]
    fn a_plate_kit_wears_plate_and_the_base_outfit_fills_the_rest() {
        let rules = solvane_rules::test_rules();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let inv = starting_inventory(rules, "paladin", 10, PlayerId(0), 1).unwrap();
        let ids: Vec<String> = outfit(rules, &looks, &inv)
            .into_iter()
            .map(|w| w.id)
            .collect();
        for g in [
            "briefs",
            "tailored/cuirass",
            "tailored/hauberk",
            "tailored/hose",
            "tailored/cuisse",
            "tailored/sabaton",
            "tailored/helm",
        ] {
            assert!(ids.iter().any(|i| i == g), "{g} missing from {ids:?}");
        }
        assert!(
            !ids.iter().any(|i| i == "tailored/tunic"),
            "the cuirass covers the chest: {ids:?}"
        );
        let dir = crate::bodies::metahumans(solvane_base::repo::game());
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

    // Test the silhouette of the actual thighs, independent of gaps elsewhere
    // and of the absolute height of the export. Area is in square centimetres.
    fn thigh_gap(
        original: &AnimatedModel,
        dressed: &AnimatedModel,
        layers: &[Layered],
        upper_only: bool,
    ) -> f32 {
        let frame = crate::physique::frame(original).unwrap();
        let from = if upper_only {
            (frame.hip_y + frame.knee_y) * 0.5
        } else {
            frame.knee_y
        };
        leg_gap(original, dressed, layers, from)
    }

    /// The largest area of leg skin (from height `from` up to the hips) that
    /// shows through the dressed model's garments, in cm², over idle, walk
    /// and jog: skin that is cut away under a garment that is not there.
    fn leg_gap(
        original: &AnimatedModel,
        dressed: &AnimatedModel,
        layers: &[Layered],
        from: f32,
    ) -> f32 {
        let frame = crate::physique::frame(original).unwrap();
        let skin = original
            .meshes
            .iter()
            .position(|m| m.material == BODY_MATERIAL)
            .unwrap();
        let body = &original.meshes[skin];
        let thigh: Vec<_> = body
            .indices
            .chunks_exact(3)
            .filter(|t| {
                t.iter()
                    .all(|i| (from..frame.hip_y).contains(&body.positions[*i as usize].y))
            })
            .flatten()
            .copied()
            .collect();
        assert!(!thigh.is_empty());
        let times = sample_times(dressed, &["idle", "walk", "jog"], 6);
        let samples: Vec<_> = times.iter().map(|(c, t)| (*c, t.as_slice())).collect();
        engine::dress::exposed_skin(dressed, layers, skin, &thigh, &samples)
            .unwrap()
            .area
            * 10_000.
    }

    #[test]
    #[ignore = "slow: samples the starter outfit on the private player exports"]
    fn starter_leggings_stay_covered() {
        let rules = solvane_rules::test_rules();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let inv = starting_inventory(&rules, "enchanter", 1, PlayerId(0), 1).unwrap();
        let wear = outfit(&rules, &looks, &inv);
        assert!(
            ["tailored/tunic", "tailored/hose"]
                .iter()
                .all(|id| wear.iter().any(|w| w.id == *id))
        );
        let limits: BTreeMap<String, [usize; 2]> =
            serde_json::from_str(include_str!("../clipping-baseline.json")).unwrap();
        let mut bad = vec![];
        let only = engine::env::text("GATE_BASES");
        let mut checked = 0;
        for (id, base) in crate::character::Base::all(solvane_base::repo::game()).unwrap() {
            if only
                .as_deref()
                .is_some_and(|o| !o.split(',').any(|b| b == id))
            {
                continue;
            }
            checked += 1;
            let body = Arc::new(base.model().unwrap());
            let (plain, _) = plain_model(&base, (*body).clone(), &wear);
            let mut wardrobe = Wardrobe::new(&base.garments(), body.clone());
            let (model, layers) = wardrobe.dress_layered(&wear).unwrap();
            assert!(model.cloth.is_some(), "{id} has a rigid hem");
            let gap = thigh_gap(&body, &model, &layers, false);
            // At a large scale the hose itself can have a knee seam over
            // 4 cm2. Require the tunic to add no net exposure in that case
            // AND keep the original limit on the upper thigh independently.
            let covered = gap < 4. || {
                let inner: Vec<_> = wear
                    .iter()
                    .filter(|w| w.id != "tailored/tunic")
                    .cloned()
                    .collect();
                let (hose, inner_layers) = wardrobe.dress_layered(&inner).unwrap();
                let baseline = thigh_gap(&body, &hose, &inner_layers, false);
                let upper = thigh_gap(&body, &model, &layers, true);
                println!("{id} hose alone {baseline:.2} cm2, upper thigh dressed {upper:.2} cm2");
                gap <= baseline && upper < 4.
            };
            let times = sample_times(&model, &["idle", "walk", "jog"], 6);
            let samples: Vec<_> = times.iter().map(|(c, t)| (*c, t.as_slice())).collect();
            let clips = engine::dress::clipping_in(&model, &layers, &samples)
                .unwrap()
                .total();
            let tears = engine::dress::tears(&model, &plain, &layers, &samples)
                .unwrap()
                .total();
            let [allowed, edges] = limits[&format!("{id} base outfit")];
            println!(
                "{id} thigh gap {gap:.2} cm2, {clips} crossings, {tears}/{edges} stretched edges"
            );
            if !covered || clips > allowed || tears > edges {
                bad.push(id);
            }
        }
        assert!(checked > 0, "no matching player exports");
        assert!(bad.is_empty(), "starter outfit regressed on {bad:?}");
    }

    /// The reported starter kit, using the same wardrobe for both swaps.
    /// Returns the dressed Wizard before and after removing just the hood.
    fn linen_wizard() -> (AnimatedModel, AnimatedModel) {
        use solvane_rules::data::Rarity;
        use solvane_rules::inventory::{paperdoll_index, Thing};
        use solvane_rules::items::Slot;
        use solvane_rules::save::{Body, Look};
        use solvane_rules::{ItemOp, ItemSpec};

        let rules = solvane_rules::test_rules();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let mut inv = starting_inventory(&rules, "wizard", 1, PlayerId(0), 1).unwrap();
        for id in ["cloth_legs", "cloth_head"] {
            let spec = ItemSpec {
                base: id.into(),
                rarity: Rarity::Common,
                ilvl: 1,
                region: None,
                lineage: None,
                quality: Some(1.0),
                crafted: false,
                class: None,
            };
            let item = rules
                .loot(&solvane_rules::LootSource::Exact(&spec), 7)
                .and_then(|d| d.one())
                .unwrap();
            let take = ItemOp::Take {
                thing: Thing::Gear(Box::new(item)),
                count: 1,
            };
            let added = inv.apply(&rules, take).unwrap().added.unwrap();
            let from = inv.find(added).unwrap();
            inv.apply(&rules, ItemOp::Equip { from }).unwrap();
        }
        let base = crate::character::Base::find(solvane_base::repo::game(), "human", Body::M).unwrap();
        let look = Look {
            body: Body::M,
            height_m: base.height_m(),
            face_seed: 7,
            persona: Default::default(),
            face: Default::default(),
            skin_tone: 0.0,
            hair: "Hair_S_Clean".into(),
            beard: String::new(),
            hair_colour: Some(engine::srgb::Srgb([0x3b, 0x26, 0x18])),
            skin_colour: None,
            brows: String::new(),
            complexion: String::new(),
            eye_colour: None,
        };
        let mut model = base.model().unwrap();
        crate::character::dress(&mut model, &base, &look).unwrap();
        let original = Arc::new(model);
        let mut wardrobe = Wardrobe::new(&base.garments(), original.clone());
        let wear = outfit(&rules, &looks, &inv);
        // Plain first clothes keep the colours they were drawn in.
        for id in ["tailored/hose", "tailored/tunic"] {
            assert!(
                wear.iter().any(|w| w.id == id && w.colour.is_none()),
                "{id}"
            );
        }
        let (hooded, layers) = wardrobe.dress_layered(&wear).unwrap();
        assert!(hooded.cloth.is_some(), "the exposed tunic must move freely");
        assert!(thigh_gap(&original, &hooded, &layers, false) < 4.);
        let slot = paperdoll_index(Slot::Head);
        inv.apply(&rules, ItemOp::Unequip { slot }).unwrap();
        let restored = wardrobe.dress(&outfit(&rules, &looks, &inv)).unwrap();
        for (i, m) in original.meshes.iter().enumerate() {
            if matches!(m.material.as_str(), "hair" | "hair_core" | "scalp") {
                assert_eq!(restored.meshes[i].indices, m.indices);
            }
        }
        (hooded, restored)
    }

    #[test]
    #[ignore = "slow: dresses the full human-m model twice from the private exports"]
    fn linen_hood_covers_the_hair_and_leaves_both_eyes_clear() {
        let (hooded, restored) = linen_wizard();
        let visible = |model: &AnimatedModel, name: &str| {
            model
                .meshes
                .iter()
                .any(|m| m.material == name && !m.indices.is_empty())
        };
        for name in ["hair", "scalp"] {
            assert!(!visible(&hooded, name), "{name} came through the hood");
        }
        // Some hairstyles ship without a separate scalp. All original
        // indices are compared in linen_wizard, even for empty meshes.
        assert!(visible(&restored, "hair"));
        for name in ["head", "eyebrows", "hose", "tunic"] {
            assert!(visible(&hooded, name) && visible(&restored, name), "{name}");
        }
        assert!(visible(&hooded, "hood"));
        assert!(!visible(&restored, "hood"));

        eyes_clear(&hooded, "hood");
    }

    fn eyes_clear(model: &AnimatedModel, brim: &str) {
        let mesh = |name: &str| model.meshes.iter().find(|m| m.material == name).unwrap();
        let hood = mesh(brim);
        for name in ["eyeL", "eyeR"] {
            // Trace straight ahead (+Z) from each eye's foremost point through
            // the actual brim triangles. The stock hood covered both sightlines.
            let eye = *mesh(name)
                .positions
                .iter()
                .max_by(|a, b| a.z.total_cmp(&b.z))
                .unwrap();
            for tri in hood.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| hood.positions[tri[i] as usize]);
                let area = (b - a).cross(c - a).z;
                if area.abs() < 1e-10 {
                    continue;
                }
                let u = (eye - a).cross(c - a).z / area;
                let v = (b - a).cross(eye - a).z / area;
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                    let hit = a + (b - a) * u + (c - a) * v;
                    assert!(hit.z < eye.z, "{brim} covers {name} at {hit:?}");
                }
            }
        }
    }

    /// The kits every base must wear without clipping: the base outfit, and each
    /// armour weight's full set at every change of silhouette over the underwear.
    fn kits(looks: &ItemLooks) -> Vec<(String, u32, Vec<Wear>)> {
        let mut out = vec![("base outfit".to_string(), 1, kit(looks, "base", 1).unwrap())];
        for (name, weight) in &looks.armour.weights {
            let tiers: BTreeSet<_> = std::iter::once(1)
                .chain(weight.tier_slots.keys().copied())
                .collect();
            for tier in tiers {
                out.push((name.clone(), tier, kit(looks, name, tier).unwrap()));
            }
        }
        out
    }

    fn sample_times<'a>(
        body: &AnimatedModel,
        clips: &[&'a str],
        steps: usize,
    ) -> Vec<(&'a str, Vec<f32>)> {
        clips
            .iter()
            .map(|c| {
                let len = body
                    .find_clip(c)
                    .unwrap_or_else(|| panic!("no clip {c}"))
                    .duration;
                (
                    *c,
                    (0..steps)
                        .map(|i| len * (i as f32 + 0.37) / steps as f32)
                        .collect(),
                )
            })
            .collect()
    }

    /// Dresses `base` in `wear` and counts what comes through in `clips`
    /// at `steps` even times of each.
    fn clipping_of(
        base: &crate::character::Base,
        wear: &[Wear],
        clips: &[&str],
        steps: usize,
    ) -> (engine::dress::Clipping, engine::dress::Stretch) {
        let body = AnimatedModel::load_with(
            base.dir.join(&base.file),
            &base.dir,
            &EngineLimits::default(),
        )
        .expect("the base loads");
        clipping_on(base, body, wear, clips, steps, &[])
    }

    /// [`clipping_of`] on a body with `strains` baked on, which its clothes
    /// are checked in as a player's are ([`Wardrobe::strained_by`]).
    fn clipping_on(
        base: &crate::character::Base,
        body: AnimatedModel,
        wear: &[Wear],
        clips: &[&str],
        steps: usize,
        strains: &[&str],
    ) -> (engine::dress::Clipping, engine::dress::Stretch) {
        let times = sample_times(&body, clips, steps);
        let times: Vec<(&str, &[f32])> = times.iter().map(|(c, t)| (*c, t.as_slice())).collect();
        let (plain, plain_layers) = plain_model(base, body.clone(), wear);
        if engine::env::flag("PLAIN", false) {
            let all = engine::dress::clipping_in(&plain, &plain_layers, &times).expect("measures");
            return (all, engine::dress::Stretch::default());
        }
        let inspect = engine::env::flag("GATE_EXPOSURE", false);
        let skin = inspect.then(|| {
            let i = body
                .meshes
                .iter()
                .position(|m| m.material.starts_with(BODY_MATERIAL))
                .unwrap();
            (i, body.meshes[i].indices.clone())
        });
        let mut w = Wardrobe::new(&base.garments(), Arc::new(body))
            .strained_by(strains.iter().map(|c| c.to_string()));
        w.dress_layered(wear).expect("dresses"); // garments read
        let t0 = std::time::Instant::now();
        let (model, layers) = w.dress_layered(wear).expect("dresses");
        if engine::env::flag("TIMING", false) {
            println!("dress {:?}", t0.elapsed());
        }
        if let Some((i, original)) = skin {
            let peak = engine::dress::exposed_skin(&model, &layers, i, &original, &times).unwrap();
            println!(
                "skin gap {:.2} cm² at {} sample {} (yaw {}), kept {} of {} faces",
                peak.area * 10000.,
                clips[peak.sample / steps],
                peak.sample % steps,
                peak.yaw,
                model.meshes[i].indices.len() / 3,
                original.len() / 3
            );
        }
        let all = engine::dress::clipping_in(&model, &layers, &times).expect("measures");
        let tears = engine::dress::tears(&model, &plain, &layers, &times).expect("measures tears");
        (all, tears)
    }

    /// The garments put on as before Engine's dressing (attached with their own
    /// weights, Actors' hide lists only), in the order dressing attaches them:
    /// the "before", and the weights tears are measured against.
    fn plain_model(
        base: &crate::character::Base,
        mut body: AnimatedModel,
        wear: &[Wear],
    ) -> (AnimatedModel, Vec<Layered>) {
        let mut closet = Closet {
            of: None,
            player: true,
            plays: BTreeSet::new(),
            fit: None,
            dir: base.garments(),
            body: Arc::new(body.clone()),
            natural: None,
            garments: BTreeMap::new(),
            dresser: None,
            carrier: None,
        };
        let mut parts = vec![];
        for (index, w) in wear.iter().enumerate() {
            let g = closet.garment(&w.id).unwrap();
            parts.push((g.file.layer, index, &w.id));
        }
        let worn: Vec<_> = wear.iter().map(|w| &closet.garments[&w.id]).collect();
        let under = skirts_under(&worn);
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut layers: Vec<Layered> = body
            .meshes
            .iter()
            .enumerate()
            .filter(|(_, m)| SKIN_MATERIALS.iter().any(|s| m.material.starts_with(s)))
            .map(|(i, _)| Layered {
                mesh: i,
                layer: 0.0,
                garment: None,
            })
            .collect();
        let mut hidden: BTreeSet<u32> = BTreeSet::new();
        for (layer, index, id) in parts {
            let g = &closet.garments[id];
            let first = body.meshes.len();
            body.attach_meshes(&g.model).unwrap();
            if let Some(skirt) = g.skirt.as_ref().filter(|_| !under[index]) {
                body.attach_meshes(skirt).unwrap();
            }
            hidden.extend(g.file.hides.iter().copied());
            for i in first..body.meshes.len() {
                layers.push(Layered {
                    mesh: i,
                    layer,
                    garment: Some(index),
                });
            }
        }
        let b = body
            .meshes
            .iter()
            .position(|m| m.material.starts_with(BODY_MATERIAL))
            .unwrap();
        let kept: Vec<u32> = body.meshes[b]
            .indices
            .chunks_exact(3)
            .filter(|t| !t.iter().all(|v| hidden.contains(v)))
            .flatten()
            .copied()
            .collect();
        body.meshes[b].indices = kept.into();
        (body, layers)
    }

    #[test]
    fn every_tier_and_enchantment_has_dyes_of_its_own() {
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        for name in ["cloth", "leather", "chain", "plate"] {
            let chest = |tier, dyes, fine| {
                let mut wear = Vec::new();
                add_armour(&mut wear, &looks, name, Slot::Chest, tier, dyes, fine).unwrap();
                wear.pop().unwrap()
            };
            let plain = chest(1, None, false);
            assert!(plain.id.starts_with(tailored::PREFIX) && !plain.ornate);
            assert_eq!((plain.colour, plain.trim), (None, None), "its own colours");
            let tiers: BTreeSet<_> = (2..=6)
                .map(|t| chest(t, None, false))
                .map(|w| (w.colour, w.trim))
                .collect();
            assert_eq!(tiers.len(), 5, "{name}");
            for pair in &looks.enchantments.dyes {
                let w = chest(1, Some(pair), true);
                assert!(w.ornate, "a fine find is gilded at any tier");
                assert_eq!((w.colour, w.trim), (Some(pair[0]), Some(pair[1])));
                assert_eq!(w, chest(6, Some(pair), false), "the last tiers are, always");
            }
        }
    }

    #[test]
    #[ignore = "slow"]
    fn the_base_outfit_stays_over_the_skin_while_standing() {
        let bases = crate::character::Base::all(solvane_base::repo::game()).unwrap();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let (_, _, wear) = &kits(&looks)[0];
        let (r, tears) = clipping_of(&bases["human-f"], wear, &["idle"], 2);
        if engine::env::flag("SPOTS", false) {
            let body = AnimatedModel::load_with(
                bases["human-f"].dir.join(&bases["human-f"].file),
                &bases["human-f"].dir,
                &EngineLimits::default(),
            )
            .unwrap();
            let mut w = Wardrobe::new(&bases["human-f"].garments(), Arc::new(body));
            let (m, _) = w.dress_layered(wear).unwrap();
            for (mi, v) in &r.spots {
                let p = m.meshes[*mi].positions[*v as usize];
                println!(
                    "SPOT {} {:.3} {:.3} {:.3}",
                    m.meshes[*mi].material, p.x, p.y, p.z
                );
            }
        }
        // Inner cloth that would leave a hole if cut stays drawn (Engine
        // 0.363): standing, briefs sit a few millimetres inside the hose at
        // the crotch and the hose inside the boot tops, never seen. Anything
        // deeper is a real poke.
        assert!(r.deepest <= 0.003, "human-f in the base outfit, idle: {r}");
        // Short edges in folds stretch past the meter's limit; in pictures from
        // the front and behind nothing is open (2026-12-23: 59).
        assert!(
            tears.total() <= 65,
            "human-f in the base outfit, idle: torn {:?}",
            tears.torn
        );
    }

    /// Legs never turn see-through: in every people, both bodies and every
    /// kit, no more than a sliver of the cut-away leg skin shows through the
    /// garments in any sampled pose of idle, walk and jog. Hose that came
    /// through a greave, tunic or robe skirt in one pose used to be cut, so
    /// the leg showed a hole where it bent out (up to 244 cm² on giantkin in
    /// plate). The clipping gate counts what comes through; this counts what
    /// is missing. Slow (several minutes in release); `GATE_BASES=a,b`
    /// narrows the run.
    #[test]
    #[ignore = "slow: dresses every base in every kit"]
    fn legs_never_show_through_any_kit() {
        const LIMIT_CM2: f32 = 10.0;
        let bases = crate::character::Base::all(solvane_base::repo::game()).unwrap();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let only = engine::env::text("GATE_BASES");
        let mut bad = vec![];
        for (id, base) in &bases {
            if only
                .as_deref()
                .is_some_and(|o| !o.split(',').any(|b| b == id))
            {
                continue;
            }
            let body = Arc::new(base.model().unwrap());
            let mut wardrobe = Wardrobe::new(&base.garments(), body.clone());
            for (kit, tier, wear) in kits(&looks) {
                let (model, layers) = wardrobe.dress_layered(&wear).unwrap();
                let gap = leg_gap(&body, &model, &layers, f32::MIN);
                println!("{id:12} {kit:12} tier {tier} legs gap {gap:6.2} cm²");
                if gap > LIMIT_CM2 {
                    bad.push(format!(
                        "{id} in {kit} tier {tier}: {gap:.1} cm² of leg shows through"
                    ));
                }
            }
        }
        assert!(bad.is_empty(), "legs show through:\n{}", bad.join("\n"));
    }

    /// The players' ratchet: each body and outfit may clip and tear no more
    /// than `clipping-baseline.json` allows (one missing there allows nothing).
    struct Ratchet {
        path: PathBuf,
        allowed: BTreeMap<String, [usize; 2]>,
        bad: Vec<String>,
        lowered: bool,
    }

    impl Ratchet {
        fn load() -> Ratchet {
            let path = solvane_base::repo::game().join("clipping-baseline.json");
            let allowed = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            Ratchet { path, allowed, bad: vec![], lowered: false }
        }

        /// Holds what was measured (through, torn) to the limit of `key`.
        fn hold(&mut self, key: String, now: [usize; 2]) {
            let allowed = self.allowed.get(&key).copied().unwrap_or([0, 0]);
            if now[0] > allowed[0] || now[1] > allowed[1] {
                self.bad.push(format!(
                    "{key}: {} through, {} torn, allowed {} through, {} torn",
                    now[0], now[1], allowed[0], allowed[1]
                ));
            } else if now != allowed {
                self.lowered = true;
                println!("{key}: down from {allowed:?} to {now:?}");
                if now == [0, 0] {
                    self.allowed.remove(&key);
                } else {
                    self.allowed.insert(key, now);
                }
            }
        }

        /// Fails over a limit; `GATE_UPDATE=1` writes what went down.
        fn close(self) {
            if self.lowered && engine::env::flag("GATE_UPDATE", false) && self.bad.is_empty() {
                let mut text = serde_json::to_string_pretty(&self.allowed).unwrap();
                text.push('\n');
                std::fs::write(&self.path, text).unwrap();
                println!("baseline lowered: {}", self.path.display());
            }
            assert!(
                self.bad.is_empty(),
                "clipping worse than the baseline:\n{}",
                self.bad.join("\n")
            );
        }
    }

    /// Whether `GATE_BASES=a,b` leaves `id` in the run.
    fn in_this_run(id: &str) -> bool {
        engine::env::text("GATE_BASES").is_none_or(|o| o.split(',').any(|b| b == id))
    }

    /// A shirt under a jerkin with no belt over them, in the runs and strokes
    /// of a staff: the back bends and twists there as in no walk, and slivers
    /// of the shirt came through the leather (seen in play, 2026-12-26). A
    /// ratchet like the gate below, with the same switches.
    #[test]
    #[ignore = "slow: dresses every base and bakes its staff clips, about 15 s each"]
    fn a_shirt_stays_under_a_jerkin_in_runs_and_staff_strokes() {
        let bases = crate::character::Base::all(solvane_base::repo::game()).unwrap();
        let book = solvane_base::repo::data().join("looks/clips.json");
        let book = crate::clips::ClipBook::load(book).unwrap();
        let way = book.way(solvane_rules::data::WeaponStyle::Staff, Some("staff"));
        let slots = ["run.travel", "run.forward", "attack"];
        let strains: BTreeSet<String> = (slots.iter())
            .flat_map(|s| book.slot_in(&way, s).expect("a staff has its moves").all())
            .filter(|c| !c.starts_with("pack:"))
            .cloned()
            .collect();
        let clips: Vec<&str> = strains.iter().map(String::as_str).collect();
        let wear = ["briefs", "tailored/hose", "tailored/shoe", "tailored/tunic", "tailored/jerkin"]
            .map(|g| Wear::plain(g.into(), None));
        let mut ratchet = Ratchet::load();
        for (id, base) in bases.iter().filter(|(id, _)| in_this_run(id)) {
            let mut body = base.model().unwrap();
            let assets = solvane_base::repo::assets();
            crate::humanoids::bake(&mut body, &assets, &book, strains.clone()).unwrap();
            let (r, tears) = clipping_on(base, body, &wear, &clips, 12, &clips);
            println!("{id:12} {clips:?} {r}; tears {} worst {:.2}", tears.total(), tears.worst);
            ratchet.hold(format!("{id} jerkin in fights"), [r.total(), tears.total()]);
        }
        ratchet.close();
    }

    /// The anti-clipping gate: every people, both bodies, every kit, standing,
    /// walking and running, with the loose cloth simulated. A ratchet: each
    /// body and kit may clip and tear no more than `clipping-baseline.json`
    /// allows (one missing there allows nothing). Slow (about ten minutes
    /// in release): run it when garments, bases, clips or the dressing
    /// change. `GATE_UPDATE=1` writes the counts that went down into the
    /// baseline, so it only tightens; `GATE_BASES=a,b` narrows the run.
    #[test]
    #[ignore = "slow"]
    fn every_base_wears_every_kit_without_clipping() {
        let bases = crate::character::Base::all(solvane_base::repo::game()).unwrap();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        let mut ratchet = Ratchet::load();
        let mut total = 0;
        // Filter by silhouette for focused runs. A partial run must never
        // lower a limit shared with another tier.
        let filter = engine::env::text("GATE_KITS");
        assert!(filter.is_none() || !engine::env::flag("GATE_UPDATE", false));
        let mut measured = 0;
        for (id, base) in bases.iter().filter(|(id, _)| in_this_run(id)) {
            // All silhouettes of a weight have to meet the same existing
            // ceiling. Tighten only to the worst result across its tiers.
            let mut worst = BTreeMap::<String, [usize; 2]>::new();
            for (kit, tier, wear) in kits(&looks) {
                if let Some(list) = &filter {
                    let label = format!("{kit}-t{tier}");
                    if !list.split(',').any(|entry| entry == label) {
                        continue;
                    }
                }
                measured += 1;
                let (r, tears) = clipping_of(base, &wear, &["idle", "walk", "jog"], 6);
                let torn = tears
                    .torn
                    .iter()
                    .map(|(m, n)| format!("mesh {m}: {n}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                println!(
                    "{id:12} {kit:12} tier {tier} {r}; tears {} {torn} worst {:.2} at {:?}",
                    tears.total(),
                    tears.worst,
                    tears.at
                );
                total += r.total() + tears.total();
                let counts = worst.entry(kit).or_default();
                counts[0] = counts[0].max(r.total());
                counts[1] = counts[1].max(tears.total());
            }
            for (kit, now) in worst {
                ratchet.hold(format!("{id} {kit}"), now);
            }
        }
        assert!(measured > 0, "no matching body or kit");
        println!("total {total}");
        ratchet.close();
    }
}
