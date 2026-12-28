//! A character's look on Engine: the people's base body (made by Actors, one
//! per people and body: `assets/metahuman/peoples/<people>-<f|m>/`), with
//! the player's choices mixed in live: face sliders as morph weights, height
//! as a scale, hair as attached pieces, hair, skin and eye colour as tints.
//!
//! There is no stand-in: a missing base, hair piece or garment is an error
//! that names the file ([`missing_assets`] lists them all at start).

pub mod features;
mod model_shelf;
mod shared_hair;
pub mod skins;

use solvane_base::rng::Rng;
use solvane_base::srgb::Srgb;
use crate::bodies::{clip_pack, metahumans};
use engine::glam::Vec4;
use engine::prelude::*;
use serde::Deserialize;
use solvane_rules::save::{Body, Look};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Longest side of a character material map, including the creator and crowds.
pub(crate) const CHARACTER_MAP_MAX: u32 = 512;

/// The one way to a character, creature or garment file: read once, shared
/// by everyone who asks ([`model_shelf`]).
pub fn load_model(path: impl AsRef<Path>, root: &Path) -> EngineResult<AnimatedModel> {
    model_shelf::load(path.as_ref(), root, CHARACTER_MAP_MAX)
}

/// [`load_model`] with maps of up to [`CLOSE_UP_MAP_MAX`]: a coat or a mail
/// shirt covers half a player, and its weave shows at arm's length.
pub(crate) fn load_close_up(path: &Path, root: &Path) -> EngineResult<AnimatedModel> {
    model_shelf::load(path, root, CLOSE_UP_MAP_MAX)
}

/// The largest side of the maps of the big garments players wear.
const CLOSE_UP_MAP_MAX: u32 = 1024;

/// One face slider of a base: its morph target and how the people's faces spread on it.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct FaceSlider {
    pub slider: String,
    pub morph: String,
    #[serde(default)]
    pub mean: f32,
    #[serde(default = "one")]
    pub sd: f32,
    /// The base face's own value on the slider (the morph's zero).
    #[serde(default)]
    pub base: f32,
    /// The range the people's faces were seen in.
    #[serde(default = "minus_one")]
    pub min: f32,
    #[serde(default = "one")]
    pub max: f32,
}

fn minus_one() -> f32 {
    -1.0
}

fn one() -> f32 {
    1.0
}

/// A hair piece of a base: hair, brows, a beard, leaf hair, a crest.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct HairPiece {
    pub id: String,
    pub kind: String,
    pub file: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ExportSpec {
    pub eyes: EyeSpec,
    pub skin: SkinSpec,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct SkinSpec {
    pub texture: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct EyeSpec {
    pub pupil: String,
    pub glow: f32,
}

/// `data/looks/faces.json`: how the builder offers the bases' face sliders.
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct FaceTuning {
    pub note: String,
    /// The least range a slider offers, in its own units.
    pub reach: BTreeMap<String, [f32; 2]>,
    /// Where a people's faces sit on a slider, relative to the base face
    /// ("elf": both bodies, "human-m": one, on top of that).
    pub people: BTreeMap<String, BTreeMap<String, f32>>,
}

impl FaceTuning {
    pub fn load(root: &Path) -> EngineResult<FaceTuning> {
        let path = root.join("../data/looks/faces.json");
        solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)
    }

    /// The sliders of `people` moved to the people's own faces and widened to
    /// their reach. A slider the file names that the base lacks is an error.
    pub fn apply(&self, people: &str, body: Body, face: &mut [FaceSlider]) -> EngineResult<()> {
        let unknown = |name: &str| {
            EngineError::InvalidValue(format!(
                "data/looks/faces.json names face slider {name:?}, which the {people} bases lack"
            ))
        };
        let own = format!("{people}-{}", body.id());
        let offsets = [people, &own].into_iter().filter_map(|k| self.people.get(k));
        for (name, &offset) in offsets.flatten() {
            let f = face
                .iter_mut()
                .find(|f| &f.slider == name)
                .ok_or_else(|| unknown(name))?;
            f.mean += offset;
            f.min += offset;
            f.max += offset;
        }
        for (name, &[lo, hi]) in &self.reach {
            let f = face
                .iter_mut()
                .find(|f| &f.slider == name)
                .ok_or_else(|| unknown(name))?;
            f.min = f.min.min(lo).min(f.mean);
            f.max = f.max.max(hi).max(f.mean);
        }
        Ok(())
    }
}

/// A base's `look.json` (Actors' export writes it).
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct BaseLook {
    pub spec: ExportSpec,
    pub people: String,
    pub body: String,
    /// Height of the base as exported (top of the head), metres.
    pub height_m: f32,
    pub face: Vec<FaceSlider>,
    pub hair: Vec<HairPiece>,
    /// The colours the hair and iris textures have now.
    pub colours: BTreeMap<String, Srgb>,
    /// Material names by part: skin, hair, iris.
    pub materials: BTreeMap<String, Vec<String>>,
    /// The first look the screen shows: hair, eyebrows, beard ids.
    pub default: BTreeMap<String, String>,
    /// Colours the people come in, by part (skin, hair, iris), each with the
    /// tint that turns the textures' own colour into it.
    pub palettes: BTreeMap<String, Vec<Swatch>>,
}

/// One colour of a base's palette.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Swatch {
    pub colour: Srgb,
    /// Linear tint on the texture's own colour.
    pub factor: [f32; 3],
}

