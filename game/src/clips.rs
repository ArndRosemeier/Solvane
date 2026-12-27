//! Which animation clip a character plays for what: `data/looks/clips.json`.
//!
//! The clips are Mixamo mocap in the clip library the game ships encrypted
//! (`assets/mixamo/clips.pack`, Actors' clip library format inside; see `cliplib`),
//! plus a few clips of the Actors human pack (names starting `pack:`). The
//! book names clips by **slot** ("attack", "block.hold", "cast.bolt",
//! "react.knockdown"); each weapon style fills the slots it has its own clips
//! for, and the `shared` slots fill the rest. Abilities get their slot from
//! ordered rules on their data (spell, target, aoe, effects, cast time), so a
//! new ability needs no entry; `abilities` overrides the few the rules can't
//! guess (feign death, pick locks).
//!
//! Engine-free: the game asks for clip names and loads them with Actors.

use serde::Deserialize;
use solvane_rules::data::{Ability, Cc, Resource, TargetKind, WeaponStyle};
use solvane_rules::items::BaseDef;
use std::collections::BTreeMap;
use std::path::Path;

/// One or several clips for a slot; several are varied (the n-th swing plays
/// the n-th clip, a death picks one at random).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Clips {
    One(String),
    Many(Vec<String>),
}

impl Clips {
    pub fn all(&self) -> &[String] {
        match self {
            Clips::One(c) => std::slice::from_ref(c),
            Clips::Many(v) => v,
        }
    }

    /// The `n`-th variant, wrapping around.
    pub fn pick(&self, n: usize) -> &str {
        let all = self.all();
        &all[n % all.len()]
    }
}

/// What an ability must have for a rule to match. Unset fields match anything.
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct When {
    pub spell: Option<bool>,
    /// "self" or "enemy".
    pub target: Option<String>,
    pub aoe: Option<bool>,
    /// Effects that must be present: damage, heal, statuses, resources,
    /// threat, interrupt, movement, cleanse, summon, cooldowns, end_statuses,
    /// wipe (drops all hate), threat_drop (sheds some), resurrect,
    /// summon_remains, pick_lock, portal, requires (an opening it needs),
    /// spends_edge (a finisher), stun (a status that stuns).
    #[serde(default)]
    pub has: Vec<String>,
    /// Effects that must be absent.
    #[serde(default)]
    pub lacks: Vec<String>,
    /// Cast time at least / below this many seconds.
    pub cast_min: Option<f32>,
    pub cast_below: Option<f32>,
    /// "toward", "away", "behind", "pull", "knockback".
    pub moves: Option<String>,
    /// A status it gives has one of these tags (stealth, venom ...).
    #[serde(default)]
    pub tags: Vec<String>,
    /// Who it is aimed at exactly: "caster", "ally" or "enemy".
    pub aim: Option<String>,
    /// Performed as music (`Ability::sung`).
    pub sung: Option<bool>,
    /// Reaches at least this many metres (a blow thrown from afar).
    pub range_min: Option<f32>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    #[serde(default)]
    pub when: When,
    pub play: String,
    #[serde(default)]
    pub why: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ClipBook {
    #[serde(default)]
    pub about: String,
    /// Where the clip library came from in PrivateAssets (the game reads
    /// the packed copy, `assets/mixamo/clips.pack`).
    pub library: String,
    /// Slots every style must fill (on its own or through `shared`).
    pub required: Vec<String>,
    pub styles: BTreeMap<String, BTreeMap<String, Clips>>,
    pub shared: BTreeMap<String, Clips>,
    /// Optional left and right touchdown times, as fractions of a loop.
    #[serde(default)]
    footfall_phases: BTreeMap<String, [f32; 2]>,
    /// The slot an ability plays, by what it does: the first rule that
    /// matches. There is no list by ability: an ability is a combination of
    /// effects, and how it moves follows from them (Arnd, 2026-12-20).
    pub rules: Vec<Rule>,
    /// How each style holds its weapons (Actors grip: `HoldOptions` / `actors_core::grip`).
    #[serde(default)]
    pub holds: BTreeMap<String, StyleHolds>,
    /// Weapon kinds, or single bases (`items.json`), with moves of their own,
    /// whoever holds them: the styles to ask for a slot, in turn. A long shaft
    /// needs it: sword moves would drive its foot through the body.
    #[serde(default)]
    pub in_hand: BTreeMap<String, Vec<String>>,
    /// Clips put together from two while baking, by name.
    #[serde(default)]
    pub made: BTreeMap<String, Made>,
    #[serde(default)]
    pub fist: Fist,
}

/// A clip put together while baking: the moves of `body` with the right arm
/// of `arm`, held as that clip begins, or with arms that carry what they hold.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Made {
    pub body: String,
    #[serde(default)]
    pub arm: Option<String>,
    #[serde(default)]
    pub right: Option<Carry>,
    #[serde(default)]
    pub left: Option<Carry>,
}

