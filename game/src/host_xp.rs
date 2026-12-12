//! Levelling on the host: XP from kills and discoveries (quests call
//! [`Host::grant_xp`]), level-ups that rebuild the sheet, and the Ashen XP
//! Debt of a death. The numbers are the rules' ([`solvane_rules::progress`]);
//! this file only decides who gets them and tells the world.

use super::{flat, Event, Host};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_areas::SiteKind;
use solvane_rules::UnitId;

/// Where XP came from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum XpFrom {
    /// A kill (the mob's unit), shared by the party within range.
    Kill { unit: UnitId },
    /// A quest (its id).
    Quest { id: String },
    /// The first arrival at a named place.
    Discovery { site: String },
}

/// The `progression.json` discovery key of a place's kind.
pub fn site_kind_key(kind: SiteKind) -> &'static str {
    match kind {
        SiteKind::Landmark => "landmark",
        SiteKind::Spot => "spot",
        SiteKind::Poi => "poi",
        SiteKind::Town => "town",
    }
}

impl Host {
    /// Multiplies every XP gain from now on (1 = the curve as designed).
    /// A test knob for seeing level-ups quickly, not a game setting.
    pub fn set_xp_rate(&mut self, rate: f32) {
        self.xp_rate = rate.max(0.0);
    }

    /// Gives `who` `amount` XP: debt takes its share, the rest fills the
    /// bar, and every level reached rebuilds the sheet (stats grow, new
    /// abilities go on the bar) and, by `progression.json` level_up, refills
    /// health and pools.
    pub fn grant_xp(&mut self, who: PlayerId, amount: f32, from: XpFrom) {
        let amount = amount * self.xp_rate;
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if amount <= 0.0 {
            return;
        }
        let mut prog = p.kit.progress();
        let gain = self.rules.gain_xp(&mut prog, amount);
        p.kit.set_progress(prog);
        p.inventory.owner.level = prog.level;
        let (class, unit) = (p.kit.class.clone(), p.unit);
        self.emit(Event::Xp {
            who,
            earned: gain.earned,
            paid: gain.paid,
            from,
        });
        if gain.levels.is_empty() {
            return;
        }
        // New abilities wait at the hall master (services.json halls).
        for level in gain.levels {
            let to_train = self.rules.unlocked_at(&class, level);
            if let Some(p) = self.players.get_mut(&who) {
                p.kit.untrained.extend(to_train.iter().cloned());
            }
            self.emit(Event::LevelUp {
                who,
                level,
                learned: vec![],
                to_train,
            });
        }
        self.refit(who);
        if self.rules.progression.level_up.refill {
            self.fight.refill(unit);
        }
    }

    /// A mob died: everyone in the party within `session.json` xp.range of
    /// the corpse shares its XP, if a player (or a pet) had a hand in it.
    pub(super) fn kill_xp(&mut self, unit: UnitId, killer: UnitId) {
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let (level, rank, at) = (m.level, m.rank, m.feet);
        let killer = self.fight.unit(killer).owner().unwrap_or(killer);
        let players_hand = self.player_of(killer).is_some()
            || self
                .players
                .values()
                .any(|p| self.fight.unit(unit).threat_on(p.unit) > 0.0);
        if !players_hand {
            return;
        }
        let range = self.rules.session.xp.range;
        let sharers: Vec<(PlayerId, u32)> = self
            .players
            .iter()
            .filter(|(_, p)| flat(p.feet, at) <= range)
            .map(|(w, p)| (*w, p.kit.level))
            .collect();
        let levels: Vec<u32> = sharers.iter().map(|(_, l)| *l).collect();
        let Ok(shares) = self.rules.kill_shares(level, rank, &levels) else {
            return;
        };
        for ((who, _), xp) in sharers.into_iter().zip(shares) {
            if xp > 0.0 {
                self.grant_xp(who, xp, XpFrom::Kill { unit });
            }
        }
    }

    /// `who` arrived at `site`: the first time pays discovery XP.
    pub(super) fn discover(&mut self, who: PlayerId, site: &str, kind: SiteKind) {
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if !p.kit.discovered.insert(site.to_string()) {
            return;
        }
        let xp = self.rules.discovery_xp(site_kind_key(kind), p.kit.level);
        self.grant_xp(
            who,
            xp,
            XpFrom::Discovery {
                site: site.to_string(),
            },
        );
    }

    /// `who` discovered a named world pocket or landmark with an authored
    /// one-time XP award (`pockets.json` `lore.discovery_xp`). Cannot be
    /// re-earned on revisit or reload because `kit.discovered` is saved.
    pub fn discover_with_xp(
        &mut self,
        who: PlayerId,
        site_id: &str,
        site_name: &str,
        xp: f32,
    ) -> bool {
        let Some(p) = self.players.get_mut(&who) else {
            return false;
        };
        if !p.kit.discovered.insert(site_id.to_string()) {
            return false;
        }
        if xp > 0.0 {
            self.grant_xp(
                who,
                xp,
                XpFrom::Discovery {
                    site: site_name.to_string(),
                },
            );
        }
        true
    }

    /// `who` died: Ashen XP Debt grows (never a lost level).
    pub(super) fn death_debt(&mut self, who: PlayerId) {
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        let mut prog = p.kit.progress();
        let added = self.rules.die_xp(&mut prog);
        p.kit.set_progress(prog);
        if added > 0.0 {
            self.emit(Event::Debt { who, added });
        }
    }
}