/// The base body a character of a people and body stands in.
#[derive(Clone, Debug, PartialEq)]
pub struct Base {
    /// Folder of `file` (its garments are in `garments/` beside it).
    pub dir: PathBuf,
    pub file: String,
    pub look: BaseLook,
    pub portrait: crate::portrait::Portrait,
}

/// The ten peoples, in the order the creation screen rings them.
pub const PEOPLES: [&str; 10] = [
    "human",
    "elf",
    "dwarf",
    "halfling",
    "sylvan",
    "giantkin",
    "orc",
    "goblin",
    "drakeborn",
    "umbral",
];

/// A private file the game needs and cannot find: an error that names it.
fn missing(path: &Path, what: &str) -> EngineError {
    EngineError::InvalidValue(format!(
        "missing asset: {} ({what}; see systems/ASSETS.md)",
        path.display()
    ))
}

impl Base {
    /// The base of `people` and `body` in `assets/metahuman/`. There is no
    /// stand-in: a missing or broken base is an error that names the file.
    pub fn find(root: &Path, people: &str, body: Body) -> EngineResult<Base> {
        let dir = metahumans(root)
            .join("peoples")
            .join(format!("{people}-{}", body.id()));
        let glb = dir.join("character.glb");
        if !glb.is_file() {
            return Err(missing(&glb, "a people's base body, made by Actors"));
        }
        let path = dir.join("look.json");
        if !path.is_file() {
            return Err(missing(&path, "the base's look"));
        }
        let mut look: BaseLook = solvane_base::files::read_json(&path).map_err(EngineError::InvalidValue)?;
        FaceTuning::load(root)?.apply(people, body, &mut look.face)?;
        if look.height_m <= 0.1 {
            return Err(EngineError::InvalidValue(format!(
                "{}: height_m is missing",
                path.display()
            )));
        }
        Ok(Base {
            portrait: crate::portrait::Portrait::for_export(
                people,
                &look.body,
                &look.spec.skin.texture,
            )?,
            dir,
            file: "character.glb".into(),
            look,
        })
    }

    /// The creator needs finer geometry when zoomed into the eyes.
    pub fn model(&self) -> EngineResult<AnimatedModel> {
        let mut model = self.crowd_model()?;
        crate::portrait::refine_eyes(&mut model)?;
        Ok(model)
    }

    /// Prepare maps before sharing the same base with a whole cast.
    pub(crate) fn crowd_model(&self) -> EngineResult<AnimatedModel> {
        let mut model = load_model(self.dir.join(&self.file), &self.dir)?;
        crate::portrait::prepare(&mut model, Some(&self.portrait));
        Ok(model)
    }

    /// Every people's two bases, keyed "<people>-<f|m>".
    pub fn all(root: &Path) -> EngineResult<BTreeMap<String, Base>> {
        let mut out = BTreeMap::new();
        for p in PEOPLES {
            for b in [Body::F, Body::M] {
                out.insert(format!("{p}-{}", b.id()), Base::find(root, p, b)?);
            }
        }
        Ok(out)
    }

    /// Exported height of the base (top of the head), metres.
    pub fn height_m(&self) -> f32 {
        self.look.height_m
    }

    /// The uniform scale that makes this base `look.height_m` tall.
    pub fn scale(&self, look: &Look) -> f32 {
        (look.height_m / self.height_m()).clamp(0.3, 2.5)
    }

    /// The palette colours of a part ("skin", "hair", "iris"), if the base has them.
    pub fn palette(&self, part: &str) -> Vec<Srgb> {
        self.look
            .palettes
            .get(part)
            .map(|p| p.iter().map(|s| s.colour).collect())
            .unwrap_or_default()
    }

    /// The tint for `colour` of `part`: the palette's own factor, else the
    /// ratio to the texture's colour (capped, so dark hair never turns to paint).
    fn tint(&self, part: &str, colour: Option<Srgb>) -> Option<Vec3> {
        let colour = colour?;
        if let Some(s) = self
            .look
            .palettes
            .get(part)
            .and_then(|p| p.iter().find(|s| s.colour == colour))
        {
            return Some(Vec3::from_array(s.factor).clamp(Vec3::ZERO, Vec3::splat(32.0)));
        }
        let own = self
            .look
            .colours
            .get(part)
            .map(|c| Vec3::from(c.linear()))
            .unwrap_or(Vec3::new(0.11, 0.06, 0.03));
        let want = Vec3::from(colour.linear());
        Some((want / own.max(Vec3::splat(0.01))).min(Vec3::splat(6.0)))
    }

    /// Hair pieces of one kind.
    pub fn pieces(&self, kind: &str) -> impl Iterator<Item = &HairPiece> {
        let kind = kind.to_string();
        self.look.hair.iter().filter(move |h| h.kind == kind)
    }

