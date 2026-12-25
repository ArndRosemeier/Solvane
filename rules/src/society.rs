//! Factions, deities and character creation: `data/factions.json` and
//! `data/character.json` (GAPS FAC-01..07, PRG-11). Standing is a number;
//! the tiers are ranges of it. `Rules::starting_standing` and
//! `Rules::standing_changes` are the only places standing is made or moved.

use crate::data::Rank;
use crate::load::{LoadError, Rules};
use serde::{Deserialize, Serialize};
use solvane_base::standing::StandingGate;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FactionsFile {
    pub note: String,
    pub range: StandingRange,
    /// Highest first; a standing belongs to the first tier whose `min` it reaches.
    pub tiers: Vec<TierDef>,
    /// The number a tier name means when the data gives a tier (race matrix, `start`).
    pub start_value: BTreeMap<String, f32>,
    pub alliances: Vec<AllianceDef>,
    /// Capital id → its guard faction (the columns of 02 §5's matrix).
    pub capitals: BTreeMap<String, String>,
    /// Race → faction → tier name, for factions that have no `start`/`start_from`.
    pub race_start: BTreeMap<String, BTreeMap<String, String>>,
    pub class_mods: Vec<ClassMod>,
    /// Apply only to the named factions, after the race/class/deity sum.
    pub(crate) local_starts: Vec<LocalStart>,
    pub factions: Vec<FactionDef>,
    pub changes: Changes,
    pub triangle: Triangle,
    pub illusion: Illusion,
    pub diplomacy: Diplomacy,
    pub sneak_trade: SneakTrade,
    pub crossblood: CrossbloodFactions,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StandingRange {
    pub min: f32,
    pub max: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TierDef {
    pub id: String,
    pub name: String,
    pub min: f32,
    pub consider: String,
    /// Vendor prices and refusals live in `economy.json` price_mods.faction,
    /// keyed by these tier ids; trainers need `quests.json` trainers.faction.
    /// What the faction's guards and fighters do about a player of this
    /// standing when they see one.
    pub guards: Guards,
}

/// How a faction's armed people meet a player, by the player's standing
/// (`factions.json` tiers `guards`).
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Guards {
    /// They come to the player's help against their own foes.
    Aid,
    /// They let the player be.
    Ignore,
    /// They keep an eye on the player but do nothing.
    Watch,
    /// They warn the player off, and attack one who stays too close.
    Warn,
    /// They attack on sight.
    Attack,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AllianceDef {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClassMod {
    pub classes: Vec<String>,
    pub factions: BTreeMap<String, f32>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct LocalStart {
    race: String,
    classes: Vec<String>,
    deities: Vec<Option<String>>,
    /// Last 0.xxx release that used these original scores.
    through: u16,
    factions: BTreeMap<String, RevisedStart>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct RevisedStart {
    // Historical baseline, independent of later edits to class or deity data.
    original: f32,
    value: f32,
}

impl LocalStart {
    fn matches(&self, race: &str, class: &str, deity: Option<&str>) -> bool {
        self.race == race
            && self.classes.iter().any(|c| c == class)
            && self.deities.iter().any(|d| d.as_deref() == deity)
    }

    /// True if this start applies, even if every standing has since moved.
    pub(crate) fn update_original(&self, c: &mut crate::save::CharacterSave, release: u16) -> bool {
        if release > self.through || !self.matches(&c.people, &c.class, c.deity.as_deref()) {
            return false;
        }
        for (id, start) in &self.factions {
            if let Some(v) = c.standing.get_mut(id) {
                if *v == start.original {
                    *v = start.value;
                }
            }
        }
        true
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FactionDef {
    pub id: String,
    pub name: String,
    pub alliance: String,
    /// Zone, capital or dungeon id where it sits.
    pub seat: String,
    /// `city`, `temple`, `merchant`, `guild`, `order`, `raiders`, `cult`,
    /// `undead`, `monsters` or `endgame`.
    pub kind: String,
    pub allies: Vec<String>,
    pub enemies: Vec<String>,
    /// Every race starts with this faction as it starts with that one.
    #[serde(default)]
    pub start_from: Option<String>,
    /// Every race starts at this tier.
    #[serde(default)]
    pub start: Option<String>,
    /// Starting standing never goes below this (race, class and deity alone).
    #[serde(default)]
    pub start_floor: Option<f32>,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct LocalBounty {
    zones: Vec<String>,
    targets: Vec<String>,
    sponsors: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Changes {
    pub kill: BTreeMap<Rank, f32>,
    // Mutate only via data loading. Resolve through Rules::kill_standing.
    #[serde(default)]
    local_bounties: Vec<LocalBounty>,
    pub repeatable_turn_in: f32,
    pub ripple: Ripple,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ripple {
    #[serde(rename = "self")]
    pub own: f32,
    pub ally: f32,
    pub enemy: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Triangle {
    pub factions: Vec<String>,
    pub patron_gain: f32,
    pub losses: BTreeMap<String, BTreeMap<String, f32>>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Illusion {
    pub masks: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Diplomacy {
    pub bonus: f32,
    pub max_tier: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SneakTrade {
    pub from_tiers: Vec<String>,
    pub as_tier: String,
    pub max_distance: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CrossbloodFactions {
    pub second_homeland_bonus: f32,
    pub war_cap_tier: String,
    pub wayfarer_gain_pct: f32,
    pub note: String,
}

// ---------------------------------------------------------------------------
// character.json
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CharacterFile {
    pub note: String,
    pub deities: Vec<DeityDef>,
    pub class_deities: BTreeMap<String, ClassDeities>,
    pub grace: Grace,
    pub races: BTreeMap<String, RaceCreation>,
    pub crossblood: Note,
    pub appearance: Note,
    /// The shift the bible's "(Kill-on-Sight)" deity penalties stand for.
    pub kill_on_sight_shift: f32,
    pub start: Start,
}

/// Where a new character starts.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub level: u32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DeityDef {
    pub id: String,
    pub name: String,
    /// `light_order`, `wild_balance` or `shadow_ambition`.
    pub triad: String,
    pub faction_shifts: BTreeMap<String, f32>,
    /// Starting standing with these factions never goes below the value.
    #[serde(default)]
    pub floors: BTreeMap<String, f32>,
    /// The deity's questline id.
    pub quest: String,
    pub gear: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClassDeities {
    pub triads: Vec<String>,
    /// The class may worship no one.
    pub agnostic: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Grace {
    pub classes: Vec<String>,
    pub breaks_on: String,
    pub healing_done_pct: f32,
    pub mana_cost_pct: f32,
    pub penance_kills: u32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RaceCreation {
    pub height_m: [f32; 2],
    pub deities: Vec<String>,
    pub homeland: Vec<String>,
    pub classes: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Note {
    #[serde(default)]
    pub dominant_share: Option<f32>,
    pub note: String,
}

/// Something that moves standing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FactionEvent<'a> {
    /// The player killed a member of the faction.
    Kill(Rank),
    /// The player finished a quest for the faction (a size in `quests.json` rewards.faction).
    Quest(&'a str),
    /// One repeatable turn-in.
    TurnIn,
}

impl Rules {
    pub fn faction(&self, id: &str) -> Result<&FactionDef, LoadError> {
        self.factions
            .factions
            .iter()
            .find(|f| f.id == id)
            .ok_or_else(|| LoadError(format!("unknown faction `{id}`")))
    }

    /// Where the tier `id` begins. Data names its tiers in gates that
    /// [`Rules::check_gate`] has read.
    pub fn tier_min(&self, id: &str) -> f32 {
        let tier = self.factions.tiers.iter().find(|t| t.id == id);
        tier.unwrap_or_else(|| panic!("no standing tier `{id}`"))
            .min
    }

    /// Whether a gate in a data file names a faction and tiers there are.
    pub fn check_gate(&self, gate: &StandingGate) -> Result<(), LoadError> {
        self.faction(&gate.faction)?;
        for id in gate.tiers() {
            if !self.factions.tiers.iter().any(|t| t.id == *id) {
                return Err(LoadError(format!("unknown standing tier `{id}`")));
            }
        }
        Ok(())
    }

    /// The tier a standing falls in.
    pub fn tier_of(&self, standing: f32) -> &TierDef {
        let tiers = &self.factions.tiers;
        tiers
            .iter()
            .find(|t| standing >= t.min)
            // Validation guarantees the last tier's min is the range minimum.
            .unwrap_or(&tiers[tiers.len() - 1])
    }

    fn race_part(&self, race: &str, f: &FactionDef) -> Result<f32, LoadError> {
        if let Some(t) = &f.start {
            return Ok(self.factions.start_value[t]);
        }
        if let Some(src) = &f.start_from {
            return self.race_part(race, self.faction(src)?);
        }
        let tier = self
            .factions
            .race_start
            .get(race)
            .and_then(|m| m.get(&f.id))
            .ok_or_else(|| {
                LoadError(format!(
                    "factions.json: race_start has no {race} → {}",
                    f.id
                ))
            })?;
        Ok(self.factions.start_value[tier])
    }

    /// How `faction` sees a character of people `race` with `standing`
    /// while they look like people `shown` (Racial Illusion & Alliance):
    /// the race part of their standing is the shown people's (`factions.json`
    /// illusion), then the alliance's bonus, which never lifts standing past
    /// `diplomacy.max_tier` on its own.
    pub fn illusion_standing(
        &self,
        race: &str,
        shown: &str,
        faction: &str,
        standing: f32,
    ) -> Result<f32, LoadError> {
        let f = self.faction(faction)?;
        let v = standing - self.race_part(race, f)? + self.race_part(shown, f)?;
        let d = &self.factions.diplomacy;
        let tiers = &self.factions.tiers;
        let top = tiers
            .iter()
            .find(|t| t.id == d.max_tier)
            .ok_or_else(|| LoadError(format!("unknown tier `{}`", d.max_tier)))?;
        // The next tier up starts here: the bonus stops just below it.
        let cap = (tiers.iter())
            .filter(|t| t.min > top.min)
            .map(|t| t.min)
            .fold(self.factions.range.max + 1.0, f32::min)
            - 1.0;
        let v = if v >= cap { v } else { (v + d.bonus).min(cap) };
        Ok(v.clamp(self.factions.range.min, self.factions.range.max))
    }

    /// Standing a new character starts with: race (or the illusion's race),
    /// class and deity, clamped to the faction's and the deity's floors.
    pub fn starting_standing(
        &self,
        race: &str,
        class: &str,
        deity: Option<&str>,
        faction: &str,
    ) -> Result<f32, LoadError> {
        let f = self.faction(faction)?;
        let mut v = self.race_part(race, f)?;
        for m in &self.factions.class_mods {
            if m.classes.iter().any(|c| c == class) {
                v += m.factions.get(faction).copied().unwrap_or(0.0);
            }
        }
        let mut floor = f.start_floor.unwrap_or(self.factions.range.min);
        if let Some(d) = deity {
            let d = self
                .character
                .deities
                .iter()
                .find(|x| x.id == d)
                .ok_or_else(|| LoadError(format!("unknown deity `{d}`")))?;
            v += d.faction_shifts.get(faction).copied().unwrap_or(0.0);
            if let Some(fl) = d.floors.get(faction) {
                floor = floor.max(*fl);
            }
        }
        // Keep this out of race_part: start_from shares only a race's
        // base, never a particular class's agreement with the city.
        if let Some(start) = self
            .factions
            .local_starts
            .iter()
            .filter(|s| s.matches(race, class, deity))
            .find_map(|s| s.factions.get(faction))
        {
            v = start.value;
        }
        Ok(v.max(floor)
            .clamp(self.factions.range.min, self.factions.range.max))
    }

    /// Local sponsors recognise a kill at the enemy's home even if it has no
    /// faction. Never stack credit or override an existing diplomatic reaction.
    pub fn kill_standing(
        &self,
        faction: Option<&str>,
        rank: Rank,
        creature: &str,
        zone: &str,
    ) -> Result<Vec<(String, f32)>, LoadError> {
        let mut changes = match faction {
            Some(id) => self.standing_changes(id, FactionEvent::Kill(rank))?,
            None => Vec::new(),
        };
        let ch = &self.factions.changes;
        for bounty in &ch.local_bounties {
            if bounty.zones.iter().any(|id| id == zone)
                && bounty.targets.iter().any(|id| id == creature)
            {
                for sponsor in &bounty.sponsors {
                    if !changes.iter().any(|(id, _)| id == sponsor) {
                        changes.push((sponsor.clone(), -ch.kill[&rank] * ch.ripple.enemy));
                    }
                }
            }
        }
        Ok(changes)
    }

    /// Every standing change one event causes, faction by faction.
    pub fn standing_changes(
        &self,
        faction: &str,
        ev: FactionEvent,
    ) -> Result<Vec<(String, f32)>, LoadError> {
        let f = self.faction(faction)?;
        let ch = &self.factions.changes;
        let tri = &self.factions.triangle;
        if tri.factions.iter().any(|t| t == faction) {
            // The Frozen Crown triangle has its own numbers instead of ripples.
            let sign = match ev {
                FactionEvent::Kill(_) => -1.0,
                _ => 1.0,
            };
            let mut out = vec![(faction.to_string(), sign * tri.patron_gain)];
            for (other, loss) in &tri.losses[faction] {
                out.push((other.clone(), sign * loss));
            }
            return Ok(out);
        }
        let (amount, sign) = match ev {
            FactionEvent::Kill(rank) => (ch.kill[&rank], -1.0),
            FactionEvent::Quest(size) => (
                *self.quests.rewards.faction.get(size).ok_or_else(|| {
                    LoadError(format!("quests.json: rewards.faction has no `{size}`"))
                })? as f32,
                1.0,
            ),
            FactionEvent::TurnIn => (ch.repeatable_turn_in, 1.0),
        };
        let mut out = vec![(f.id.clone(), sign * amount * ch.ripple.own)];
        for a in &f.allies {
            out.push((a.clone(), sign * amount * ch.ripple.ally));
        }
        for e in &f.enemies {
            out.push((e.clone(), sign * amount * ch.ripple.enemy));
        }
        Ok(out)
    }

    pub(crate) fn validate_society(&self) -> Result<(), LoadError> {
        let fx = &self.factions;
        let e = |m: String| Err(LoadError(format!("factions.json: {m}")));
        for bounty in &fx.changes.local_bounties {
            for id in &bounty.zones {
                if !self.bestiary.zones.iter().any(|zone| &zone.id == id) {
                    return e(format!("unknown bounty zone {id}"));
                }
            }
            for id in &bounty.targets {
                if self.creature(id).is_err() && self.boss(id).is_err() {
                    return e(format!("unknown bounty target {id}"));
                }
            }
            for id in &bounty.sponsors {
                self.faction(id)?;
            }
        }
        if fx.tiers.is_empty() || fx.tiers.windows(2).any(|w| w[0].min <= w[1].min) {
            return e("tiers must be listed highest first with falling `min`".into());
        }
        if fx.tiers[fx.tiers.len() - 1].min > fx.range.min {
            return e("the last tier must reach range.min".into());
        }
        let tier_ids: Vec<&str> = fx.tiers.iter().map(|t| t.id.as_str()).collect();
        for (t, v) in &fx.start_value {
            let Some(_) = tier_ids.iter().find(|x| **x == t) else {
                return e(format!("start_value names unknown tier `{t}`"));
            };
            if self.tier_of(*v).id != *t {
                return e(format!("start_value {t} = {v} is not inside tier {t}"));
            }
        }
        for t in &tier_ids {
            if !fx.start_value.contains_key(*t) {
                return e(format!("start_value needs tier `{t}`"));
            }
            if !self.economy.price_mods.faction.contains_key(*t) {
                return e(format!(
                    "tier `{t}` has no vendor price in economy.json price_mods.faction"
                ));
            }
        }
        if self.economy.price_mods.faction.len() != tier_ids.len() {
            return e("economy.json price_mods.faction must list exactly the faction tiers".into());
        }
        let ids: std::collections::BTreeSet<&str> =
            fx.factions.iter().map(|f| f.id.as_str()).collect();
        if ids.len() != fx.factions.len() {
            return e("duplicate faction id".into());
        }
        let alliances: Vec<&str> = fx.alliances.iter().map(|a| a.id.as_str()).collect();
        let known = |id: &str, what: &str| -> Result<(), LoadError> {
            if ids.contains(id) {
                Ok(())
            } else {
                Err(LoadError(format!(
                    "factions.json: {what} names unknown faction `{id}`"
                )))
            }
        };
        for f in &fx.factions {
            if !alliances.contains(&f.alliance.as_str()) {
                return e(format!(
                    "faction `{}` has unknown alliance `{}`",
                    f.id, f.alliance
                ));
            }
            for x in f.allies.iter().chain(&f.enemies) {
                known(x, &format!("faction `{}`", f.id))?;
                if x == &f.id {
                    return e(format!("faction `{}` lists itself as ally or enemy", f.id));
                }
            }
            if let Some(s) = &f.start_from {
                known(s, &format!("faction `{}` start_from", f.id))?;
            }
            if let Some(t) = &f.start {
                if !tier_ids.contains(&t.as_str()) {
                    return e(format!("faction `{}` starts at unknown tier `{t}`", f.id));
                }
            }
            if f.start.is_some() && f.start_from.is_some() {
                return e(format!("faction `{}` has both start and start_from", f.id));
            }
            for race in self.races.keys() {
                self.race_part(race, f)?;
            }
        }
        for (cap, fid) in &fx.capitals {
            known(fid, &format!("capital `{cap}`"))?;
        }
        for (race, m) in &fx.race_start {
            if !self.races.contains_key(race) {
                return e(format!("race_start has unknown race `{race}`"));
            }
            for (fid, t) in m {
                known(fid, &format!("race_start.{race}"))?;
                if !tier_ids.contains(&t.as_str()) {
                    return e(format!("race_start.{race}.{fid} is unknown tier `{t}`"));
                }
            }
        }
        for m in &fx.class_mods {
            for c in &m.classes {
                if !self.classes.contains_key(c) {
                    return e(format!("class_mods names unknown class `{c}`"));
                }
            }
            for f in m.factions.keys() {
                known(f, "class_mods")?;
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for s in &fx.local_starts {
            if s.classes.is_empty() || s.deities.is_empty() || s.factions.is_empty() {
                return e("local_starts: empty class, deity or faction list".into());
            }
            for class in &s.classes {
                if !self.classes_of(&s.race)?.contains(class) {
                    return e(format!("local_starts: {} cannot be {}", s.race, class));
                }
                let allowed = self.deities_of(&s.race, class)?;
                for d in &s.deities {
                    if !allowed.contains(d) {
                        return e(format!(
                            "local_starts: invalid deity {d:?} for {} {}",
                            s.race, class
                        ));
                    }
                    for (id, start) in &s.factions {
                        known(id, "local_starts")?;
                        if !seen.insert((&s.race, class, d, id)) {
                            return e(format!(
                                "local_starts: duplicate starting standing for {id}"
                            ));
                        }
                        for v in [start.original, start.value] {
                            if !(fx.range.min..=fx.range.max).contains(&v) {
                                return e(format!(
                                    "local_starts: {id} standing {v} outside faction range"
                                ));
                            }
                        }
                    }
                }
            }
        }
        for r in [
            Rank::Minion,
            Rank::Standard,
            Rank::Veteran,
            Rank::Boss,
            Rank::Sovereign,
        ] {
            if !fx.changes.kill.contains_key(&r) {
                return e(format!("changes.kill needs {r:?}"));
            }
        }
        let tri = &fx.triangle;
        for t in &tri.factions {
            known(t, "triangle")?;
            let l = tri
                .losses
                .get(t)
                .ok_or_else(|| LoadError(format!("factions.json: triangle.losses needs `{t}`")))?;
            let others: Vec<&String> = tri.factions.iter().filter(|x| *x != t).collect();
            if l.len() != others.len() || others.iter().any(|o| !l.contains_key(*o)) {
                return e(format!(
                    "triangle.losses.{t} must name exactly the other two powers"
                ));
            }
        }
        for t in fx.sneak_trade.from_tiers.iter().chain([
            &self.quests.trainers.faction,
            &fx.sneak_trade.as_tier,
            &fx.diplomacy.max_tier,
            &fx.crossblood.war_cap_tier,
        ]) {
            if !tier_ids.contains(&t.as_str()) {
                return e(format!("unknown tier `{t}`"));
            }
        }

        // character.json
        let ch = &self.character;
        let ce = |m: String| Err(LoadError(format!("character.json: {m}")));
        let triads = ["light_order", "wild_balance", "shadow_ambition"];
        for d in &ch.deities {
            if !triads.contains(&d.triad.as_str()) {
                return ce(format!("deity `{}` has unknown triad `{}`", d.id, d.triad));
            }
            for f in d.faction_shifts.keys().chain(d.floors.keys()) {
                if !ids.contains(f.as_str()) {
                    return ce(format!("deity `{}` names unknown faction `{f}`", d.id));
                }
            }
        }
        for c in self.classes.keys() {
            let Some(cd) = ch.class_deities.get(c) else {
                return ce(format!("class_deities needs `{c}`"));
            };
            if cd.triads.iter().any(|t| !triads.contains(&t.as_str())) {
                return ce(format!("class_deities.{c} has an unknown triad"));
            }
        }
        for c in &ch.grace.classes {
            if !self.classes.contains_key(c) {
                return ce(format!("grace names unknown class `{c}`"));
            }
        }
        for r in self.races.keys() {
            let Some(rc) = ch.races.get(r) else {
                return ce(format!("races needs `{r}`"));
            };
            if !(rc.height_m[0] > 0.0 && rc.height_m[0] < rc.height_m[1]) {
                return ce(format!(
                    "races.{r}.height_m must be a rising pair of positive metres"
                ));
            }
            for h in &rc.homeland {
                if !fx.capitals.contains_key(h) {
                    return ce(format!(
                        "races.{r} homeland `{h}` is not a capital in factions.json"
                    ));
                }
            }
            for c in &rc.classes {
                let Some(cd) = ch.class_deities.get(c) else {
                    return ce(format!("races.{r} has unknown class `{c}`"));
                };
                let ok = rc.deities.iter().any(|d| {
                    ch.deities
                        .iter()
                        .find(|x| &x.id == d)
                        .is_some_and(|x| cd.triads.contains(&x.triad))
                });
                if !ok && !cd.agnostic {
                    return ce(format!("a {r} {c} would have no deity to choose"));
                }
            }
            for d in &rc.deities {
                if !ch.deities.iter().any(|x| &x.id == d) {
                    return ce(format!("races.{r} names unknown deity `{d}`"));
                }
            }
        }
        Ok(())
    }
}
