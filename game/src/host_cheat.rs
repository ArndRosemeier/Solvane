//! The cheat menu's deeds on the host ([`crate::intent::Cheat`], the menu is
//! `cheat_ui.rs`). For testing only: nothing here is a game rule.

use solvane_base::flat;
use super::{Event, Host};
use solvane_rules::data::Rarity;
use solvane_rules::inventory::{ItemOp, Thing};
use solvane_rules::LootSource::Seeded;
use crate::intent::{Cheat, PlayerId};
use solvane_rules::fight::Cause;

impl Host {
    pub(super) fn cheat(&mut self, who: PlayerId, cheat: Cheat) {
        let Some(unit) = self.players.get(&who).map(|p| p.unit) else {
            return;
        };
        let said = match cheat {
            Cheat::AggroOff(on) => {
                self.fight.set_aggro_off(unit, on);
                format!("Aggro off: {}", on_off(on))
            }
            Cheat::God(on) => {
                self.fight.set_unhurt(unit, on);
                format!("God mode: {}", on_off(on))
            }
            Cheat::SetLevel(level) => {
                let cap = self.rules.progression.level_cap.max(1);
                let level = level.clamp(1, cap);
                let p = self.players.get_mut(&who).expect("looked up above");
                let was = p.kit.level;
                let before = self.fight.max_hp(unit);
                p.set_progress(solvane_rules::Progress::at(level));
                // A change under way was checked against the old level.
                let broken_off = p.respec.take().is_some();
                let class = p.kit.class.clone();
                super::host_augments::fit_to_level(self.rules, &mut p.kit, level);
                if broken_off {
                    self.emit(Event::AugmentRefused { who, why: "Broken off: your level was set.".into() });
                }
                self.refit(who);
                self.fight.refill(unit);
                // Abilities that come with the levels gained, as at level-ups.
                let learned = ((was + 1)..=level)
                    .flat_map(|l| self.rules.unlocked_at(&class, l))
                    .collect();
                self.emit(Event::LevelUp {
                    who,
                    level,
                    learned,
                    to_train: vec![],
                    hp_gain: self.fight.max_hp(unit) - before,
                });
                format!("Level set to {level}")
            }
            Cheat::Heal => {
                self.fight.refill(unit);
                "Health and power full".to_string()
            }
            Cheat::Fill(share) => {
                let share = share.clamp(0.01, 1.0);
                self.fight.refill_to(unit, share);
                format!("Health and power at {:.0} %", share * 100.0)
            }
            Cheat::Die if self.fight.unit(unit).alive() => {
                self.cheat_wound(unit, 0.0);
                "You died".to_string()
            }
            Cheat::Die => "You are already dead".to_string(),
            Cheat::KillTarget => self.cheat_target(unit, 0.0, "Target killed"),
            // (A little under: the next blow sets off what it does from half health.)
            Cheat::HalveTarget => self.cheat_target(unit, 0.49, "Target at half health"),
            Cheat::VeteranTarget => self.cheat_veteran(unit),
            Cheat::PutAt { feet, yaw_deg } => {
                self.put_player(who, feet, yaw_deg);
                self.emit(Event::PutAt { who, to: feet });
                format!("Put at {:.0} {:.0} {:.0}", feet[0], feet[1], feet[2])
            }
            Cheat::Spawn { creature, level } => {
                let p = &self.players[&who];
                let at = flat::ahead(p.feet, p.yaw_deg, 6.0);
                let face = p.yaw_deg + 180.0;
                match self.spawn_mob(&creature, level.max(1), at, face, usize::MAX, 0) {
                    Ok(_) => format!("Spawned {creature} (level {})", level.max(1)),
                    Err(e) => format!("Cannot spawn {creature}: {e}"),
                }
            }
            Cheat::Rune(id) => {
                let p = self.players.get_mut(&who).expect("looked up above");
                match self.rules.graded_rune(&id, p.kit.level, Rarity::Uncommon) {
                    Ok(g) => {
                        let name = g.name.clone();
                        let take = ItemOp::Take {
                            thing: Thing::Goods(g),
                            count: 1,
                        };
                        match p.inventory.apply(self.rules, take) {
                            Ok(_) => format!("{name} in your bags"),
                            Err(r) => format!("No room for {name}: {r:?}"),
                        }
                    }
                    Err(e) => format!("No rune: {e}"),
                }
            }
            Cheat::ClassRunes => {
                let p = self.players.get_mut(&who).expect("looked up above");
                let pool = (self.rules.augments.pools.get(&p.kit.class))
                    .cloned()
                    .unwrap_or_default();
                let (mut n, mut full) = (0, 0);
                for id in pool {
                    if !self.rules.needs_rune(&id).unwrap_or(false) {
                        continue;
                    }
                    let made = self.rules.graded_rune(&id, p.kit.level, Rarity::Uncommon);
                    let Ok(g) = made else {
                        continue;
                    };
                    let take = ItemOp::Take {
                        thing: Thing::Goods(g),
                        count: 1,
                    };
                    match p.inventory.apply(self.rules, take) {
                        Ok(_) => n += 1,
                        Err(_) => full += 1,
                    }
                }
                match full {
                    0 => format!("{n} runes in your bags"),
                    _ => format!("{n} runes in your bags; {full} found no room"),
                }
            }
            Cheat::Give(what) => {
                let want = what.trim().to_lowercase();
                let found = (self.rules.loot.seeded_items.iter())
                    .find(|s| s.id == want || s.name.to_lowercase() == want);
                match found {
                    None => format!("No named item `{what}` (an id or name of the Library's items)"),
                    Some(sd) => {
                        let (id, name) = (sd.id.clone(), sd.name.clone());
                        match self.rules.loot(&Seeded { id: &id }, self.tick ^ 0x9e37_79b9).and_then(|d| d.one()) {
                            Err(e) => format!("Cannot make {name}: {e}"),
                            Ok(item) => {
                                let p = self.players.get_mut(&who).expect("looked up above");
                                let take = ItemOp::Take {
                                    thing: Thing::Gear(Box::new(item)),
                                    count: 1,
                                };
                                match p.inventory.apply(self.rules, take) {
                                    Ok(_) => format!("{name} in your bags"),
                                    Err(r) => format!("No room for {name}: {r:?}"),
                                }
                            }
                        }
                    }
                }
            }
            Cheat::Respawn => format!("{} slain mobs come back", self.respawn_all()),
        };
        self.emit(Event::Cheated { who, said });
    }
}