    pub fn garments(&self) -> PathBuf {
        self.dir.join("garments")
    }
}

/// Materials that belong to hair/beard strands and receive hair-dye tinting and
/// anisotropic hair shading. Hardware accessories on hair pieces (such as
/// `"beard_clasp"` bronze rings) are excluded so they keep true untinted PBR.
pub(crate) fn is_hair_material(material: &str) -> bool {
    let base = material.split(':').next().unwrap_or(material);
    matches!(
        base,
        "hair"
            | "hair_core"
            | "beard"
            | "beard_cards"
            | "beard_fringe"
            | "mustache"
            | "scalp"
            | "eyebrows"
            | "lashes"
            | "eyelashes"
            | "leaves"
            | "crest"
    )
}

pub(crate) fn matches_hair(material: &str, hair_mats: &[String]) -> bool {
    if !is_hair_material(material) {
        return false;
    }
    let base = material.split(':').next().unwrap_or(material);
    hair_mats
        .iter()
        .any(|x| material == x || base == x || material.starts_with(&format!("{x}:")))
}

fn tint_materials(model: &mut AnimatedModel, names: &[String], k: Vec3) -> usize {
    tint_matching(model, k, |mat| {
        names.iter().any(|x| mat.starts_with(x.as_str()))
    })
}

fn tint_matching(
    model: &mut AnimatedModel,
    k: Vec3,
    mut pred: impl FnMut(&str) -> bool,
) -> usize {
    let mut n = 0;
    for m in &mut model.meshes {
        if pred(&m.material) {
            if m.colors.len() != m.positions.len() {
                m.colors = vec![Vec4::ONE; m.positions.len()].into();
            }
            for c in &mut m.colors {
                *c = Vec4::new(c.x * k.x, c.y * k.y, c.z * k.z, c.w);
            }
            n += 1;
        }
    }
    n
}

fn names(base: &Base, part: &str, fallback: &[&str]) -> Vec<String> {
    base.look
        .materials
        .get(part)
        .cloned()
        .unwrap_or_else(|| fallback.iter().map(|s| s.to_string()).collect())
}

/// The base dressed in a look: the hair pieces attached and every tint
/// applied. Players dress before their garments, crowds after. Face sliders are morph
/// weights on the spawned entity: [`face_weights`]. The face's shape is worked
/// into the head here ([`features`]), with all that is on it by then. What
/// is put on later is made for the head as it is (`outfit::tailored`).
pub fn dress(model: &mut AnimatedModel, base: &Base, look: &Look) -> EngineResult<()> {
    let shift = features::shape(model, base, &look.face)?;
    skins::wear(model, base, &look.complexion)?;
    if let Some(map) = model.meshes.iter_mut().find(|m| m.material == "head").and_then(|m| m.albedo.as_mut()) {
        crate::portrait::settle_lips(map, if look.body == Body::M { 0.66 } else { 0.48 });
    }
    let mut hair_mats: Vec<String> = names(
        base,
        "hair",
        &["hair", "eyebrows", "beard", "mustache", "lashes"],
    );
    let mut wanted = Vec::new();
    if !crate::outfit::headwear::covers_hair(&model.meshes) {
        wanted.push(look.hair.clone());
    }
    wanted.push(look.beard.clone());
    if look.brows.is_empty() {
        wanted.extend(base.look.default.get("eyebrows").cloned());
    } else {
        wanted.push(look.brows.clone());
    }
    for id in wanted.iter().filter(|w| !w.is_empty()) {
        let piece = base.load_piece(model, id, shift.as_ref())?;
        for m in &piece.meshes {
            if is_hair_material(&m.material) {
                hair_mats.push(m.material.clone());
            }
        }
        model.attach_meshes(&piece)?;
    }
    crate::outfit::long_hair::lay(&mut model.meshes);
    for m in &mut model.meshes {
        if matches_hair(&m.material, &hair_mats) {
            m.maps.look = SurfaceLook::hair();
        }
    }
    // Hair colour (every piece's hair/beard materials, leaving hardware clasps untinted).
    if let Some(k) = base.tint("hair", look.hair_colour) {
        tint_matching(model, k, |mat| matches_hair(mat, &hair_mats));
    }
    // Skin: a palette colour, then lighter or darker in one scale.
    let skin = names(base, "skin", &["skin", "head", "body"]);
    let s = 2f32.powf(look.skin_tone.clamp(-1.0, 1.0) * 0.9);
    let gain = base.tint("skin", look.skin_colour).unwrap_or(Vec3::ONE);
    let k = Vec3::from_array(gain.to_array().map(actors_core::portrait::skin_gain)) * s;
    tint_materials(model, &skin, k);
    crate::portrait::personalise(model, base, look.face_seed, look.eye_colour)?;
    // The renderer shares textures by their bytes' hash. Work the hashes out
    // here (recoloured garments are new bytes; the townsfolk are dressed on a
    // thread), so the first drawing does not read megabytes on the main thread.
    model.pack();
    model.prepare();
    Ok(())
}

