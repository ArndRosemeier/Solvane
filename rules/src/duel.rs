//! One player (and pet) against one mob on a line: the simulator's unit of work.

use crate::data::Rank;
use crate::fight::{Fight, Metrics, Side, UnitId};
use crate::load::{LoadError, Rules};
use crate::sheet::{GearSpec, Sheet};

/// The difficulty every class-balance check measures on (the slow pins, the
/// starter pulls, the augment must-pick check). Story is about the old Normal:
/// when every level got harder (Arnd 2026-12-14, issue #463) the balance
/// targets (an edge 1:1 with room for an add, bosses soloable five levels up)
/// stayed on the gentlest level.
pub const BALANCE: &str = "story";

#[derive(Debug, Clone)]
pub struct DuelSpec {
    pub class: String,
    pub race: String,
    pub level: u32,
    pub gear: GearSpec,
    pub family: String,
    pub rank: Rank,
    pub mob_level: u32,
    /// Metres between player and mob when the fight starts.
    pub distance: f32,
    pub difficulty: String,
    /// Length of the room in metres; `None` is open ground (kiting never ends).
    pub room: Option<f32>,
    pub seed: u64,
    pub log: bool,
    /// Item aspects (`loot.json` → `aspects` ids) the player wears.
    pub aspects: Vec<String>,
    /// The active Mastery Path (class mastery id), if any.
    pub mastery: Option<String>,
    /// A named boss (`bestiary.json`) instead of `family`/`rank`/`mob_level`.
    pub boss: Option<String>,
    /// An add: this many seconds after the pull a Standard of the same family
    /// and level joins from the pull distance. The duel is won when both die.
    pub add_after: Option<f32>,
    /// Ability augments the player has put on (`augments.json`): ability id →
    /// augment ids, a repeat being a higher rank.
    pub augments: crate::augments::Picks,
}

/// The mob a duel is fought against: the named boss, or the family at a rank and level.
pub fn opponent_sheet(rules: &Rules, spec: &DuelSpec) -> Result<Sheet, LoadError> {
    match &spec.boss {
        Some(b) => rules.boss_sheet(b, &spec.difficulty),
        None => rules.mob_sheet(&spec.family, spec.rank, spec.mob_level, &spec.difficulty),
    }
}

#[derive(Debug, Clone)]
pub struct DuelResult {
    pub won: bool,
    /// Neither died within `max_fight` seconds.
    pub stalemate: bool,
    pub duration: f32,
    pub player_hp_left: f32,
    pub player_max_hp: f32,
    pub mob_max_hp: f32,
    pub player: Metrics,
    pub pet: Option<Metrics>,
    pub mob: Metrics,
    /// Seconds of rest (no campfire) to refill health and mana afterwards.
    pub rest: f32,
    /// Experience the kills give (0 when the player did not win).
    pub xp: f32,
    /// The add joined the fight (`DuelSpec::add_after` reached before the end).
    pub add_joined: bool,
    pub log: Vec<String>,
}

impl DuelResult {
    /// Player and pet damage per second.
    pub fn dps(&self) -> f64 {
        let pet = self.pet.as_ref().map(|p| p.damage_done).unwrap_or(0.0);
        (self.player.damage_done + pet) / self.duration.max(0.05) as f64
    }
}

const PREP_LIMIT: f32 = 30.0;
const PREP_IDLE: f32 = 2.0;

pub fn duel(rules: &Rules, spec: &DuelSpec) -> Result<DuelResult, LoadError> {
    let gear = rules.model_gear(&spec.class, spec.level, spec.gear)?;
    duel_wearing(rules, spec, &gear)
}

/// Who fights on the player's side.
#[derive(Debug, Clone)]
pub struct Hero {
    pub class: String,
    pub race: String,
    pub level: u32,
    pub gear: GearSpec,
    /// Item aspects (`loot.json` → `aspects` ids) they wear.
    pub aspects: Vec<String>,
    /// The active Mastery Path (class mastery id), if any.
    pub mastery: Option<String>,
    /// Ability id → augment ids, a repeat being a higher rank.
    pub augments: crate::augments::Picks,
}

