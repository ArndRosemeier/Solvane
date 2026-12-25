//! A skin of one's own. A base is baked with one scanned skin, so everybody of
//! a people had the same lips, moles and lines. Any other scan of
//! `assets/metahuman/skins/` can take that one's place on the baked head: what
//! the two differ in is laid over the people's own colour and pattern.
//!
//! `data/looks/skins.json` says which there are; `Look::complexion` which one
//! a character has ("" keeps the base's own). Done once, while dressing.
use super::{missing, Base};
use engine::prelude::*;
use engine::AlbedoMap;
use serde::Deserialize;
use solvane_base::rng::Rng;
use solvane_rules::save::Body;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Skins {
    #[allow(dead_code)]
    note: String,
    old_share: f32,
    crowd: usize,
    f: Ages,
    m: Ages,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Ages {
    young: Vec<String>,
    old: Vec<String>,
}

impl Skins {
    pub fn get() -> &'static Skins {
        static ALL: OnceLock<Skins> = OnceLock::new();
        ALL.get_or_init(|| {
            serde_json::from_str(include_str!("../../../data/looks/skins.json"))
                .expect("skins.json")
        })
    }

    fn of(&self, body: Body) -> &Ages {
        match body {
            Body::F => &self.f,
            Body::M => &self.m,
        }
    }

    /// What the creator offers a body, young skins first.
    pub fn offered(&self, body: Body) -> impl Iterator<Item = &str> {
        let ages = self.of(body);
        ages.young.iter().chain(&ages.old).map(String::as_str)
    }

    /// A skin for a new face. `crowd`: from the few that many people share.
    pub(super) fn roll(&self, body: Body, crowd: bool, dice: &mut Rng) -> String {
        let ages = self.of(body);
        let few = &ages.young[..self.crowd.min(ages.young.len())];
        let from = match (crowd, dice.f32() < self.old_share) {
            (true, _) => few,
            (_, true) => &ages.old[..],
            _ => &ages.young[..],
        };
        dice.pick(from).cloned().unwrap_or_default()
    }
}

fn files(peoples: &Path, id: &str) -> [PathBuf; 2] {
    let dir = peoples.with_file_name("skins");
    [
        dir.join(format!("{id}.webp")),
        dir.join(format!("{id}_n.webp")),
    ]
}

/// Every file the skins and the bases' own need.
pub(super) fn needed(peoples: &Path, own: impl Iterator<Item = String>) -> Vec<PathBuf> {
    let skins = Skins::get();
    let offered = [Body::F, Body::M]
        .into_iter()
        .flat_map(|b| skins.offered(b))
        .map(str::to_string);
    let all: std::collections::BTreeSet<String> = offered.chain(own).collect();
    all.iter().flat_map(|id| files(peoples, id)).collect()
}

const SIDE: usize = 512;
/// The cheeks of every scan are brought to this (`TONE` in tools/skins/build.py).
const TONE: [u8; 3] = [157, 104, 79];

/// A skin's colour, and its relief as x beside y.
struct Scan {
    colour: Vec<u8>,
    relief: Vec<u8>,
}

fn scan(peoples: &Path, id: &str) -> EngineResult<Scan> {
    let open = |path: &Path, wide: usize| {
        if !path.is_file() {
            return Err(missing(path, "a skin; tools/skins/build.py makes them"));
        }
        let picture = image::open(path)
            .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))?;
        if (picture.width() as usize, picture.height() as usize) != (wide, SIDE) {
            return Err(EngineError::InvalidValue(format!(
                "{}: not {wide} x {SIDE}",
                path.display()
            )));
        }
        Ok(picture)
    };
    let [colour, relief] = files(peoples, id);
    Ok(Scan {
        colour: open(&colour, SIDE)?.into_rgb8().into_raw(),
        relief: open(&relief, SIDE * 2)?.into_luma8().into_raw(),
    })
}

/// How far a row of the head's texture takes the new skin: not at all at the
/// foot of the neck, where the head meets the body.
fn share(row: usize) -> f32 {
    1.0 - engine::ease::smoothstep(0.80, 0.95, row as f32 / SIDE as f32)
}

/// Lays `new` over a map baked from `old`. Works in the maps' own bytes: near
/// a skin's tone a ratio of bytes and one of light differ by a shade.
fn relay(map: &mut AlbedoMap, new: &[u8], old: &[u8]) {
    for (row, line) in map.rgba.chunks_exact_mut(SIDE * 4).enumerate() {
        let share = share(row);
        for (x, texel) in line.chunks_exact_mut(4).enumerate() {
            let at = (row * SIDE + x) * 3;
            for c in 0..3 {
                let k = (new[at + c] as f32 + 6.0) / (old[at + c] as f32 + 6.0);
                let k = 1.0 + (k.clamp(0.45, 1.9) - 1.0) * share;
                texel[c] = (texel[c] as f32 * k).round().min(255.0) as u8;
            }
        }
    }
}

