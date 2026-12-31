//! Endgame access and planes (`data/endgame.json`, GAPS END-01..04) and the
//! controls and HUD (`data/ui.json`, GAPS UI-01..05). The game reads these;
//! the rules only check that every reference resolves.

use solvane_base::srgb::Srgb;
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
    /// When the story tells where it is, and in which words. Without one
    /// nobody in the world knows yet.
    #[serde(default)]
    pub lead: Option<SealLead>,
    pub note: String,
}

/// What the journal's key page says of a piece not yet found, once `quest`
/// (`quests.json`) is under way or done.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SealLead {
    pub quest: String,
    pub text: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Access {
    pub item: String,
    pub personal: bool,
    /// The quest that opens the story of the key.
    pub story: String,
    pub seals: Vec<SealDef>,
    /// The quest that makes one key of the four pieces, and leaves it with
    /// the character for good ([`crate::quests::Keepsake::LoomKey`]).
    pub forged_by: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tether {
    pub anchor: String,
    pub party_max: u32,
    pub companions_get: Vec<String>,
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
    /// Action id to (display label, physical key name).
    pub keyboard_mouse: BTreeMap<String, (String, String)>,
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
    /// A hit says what resistance took off it ("40 resisted") or what a
    /// weakness added ("+20 weakness") once that is at least this share of
    /// the blow before it (Arnd, 2026-12-19: so a light hit doesn't look
    /// like a bug). A blow resisted whole says "Resisted".
    pub resisted_min_share: f32,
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

/// The sign on the unit the player has targeted (Arnd, 2026-12-11): a ring
/// on the ground under its feet and a chevron over its nameplate.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TargetRing {
    /// Times the body's radius.
    pub scale: f32,
    pub min_m: f32,
    pub max_m: f32,
    /// Emission in linear light (bloom starts near 1).
    pub glow: f32,
    pub opacity: f32,
    /// How far up and down the ring reaches onto the ground (slopes, steps).
    pub depth_m: f32,
}

/// A party member's target: a thinner dashed ring.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PartyRing {
    pub scale: f32,
    pub glow: f32,
    pub opacity: f32,
}

/// The chevron over the target's nameplate, in HUD design units.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TargetChevron {
    pub size: f32,
    /// Above the nameplate's foot.
    pub lift: f32,
    pub bob: f32,
    pub bob_hz: f32,
}

/// Colours of the sign by the unit's stance to the player ("#rrggbb", sRGB).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StanceColors {
    pub hostile: Srgb,
    pub wary: Srgb,
    pub calm: Srgb,
    pub friend: Srgb,
    /// A party member's target.
    pub party: Srgb,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TargetMarker {
    pub ring: TargetRing,
    pub party_ring: PartyRing,
    pub chevron: TargetChevron,
    pub colors: StanceColors,
    pub note: String,
}

/// Debuffs and damage over time on the target, in a row under its health
/// bar (Arnd, 2026-12-14). Each shows the icon of the ability that put it
/// on; a mob's own (no class icon) shows the first `icons` entry whose tag
/// it carries, else `fallback`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TargetDebuffs {
    /// The most shown; the viewer's own come first.
    pub max: u32,
    /// Design units between two icons.
    pub spacing: f32,
    /// Design units under the frame's anchor.
    pub below: f32,
    /// `[tag, icon id]` in order; icons are `status/<id>` ability icons.
    pub icons: Vec<[String; 2]>,
    pub fallback: String,
    pub note: String,
}

impl TargetDebuffs {
    fn validate(&self) -> Result<(), LoadError> {
        if self.max == 0 || self.spacing <= 0.0 || self.below <= 0.0 || self.fallback.is_empty() {
            let m = "ui.json: target_debuffs has a bad max, spacing, below or fallback";
            return Err(LoadError(m.into()));
        }
        Ok(())
    }

    /// The status icon id for a status with these tags.
    pub fn icon_for<'a>(&'a self, tags: &[String]) -> &'a str {
        self.icons
            .iter()
            .find(|[tag, _]| tags.iter().any(|t| t == tag))
            .map_or(self.fallback.as_str(), |[_, icon]| icon.as_str())
    }
}

/// How one mob rank looks on its name (`ui.json` `rank_names`): the
/// name's colour is its level, the letters' look its rank.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RankName {
    /// Said in the target's subtitle ("" for none).
    pub word: String,
    /// Times the name size.
    pub scale: f32,
    pub bold: bool,
    pub italic: bool,
    /// The edge round the letters, or none.
    pub edge: Option<Srgb>,
    /// Edge and glow width in points at a 14 point name.
    pub edge_width: f32,
    pub glow: f32,
}

/// A mob's rank on its name (Arnd, 2026-12-16).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RankNames {
    pub minion: RankName,
    pub standard: RankName,
    pub veteran: RankName,
    pub boss: RankName,
    pub sovereign: RankName,
    pub note: String,
}

