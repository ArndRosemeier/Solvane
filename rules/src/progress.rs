//! Levelling: where a character stands on the XP curve, what a kill, a quest
//! or a discovery is worth, level-ups and the Ashen XP Debt of a death.
//!
//! The one place XP changes ([`Rules::gain_xp`], [`Rules::die_xp`]); the
//! numbers live in `progression.json` (curve, level-up, discovery),
//! `combat.json` (con XP), `mobs.json` (rank XP), `quests.json` (quest kill
//! equivalents), `session.json` (group split) and `death.json` (debt).
//! Engine-free, so the game, saves and tests share it.

use crate::data::Rank;
use crate::load::{LoadError, Rules};
use serde::{Deserialize, Serialize};

/// Where a character stands: its level, the XP it has into that level and
/// the Ashen XP Debt it still owes. This is what a save keeps.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub level: u32,
    /// XP earned into the current level (0 .. `xp_to_next(level)`).
    #[serde(default)]
    pub xp: f32,
    /// Ashen XP Debt still owed (`death.json` → `xp_debt`).
    #[serde(default)]
    pub debt: f32,
}

impl Progress {
    /// A fresh character at `level` with no XP and no debt.
    pub fn at(level: u32) -> Self {
        Progress {
            level,
            xp: 0.0,
            debt: 0.0,
        }
    }
}

/// How fast characters level, as the host chooses on the title screen's drum
/// (a standalone server with `--xp`):
/// every XP gain (kills, quests, discoveries) times [`XpRate::times`]. The
/// curve in `progression.json` is Normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum XpRate {
    Slowest,
    Slow,
    #[default]
    Normal,
    Fast,
    Fastest,
}

impl XpRate {
    /// Slowest first, Normal in the middle.
    pub const ALL: [Self; 5] = [
        Self::Slowest,
        Self::Slow,
        Self::Normal,
        Self::Fast,
        Self::Fastest,
    ];

    /// What an XP gain is multiplied by (Arnd, 2026-12-24: five steps from
    /// 0.2 to 2 with 1 in the middle). `tools/title/plates.py` engraves the
    /// same numbers on the drum.
    pub fn times(self) -> f32 {
        [0.2, 0.6, 1.0, 1.5, 2.0][self as usize]
    }

    /// The step written as its multiplier: `1.5`, `x1.5` or `×1.5`.
    pub fn named(text: &str) -> Option<Self> {
        let times: f32 = text.trim_start_matches(['x', '×']).parse().ok()?;
        Self::ALL.into_iter().find(|r| r.times() == times)
    }
}

/// What one gain did.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gain {
    /// XP that went onto the bar.
    pub earned: f32,
    /// XP that paid off debt instead.
    pub paid: f32,
    /// Every level reached by this gain, lowest first (usually none or one).
    pub levels: Vec<u32>,
}

impl Rules {
    /// XP needed to go from `level` to `level + 1` (0 at the cap).
    pub fn xp_to_next(&self, level: u32) -> f32 {
        if level >= self.progression.level_cap {
            return 0.0;
        }
        self.progression.xp_to_next(level, self.delta_row(0).xp)
    }

    /// XP for killing a mob of `mob_level` and `rank`, conned from `level`:
    /// `kill_xp(mob level) × rank xp × con xp` (0 for grey).
    pub fn kill_xp(&self, mob_level: u32, rank: Rank, level: u32) -> f32 {
        let delta = mob_level as i32 - level as i32;
        let rank_xp = self.mobs.ranks.get(&rank).map_or(1.0, |r| r.xp);
        self.progression.kill_xp.at(mob_level as f32) * rank_xp * self.delta_row(delta).xp
    }

    /// Each sharer's XP for one kill (`session.json` → `xp`): the party earns
    /// the kill × `group_total` for its size, split evenly; the con comes
    /// from the highest level among them, so a low character in a high
    /// party earns little.
    pub fn kill_shares(
        &self,
        mob_level: u32,
        rank: Rank,
        levels: &[u32],
    ) -> Result<Vec<f32>, LoadError> {
        let Some(top) = levels.iter().copied().max() else {
            return Ok(vec![]);
        };
        let con = if self.session.xp.con_from == "highest" {
            top
        } else {
            levels.iter().copied().min().unwrap_or(top)
        };
        let share = self.group_xp_share(levels.len() as u32)?;
        let each = self.kill_xp(mob_level, rank, con) * share;
        Ok(vec![each; levels.len()])
    }

    /// XP of a quest of `size` (`quests.json` rewards: small, normal, big,
    /// relic_stage) at `quest_level`: `kill_xp(level) × white XP × kill equivalents`.
    pub fn quest_xp(&self, quest_level: u32, size: &str) -> Result<f32, LoadError> {
        let k = self
            .quests
            .rewards
            .kill_equivalents
            .get(size)
            .ok_or_else(|| LoadError(format!("quests.json: no quest size `{size}`")))?;
        Ok(self.progression.kill_xp.at(quest_level as f32) * self.delta_row(0).xp * k)
    }

    /// XP for finding a named place of `kind` (`landmark`, `spot`, `poi`)
    /// for the first time at `level` (`progression.json` → `discovery`).
    pub fn discovery_xp(&self, kind: &str, level: u32) -> f32 {
        let k = self
            .progression
            .discovery
            .kill_equivalents
            .get(kind)
            .copied()
            .unwrap_or(0.0);
        self.progression.kill_xp.at(level as f32) * self.delta_row(0).xp * k
    }

    /// Adds `amount` XP: debt takes its share first (`death.json` absorb),
    /// the rest fills the bar and carries over into new levels. At the
    /// level cap the bar stays empty.
    pub fn gain_xp(&self, p: &mut Progress, amount: f32) -> Gain {
        let amount = amount.max(0.0);
        let (earned, debt) = self.absorb_debt(amount, p.debt);
        let mut g = Gain {
            earned,
            paid: p.debt - debt,
            levels: vec![],
        };
        p.debt = debt;
        p.xp += earned;
        loop {
            let next = self.xp_to_next(p.level);
            if next <= 0.0 {
                p.xp = 0.0;
                break;
            }
            if p.xp + 1e-3 < next {
                break;
            }
            p.xp = (p.xp - next).max(0.0);
            p.level += 1;
            g.levels.push(p.level);
        }
        g
    }

    /// A death: adds Ashen XP Debt (`death.json` → `xp_debt`); you never
    /// lose a level. Returns the debt added.
    pub fn die_xp(&self, p: &mut Progress) -> f32 {
        let before = p.debt;
        p.debt = self.debt_after_death(p.level, p.debt);
        p.debt - before
    }

    /// Part of the debt taken away by a recovery (a walk back to the
    /// gravestone takes `debt_removed`, a resurrection the spell's share).
    pub fn forgive_debt(&self, p: &mut Progress, share: f32) -> f32 {
        let off = p.debt * share.clamp(0.0, 1.0);
        p.debt -= off;
        off
    }

    /// Abilities of `class` that unlock at exactly `level` (their ids, in kit order).
    pub fn unlocked_at(&self, class: &str, level: u32) -> Vec<String> {
        (self.class_spells(class))
            .filter(|a| a.level == level)
            .map(|a| a.id.clone())
            .collect()
    }
}
