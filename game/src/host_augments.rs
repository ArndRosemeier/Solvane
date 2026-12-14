//! Changing ability augments in the world (`solvane_rules::augments`): out of
//! a fight only, and it takes time, never silver (Arnd, 2026-12-10). Taking
//! the augments off one ability takes `respec.refund_s`, putting a new set on
//! takes `respec.apply_s`; a fight that starts breaks it off and nothing changes.

use super::{Event, Host, PlayerId};
use solvane_rules::inventory::{ItemOp, Loc, Thing};

/// A change under way on one ability.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Respec {
    pub ability: String,
    pub picks: Vec<String>,
    /// Host time when it is done.
    pub done_at: f32,
    /// Seconds it takes in all (for a progress bar).
    pub seconds: f32,
}

impl Host {
    /// Starts setting `who`'s augments on `ability` to `picks`, after checking
    /// that the result is a valid sheet (points, pool, fit).
    pub(super) fn start_augment(&mut self, who: PlayerId, ability: String, picks: Vec<String>) {
        let now = self.time_s();
        let refund_s = self.rules.augments.respec.refund_s;
        let apply_s = self.rules.augments.respec.apply_s;
        let why = (|| {
            let p = self.players.get(&who).ok_or("no such player")?;
            if p.dead_since.is_some() {
                return Err("You are dead.".to_string());
            }
            if self.fight.unit(p.unit).engaged() {
                return Err("Not while you are fighting.".to_string());
            }
            if p.respec.is_some() {
                return Err("You are already changing augments.".to_string());
            }
            let old = p.kit.augments.get(&ability).cloned().unwrap_or_default();
            if old == picks {
                return Err("Nothing to change.".to_string());
            }
            if let Some(id) =
                (self.rules.unlearned(&picks, &p.kit.learned_augments)).map_err(|e| e.0)?
            {
                let name = self.rules.augment(id).map_or(id, |a| a.name.as_str());
                return Err(format!(
                    "You have not learned {name}: find or buy its rune."
                ));
            }
            let mut kit = p.kit.clone();
            if picks.is_empty() {
                kit.augments.remove(&ability);
            } else {
                kit.augments.insert(ability.clone(), picks.clone());
            }
            super::sheet_for(self.rules, &p.inventory, &kit, &p.name, false)?;
            let seconds = if old.is_empty() { 0.0 } else { refund_s }
                + if picks.is_empty() { 0.0 } else { apply_s };
            Ok(seconds)
        })();
        match why {
            Ok(seconds) => {
                if let Some(p) = self.players.get_mut(&who) {
                    p.respec = Some(Respec {
                        ability: ability.clone(),
                        picks,
                        done_at: now + seconds,
                        seconds,
                    });
                }
                self.emit(Event::AugmentStarted {
                    who,
                    ability,
                    seconds,
                });
                self.augment_tick(now);
            }
            Err(why) => self.emit(Event::AugmentRefused { who, why }),
        }
    }

    /// Validate the upgraded sheet before spending a rune. A rejected grade
    /// or failed transfer leaves both the book and the live sheet unchanged.
    pub(super) fn learn_augment(&mut self, who: PlayerId, from: Loc) {
        let learn = (|| -> Result<_, String> {
            let give = ItemOp::Give { from, count: 1 };
            self.bank_allows(who, &give)?;
            let p = self.players.get_mut(&who).ok_or("no such player")?;
            let g = match p.inventory.get(from).map(|s| &s.thing) {
                Some(Thing::Goods(g)) => g,
                _ => return Err("That is not a rune.".into()),
            };
            let def = self.rules.rune_augment(g).ok_or("That is not a rune.")?;
            let mut kit = p.kit.clone();
            self.rules
                .learn_rune(&p.inventory.owner.class, g, &mut kit.learned_augments)?;
            let sheet = if kit.augments.values().flatten().any(|id| id == &def.id) {
                Some(super::sheet_for(
                    self.rules,
                    &p.inventory,
                    &kit,
                    &p.name,
                    false,
                )?)
            } else {
                None
            };
            p.inventory
                .apply(self.rules, give)
                .map_err(|r| format!("{r:?}"))?;
            p.kit.learned_augments = kit.learned_augments;
            Ok((def.id.clone(), sheet))
        })();
        let (augment, sheet) = match learn {
            Ok(learned) => learned,
            Err(why) => return self.emit(Event::AugmentRefused { who, why }),
        };
        if let Some(sheet) = sheet {
            self.install_sheet(who, sheet);
        }
        self.emit(Event::AugmentLearned { who, augment });
    }

    /// Finishes changes whose time is up; breaks off those of players in a fight.
    pub(super) fn augment_tick(&mut self, now: f32) {
        let ids: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, p)| p.respec.is_some())
            .map(|(id, _)| *id)
            .collect();
        for who in ids {
            let Some(p) = self.players.get_mut(&who) else {
                continue;
            };
            if self.fight.unit(p.unit).engaged() || p.dead_since.is_some() {
                p.respec = None;
                self.emit(Event::AugmentRefused {
                    who,
                    why: "Broken off: a fight started.".to_string(),
                });
                continue;
            }
            let Some(r) = p.respec.clone().filter(|r| now + 1e-4 >= r.done_at) else {
                continue;
            };
            p.respec = None;
            if r.picks.is_empty() {
                p.kit.augments.remove(&r.ability);
            } else {
                p.kit.augments.insert(r.ability.clone(), r.picks);
            }
            self.refit(who);
            self.emit(Event::AugmentsSet {
                who,
                ability: r.ability,
            });
        }
    }
}
