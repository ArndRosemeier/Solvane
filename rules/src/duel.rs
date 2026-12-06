//! One player (and pet) against one mob on a line: the simulator's unit of work.

use crate::data::Rank;
use crate::fight::{Fight, Metrics, Side};
use crate::load::{LoadError, Rules};
use crate::sheet::{GearSpec, Sheet};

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
    /// Experience the kill gives (0 when the player did not win).
    pub xp: f32,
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
    let mut player_sheet = rules.player_sheet(&spec.class, &spec.race, spec.level, spec.gear)?;
    for id in &spec.aspects {
        let a = rules
            .loot
            .aspects
            .iter()
            .find(|a| &a.id == id)
            .ok_or_else(|| LoadError(format!("unknown aspect `{id}`")))?;
        player_sheet.passives.push(a.status.clone());
    }
    if let Some(m) = &spec.mastery {
        rules.apply_mastery(&mut player_sheet, &spec.class, m)?;
    }
    let mob_sheet = opponent_sheet(rules, spec)?;
    let dt = rules.combat.tick;
    let mut f = Fight::new(rules, spec.seed, dt);
    if spec.log {
        f.enable_log();
    }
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

    // Preparation: buffs, pets and stances until nothing more is cast.
    let mut idle = 0.0;
    let mut last_uses = 0;
    while f.time() < PREP_LIMIT && idle < PREP_IDLE {
        f.step();
        let uses: u32 = f.unit(p).metrics.uses.values().sum();
        if uses != last_uses || f.unit(p).casting() {
            idle = 0.0;
            last_uses = uses;
        } else {
            idle += dt;
        }
    }
    f.rest_to_full(p);
    if let Some(pet) = f.pet_of(p) {
        f.rest_to_full(pet);
    }
    f.set_target(p, m);
    let start = f.time();
    f.engage();

    let max = rules.combat.max_fight;
    while f.unit(p).alive() && f.unit(m).alive() && f.time() - start < max {
        f.step();
    }
    let duration = f.time() - start;
    let won = !f.unit(m).alive() && f.unit(p).alive();
    let stalemate = f.unit(m).alive() && f.unit(p).alive();
    let pet = f
        .units()
        .iter()
        .skip(2)
        .find(|u| u.side() == Side::Players)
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
        xp: if won { kill_xp(rules, spec) } else { 0.0 },
        log: f.log().to_vec(),
    })
}

/// XP for killing the duel's mob: `kill_xp(mob level) × rank xp × con xp`.
pub fn kill_xp(rules: &Rules, spec: &DuelSpec) -> f32 {
    let delta = spec.mob_level as i32 - spec.level as i32;
    rules.progression.kill_xp.at(spec.mob_level as f32)
        * rules.mobs.ranks[&spec.rank].xp
        * rules.delta_row(delta).xp
}