/// Morph weights for the face sliders the look sets (the base's sliders only).
pub fn face_weights(base: &Base, look: &Look) -> Vec<(String, f32)> {
    base.look
        .face
        .iter()
        .map(|f| {
            let v = look.face.get(&f.slider).copied().unwrap_or(f.mean);
            (f.morph.clone(), v - f.base)
        })
        .collect()
}

/// A random, good-looking face: each slider drawn from the people's own
/// spread, a little narrower than it (Arnd: Random always gives a
/// well-rounded character; odd faces only through the sliders).
pub fn random_face(base: &Base, dice: &mut Rng) -> BTreeMap<String, f32> {
    let mut face = base
        .look
        .face
        .iter()
        .map(|f| {
            let v = f.mean + f.sd * 0.7 * dice.normal();
            (
                f.slider.clone(),
                v.clamp(f.min.min(f.max), f.max.max(f.min)),
            )
        })
        .collect();
    features::roll(&mut face, dice);
    face
}

/// Rolls a whole face into `look`: shape, sliders, skin and brows. A crowd
/// shares a few skins.
pub fn roll_face(base: &Base, look: &mut Look, crowd: bool, dice: &mut Rng) {
    look.face = random_face(base, dice);
    look.complexion = skins::Skins::get().roll(look.body, crowd, dice);
    let brows: Vec<_> = base.pieces("eyebrows").collect();
    look.brows = dice.pick(&brows).map(|b| b.id.clone()).unwrap_or_default();
}

/// The builds people come in whom nobody made by hand: how heavy, and how
/// broad their frame, -1 to 1. A few, and not a throw for each: clothes are
/// fitted to a build in seconds, and all of one base who have it share that.
const BUILDS: [(f32, f32); 6] = [
    (-1.0, -0.5), // slight
    (-0.8, 0.8),  // lean, square shoulders
    (-0.1, 0.1),
    (0.2, 1.0),  // strong
    (1.0, -0.3), // stout
    (0.9, 0.9),  // big all over
];

/// Worn all at once, no build but the base's own fits under them: in any other
/// the padding comes through mail and plate at the back.
const STACKED: [&str; 3] = ["tailored/gambeson", "tailored/hauberk", "tailored/cuirass"];

/// Gives `look` one of the [`BUILDS`] and a height of its own. Under plate over
/// mail over padding (`wear`: what they wear) it is the height alone.
pub fn roll_build(base: &Base, look: &mut Look, wear: &[String], dice: &mut Rng) {
    let &(heavy, broad) = dice.pick(&BUILDS).expect("there are builds");
    let build = [
        0.85 * broad + 0.15 * heavy,
        0.5 * broad + 0.55 * heavy,
        0.95 * heavy - 0.2 * broad,
        0.75 * heavy,
        0.65 * heavy + 0.2 * broad,
    ];
    let stacked = STACKED.iter().all(|s| wear.iter().any(|w| w == s));
    crate::physique::set(look, if stacked { [0.0; 5] } else { build });
    look.height_m = base.height_m() * (1.0 + (dice.normal() * 0.035).clamp(-0.07, 0.07));
}

/// Every asset file the game needs that is not there (the people bases,
/// their hair and garments, the default player and the clip library), so
/// the game can refuse to start with one list instead of failing later.
pub fn missing_assets(root: &Path, garments: &[String], clips: bool) -> Vec<PathBuf> {
    let mh = metahumans(root);
    let mut out = vec![];
    let mut need = |p: PathBuf| {
        if !p.is_file() {
            out.push(p);
        }
    };
    need(mh.join("actors-player.glb"));
    use crate::outfit::tailored;
    let (tailored, garments): (Vec<&String>, Vec<&String>) = garments
        .iter()
        .partition(|g| g.starts_with(tailored::PREFIX));
    for g in &tailored {
        tailored::files(&mh, g).into_iter().for_each(&mut need);
    }
    if !tailored.is_empty() {
        tailored::reference_files(&mh)
            .into_iter()
            .for_each(&mut need);
    }
    for style in shared_hair::catalogue() {
        need(mh.join("hair_fits").join(format!("{}.fit", style.id)));
    }
    if clips {
        need(clip_pack(root));
    }
    let mut own_skins = vec![];
    for p in PEOPLES {
        for b in [Body::F, Body::M] {
            let dir = mh.join("peoples").join(format!("{p}-{}", b.id()));
            need(dir.join("character.glb"));
            need(dir.join("look.json"));
            need(dir.join("features.bin"));
            let look = solvane_base::files::read_json::<BaseLook>(&dir.join("look.json")).ok();
            own_skins.extend(look.iter().map(|l| l.spec.skin.texture.clone()));
            for h in look.iter().flat_map(|l| l.hair.iter()) {
                need(dir.join(&h.file));
            }
            for g in &garments {
                need(dir.join("garments").join(format!("{g}.glb")));
                need(dir.join("garments").join(format!("{g}.json")));
            }
        }
    }
    skins::needed(&mh.join("peoples"), own_skins.into_iter())
        .into_iter()
        .for_each(&mut need);
    for g in &garments {
        need(mh.join("garments").join(format!("{g}.glb")));
        need(mh.join("garments").join(format!("{g}.json")));
    }
    out
}