impl DuelSpec {
    pub fn hero(&self) -> Hero {
        Hero {
            class: self.class.clone(),
            race: self.race.clone(),
            level: self.level,
            gear: self.gear,
            aspects: self.aspects.clone(),
            mastery: self.mastery.clone(),
            augments: self.augments.clone(),
        }
    }
}

/// A hero in `gear` with everything on: aspects, utility buffs, mastery, augments.
pub(crate) fn hero_sheet(
    rules: &Rules,
    hero: &Hero,
    gear: &crate::GearSum,
    difficulty: &str,
) -> Result<Sheet, LoadError> {
    let mut sheet = rules.player_sheet_with(&hero.class, &hero.race, hero.level, gear, difficulty)?;
    for id in &hero.aspects {
        let a = rules
            .loot
            .aspects
            .iter()
            .find(|a| &a.id == id)
            .ok_or_else(|| LoadError(format!("unknown aspect `{id}`")))?;
        sheet.passives.push(a.status.clone());
    }
    // Utility buffs (Spirit of the Wolf...) are up before every pull.
    for ut in &rules.class(&hero.class)?.utilities {
        if let (Some(st), true) = (ut.status.as_ref().filter(|s| s.pastime.is_none()), ut.level <= hero.level) {
            sheet.passives.push(st.clone());
        }
    }
    if let Some(m) = &hero.mastery {
        rules.apply_mastery(&mut sheet, &hero.class, m)?;
    }
    rules.apply_augments(&mut sheet, &hero.class, &hero.augments)?;
    Ok(sheet)
}

/// An empty fight at `difficulty`, writing down what happens if `log`.
pub(crate) fn new_fight<'r>(rules: &'r Rules, seed: u64, difficulty: &str, log: bool) -> Fight<'r> {
    let mut f = Fight::new(rules, seed, rules.combat.tick);
    if let Some(mode) = crate::data::Challenge::ALL.into_iter().find(|m| m.key() == difficulty) {
        f.set_difficulty(mode);
    }
    if log {
        f.enable_log();
    }
    f
}

/// Before the pull: buffs, pets and stances until nobody casts anything more,
/// then a rest to full.
pub(crate) fn warm_up(f: &mut Fight, heroes: &[UnitId]) {
    let mut idle = 0.0;
    let mut last_uses = 0;
    while f.time() < PREP_LIMIT && idle < PREP_IDLE {
        f.step();
        let uses: u32 = heroes.iter().flat_map(|&h| f.unit(h).metrics.uses.values()).sum();
        if uses != last_uses || heroes.iter().any(|&h| f.unit(h).casting()) {
            idle = 0.0;
            last_uses = uses;
        } else {
            idle += f.dt();
        }
    }
    for &h in heroes {
        f.rest_to_full(h);
        if let Some(pet) = f.pet_of(h) {
            f.rest_to_full(pet);
        }
    }
}

/// Prepare a single encounter, including the simulator's pre-pull rest.
fn prepare<'r>(
    rules: &'r Rules,
    spec: &DuelSpec,
    gear: &crate::GearSum,
) -> Result<(Fight<'r>, UnitId, UnitId), LoadError> {
    let player_sheet = hero_sheet(rules, &spec.hero(), gear, &spec.difficulty)?;
    let mob_sheet = opponent_sheet(rules, spec)?;
    let mut f = new_fight(rules, spec.seed, &spec.difficulty, spec.log);
    let p = f.add_unit(player_sheet, Side::Players, 0.0);
    let m = f.add_unit(mob_sheet, Side::Mobs, spec.distance);
    if let Some(room) = spec.room {
        if room < spec.distance {
            return Err(LoadError(format!(
                "room {room} m is shorter than the start distance {} m",
                spec.distance
            )));
        }
        // The room extends equally behind the player and behind the mob.
        let spare = (room - spec.distance) / 2.0;
        f.set_bounds(-spare, spec.distance + spare);
    }
    f.set_target(p, m);

    warm_up(&mut f, &[p]);
    f.set_target(p, m);
    Ok((f, p, m))
}

