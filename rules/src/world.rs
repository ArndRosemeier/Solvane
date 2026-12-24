//! The world's own rules: `data/world.json` (GAPS WLD-01..12, CLS-10).
//! The clock, Star-Ash nights, movement speed and falls are computed here
//! and nowhere else.

use crate::data::StatusDef;
use crate::load::{LoadError, Rules};
use crate::rng::{name_hash, Rng};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorldFile {
    pub note: String,
    pub partition: Partition,
    pub clock: Clock,
    pub movement: Movement,
    pub mounts: Mounts,
    pub travel: Travel,
    pub bind: Bind,
    pub dungeonometer: Dungeonometer,
    pub star_ash: StarAsh,
    pub statuses: BTreeMap<String, StatusDef>,
    pub exposure: Exposure,
    pub magic_places: MagicPlaces,
    pub size: Size,
    pub vision: Vision,
    /// What each world tag a utility spell puts on a character means
    /// (levitate, invisible, water_breathing...): tag → rule, for the game to read.
    pub utility_tags: BTreeMap<String, String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Partition {
    pub model: String,
    pub continents: Vec<String>,
    pub links: Vec<Link>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub by: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    /// Real seconds in one Solvanic day.
    pub day_s: f64,
    pub phases: Vec<Phase>,
    pub year_days: u32,
    pub season_days: u32,
    pub seasons: bool,
    pub start: Date,
    pub runs: String,
    pub crown_tide: CrownTideClock,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    pub id: String,
    pub s: f64,
    /// The hours of the sky this phase runs through, from and to (the
    /// second may pass 24: night runs on into the next morning). The sun
    /// moves evenly within a phase, so a short dawn moves it faster.
    pub hours: [f64; 2],
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Date {
    pub year: u32,
    pub day: u32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CrownTideClock {
    pub every_days: u32,
    pub nights: u32,
    pub first_day: u32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Movement {
    pub run: String,
    pub walk_mult: f32,
    pub sprint_mult: f32,
    pub sprint_cost_per_s: f32,
    pub swim_mult: f32,
    /// Climbing speed as a share of running speed.
    pub climb_mult: f32,
    pub breath_s: f32,
    pub drown_pct_per_tick: f32,
    pub drown_tick_s: f32,
    /// What standing in lava costs every `lava_tick_s`, a share of the most health.
    pub lava_pct_per_tick: f32,
    pub lava_tick_s: f32,
    pub jump_m: f32,
    pub fall: Fall,
    pub climb: ClimbSlip,
    pub speed_rule: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fall {
    /// A drop up to this height does no harm.
    pub safe_m: f32,
    /// Share of max health per metre beyond `safe_m`.
    pub pct_per_m: f32,
    /// Below `lethal_m` a fall takes at most this share of max health, and
    /// never the last point of health.
    pub most_pct: f32,
    /// A drop this high (plus any extra safe metres) kills.
    pub lethal_m: f32,
    /// Safe metres added by the class skill `safe_fall` at 1.
    pub safe_fall_m: f32,
}

/// How often a climber slips (Arnd, 2026-12-15: a chance to drop that never
/// goes away and depends on the class; no stamina, nothing to grind).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClimbSlip {
    /// Chance per metre on a wall at climbing skill 0.
    pub slip_most_per_m: f32,
    /// Chance per metre at skill 1 and above: never 0.
    pub slip_least_per_m: f32,
    /// The most skill DEX adds.
    pub dex_most: f32,
    /// DEX above the baseline that gives all of `dex_most`, as a + b·level.
    pub dex_full: [f32; 2],
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mounts {
    pub from_level: u32,
    pub list: Vec<MountDef>,
    pub dismount: Dismount,
    pub indoors: bool,
    pub hitch_posts: String,
    pub tack_slot: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MountDef {
    pub id: String,
    pub name: String,
    /// Run speed bonus at a gallop (0.5 = +50%).
    pub speed: f32,
    pub daze_resist: f32,
    /// `vendor`, `crafted`, `quest:<id>`, `faction:<id>>=<tier>` or `class:<id>` (a class utility summons it).
    pub get: String,
    #[serde(default)]
    pub seats: Option<u32>,
    #[serde(default)]
    pub glide: Option<f32>,
    #[serde(default)]
    pub fall_damage_pct: Option<f32>,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dismount {
    pub on_hit_chance: f32,
    pub daze_s: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Travel {
    pub galleon: Galleon,
    pub way_spires: Network,
    pub star_circles: Network,
    pub safe_spots: String,
    pub safe_spot_note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Galleon {
    pub departure_every_s: f32,
    pub voyage_s: [f32; 2],
    pub skip: String,
    pub skip_speed: f32,
    pub routes: Vec<Route>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub id: String,
    pub ports: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Network {
    pub nodes: Vec<String>,
    #[serde(default)]
    pub broken: Vec<String>,
    pub attune: String,
    pub channel_s: f32,
    pub party: bool,
    #[serde(default)]
    pub stone_faction: Option<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bind {
    pub points: u32,
    pub self_anywhere: Vec<String>,
    pub bind_others_at: Vec<String>,
    pub binders: Vec<String>,
    pub npc_binders: Vec<String>,
    pub forbidden: Vec<String>,
    /// Every character's home stone: a portal home to the bind point.
    pub home_stone: HomeStone,
    pub note: String,
}

/// Tivik's device: used before a picture in the cellars of the Grand
/// Athenaeum, it opens a doorway to the dungeon in the picture.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dungeonometer {
    /// How long the doorway stays open (seconds).
    pub open_s: f32,
    /// How near the picture its bearer stands (metres, on the floor).
    pub reach_m: f32,
    pub note: String,
}

/// The home stone every character carries in its own reserved slot: used,
/// it opens a doorway from in front of its bearer to their bind point.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HomeStone {
    /// How long the doorway stays open (seconds).
    pub open_s: f32,
    /// How long the stone rests after use before it opens another (seconds,
    /// real time: it rests while the character is away too).
    pub rest_s: f32,
    /// A bind point this near (metres) is "here": no doorway to it.
    pub here_m: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StarAsh {
    pub warning_s: f32,
    pub ashfall: Ashfall,
    pub squall: Squall,
    pub crown_tide: CrownTide,
    pub clear_night_chance: BTreeMap<String, f32>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ashfall {
    pub chance_per_clear_night: f32,
    pub duration_s: [f32; 2],
    pub crown_tide: bool,
    pub effects: Vec<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Squall {
    pub chance_per_night: f32,
    pub crown_tide: bool,
    pub duration_s: [f32; 2],
    pub ferocity_tags: Vec<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CrownTide {
    pub spell_power_near_ley: f32,
    pub ley_radius_m: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Exposure {
    pub ash_choke: ExposureRule,
    pub chill: ExposureRule,
    pub rain_fog: RainFog,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExposureRule {
    pub stack_every_s: f32,
    pub decay_every_s: f32,
    #[serde(default)]
    pub shelter: Vec<String>,
    #[serde(default, rename = "where")]
    pub place: Option<String>,
    #[serde(default)]
    pub warmth: Vec<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RainFog {
    pub fog_sight_mult: f32,
    pub rain_sight_mult: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MagicPlaces {
    pub blight_primal_tax: BlightTax,
    pub ley_burn: LeyBurn,
    pub shadow_cost: Lore,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BlightTax {
    pub classes: Vec<String>,
    pub mana_cost_pct: f32,
    #[serde(rename = "where")]
    pub place: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LeyBurn {
    pub radius_m: f32,
    pub status: String,
    #[serde(rename = "where")]
    pub place: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lore {
    pub rule: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub classes: BTreeMap<String, SizeClass>,
    pub low_spaces: LowSpaces,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SizeClass {
    pub max_m: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LowSpaces {
    pub clearance_m: f32,
    pub huge: String,
    pub crouch_speed_mult: f32,
    pub shrink_spell: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Vision {
    pub radii: String,
    pub reveals: BTreeMap<String, String>,
    pub rules: String,
    pub note: String,
}

/// What a night brings to one continent.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Night {
    pub crown_tide: bool,
    pub clear: bool,
    pub ashfall: bool,
    pub squall: bool,
}

impl WorldFile {
    /// Day number (0 = the start day) and phase id at `world_s` seconds of world time.
    pub fn time_of(&self, world_s: f64) -> (u64, &str) {
        let c = &self.clock;
        let day = (world_s / c.day_s).floor().max(0.0) as u64;
        let mut t = world_s - day as f64 * c.day_s;
        for p in &c.phases {
            if t < p.s {
                return (day, &p.id);
            }
            t -= p.s;
        }
        // Validation guarantees the phases fill the day.
        (day, &c.phases[c.phases.len() - 1].id)
    }

    /// The sky's hour (0..24) at `world_s` seconds of world time: where
    /// the sun and the moons stand.
    pub fn hour_of(&self, world_s: f64) -> f64 {
        let c = &self.clock;
        let mut t = world_s.rem_euclid(c.day_s);
        for p in &c.phases {
            if t < p.s {
                let [from, to] = p.hours;
                return (from + (to - from) * t / p.s).rem_euclid(24.0);
            }
            t -= p.s;
        }
        c.phases[c.phases.len() - 1].hours[1].rem_euclid(24.0)
    }

    /// Seconds of world time at `hour` (0..24) of world day `day`: the
    /// inverse of [`WorldFile::hour_of`], for a game that starts at an hour.
    pub fn world_s_at(&self, day: u64, hour: f64) -> f64 {
        let c = &self.clock;
        let mut before = 0.0;
        for p in &c.phases {
            let [from, to] = p.hours;
            // The hour as this phase counts it (night runs past 24).
            let h = if hour < from { hour + 24.0 } else { hour };
            if h >= from && h < to {
                return day as f64 * c.day_s + before + p.s * (h - from) / (to - from);
            }
            before += p.s;
        }
        day as f64 * c.day_s
    }

    /// The calendar date of world day `day`.
    pub fn date(&self, day: u64) -> Date {
        let c = &self.clock;
        let from_start = (c.start.day as u64 - 1) + day;
        Date {
            year: c.start.year + (from_start / c.year_days as u64) as u32,
            day: (from_start % c.year_days as u64) as u32 + 1,
        }
    }

    /// The night after world day `day` is a Crown-Tide night.
    pub fn is_crown_tide(&self, day: u64) -> bool {
        let ct = &self.clock.crown_tide;
        let d = day as i64 - ct.first_day as i64;
        d >= 0 && (d % ct.every_days as i64) < ct.nights as i64
    }

    /// What the night after `day` brings to `continent`, from the world seed.
    pub fn night(&self, seed: u64, continent: &str, day: u64) -> Night {
        let h = name_hash(0, continent);
        let mut rng = Rng::new(seed ^ h ^ day.wrapping_mul(0x2545_F491_4F6C_DD1D));
        let sa = &self.star_ash;
        let tide = self.is_crown_tide(day);
        let clear = rng.chance(sa.clear_night_chance.get(continent).copied().unwrap_or(0.0));
        let ashfall = clear
            && ((tide && sa.ashfall.crown_tide) || rng.chance(sa.ashfall.chance_per_clear_night));
        let sky = sa.clear_night_chance.get(continent).copied().unwrap_or(0.0) > 0.0;
        let squall =
            sky && ((tide && sa.squall.crown_tide) || rng.chance(sa.squall.chance_per_night));
        Night {
            crown_tide: tide,
            clear,
            ashfall,
            squall,
        }
    }

    /// Fall damage as a fraction of max health (`extra_safe_m`: Safe Fall and
    /// the like). 1 only from `lethal_m` up; below it at most `most_pct`.
    pub fn fall_damage(&self, height_m: f32, extra_safe_m: f32) -> f32 {
        let f = &self.movement.fall;
        if height_m >= f.lethal_m + extra_safe_m {
            return 1.0;
        }
        ((height_m - f.safe_m - extra_safe_m).max(0.0) * f.pct_per_m).min(f.most_pct)
    }

    /// Health a fall of `height_m` takes from a unit with `hp` of `max_hp`.
    /// Gentle: below the lethal height it always leaves at least 1 health.
    pub fn fall_harm(&self, height_m: f32, extra_safe_m: f32, hp: f32, max_hp: f32) -> f32 {
        let share = self.fall_damage(height_m, extra_safe_m);
        if share >= 1.0 {
            return hp.max(max_hp);
        }
        (share * max_hp).min(hp - 1.0).max(0.0)
    }

    /// The climbing skill DEX adds at `level`: `dex_most` once DEX above
    /// `baseline` reaches `dex_full`, in proportion below it.
    pub fn climb_from_dex(&self, dex: f32, baseline: f32, level: u32) -> f32 {
        let c = &self.movement.climb;
        let full = (c.dex_full[0] + c.dex_full[1] * level as f32).max(1.0);
        c.dex_most * ((dex - baseline) / full).clamp(0.0, 1.0)
    }

    /// Chance a climber of climbing skill `skill` slips over `metres` on a
    /// wall. The skill counts up to 1, where the chance is the least, never 0.
    pub fn slip_chance(&self, skill: f32, metres: f32) -> f32 {
        let c = &self.movement.climb;
        let s = skill.clamp(0.0, 1.0);
        let per_m = c.slip_least_per_m + (c.slip_most_per_m - c.slip_least_per_m) * (1.0 - s);
        1.0 - (1.0 - per_m).powf(metres.max(0.0))
    }

    /// Run speed multiplier: the best of mount and run buff, then snares (negative).
    pub fn speed_mult(&self, run_buff: f32, mount: f32, snares: f32) -> f32 {
        ((1.0 + run_buff.max(mount)) * (1.0 + snares)).max(0.0)
    }
}

impl Rules {
    pub(crate) fn validate_world_file(&self) -> Result<(), LoadError> {
        let w = &self.world;
        let e = |m: String| Err(LoadError(format!("world.json: {m}")));
        let total: f64 = w.clock.phases.iter().map(|p| p.s).sum();
        if (total - w.clock.day_s).abs() > 0.5 || w.clock.phases.iter().any(|p| p.s <= 0.0) {
            return e(format!(
                "clock.phases add up to {total} s, not day_s {}",
                w.clock.day_s
            ));
        }
        let first = w.clock.phases.first().map_or(0.0, |p| p.hours[0]);
        let mut at = first;
        for p in &w.clock.phases {
            if (p.hours[0] - at).abs() > 1e-6 || p.hours[1] <= p.hours[0] {
                return e(format!(
                    "clock.phases {}: hours {:?} must start where the last ended ({at}) and run forward",
                    p.id, p.hours
                ));
            }
            at = p.hours[1];
        }
        let c = &w.movement.climb;
        if !(0.0 < c.slip_least_per_m
            && c.slip_least_per_m <= c.slip_most_per_m
            && c.slip_most_per_m < 1.0
            && (0.0..=1.0).contains(&c.dex_most)
            && c.dex_full[0] > 0.0
            && c.dex_full[1] >= 0.0)
        {
            return e(
                "movement.climb: slips need 0 < slip_least_per_m <= slip_most_per_m < 1 (never 0: \
                 even the best climber slips), dex_most 0..1 and dex_full above 0"
                    .into(),
            );
        }
        if (at - first - 24.0).abs() > 1e-6 {
            return e(format!("clock.phases run {} hours, not 24", at - first));
        }
        if !w.clock.phases.iter().any(|p| p.id == "night") {
            return e("clock.phases needs a `night`".into());
        }
        if w.clock.start.day == 0 || w.clock.start.day > w.clock.year_days {
            return e("clock.start.day must be within the year".into());
        }
        if w.clock.crown_tide.every_days == 0
            || w.clock.crown_tide.nights > w.clock.crown_tide.every_days
        {
            return e("clock.crown_tide needs every_days ≥ nights > 0".into());
        }
        let caps = &self.factions.capitals;
        for r in &w.travel.galleon.routes {
            for p in &r.ports {
                if !caps.contains_key(p) {
                    return e(format!(
                        "galleon route `{}` calls at `{p}`, which is not a capital",
                        r.id
                    ));
                }
            }
        }
        if let Some(f) = &w.travel.way_spires.stone_faction {
            self.faction(f)?;
        }
        for m in &w.mounts.list {
            let ok = match m.get.split_once(':') {
                None => m.get == "vendor" || m.get == "crafted",
                Some(("quest", q)) => !q.is_empty(),
                Some(("class", c)) => self.classes.get(c).is_some_and(|cl| {
                    cl.utilities
                        .iter()
                        .any(|u| u.kind == "mount" && u.uses.as_deref() == Some(&m.id))
                }),
                Some(("faction", rule)) => rule.split_once(">=").is_some_and(|(f, t)| {
                    self.faction(f).is_ok() && self.factions.tiers.iter().any(|x| x.id == t)
                }),
                _ => false,
            };
            if !ok {
                return e(format!("mount `{}` has a bad `get`: {}", m.id, m.get));
            }
            if !(0.0..=1.0).contains(&m.daze_resist) || m.speed <= 0.0 {
                return e(format!(
                    "mount `{}` needs speed > 0 and daze_resist in [0, 1]",
                    m.id
                ));
            }
        }
        if !self
            .items
            .slots
            .contains_key(&crate::items::Slot::MountTack)
            || w.mounts.tack_slot != "mount_tack"
        {
            return e("mounts.tack_slot must be items.json's mount_tack slot".into());
        }
        for c in w
            .bind
            .self_anywhere
            .iter()
            .chain(&w.bind.binders)
            .chain(&w.magic_places.blight_primal_tax.classes)
        {
            if !self.classes.contains_key(c) {
                return e(format!("unknown class `{c}`"));
            }
        }
        for k in w.star_ash.clear_night_chance.keys() {
            if !w.partition.continents.contains(k) {
                return e(format!(
                    "star_ash.clear_night_chance names unknown continent `{k}`"
                ));
            }
        }
        for c in &w.partition.continents {
            if !w.star_ash.clear_night_chance.contains_key(c) {
                return e(format!("star_ash.clear_night_chance needs `{c}`"));
            }
        }
        if !w.statuses.contains_key(&w.magic_places.ley_burn.status) {
            return e(format!(
                "magic_places.ley_burn names unknown status `{}`",
                w.magic_places.ley_burn.status
            ));
        }
        for (k, s) in &w.statuses {
            let fx = crate::data::Effects {
                statuses: vec![s.clone()],
                ..Default::default()
            };
            crate::load::check_effects("world.json statuses", k, &fx, &Default::default())?;
            if &s.id != k {
                return e(format!("statuses.{k} has id `{}`", s.id));
            }
            if let Some(g) = &s.group {
                if !self.combat.stacking.contains_key(g) {
                    return e(format!("status `{k}` is in unknown stacking group `{g}`"));
                }
            }
        }
        for r in self.races.values() {
            if !w.size.classes.contains_key(&r.size) {
                return e(format!(
                    "race `{}` has size `{}`, not in size.classes",
                    r.id, r.size
                ));
            }
            if !w.vision.reveals.contains_key(&r.vision) {
                return e(format!(
                    "race `{}` has vision `{}`, not in vision.reveals",
                    r.id, r.vision
                ));
            }
        }
        let radii = ["normal", "low_light", "infravision", "ultravision"];
        if w.vision.reveals.len() != radii.len()
            || radii.iter().any(|r| !w.vision.reveals.contains_key(*r))
        {
            return e(format!(
                "vision.reveals must list exactly the ai.json vision tiers {radii:?}"
            ));
        }
        Ok(())
    }
}