#[test]
#[ignore = "slow: loads the player GLB and filters its material maps"]
fn player_maps_fit_the_character_limit_before_dressing() {
    let dir = metahumans(solvane_base::repo::game());
    let model = load_model(dir.join("actors-player.glb"), &dir).unwrap();
    let mut largest = 0;
    for mesh in &model.meshes {
        for map in [
            &mesh.albedo,
            &mesh.maps.normal,
            &mesh.maps.orm,
            &mesh.maps.emissive,
        ]
        .into_iter()
        .flatten()
        {
            assert_eq!(map.rgba.len(), (map.width * map.height * 4) as usize);
            largest = largest.max(map.width.max(map.height));
        }
    }
    assert_eq!(largest, 512);
}

#[test]
fn face_tuning_starts_thinner_lips_and_reaches_a_visible_range() {
    let tuning = FaceTuning::load(solvane_base::repo::game()).unwrap();
    let shown: Vec<&str> = crate::front::appearance::GROUPS
        .iter()
        .flat_map(|g| g.1.iter().copied())
        .collect();
    for (people, sliders) in &tuning.people {
        assert!(
            PEOPLES.contains(&people.trim_end_matches("-f").trim_end_matches("-m")),
            "unknown people {people}"
        );
        assert!(
            sliders.keys().all(|s| shown.contains(&s.as_str())),
            "{people}: {sliders:?}"
        );
    }
    assert!(tuning.reach.keys().all(|s| shown.contains(&s.as_str())));
    // An elf base as Actors wrote it: lips at the base face, seen only within ±0.35.
    let lips = FaceSlider {
        slider: "lips.fullness".into(),
        morph: "face:lips.fullness".into(),
        mean: 0.0,
        sd: 0.2,
        base: 0.0,
        min: -0.35,
        max: 0.36,
    };
    // Lips first, then every other slider the file names.
    let named = tuning.reach.keys().chain(tuning.people.values().flat_map(|p| p.keys()));
    let others: std::collections::BTreeSet<&String> = named.filter(|n| *n != &lips.slider).collect();
    let others = others.into_iter().map(|n| FaceSlider { slider: n.clone(), ..lips.clone() });
    let all: Vec<FaceSlider> = std::iter::once(lips.clone()).chain(others).collect();
    let mut face = all.clone();
    tuning.apply("elf", Body::F, &mut face).unwrap();
    let f = &face[0];
    assert!(f.mean <= -2.0, "elves start with thinner lips: {f:?}");
    assert!(f.min <= -4.0 && f.max >= 3.0 && f.min <= f.mean && f.mean <= f.max);
    // Give the tusks clearance while keeping the full slider range.
    let mut face = all.clone();
    tuning.apply("orc", Body::F, &mut face).unwrap();
    assert!(face[0].mean < 0.0 && face[0].min <= -4.0 && face[0].max >= 3.0);
    // A people the file does not move keeps its mean but gets the reach.
    let mut face = all.clone();
    tuning.apply("goblin", Body::F, &mut face).unwrap();
    assert_eq!(face[0].mean, 0.0);
    assert!(face[0].max - face[0].min >= 7.0);
    // A slider the bases lack is an error, not skipped.
    let mut none = vec![];
    assert!(tuning.apply("elf", Body::F, &mut none).is_err());
}

#[test]
fn hair_material_classification_excludes_beard_clasp_and_keeps_beard_layers() {
    let hair_mats: Vec<String> = ["hair", "eyebrows", "beard", "beard_cards", "mustache"]
        .into_iter()
        .map(String::from)
        .collect();
    for included in [
        "hair",
        "hair:Hair_S_Messy",
        "beard",
        "beard_cards",
        "eyebrows",
        "mustache",
    ] {
        assert!(is_hair_material(included), "{included} must be hair");
        assert!(
            matches_hair(included, &hair_mats),
            "{included} must match hair_mats"
        );
    }
    for excluded in ["beard_clasp", "head", "skin_body", "eye_left", "monk-hood"] {
        assert!(!is_hair_material(excluded), "{excluded} must not be hair");
        assert!(
            !matches_hair(excluded, &hair_mats),
            "{excluded} must never match hair_mats (even by prefix)"
        );
    }
}