/// [`duel`] with the player wearing `gear` (real items: [`Rules::worn_gear`])
/// instead of the model kit `spec.gear` names.
pub fn duel_wearing(
    rules: &Rules,
    spec: &DuelSpec,
    gear: &crate::sheet::GearSum,
) -> Result<DuelResult, LoadError> {
    let (mut f, p, m) = prepare(rules, spec, gear)?;
    resolve(rules, spec, &mut f, p, m)
}

fn resolve(
    rules: &Rules,
    spec: &DuelSpec,
    f: &mut Fight<'_>,
    p: UnitId,
    m: UnitId,
) -> Result<DuelResult, LoadError> {
    let start = f.time();
    f.engage();

    let add_sheet = match spec.add_after {
        Some(t) if t.is_nan() || t < 0.0 => {
            return Err(LoadError(format!(
                "add_after must be 0 or more seconds, got {t}"
            )))
        }
        Some(_) => Some(add_sheet(rules, spec)?),
        None => None,
    };
    let mut add: Option<UnitId> = None;
    let max = rules.combat.max_fight;
    let mobs_alive = |f: &Fight, add: Option<UnitId>| {
        f.unit(m).alive() || add.is_some_and(|a| f.unit(a).alive())
    };
    while f.unit(p).alive() && f.time() - start < max {
        if let (None, Some(t), Some(sheet)) = (add, spec.add_after, &add_sheet) {
            if f.time() - start >= t {
                let at = f.unit(p).pos()[0] + spec.distance;
                add = Some(f.add_unit(sheet.clone(), Side::Mobs, at));
            }
        }
        let add_pending = add_sheet.is_some() && add.is_none();
        if !mobs_alive(f, add) && !add_pending {
            break;
        }
        f.step();
    }
    let duration = f.time() - start;
    let won = !mobs_alive(f, add) && add_sheet.is_some() == add.is_some() && f.unit(p).alive();
    let stalemate = !won && f.unit(p).alive();
    let pet = f
        .units()
        .iter()
        .find(|u| u.side() == Side::Players && u.owner().is_some())
        .map(|u| u.metrics.clone());
    Ok(DuelResult {
        won,
        stalemate,
        duration,
        player_hp_left: f.unit(p).hp().max(0.0),
        player_max_hp: f.max_hp(p),
        mob_max_hp: f.max_hp(m),
        player: f.unit(p).metrics.clone(),
        pet,
        mob: f.unit(m).metrics.clone(),
        rest: if f.unit(p).alive() {
            f.rest_seconds(p)
        } else {
            0.0
        },
        xp: if won {
            kill_xp(rules, spec)
                + if add.is_some() {
                    add_xp(rules, spec)
                } else {
                    0.0
                }
        } else {
            0.0
        },
        add_joined: add.is_some(),
        log: f.log().to_vec(),
    })
}

/// The add: a Standard of the opponent's family at the opponent's level.
fn add_sheet(rules: &Rules, spec: &DuelSpec) -> Result<Sheet, LoadError> {
    match &spec.boss {
        Some(b) => {
            let def = rules.boss(b)?;
            rules.mob_sheet(&def.family, Rank::Standard, def.level, &spec.difficulty)
        }
        None => rules.mob_sheet(
            &spec.family,
            Rank::Standard,
            spec.mob_level,
            &spec.difficulty,
        ),
    }
}

/// XP for killing the add (a Standard at the duel's mob level).
fn add_xp(rules: &Rules, spec: &DuelSpec) -> f32 {
    rules.kill_xp(spec.mob_level, Rank::Standard, spec.level)
}

/// XP for killing the duel's mob: `kill_xp(mob level) × rank xp × con xp`.
pub fn kill_xp(rules: &Rules, spec: &DuelSpec) -> f32 {
    rules.kill_xp(spec.mob_level, spec.rank, spec.level)
}

#[cfg(test)]
mod first_casts;