impl Host {
    /// Every slain mob of a camp (not wild animals, which the game deals
    /// anew) fades at once and comes back on the next tick, through the
    /// usual way back (corpse gone, named turn, a sleeping camp's doze).
    fn respawn_all(&mut self) -> usize {
        let now = self.time_s();
        let mut n = 0;
        for m in self.mobs.values_mut() {
            if m.wild.is_some() || m.dead_since.is_none() {
                continue;
            }
            let long_ago = now - 1.0e6;
            m.dead_since = Some(long_ago);
            if m.gone() {
                m.respawn_at = now;
            }
            n += 1;
        }
        n
    }

    /// [`Self::cheat_wound`] for the target of `unit`, if it has one.
    fn cheat_target(&mut self, unit: super::UnitId, share: f32, said: &str) -> String {
        match self.fight.unit(unit).target() {
            Some(t) if t != unit && self.fight.unit(t).alive() => {
                self.cheat_wound(t, share);
                said.to_string()
            }
            _ => "No living target".to_string(),
        }
    }

    /// Brings a unit down to `share` of its health (0: dead), god mode or not.
    pub(in crate::host) fn cheat_wound(&mut self, id: super::UnitId, share: f32) {
        let over = self.fight.unit(id).hp() - self.fight.max_hp(id) * share;
        let more = if share > 0.0 { 0.0 } else { 1.0 };
        let unhurt = self.fight.unhurt(id);
        self.fight.set_unhurt(id, false);
        self.fight.harm(id, over + more, Cause::Status("cheat".into()));
        self.fight.set_unhurt(id, unhurt);
        self.drain_fight();
    }
}

fn on_off(on: bool) -> &'static str {
    if on {
        "on"
    } else {
        "off"
    }
}