/// Fast seek-only PNG header check inside a GLB's BIN chunk (parses only `bufferViews` and `images`, < 15 ms for all 42 GLBs at opt-level 0).
/// Returns `(width, height, color_type)` from each embedded PNG's IHDR chunk (byte 25 is `color_type`).
#[cfg(test)]
fn glb_png_headers(path: &Path) -> Vec<(u32, u32, u8)> {
    use std::io::{Read, Seek, SeekFrom};
    #[derive(serde::Deserialize)]
    struct Bv {
        #[serde(rename = "byteOffset", default)]
        byte_offset: u64,
    }
    #[derive(serde::Deserialize)]
    struct Img {
        #[serde(rename = "bufferView")]
        buffer_view: usize,
    }
    fn extract_array_slice<'a>(json: &'a str, key: &str) -> Option<&'a str> {
        let start = json.find(key)? + key.len();
        let rest = &json[start..];
        let open = rest.find('[')?;
        let bytes = rest.as_bytes();
        let mut depth = 0i32;
        for (i, &b) in bytes[open..].iter().enumerate() {
            match b {
                b'[' => depth += 1,
                b']' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(&rest[open..=open + i]);
                    }
                }
                _ => {}
            }
        }
        None
    }

    let mut f = std::fs::File::open(path)
        .unwrap_or_else(|e| panic!("open {}: {e}", path.display()));
    let mut hdr = [0u8; 20];
    f.read_exact(&mut hdr).expect("GLB header");
    assert_eq!(&hdr[0..4], b"glTF", "bad GLB: {}", path.display());
    let json_len = u32::from_le_bytes(hdr[12..16].try_into().unwrap()) as usize;
    let mut jbuf = vec![0u8; json_len];
    f.read_exact(&mut jbuf).expect("GLB JSON chunk");
    let jstr = std::str::from_utf8(&jbuf).expect("GLB JSON utf8");
    let bvs: Vec<Bv> = serde_json::from_str(
        extract_array_slice(jstr, "\"bufferViews\"").expect("bufferViews"),
    )
    .expect("parse bufferViews");
    let images: Vec<Img> = extract_array_slice(jstr, "\"images\"")
        .map(|s| serde_json::from_str(s).expect("parse images"))
        .unwrap_or_default();
    let bin_data_start = (20 + json_len + 8) as u64;
    let mut headers = Vec::with_capacity(images.len());
    for img in images {
        let off = bvs[img.buffer_view].byte_offset;
        f.seek(SeekFrom::Start(bin_data_start + off))
            .expect("seek PNG");
        let mut png = [0u8; 26];
        f.read_exact(&mut png).expect("read PNG IHDR");
        assert!(
            &png[0..8] == b"\x89PNG\r\n\x1a\n" && &png[12..16] == b"IHDR",
            "embedded image in {} is not a valid PNG",
            path.display()
        );
        let w = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(png[20..24].try_into().unwrap());
        let color_type = png[25];
        headers.push((w, h, color_type));
    }
    headers
}

#[test]
fn beard_catalog_preserves_legacy_beards_and_caps_new_textures_at_512() {
    let peoples_root = metahumans(solvane_base::repo::game()).join("peoples");
    if !peoples_root.is_dir() {
        // CI sparse-checkout skips assets/metahuman/peoples/.
        return;
    }
    let mut legacy_seen = std::collections::BTreeSet::new();
    let mut new_seen = std::collections::BTreeSet::new();
    let mut checked_glbs = 0usize;
    let mut legacy_checked_glbs = 0usize;

    for p in PEOPLES {
        for b in [Body::F, Body::M] {
            let dir = peoples_root.join(format!("{p}-{}", b.id()));
            let look_path = dir.join("look.json");
            let text = std::fs::read_to_string(&look_path)
                .unwrap_or_else(|e| panic!("read {}: {e}", look_path.display()));
            let look: BaseLook = serde_json::from_str(&text)
                .unwrap_or_else(|e| panic!("parse {}: {e}", look_path.display()));
            for h in look.hair.iter().filter(|h| h.kind == "beard") {
                assert_ne!(p, "elf", "elves grow no beards: {}", h.id);
                let glb = dir.join(&h.file);
                assert!(glb.is_file(), "missing beard GLB: {}", glb.display());
                let headers = glb_png_headers(&glb);
                assert!(!headers.is_empty(), "{} has no embedded textures", glb.display());
                for (w, h_px, color_type) in headers {
                    assert!(
                        w <= 512 && h_px <= 512,
                        "{} has texture {w}x{h_px} > 512x512",
                        glb.display()
                    );
                    assert!(
                        color_type == 2 || color_type == 6,
                        "{} has unsupported PNG color_type={color_type} (Engine glTF loader requires RGB=2 or RGBA=6)",
                        glb.display()
                    );
                }
                if h.id.starts_with("Beard_Dwarf_")
                    || h.id.starts_with("Beard_Noble_")
                    || h.id.starts_with("Beard_Classic_")
                {
                    assert!(
                        h.label.as_deref().is_some_and(|s| !s.trim().is_empty()),
                        "{}: {} must have a display label in look.json",
                        look_path.display(),
                        h.id
                    );
                    new_seen.insert(h.id.clone());
                    checked_glbs += 1;
                } else {
                    legacy_seen.insert(h.id.clone());
                    legacy_checked_glbs += 1;
                }
            }
        }
    }

    for legacy in [
        "Beard_L_Full",
        "Beard_M_Curly",
        "Beard_S_Full",
        "Beard_S_Curly",
        "Beard_S_Uneven",
    ] {
        assert!(
            legacy_seen.contains(legacy),
            "legacy wild beard {legacy} must remain intact"
        );
    }
    assert_eq!(legacy_checked_glbs, 15, "all 15 overhauled legacy beard GLBs must exist");
    assert_eq!(new_seen.len(), 10, "all 10 new beard styles must be registered");
    assert_eq!(checked_glbs, 42, "all 42 per-people new beard GLBs must exist");
}

