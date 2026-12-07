//! Endgame access and planes (`data/endgame.json`, GAPS END-01..04) and the
//! controls and HUD (`data/ui.json`, GAPS UI-01..05). The game reads these;
//! the rules only check that every reference resolves.

use crate::data::Rank;
use crate::load::{LoadError, Rules};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SealDef {
    pub id: String,
    pub name: String,
    /// `None` when any of `bosses` may give it, wherever they live.
    pub dungeon: Option<String>,
    /// Killing any one of these (bestiary ids) earns the seal.
    pub bosses: Vec<String>,
    /// The quest item the boss drops for it, if it has a name of its own.
    pub reagent: Option<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct KeyExtra {
    pub faction: String,
    pub tier: String,
    pub star_ash_shards: u32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Access {
    pub item: String,
    pub personal: bool,
    pub seals: Vec<SealDef>,
    pub extra: KeyExtra,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tether {
    pub anchor: String,
    pub party_max: u32,
    pub companions_get: Vec<String>,
    pub companions_lose_on: String,
    pub pull_out_s: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlaneTier {
    pub tier: u32,
    pub name: String,
    pub realms: Vec<String>,
    /// Ships in v1.0.
    pub v1: bool,
    pub entry: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Planes {
    pub level: u32,
    pub tiers: Vec<PlaneTier>,
    pub ranks_by_tier: BTreeMap<String, Vec<Rank>>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Renown {
    pub per_title: f64,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TitleDef {
    pub id: String,
    pub name: String,
    pub deed: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Capstones {
    pub tier: String,
    pub reward: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PostCap {
    pub xp_at_cap: String,
    pub renown: Renown,
    pub titles: Vec<TitleDef>,
    pub faction_capstones: Capstones,
    pub over_power: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EndgameFile {
    pub note: String,
    pub access: Access,
    pub tether: Tether,
    pub planes: Planes,
    pub post_cap: PostCap,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hotbars {
    pub bars: u32,
    pub slots: u32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Controls {
    /// Key layout for keyboard and mouse; free-form, read by the game's input layer.
    pub keyboard_mouse: Value,
    pub controller: Value,
    pub hotbars: Hotbars,
    pub rebinding: bool,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HudElement {
    pub id: String,
    #[serde(rename = "where")]
    pub place: String,
    pub default: bool,
    #[serde(default)]
    pub shows: Vec<String>,
    #[serde(default)]
    pub co_op_only: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hud {
    pub elements: Vec<HudElement>,
    pub hide_out_of_combat: Vec<String>,
    pub note: String,
}

/// Damage and healing numbers that rise from whoever was hit or healed
/// (Arnd, 2026-12-07). How they look is in the game's UI skin.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FloatingNumbers {
    /// Seconds a number lives.
    pub life_s: f32,
    /// Metres it rises in that time.
    pub rise_m: f32,
    pub max_on_screen: u32,
    /// A short name of what did it under the number ("Smite", "Attack").
    pub cause: bool,
    /// Longer names are cut at a word.
    pub cause_max_chars: u32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DamageFeedback {
    /// "on" or "off".
    pub floating_numbers: String,
    pub numbers: FloatingNumbers,
    pub combat_log: bool,
    pub hit_feedback: Vec<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MapRules {
    pub reveal: String,
    pub explore_radius_m: f32,
    pub player_position: bool,
    pub party_positions: bool,
    pub quest_pins: bool,
    pub player_notes: bool,
    pub style: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ThreatTell {
    /// Fraction of the switch threshold (`combat.json` threat_flip_*) at which the rim shows.
    pub warn_at: f32,
    pub of: String,
    pub rim: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiFile {
    pub note: String,
    pub controls: Controls,
    pub hud: Hud,
    pub damage_feedback: DamageFeedback,
    pub map: MapRules,
    pub threat: ThreatTell,
}

impl Rules {
    /// Threat at which `ui.json` rims a party member: `warn_at` of the
    /// threshold that makes the mob switch (melee or ranged).
    pub fn threat_warning(&self, current_target_threat: f32, ranged: bool) -> f32 {
        let flip = if ranged {
            self.combat.threat_flip_ranged
        } else {
            self.combat.threat_flip_melee
        };
        current_target_threat * flip * self.ui.threat.warn_at
    }

    pub(crate) fn validate_endgame_ui(&self) -> Result<(), LoadError> {
        let e = |m: String| Err(LoadError(m));
        let a = &self.endgame.access;
        let mut seen = BTreeSet::new();
        for s in &a.seals {
            if !seen.insert(s.id.as_str()) || s.bosses.is_empty() {
                return e(format!(
                    "endgame.json: seal `{}` repeated or without bosses",
                    s.id
                ));
            }
            for b in &s.bosses {
                let bd = self
                    .boss(b)
                    .map_err(|x| LoadError(format!("endgame.json seal `{}`: {}", s.id, x.0)))?;
                if s.dungeon.is_some() && bd.dungeon != s.dungeon {
                    return e(format!(
                        "endgame.json: seal `{}` boss `{b}` is not in its dungeon",
                        s.id
                    ));
                }
            }
        }
        self.faction(&a.extra.faction)?;
        let tiers: BTreeSet<&str> = self.factions.tiers.iter().map(|t| t.id.as_str()).collect();
        for t in [&a.extra.tier, &self.endgame.post_cap.faction_capstones.tier] {
            if !tiers.contains(t.as_str()) {
                return e(format!("endgame.json: unknown faction tier `{t}`"));
            }
        }
        let p = &self.endgame.planes;
        if p.level != self.progression.level_cap {
            return e(format!(
                "endgame.json: planes.level {} is not the level cap",
                p.level
            ));
        }
        for t in &p.tiers {
            if !p.ranks_by_tier.contains_key(&t.tier.to_string()) {
                return e(format!("endgame.json: planes tier {} has no ranks", t.tier));
            }
        }
        if p.ranks_by_tier.len() != p.tiers.len() {
            return e("endgame.json: ranks_by_tier names a tier that does not exist".into());
        }
        if self.endgame.tether.party_max != self.session.party.max_players {
            return e("endgame.json: tether.party_max must equal session.json max_players".into());
        }
        let u = &self.ui;
        if !(0.0..1.0).contains(&u.threat.warn_at) || u.threat.warn_at <= 0.0 {
            return e("ui.json: threat.warn_at must be in (0, 1)".into());
        }
        let n = &u.damage_feedback.numbers;
        if !["on", "off"].contains(&u.damage_feedback.floating_numbers.as_str()) {
            return e("ui.json: damage_feedback.floating_numbers must be on or off".into());
        }
        if !(n.life_s > 0.0 && n.rise_m >= 0.0 && n.max_on_screen >= 1 && n.cause_max_chars >= 3) {
            return e(
                "ui.json: damage_feedback.numbers has a bad life, rise, count or length".into(),
            );
        }
        let slots = (u.controls.hotbars.bars * u.controls.hotbars.slots) as usize;
        for (id, c) in &self.classes {
            if c.abilities.len() > slots {
                return e(format!(
                    "ui.json: class `{id}` has {} abilities, more than {slots} hotbar slots",
                    c.abilities.len()
                ));
            }
        }
        let kinds = [
            "travel",
            "tracking",
            "summon_food",
            "mount",
            "diplomacy",
            "buff",
        ];
        for (id, c) in &self.classes {
            for ut in &c.utilities {
                if (ut.kind == "buff") != ut.status.is_some() {
                    return e(format!(
                        "classes/{id}.json: utility `{}`: a buff needs a status and only a buff has one",
                        ut.id
                    ));
                }
                if let Some(st) = &ut.status {
                    for t in &st.tags {
                        if t != "buff" && !self.world.utility_tags.contains_key(t) {
                            return e(format!(
                                "classes/{id}.json: utility `{}` uses tag `{t}`, which world.json utility_tags does not define",
                                ut.id
                            ));
                        }
                    }
                }
                let ok = kinds.contains(&ut.kind.as_str())
                    && ut.level >= 1
                    && ut.level <= self.progression.level_cap
                    && (ut.kind != "mount"
                        || self
                            .world
                            .mounts
                            .list
                            .iter()
                            .any(|m| Some(&m.id) == ut.uses.as_ref()));
                if !ok {
                    return e(format!(
                        "classes/{id}.json: utility `{}` has a bad kind, level or mount",
                        ut.id
                    ));
                }
            }
        }
        let pr = &self.mobs.pet_rules;
        for p in &self.mobs.pets {
            let mut last = 0;
            for st in &p.palettes {
                if st.level <= last || !pr.palettes.contains(&st.palette) {
                    return e(format!("mobs.json pet `{}`: palettes must rise in level and use pet_rules.palettes", p.id));
                }
                last = st.level;
            }
        }
        let ids: BTreeSet<&str> = u.hud.elements.iter().map(|h| h.id.as_str()).collect();
        for h in &u.hud.hide_out_of_combat {
            if !ids.contains(h.as_str()) {
                return e(format!(
                    "ui.json: hide_out_of_combat names unknown element `{h}`"
                ));
            }
        }
        Ok(())
    }
}