fn emboss(map: &mut AlbedoMap, new: &[u8], old: &[u8]) {
    for (row, line) in map.rgba.chunks_exact_mut(SIDE * 4).enumerate() {
        let share = share(row);
        for (x, texel) in line.chunks_exact_mut(4).enumerate() {
            for c in 0..2 {
                let at = row * SIDE * 2 + x + c * SIDE;
                let d = (new[at] as f32 - old[at] as f32) * share;
                texel[c] = (texel[c] as f32 + d).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Gives the head the skin `id` in place of the one it was baked with.
pub(super) fn wear(model: &mut AnimatedModel, base: &Base, id: &str) -> EngineResult<()> {
    let own = &base.look.spec.skin.texture;
    if id.is_empty() || id == own {
        return Ok(());
    }
    if ![Body::F, Body::M]
        .iter()
        .any(|b| Skins::get().offered(*b).any(|s| s == id))
    {
        return Err(EngineError::InvalidValue(format!(
            "data/looks/skins.json has no skin {id:?}"
        )));
    }
    let peoples = base.dir.parent().unwrap_or(&base.dir);
    let (mut new, mut old) = (scan(peoples, id)?, scan(peoples, own)?);
    base.portrait.soften_scan(&mut old.colour, SIDE, TONE);
    base.portrait.shave_scan(&mut new.colour, SIDE, TONE);
    let fits = |m: &AlbedoMap| (m.width as usize, m.height as usize) == (SIDE, SIDE);
    let head = model.meshes.iter_mut().find(|m| m.material == "head");
    let maps = head.and_then(|h| h.albedo.as_mut().zip(h.maps.normal.as_mut()));
    let Some((colour, relief)) = maps.filter(|(a, n)| fits(a) && fits(n)) else {
        return Err(EngineError::Model(format!(
            "{}: the head's maps are not {SIDE} texels wide",
            base.dir.display()
        )));
    };
    // Scales hide the scan: only its relief shows through them.
    if !base.portrait.scaled() {
        relay(colour, &new.colour, &old.colour);
    }
    emboss(relief, &new.relief, &old.relief);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(texel: [u8; 4]) -> AlbedoMap {
        AlbedoMap {
            width: SIDE as u32,
            height: SIDE as u32,
            rgba: texel.repeat(SIDE * SIDE).into(),
        }
    }

    #[test]
    fn a_new_skin_changes_the_face_by_what_it_differs_in_and_never_the_neck() {
        // Over budget: walks two whole face maps, as the game does.
        let mut face = map([60, 120, 40, 255]);
        let (old, mut new) = (TONE.repeat(SIDE * SIDE), TONE.repeat(SIDE * SIDE));
        let at = (300 * SIDE + 200) * 3;
        new[at..at + 3].copy_from_slice(&[80, 52, 38]);
        let neck = ((SIDE - 5) * SIDE + 200) * 3;
        new[neck..neck + 3].copy_from_slice(&[80, 52, 38]);
        relay(&mut face, &new, &old);
        let texel = |i: usize| &face.rgba[i / 3 * 4..][..3];
        assert_eq!(texel(0), [60, 120, 40], "the same skin changes nothing");
        assert!(texel(at)[1] < 70, "a mole shows in the people's own colour");
        assert_eq!(texel(neck), [60, 120, 40], "the neck meets the body");
    }

    #[test]
    fn every_skin_offered_is_one_of_a_kind_and_its_files_are_there() {
        let skins = Skins::get();
        let peoples = solvane_base::repo::assets().join("metahuman/peoples");
        for body in [Body::F, Body::M] {
            let all: Vec<&str> = skins.offered(body).collect();
            let once: std::collections::BTreeSet<_> = all.iter().collect();
            assert_eq!(once.len(), all.len());
            assert!(skins.crowd <= skins.of(body).young.len());
            let mut dice = Rng::raw(5);
            let few: std::collections::BTreeSet<String> = (0..200)
                .map(|_| skins.roll(body, true, &mut dice))
                .collect();
            assert_eq!(few.len(), skins.crowd, "a crowd shares its skins");
        }
        // A sparse checkout has no MetaHuman files.
        if peoples.is_dir() {
            for file in needed(&peoples, std::iter::empty()) {
                assert!(file.is_file(), "{} is missing", file.display());
            }
        }
    }

    #[test]
    #[ignore = "slow: reads every base and every skin"]
    fn every_base_can_wear_every_skin() {
        let root = Path::new(solvane_base::repo::game());
        for base in Base::all(root).unwrap().values() {
            let raw = base.model().unwrap();
            let body = if base.look.body == "f" {
                Body::F
            } else {
                Body::M
            };
            for id in Skins::get().offered(body) {
                wear(&mut raw.clone(), base, id).unwrap();
            }
            assert!(wear(&mut raw.clone(), base, "nobody").is_err());
        }
    }
}