#[test]
#[ignore = "slow: dresses all 42 new beard GLBs through real Engine loader"]
fn all_42_new_beards_dress_cleanly_through_engine() {
    let root = solvane_base::repo::game();
    let mut dressed = 0usize;

    for p in PEOPLES {
        for b in [Body::F, Body::M] {
            let base = Base::find(root, p, b)
                .unwrap_or_else(|e| panic!("Base::find({p}-{}) failed: {e}", b.id()));
            let new_beards: Vec<&HairPiece> = base
                .look
                .hair
                .iter()
                .filter(|h| {
                    h.kind == "beard"
                        && (h.id.starts_with("Beard_Dwarf_")
                            || h.id.starts_with("Beard_Noble_")
                            || h.id.starts_with("Beard_Classic_"))
                })
                .collect();
            if new_beards.is_empty() {
                continue;
            }
            // Prepare base once through the real portrait pipeline, then clone per beard.
            let base_model = base
                .crowd_model()
                .unwrap_or_else(|e| panic!("crowd_model({p}-{}) failed: {e}", b.id()));
            let base_morphs = base_model.morph_targets.len();
            assert!(
                base_morphs >= 33,
                "{p}-{} expected >= 33 morph targets, got {base_morphs}",
                b.id()
            );
            let hair_colour = base
                .palette("hair")
                .into_iter()
                .next()
                .or(Some(Srgb([0x8b, 0x45, 0x13])));
            let skin_colour = base
                .palette("skin")
                .into_iter()
                .next();
            let eye_colour = base
                .palette("iris")
                .into_iter()
                .next();
            let default_hair = base.look.default.get("hair").cloned().unwrap_or_default();

            for h in new_beards {
                let look = Look {
                    body: b,
                    height_m: base.height_m(),
                    face_seed: 42,
                    persona: Default::default(),
                    face: BTreeMap::new(),
                    skin_tone: 0.0,
                    hair: default_hair.clone(),
                    beard: h.id.clone(),
                    hair_colour,
                    skin_colour,
                    brows: String::new(),
                    complexion: String::new(),
                    eye_colour,
                };
                let mut model = base_model.clone();
                dress(&mut model, &base, &look).unwrap_or_else(|e| {
                    panic!("dressing {p}-{} with {} failed: {e}", b.id(), h.id)
                });
                assert_eq!(
                    model.morph_targets.len(),
                    base_morphs,
                    "{p}-{} {}: morph target count changed after attach",
                    b.id(),
                    h.id
                );
                let has_beard = model
                    .meshes
                    .iter()
                    .any(|m| m.material == "beard" && m.maps.look.strands > 0.0);
                assert!(
                    has_beard,
                    "{p}-{} {}: missing shaded 'beard' mesh after dress()",
                    b.id(),
                    h.id
                );
                if matches!(
                    h.id.as_str(),
                    "Beard_Dwarf_TwinBraids" | "Beard_Dwarf_RoyalRinged"
                ) {
                    let clasp = model
                        .meshes
                        .iter()
                        .find(|m| m.material == "beard_clasp")
                        .unwrap_or_else(|| {
                            panic!("{p}-{} {}: missing 'beard_clasp' mesh", b.id(), h.id)
                        });
                    assert_eq!(
                        clasp.maps.look.strands, 0.0,
                        "{p}-{} {}: beard_clasp must not receive hair shading",
                        b.id(),
                        h.id
                    );
                    assert!(
                        clasp.colors.is_empty()
                            || clasp
                                .colors
                                .iter()
                                .all(|c| (c.truncate() - Vec3::ONE).length() < 1e-4),
                        "{p}-{} {}: beard_clasp must stay untinted by hair dye",
                        b.id(),
                        h.id
                    );
                }
                for m in model.meshes.iter().filter(|m| {
                    matches!(m.material.as_str(), "beard" | "beard_cards" | "beard_clasp")
                }) {
                    for map in [&m.albedo, &m.maps.normal, &m.maps.orm, &m.maps.emissive]
                        .into_iter()
                        .flatten()
                    {
                        assert!(
                            map.width <= CHARACTER_MAP_MAX && map.height <= CHARACTER_MAP_MAX,
                            "{p}-{} {} ({}) map {}x{} > {CHARACTER_MAP_MAX}",
                            b.id(),
                            h.id,
                            m.material,
                            map.width,
                            map.height
                        );
                        assert_eq!(
                            map.rgba.len(),
                            (map.width * map.height * 4) as usize
                        );
                    }
                }
                dressed += 1;
            }
        }
    }
    assert_eq!(dressed, 42, "expected to dress all 42 new beard GLBs");
}