/// How an arm carries a weapon while its bearer stands or walks
/// (`clipbake::carry`). Three numbers are outwards, up and ahead.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Carry {
    /// Where the fist is from the shoulder (m, on a man of 1.8 m). For a shaft
    /// on the ground its height follows from the shaft.
    pub hand: [f32; 3],
    /// Where the business end points.
    pub points: [f32; 3],
    /// What the weapon goes with.
    #[serde(default)]
    pub with: With,
    /// Where the elbow hangs.
    #[serde(default = "elbow")]
    pub elbow: [f32; 3],
    /// The share of the clip's own swing of the arm that is left (with
    /// [`With::Step`]: the share of the shaft's way the hand goes along).
    #[serde(default)]
    pub sway: f32,
}

fn elbow() -> [f32; 3] {
    [0.35, -0.6, -0.7]
}

/// What a carried weapon goes with.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum With {
    /// The shoulder: it hangs from the arm or lies on the shoulder.
    #[default]
    Shoulder,
    /// The ground: its foot stands there and stays.
    Ground,
    /// The steps: its foot is set down with the other foot, as a walking staff.
    Step,
}

/// The styles whose clips were recorded with an open right hand, and the
/// clip whose fist closes it round what it holds (`left`: the clip whose left
/// hand is closed, for what that one carries).
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fist {
    pub styles: Vec<String>,
    pub from: String,
    #[serde(default)]
    pub left: String,
}

/// How one hand holds its weapon in a style's clips.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    /// Wrist tilt in degrees on top of the clip, measured on the style's clips (Actors grip-style.mjs).
    #[serde(default)]
    pub tilt: f32,
    /// The other hand takes the weapon's second grip by arm IK (two-handers, staves swung).
    #[serde(default)]
    pub second: bool,
    /// A shield worn on the forearm strap (the shield turns on its handle to fit the strap).
    #[serde(default)]
    pub strap: bool,
    /// A bow: the other hand draws the string.
    #[serde(default)]
    pub bow: bool,
    /// A long shaft is held this far above its foot, as a share of the height
    /// of the bearer's shoulder: upright, it stands on the ground. Without it
    /// the hand is where the model's `grip` mark says.
    #[serde(default)]
    pub foot: Option<f32>,
}

/// The hands of a weapon style: `main` (right), `off` (left), and `melee` for a staff swung two-handed.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StyleHolds {
    pub main: Option<Hold>,
    pub off: Option<Hold>,
    pub melee: Option<Hold>,
}

#[derive(Debug)]
pub struct ClipError(pub String);

impl std::fmt::Display for ClipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ClipError {}

/// The key a weapon style has in the book.
pub fn style_key(style: WeaponStyle) -> &'static str {
    match style {
        WeaponStyle::OneHand => "one_hand",
        WeaponStyle::OneHandShield => "one_hand_shield",
        WeaponStyle::TwoHand => "two_hand",
        WeaponStyle::DualWield => "dual_wield",
        WeaponStyle::Ranged => "ranged",
        WeaponStyle::Staff => "staff",
        WeaponStyle::Unarmed => "unarmed",
    }
}