impl RankNames {
    pub fn of(&self, rank: Rank) -> &RankName {
        match rank {
            Rank::Minion => &self.minion,
            Rank::Standard => &self.standard,
            Rank::Veteran => &self.veteran,
            Rank::Boss => &self.boss,
            Rank::Sovereign => &self.sovereign,
        }
    }

    fn validate(&self) -> Result<(), LoadError> {
        for (name, r) in self.all() {
            let sized = r.scale > 0.0 && r.scale.is_finite();
            let widths = r.edge_width >= 0.0 && r.glow >= 0.0;
            if !(sized && widths && r.edge_width.is_finite() && r.glow.is_finite()) {
                return Err(LoadError(format!(
                    "ui.json: rank_names.{name} needs scale > 0, edge_width and glow >= 0"
                )));
            }
        }
        Ok(())
    }

    fn all(&self) -> [(&'static str, &RankName); 5] {
        [
            ("minion", &self.minion),
            ("standard", &self.standard),
            ("veteran", &self.veteran),
            ("boss", &self.boss),
            ("sovereign", &self.sovereign),
        ]
    }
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
    pub target_marker: TargetMarker,
    pub target_debuffs: TargetDebuffs,
    pub rank_names: RankNames,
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

    /// The training dummy (`mobs.json`): health, a resistance below whole and
    /// a chant that takes time (the ability sweep interrupts it).
    pub(crate) fn validate_training_dummy(&self) -> Result<(), LoadError> {
        let td = &self.mobs.training_dummy;
        if let Some(id) = self.mobs.sources.kinds.iter().find(|(_, s)| s.hp <= 0.0).map(|(id, _)| id) {
            return Err(LoadError(format!("mobs.json sources: {id} needs hp above 0")));
        }
        if td.hp > 0.0 && (0.0..1.0).contains(&td.resist) && td.chant.cast > 0.0 {
            return Ok(());
        }
        Err(LoadError(
            "mobs.json training_dummy: needs hp above 0, resist in 0..1 and a chant with a cast time"
                .to_string(),
        ))
    }

    fn validate_utilities(&self) -> Result<(), LoadError> {
        let e = |m: String| Err(LoadError(m));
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
                let carries = ut.kind == "buff" || ut.kind == "summon_food";
                if carries != ut.status.is_some() || ut.cast < 0.0 {
                    return e(format!(
                        "classes/{id}.json: utility `{}`: a buff or conjured food needs a status, nothing else has one, and a cast time is never negative",
                        ut.id
                    ));
                }
                if let Some(st) = ut.status.as_ref().filter(|_| ut.kind == "buff") {
                    if let Some(show) = &st.pastime {
                        if !show.valid() || st.group.as_deref() != Some("pastime") || ut.party {
                            return e(format!("classes/{id}.json: invalid personal pastime {}", ut.id));
                        }
                    }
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
        Ok(())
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
        let tiers: BTreeSet<&str> = self.factions.tiers.iter().map(|t| t.id.as_str()).collect();
        let t = &self.endgame.post_cap.faction_capstones.tier;
        if !tiers.contains(t.as_str()) {
            return e(format!("endgame.json: unknown faction tier `{t}`"));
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
        let tm = &u.target_marker;
        let r = &tm.ring;
        if !(r.scale > 0.0
            && r.min_m > 0.0
            && r.max_m >= r.min_m
            && r.glow >= 0.0
            && (0.0..=1.0).contains(&r.opacity)
            && r.depth_m > 0.0
            && tm.party_ring.scale > 0.0
            && tm.party_ring.glow >= 0.0
            && (0.0..=1.0).contains(&tm.party_ring.opacity)
            && tm.chevron.size > 0.0)
        {
            return e("ui.json: target_marker has a bad ring, party ring or chevron".into());
        }
        u.target_debuffs.validate()?;
        u.rank_names.validate()?;
        // These dimensions also define the serialized character save layout.
        // Incompatible data must never silently change the meaning of a save.
        let bars = &u.controls.hotbars;
        if bars.bars as usize != crate::bars::BARS || bars.slots as usize != crate::bars::SLOTS {
            return e("ui.json: hotbar dimensions disagree with the save format".into());
        }
        let slots = crate::bars::BARS * crate::bars::SLOTS;
        for (id, c) in &self.classes {
            // Only the starting loadout must fit. ActionBars::settle leaves
            // later overflow in the book for the player to place manually.
            let initial = c.abilities.iter()
                .filter(|a| a.level <= self.character.start.level)
                .count();
            if initial > slots {
                return e(format!(
                    "ui.json: class `{id}` starts with {initial} abilities, more than {slots} hotbar slots"
                ));
            }
        }
        self.validate_utilities()?;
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
