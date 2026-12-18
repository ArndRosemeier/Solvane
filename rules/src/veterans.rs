//! Veterans (`data/veterans.json`): now and then an ordinary mob of the
//! world's camps comes into the world as a tougher version of itself, with
//! a name of its own and a keepsake on its body. Nothing is authored per
//! veteran: this generator makes the name from its family's words and the
//! keepsake from its style's bases, the same for the same seed. The host
//! rolls and roams them (game/src/host_veterans.rs).

use crate::data::{Rank, Rarity};
use crate::loot::{Item, ItemSpec};
use crate::rng::Rng;
use crate::sheet::Sheet;
use crate::{LoadError, Rules};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct VeteransFile {
    #[allow(dead_code)]
    note: String,
    /// The chance that a mob turns up as its veteran, each time it comes.
    pub chance: f32,
    /// The ranks that have veterans.
    pub ranks: Vec<Rank>,
    /// How much bigger a veteran's body is drawn.
    pub size: f32,
    pub roam: Roam,
    pub keepsake: Keepsake,
    /// Families that never have veterans (game animals).
    pub never: Vec<String>,
    pub styles: BTreeMap<String, NameStyle>,
    pub families: BTreeMap<String, FamilyNames>,
}

/// The ring a veteran walks round its camp.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Roam {
    /// Points tried round the camp, and how many must be good for a ring.
    pub points: usize,
    pub min_points: usize,
    /// How far from the camp's middle (m).
    pub radius_m: [f32; 2],
    /// How long it stands at a point (s).
    pub pause_s: [f32; 2],
    /// A point higher or lower than the camp by more than this is no good.
    pub max_rise_m: f32,
    /// Its pace when its model has no camp walk of its own (m/s).
    pub walk_mps: f32,
    /// Stuck this long on the way, it goes on to the next point (s).
    pub stall_s: f32,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Keepsake {
    /// `{owner}` and `{base}`.
    pub name: String,
    pub rarity: BTreeMap<Rarity, f32>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NameStyle {
    pub forms: Vec<NameForm>,
    pub lists: BTreeMap<String, Vec<String>>,
    /// Item bases of its keepsakes; `*`: any but mount tack.
    pub bases: Vec<String>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NameForm {
    pub name: String,
    pub owner: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FamilyNames {
    pub style: String,
    /// Words that replace the style's list of the same key.
    #[serde(default)]
    pub lists: BTreeMap<String, Vec<String>>,
}

/// A veteran's generated name, and how its keepsake names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VeteranName {
    pub name: String,
    pub owner: String,
}

/// A stable number for a word (so each list draws its own dice).
fn key_seed(key: &str) -> u64 {
    key.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

/// The `{key}` and `{Key}` slots of a form.
fn slots(form: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = form;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        out.push(&rest[open + 1..open + close]);
        rest = &rest[open + close + 1..];
    }
    out
}

fn capital(word: &str) -> String {
    let mut c = word.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// `owner` with an `'s` (`'` after a final s).
fn possessive(owner: &str) -> String {
    if owner.ends_with('s') {
        format!("{owner}'")
    } else {
        format!("{owner}'s")
    }
}

impl Rules {
    fn veteran_style(&self, family: &str) -> Result<(&NameStyle, &FamilyNames), LoadError> {
        let v = &self.veterans;
        let f = v
            .families
            .get(family)
            .ok_or_else(|| LoadError(format!("veterans.json: no family `{family}`")))?;
        let s = v
            .styles
            .get(&f.style)
            .ok_or_else(|| LoadError(format!("veterans.json: no style `{}`", f.style)))?;
        Ok((s, f))
    }

    /// Whether a mob of `family` and `rank` can come as a veteran at all.
    pub fn has_veterans(&self, family: &str, rank: Rank) -> bool {
        let v = &self.veterans;
        v.ranks.contains(&rank) && !v.never.iter().any(|n| n == family)
    }

    /// The name of the veteran of `family` with `seed`.
    pub fn veteran_name(&self, family: &str, seed: u64) -> Result<VeteranName, LoadError> {
        let (style, fam) = self.veteran_style(family)?;
        let mut rng = Rng::new(seed);
        let form = &style.forms[(rng.next_u64() % style.forms.len() as u64) as usize];
        // One pick per list: the owner names the same word the name does.
        let word = |key: &str| -> Result<String, LoadError> {
            let lower = key.to_lowercase();
            let list = fam
                .lists
                .get(&lower)
                .or_else(|| style.lists.get(&lower))
                .filter(|l| !l.is_empty())
                .ok_or_else(|| {
                    LoadError(format!("veterans.json: {family} has no words `{lower}`"))
                })?;
            let mut r = Rng::new(seed ^ key_seed(&lower));
            let w = &list[(r.next_u64() % list.len() as u64) as usize];
            Ok(if key == lower { w.clone() } else { capital(w) })
        };
        let fill = |text: &str| -> Result<String, LoadError> {
            let mut out = text.to_string();
            for key in slots(text) {
                out = out.replacen(&format!("{{{key}}}"), &word(key)?, 1);
            }
            Ok(out)
        };
        Ok(VeteranName {
            name: fill(&form.name)?,
            owner: fill(&form.owner)?,
        })
    }

    /// The sheet and name of the veteran of bestiary `creature` at `level`.
    pub fn veteran_sheet(
        &self,
        creature: &str,
        level: u32,
        difficulty: &str,
        seed: u64,
    ) -> Result<(Sheet, VeteranName), LoadError> {
        let def = self.creature(creature)?;
        if !self.has_veterans(&def.family, def.rank) {
            return Err(LoadError(format!("{creature} has no veterans")));
        }
        let named = self.veteran_name(&def.family, seed)?;
        let mut sheet = self.mob_sheet(&def.family, Rank::Veteran, level, difficulty)?;
        sheet.name = named.name.clone();
        Ok((sheet, named))
    }

    /// The keepsake a veteran of `family` called `owner` leaves for a
    /// looter of `class` (one it can use, where its style has one).
    pub fn veteran_keepsake(
        &self,
        family: &str,
        owner: &str,
        level: u32,
        class: Option<&str>,
        seed: u64,
    ) -> Result<Item, LoadError> {
        let (style, _) = self.veteran_style(family)?;
        let k = &self.veterans.keepsake;
        let mut rng = Rng::new(seed);
        let any = style.bases.iter().any(|b| b == "*");
        let bases: Vec<&crate::items::BaseDef> = self
            .items
            .bases
            .iter()
            .filter(|b| {
                if any {
                    b.slot != crate::items::Slot::MountTack
                } else {
                    style.bases.contains(&b.id)
                }
            })
            .collect();
        let usable: Vec<&crate::items::BaseDef> = match class {
            Some(c) => bases
                .iter()
                .copied()
                .filter(|b| self.can_use(c, b).unwrap_or(false))
                .collect(),
            None => vec![],
        };
        let from = if usable.is_empty() { &bases } else { &usable };
        let base = from[(rng.next_u64() % from.len() as u64) as usize];
        let total: f32 = k.rarity.values().sum();
        let mut x = rng.f32() * total;
        let mut rarity = *k.rarity.keys().last().expect("validated: not empty");
        for (r, w) in &k.rarity {
            if x < *w {
                rarity = *r;
                break;
            }
            x -= w;
        }
        let spec = ItemSpec {
            base: base.id.clone(),
            rarity,
            ilvl: level.max(1),
            region: None,
            lineage: None,
            quality: None,
            crafted: false,
            class: class.map(str::to_string),
        };
        let mut item = self.build_item(&spec, rng.next_u64())?;
        item.name = capital(
            &k.name
                .replace("{owner}'s", &possessive(owner))
                .replace("{owner}", owner)
                .replace("{base}", &base.name),
        );
        Ok(item)
    }

    pub(crate) fn validate_veterans(&self) -> Result<(), LoadError> {
        let v = &self.veterans;
        let bad = |m: String| Err(LoadError(format!("veterans.json: {m}")));
        if !(0.0..=1.0).contains(&v.chance) {
            return bad(format!("chance {} is not a share", v.chance));
        }
        if !(1.0..=2.0).contains(&v.size) {
            return bad(format!("size {} should be 1..2", v.size));
        }
        let r = &v.roam;
        if r.min_points < 2 || r.min_points > r.points {
            return bad("roam: min_points must be 2..=points".into());
        }
        if !(r.radius_m[0] > 0.0 && r.radius_m[0] <= r.radius_m[1]) {
            return bad("roam: radius_m must be [near, far]".into());
        }
        if !(r.pause_s[0] >= 0.0 && r.pause_s[0] <= r.pause_s[1]) {
            return bad("roam: pause_s must be [short, long]".into());
        }
        if r.walk_mps <= 0.0 || r.stall_s <= 0.0 || r.max_rise_m <= 0.0 {
            return bad("roam: walk_mps, stall_s and max_rise_m must be above 0".into());
        }
        if v.keepsake.rarity.is_empty() || v.keepsake.rarity.values().any(|w| *w < 0.0) {
            return bad("keepsake: rarity needs weights of 0 or more".into());
        }
        if !v.keepsake.name.contains("{owner}") || !v.keepsake.name.contains("{base}") {
            return bad("keepsake: name must hold {owner} and {base}".into());
        }
        for f in &self.mobs.families {
            let listed = v.families.contains_key(&f.id);
            let never = v.never.contains(&f.id);
            if listed == never {
                return bad(format!(
                    "family `{}` must be in exactly one of families and never",
                    f.id
                ));
            }
        }
        for (id, s) in &v.styles {
            if s.forms.is_empty() || s.bases.is_empty() {
                return bad(format!("style {id} needs forms and bases"));
            }
            for b in s.bases.iter().filter(|b| *b != "*") {
                self.base(b)
                    .map_err(|e| LoadError(format!("veterans.json: style {id}: {e}")))?;
            }
        }
        for (id, f) in &v.families {
            self.family(id)
                .map_err(|e| LoadError(format!("veterans.json: {e}")))?;
            let (style, _) = self.veteran_style(id)?;
            // Every form of every family fills: each slot has words.
            for form in &style.forms {
                for key in slots(&form.name).into_iter().chain(slots(&form.owner)) {
                    let k = key.to_lowercase();
                    let words = f.lists.get(&k).or_else(|| style.lists.get(&k));
                    if words.is_none_or(|w| w.is_empty()) {
                        return bad(format!("{id}: form `{}` needs words `{k}`", form.name));
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_and_possessives() {
        assert_eq!(slots("{a}-{B} the {title}"), vec!["a", "B", "title"]);
        assert_eq!(possessive("Brask"), "Brask's");
        assert_eq!(possessive("Ironjaws"), "Ironjaws'");
        assert_eq!(possessive("Old Greymuzzle"), "Old Greymuzzle's");
        assert_eq!(
            capital("the Cinderheart's Charm"),
            "The Cinderheart's Charm"
        );
    }
}