fn effects_present(a: &Ability) -> Vec<&'static str> {
    let e = &a.effects;
    let mut v = Vec::new();
    let mut add = |on: bool, name: &'static str| {
        if on {
            v.push(name);
        }
    };
    add(e.damage.is_some(), "damage");
    add(e.heal.is_some(), "heal");
    add(!e.statuses.is_empty(), "statuses");
    add(!e.resources.is_empty(), "resources");
    add(e.threat.is_some(), "threat");
    add(e.interrupt, "interrupt");
    add(e.movement.is_some(), "movement");
    add(e.cleanse.is_some(), "cleanse");
    add(e.summon.is_some(), "summon");
    add(!e.cooldowns.is_empty(), "cooldowns");
    add(!e.end_statuses.is_empty(), "end_statuses");
    let threat = e.threat.as_ref();
    add(threat.is_some_and(|t| t.wipe), "wipe");
    add(threat.is_some_and(|t| t.drop_pct > 0.0), "threat_drop");
    add(e.resurrect.is_some(), "resurrect");
    add(e.summon_remains.is_some(), "summon_remains");
    add(e.pick_lock, "pick_lock");
    add(e.portal.is_some(), "portal");
    add(!a.requires.is_empty(), "requires");
    add(a.costs.iter().any(|c| c.resource == Resource::Edge), "spends_edge");
    add(e.statuses.iter().any(|s| s.cc == Some(Cc::Stun)), "stun");
    v
}

impl When {
    pub fn matches(&self, a: &Ability) -> bool {
        let present = effects_present(a);
        let target = match a.target {
            // Friendly spells share the caster's support animations.
            TargetKind::Caster | TargetKind::Ally => "self",
            TargetKind::Enemy => "enemy",
        };
        let moves = a.effects.movement.as_ref().map(|m| {
            if m.behind_target {
                "behind"
            } else if m.pull_target {
                "pull"
            } else if m.knockback > 0.0 {
                "knockback"
            } else if m.self_move < 0.0 {
                "away"
            } else {
                "toward"
            }
        });
        let aim = match a.target {
            TargetKind::Caster => "caster",
            TargetKind::Ally => "ally",
            TargetKind::Enemy => "enemy",
        };
        let tagged = |t: &String| a.effects.statuses.iter().any(|s| s.tags.contains(t));
        self.spell.is_none_or(|s| s == a.spell)
            && self.sung.is_none_or(|s| s == a.sung)
            && self.aim.as_deref().is_none_or(|x| x == aim)
            && (self.tags.is_empty() || self.tags.iter().any(tagged))
            && self.target.as_deref().is_none_or(|t| t == target)
            && self.aoe.is_none_or(|x| x == a.aoe.is_some())
            && self.has.iter().all(|h| present.contains(&h.as_str()))
            && !self.lacks.iter().any(|h| present.contains(&h.as_str()))
            && self.cast_min.is_none_or(|c| a.cast >= c)
            && self.cast_below.is_none_or(|c| a.cast < c)
            && self.range_min.is_none_or(|r| a.range >= r)
            && self.moves.as_deref().is_none_or(|m| moves == Some(m))
    }
}

impl ClipBook {
    pub fn load(path: impl AsRef<Path>) -> Result<ClipBook, ClipError> {
        // Thin generic shell, so the parsing is compiled once (see Rules::load).
        Self::load_path(path.as_ref())
    }

    fn load_path(path: &Path) -> Result<ClipBook, ClipError> {
        let book: ClipBook = solvane_base::files::read_json(path).map_err(ClipError)?;
        for (clip, &[a, b]) in &book.footfall_phases {
            if !(0.0 <= a && a < b && b < 1.0) {
                return Err(ClipError(format!("{clip}: expected two increasing footfall phases in [0, 1)")));
            }
        }
        Ok(book)
    }