#[test]
#[ignore = "slow: dresses all 15 overhauled legacy beard GLBs through real Engine loader"]
fn all_15_legacy_beards_dress_cleanly_through_engine() {
    let root = solvane_base::repo::game();
    let mut dressed = 0usize;

    for p in PEOPLES {
        for b in [Body::F, Body::M] {
            let base = Base::find(root, p, b)
                .unwrap_or_else(|e| panic!("Base::find({p}-{}) failed: {e}", b.id()));
            let legacy_beards: Vec<&HairPiece> = base
                .look
                .hair
                .iter()
                .filter(|h| {
                    h.kind == "beard"
                        && matches!(
                            h.id.as_str(),
                            "Beard_L_Full"
                                | "Beard_M_Curly"
                                | "Beard_S_Curly"
                                | "Beard_S_Full"
                                | "Beard_S_Uneven"
                        )
                })
                .collect();
            if legacy_beards.is_empty() {
                continue;
            }
            let base_model = base
                .crowd_model()
                .unwrap_or_else(|e| panic!("crowd_model({p}-{}) failed: {e}", b.id()));
            let base_morphs = base_model.morph_targets.len();
            assert!(
                base_morphs >= 33,
                "{p}-{} expected >= 33 morph targets, got {base_morphs}",
                b.id()
            );
            let hair_colour = base
                .palette("hair")
                .into_iter()
                .next()
                .or(Some(Srgb([0x8b, 0x45, 0x13])));
            let skin_colour = base
                .palette("skin")
                .into_iter()
                .next();
            let eye_colour = base
                .palette("iris")
                .into_iter()
                .next();
            let default_hair = base.look.default.get("hair").cloned().unwrap_or_default();

            for h in legacy_beards {
                let look = Look {
                    body: b,
                    height_m: base.height_m(),
                    face_seed: 42,
                    persona: Default::default(),
                    face: BTreeMap::new(),
                    skin_tone: 0.0,
                    hair: default_hair.clone(),
                    beard: h.id.clone(),
                    hair_colour,
                    skin_colour,
                    brows: String::new(),
                    complexion: String::new(),
                    eye_colour,
                };
                let mut model = base_model.clone();
                dress(&mut model, &base, &look).unwrap_or_else(|e| {
                    panic!("dressing {p}-{} with {} failed: {e}", b.id(), h.id)
                });
                assert_eq!(
                    model.morph_targets.len(),
                    base_morphs,
                    "{p}-{} {}: morph target count changed after attach",
                    b.id(),
                    h.id
                );
                let has_beard = model
                    .meshes
                    .iter()
                    .any(|m| m.material == "beard" && m.maps.look.strands > 0.0);
                let has_cards = model
                    .meshes
                    .iter()
                    .any(|m| m.material == "beard_cards" && m.maps.look.strands > 0.0);
                assert!(
                    has_beard && has_cards,
                    "{p}-{} {}: missing shaded 'beard'/'beard_cards' meshes after dress()",
                    b.id(),
                    h.id
                );
                for m in model
                    .meshes
                    .iter()
                    .filter(|m| matches!(m.material.as_str(), "beard" | "beard_cards"))
                {
                    for map in [&m.albedo, &m.maps.normal, &m.maps.orm, &m.maps.emissive]
                        .into_iter()
                        .flatten()
                    {
                        assert!(
                            map.width <= CHARACTER_MAP_MAX && map.height <= CHARACTER_MAP_MAX,
                            "{p}-{} {} ({}) map {}x{} > {CHARACTER_MAP_MAX}",
                            b.id(),
                            h.id,
                            m.material,
                            map.width,
                            map.height
                        );
                        assert_eq!(map.rgba.len(), (map.width * map.height * 4) as usize);
                    }
                }
                dressed += 1;
            }
        }
    }
    assert_eq!(dressed, 15, "expected to dress all 15 overhauled legacy beard GLBs");
}

#[test]
fn rolled_builds_differ_and_stay_within_the_sliders() {
    let base = Base::find(solvane_base::repo::game(), "human", Body::M).unwrap();
    let roll = |seed: u64| {
        let mut look = crate::townsfolk::rolled_look(&base, Body::M, seed, None);
        let face = look.face.clone();
        roll_build(&base, &mut look, &[], &mut Rng::raw(seed));
        assert!(face.iter().all(|(k, v)| look.face[k] == *v), "a build changed a face");
        look
    };
    let looks: Vec<Look> = (1..=60).map(roll).collect();
    let waists = looks.iter().map(|l| crate::physique::weights(l)[2]);
    assert!(waists.clone().filter(|w| *w > 0.5).count() > 6, "hardly anybody is stout");
    assert!(waists.filter(|w| *w < -0.5).count() > 6, "hardly anybody is thin");
    for l in &looks {
        assert!((0.93..=1.07).contains(&(l.height_m / base.height_m())), "{} m tall", l.height_m);
        assert!(l.face.iter().filter(|(k, _)| k.starts_with("body.")).all(|(_, v)| v.abs() <= 1.0));
    }
    assert_eq!(roll(7).face, looks[6].face, "the same seed, another person");
    let mut plated = roll(7);
    roll_build(&base, &mut plated, &STACKED.map(String::from), &mut Rng::raw(7));
    assert_eq!(crate::physique::weights(&plated), [0.0; 5], "a build under plate over mail");
    assert_eq!(plated.height_m, looks[6].height_m);
}