    /// What `base` is called in [`ClipBook::in_hand`]: itself where the book
    /// names it, else its kind.
    pub fn kind_of<'a>(&self, base: &'a BaseDef) -> &'a str {
        if self.in_hand.contains_key(&base.id) { &base.id } else { &base.kind }
    }

    /// How the hand on `side` holds what it carries in the made clip `name`:
    /// as the style that plays it does.
    pub fn hold_in(&self, name: &str, side: &str) -> Hold {
        let plays = |s: &BTreeMap<String, Clips>| s.values().any(|c| c.all().iter().any(|n| n == name));
        let style = self.styles.iter().find(|(_, s)| plays(s)).map(|(k, _)| k);
        let holds = style.and_then(|k| self.holds.get(k)).copied().unwrap_or_default();
        if side == "r" { holds.main } else { holds.off }.unwrap_or_default()
    }

    /// The styles a body asks for its clips, in turn, with a weapon of
    /// `kind` ([`ClipBook::kind_of`]) in hand and `own` as its class's style.
    pub fn way(&self, own: WeaponStyle, kind: Option<&str>) -> Vec<String> {
        kind.and_then(|k| self.in_hand.get(k))
            .cloned()
            .unwrap_or_else(|| vec![style_key(own).to_string()])
    }

    /// [`ClipBook::slot`] for the styles of a [`ClipBook::way`].
    pub fn slot_in(&self, way: &[String], slot: &str) -> Option<&Clips> {
        way.iter()
            .find_map(|s| self.styles.get(s)?.get(slot))
            .or_else(|| self.shared.get(slot))
    }

    /// How a [`ClipBook::way`] holds its weapons.
    pub fn holds_in(&self, way: &[String]) -> Option<StyleHolds> {
        way.iter().find_map(|s| self.holds.get(s)).copied()
    }

    /// The library clips to bake for `wanted`: what the made ones are put
    /// together from, and the fist.
    pub fn parts_of(&self, wanted: &[String]) -> Vec<String> {
        let mut out: Vec<String> = (wanted.iter())
            .flat_map(|c| match self.made.get(c) {
                Some(m) => self.parts_of_made(m).into_iter().map(String::from).collect(),
                None => vec![c.clone()],
            })
            .collect();
        if wanted.iter().any(|c| self.needs_fist(c)) {
            out.push(self.fist.from.clone());
        }
        out.sort();
        out.dedup();
        out
    }

    /// What a made clip is put together from.
    fn parts_of_made<'a>(&'a self, m: &'a Made) -> Vec<&'a str> {
        let right = m.right.as_ref().map(|_| self.fist.from.as_str());
        let left = m.left.as_ref().map(|_| self.fist.left.as_str());
        [Some(m.body.as_str()), m.arm.as_deref(), right, left].into_iter().flatten().collect()
    }

    /// Whether `clip` belongs to a style recorded with an open hand.
    pub fn needs_fist(&self, clip: &str) -> bool {
        (self.fist.styles.iter())
            .filter_map(|s| self.styles.get(s))
            .flat_map(|s| s.values())
            .any(|c| c.all().iter().any(|n| n == clip))
    }

    /// The clips of a slot for a weapon style: the style's own, else the shared ones.
    pub fn slot(&self, style: WeaponStyle, slot: &str) -> Option<&Clips> {
        self.styles
            .get(style_key(style))
            .and_then(|s| s.get(slot))
            .or_else(|| self.shared.get(slot))
    }

    /// The slot an ability plays: the first rule that matches.
    pub fn ability_slot(&self, a: &Ability) -> Option<&str> {
        self.rules
            .iter()
            .find(|r| r.when.matches(a))
            .map(|r| r.play.as_str())
    }

    /// The clips an ability plays for a weapon style: a bow's own `shot`
    /// for a shot ([`crate::fx::is_shot`]), else its rule's slot.
    pub fn ability(&self, style: WeaponStyle, a: &Ability) -> Option<&Clips> {
        let bow = style == WeaponStyle::Ranged;
        let shot = crate::fx::is_shot(a, bow).then(|| self.slot(style, "shot")).flatten();
        shot.or_else(|| self.ability_slot(a).and_then(|s| self.slot(style, s)))
    }

    /// Authored contacts take precedence when a foot starts swinging back
    /// well before it lands. Other loops use the engine's detector.
    pub fn footfalls(&self, clip: &str, duration: f32, detect: impl FnOnce() -> Vec<f32>) -> Vec<f32> {
        self.footfall_phases.get(clip).map_or_else(detect, |phases| {
            phases.iter().map(|phase| phase * duration).collect()
        })
    }

    /// Every clip name the book uses (for checking them against the library).
    pub fn clip_names(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self
            .styles
            .values()
            .flat_map(|s| s.values())
            .chain(self.shared.values())
            .flat_map(|c| c.all().iter().map(String::as_str))
            .filter(|c| !self.made.contains_key(*c))
            .chain(self.made.values().flat_map(|m| self.parts_of_made(m)))
            .chain(Some(self.fist.from.as_str()).filter(|c| !c.is_empty()))
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    

    fn book() -> ClipBook {
        ClipBook::load(solvane_base::repo::data().join("looks/clips.json")).unwrap()
    }

    /// A skill aimed at a foe beyond reach from a bow is drawn and loosed
    /// from the bow, whatever it does on landing (a silencing Throat Shot
    /// too, not a kick), and the bow's held draw and loosing have clips.
    #[test]
    fn a_bows_shots_draw_the_bow_whatever_they_do() {
        let book = book();
        let rules = solvane_rules::test_rules();
        let bow = WeaponStyle::Ranged;
        let shot = book.slot(bow, "shot");
        assert!(shot.is_some() && book.slot(bow, "shot.hold").is_some());
        assert!(book.slot(bow, "shot.release").is_some());
        let mut shots = 0;
        for a in rules.class_spells("ranger") {
            if crate::fx::is_shot(a, true) {
                shots += 1;
                assert_eq!(book.ability(bow, a), shot, "{}", a.id);
                assert!(!crate::fx::is_shot(a, false), "only from a bow");
            }
        }
        assert!(shots >= 4, "the ranger's shots, the silencing one included");
    }

    #[test]
    fn every_class_has_every_slot_and_every_ability_a_clip() {
        let book = book();
        let rules = solvane_rules::test_rules();
        let mut missing = Vec::new();
        for class in rules.classes.values() {
            let style = class.weapon.style;
            let close = class.weapon.close.as_ref().map(|c| c.style);
            for slot in &book.required {
                if book.slot(style, slot).is_none() {
                    missing.push(format!("{} ({}): slot {slot}", class.id, style_key(style)));
                }
            }
            // A bow class's blades swing with their own style's clips.
            if close.is_some_and(|c| book.slot(c, "attack").is_none()) {
                missing.push(format!("{}: its close arms have no attack clips", class.id));
            }
            // Every class can be a game master: the GM's powers need a clip in its style too.
            for a in rules.class_spells(&class.id).chain(&rules.gm.abilities) {
                let style = crate::bodies::ability_style(style, close, a);
                match book.ability_slot(a) {
                    None => missing.push(format!("{}: ability {} matches no rule", class.id, a.id)),
                    Some(s) if book.slot(style, s).is_none() => missing.push(format!(
                        "{} ({}): ability {} plays {s}, which has no clip",
                        class.id,
                        style_key(style),
                        a.id
                    )),
                    _ => {}
                }
            }
        }
        assert!(missing.is_empty(), "{}", missing.join("\n"));
    }

    #[test]
    fn every_style_says_how_it_holds_its_weapons() {
        let book = book();
        for style in book.styles.keys() {
            assert!(book.holds.contains_key(style), "no holds for {style}");
        }
        assert_eq!(
            book.holds["two_hand"].main,
            Some(Hold {
                tilt: 20.0,
                second: true,
                ..Hold::default()
            })
        );
        assert!(book.holds["one_hand_shield"].off.is_some_and(|h| h.strap));
    }

    /// A halberd has moves and a hold of its own in anyone's hands, a sword
    /// those of the class.
    #[test]
    fn a_long_shaft_has_moves_of_its_own_in_anyones_hands() {
        let book = book();
        let rules = solvane_rules::test_rules();
        for (kind, way) in &book.in_hand {
            let bases: Vec<_> = rules.items.bases.iter().filter(|b| book.kind_of(b) == kind).collect();
            assert!(!bases.is_empty(), "no weapon is a {kind}");
            assert!(bases.iter().all(|b| b.slot == solvane_rules::items::Slot::TwoHand), "{kind}");
            assert!(way.iter().all(|s| book.styles.contains_key(s)), "{kind}: {way:?}");
            assert_eq!(&book.way(WeaponStyle::OneHandShield, Some(kind)), way);
            for slot in &book.required {
                assert!(book.slot_in(way, slot).is_some(), "{kind}: slot {slot}");
            }
        }
        assert!(book.in_hand.contains_key("polearm"));
        assert_eq!(book.way(WeaponStyle::TwoHand, Some("sword")), ["two_hand"]);
        let parts = book.parts_of(&["stand with a shaft".into(), "magic idle".into()]);
        assert_eq!(parts, ["1h block idle", "idle", "magic idle"]);
        let parts = book.parts_of(&["walk with two blades".into()]);
        assert_eq!(parts, ["1h block idle", "dagger knife idle", "walk"]);
    }

    /// Out of a fight no weapon is held out in front: every one that is stood,
    /// walked or run with is carried by an arm worked out for it, and a shaft
    /// that touches the ground says how far its foot is under the hand.
    #[test]
    fn every_weapon_is_carried_by_an_arm_of_its_own() {
        let book = book();
        let armed = book.styles.keys().filter(|s| *s != "unarmed");
        for style in armed {
            for slot in ["calm.idle", "calm.walk"] {
                let clip = book.slot_in(std::slice::from_ref(style), slot).unwrap_or_else(|| panic!("{style}: {slot}")).pick(0);
                let made = book.made.get(clip).unwrap_or_else(|| panic!("{style}: {clip}"));
                assert!(made.arm.is_none() && (made.right.is_some() || made.left.is_some()), "{clip}");
            }
        }
        for (name, made) in &book.made {
            for (side, carry) in [("r", &made.right), ("l", &made.left)] {
                let Some(carry) = carry else { continue };
                let shaft = book.hold_in(name, side).foot.is_some();
                assert!(shaft || carry.with == With::Shoulder, "{name}: how long is the shaft under the hand?");
            }
        }
    }

    /// Every Mixamo clip the book names is in the library.
    #[test]
    fn clips_exist_in_the_library() {
        let book = book();
        let pack = crate::bodies::clip_pack(solvane_base::repo::game());
        let files = crate::cliplib::open_files(
            &std::fs::read(&pack).expect("the clip pack is in the repo"),
        )
        .unwrap();
        let text = String::from_utf8(
            files
                .into_iter()
                .find(|(p, _)| p == crate::cliplib::INDEX)
                .expect("an index")
                .1,
        )
        .unwrap();
        let index: serde_json::Value = serde_json::from_str(&text).unwrap();
        let names: Vec<&str> = index["clips"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        let unknown: Vec<&str> = book
            .clip_names()
            .into_iter()
            // (`idle` and `walk` are the bodies' own.)
            .filter(|n| !n.starts_with("pack:") && !["idle", "walk"].contains(n) && !names.contains(n))
            .collect();
        assert!(unknown.is_empty(), "not in the library: {unknown:?}");
    }
}
