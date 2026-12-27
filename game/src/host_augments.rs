//! Changing ability augments in the world (`solvane_rules::augments`): out of
//! a fight only, and it takes time, never silver (Arnd, 2026-12-10). Taking
//! the augments off one ability takes `respec.refund_s`, putting a new set on
//! takes `respec.apply_s`; a fight that starts breaks it off and nothing changes.
//!
//! Runes are things (Arnd, 2026-12-16): a priced augment goes on as a rune
//! from the bags, the pick being the rune's own id. When the change is done
//! the runes set in leave the bags and the runes taken out come back whole,
//! to be set somewhere else. A rune that finds no room waits in
//! `Kit::owed_runes` and goes into the bags as soon as there is room.

use super::{Event, Host, PlayerId};
use solvane_rules::augments::{is_rune_pick, pick_augment};
use solvane_rules::inventory::{Goods, Inventory, ItemOp, Thing};
use std::collections::BTreeMap;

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

/// The bags after a change of runes on one ability, and the runes that
/// moved: set into it, and taken out (in the bags, or waiting for room).
struct Swap {
    inventory: Inventory,
    set: Vec<Goods>,
    back: Vec<Goods>,
    waiting: Vec<Goods>,
}

/// How many of each rune pick a list holds.
fn rune_counts(picks: &[String]) -> BTreeMap<&str, u32> {
    let mut out = BTreeMap::new();
    for p in picks.iter().filter(|p| is_rune_pick(p)) {
        *out.entry(p.as_str()).or_default() += 1;
    }
    out
}

impl Host {
    /// Every pick is a neutral augment or a rune this class may use; a priced
    /// augment named plainly (not as a rune) is refused.
    fn check_picks(&self, class: &str, picks: &[String]) -> Result<(), String> {
        for pick in picks {
            if is_rune_pick(pick) {
                let g = self.rules.pick_rune(pick).ok_or("That is not a rune.")?;
                self.rules.usable_rune(class, &g)?;
            } else if self.rules.needs_rune(pick).map_err(|e| e.0)? {
                let name = self.rules.augment(pick).map_or(pick.as_str(), |a| &a.name);
                return Err(format!("{name} goes on only as a rune from your bags."));
            }
        }
        Ok(())
    }

    /// `inv` with the runes `new` adds over `old` taken out of the bags and
    /// those it drops put back in. A rune set in must be in the bags (not the
    /// bank); with `strict`, a rune taken out must find room, otherwise it
    /// waits (`Swap::waiting`).
    fn swap_runes(
        &self,
        inv: &Inventory,
        old: &[String],
        new: &[String],
        strict: bool,
    ) -> Result<Swap, String> {
        let (was, will) = (rune_counts(old), rune_counts(new));
        let mut out = Swap {
            inventory: inv.clone(),
            set: vec![],
            back: vec![],
            waiting: vec![],
        };
        for (&pick, &n) in &will {
            let mut need = n.saturating_sub(was.get(pick).copied().unwrap_or(0));
            let g = self.rules.pick_rune(pick).ok_or("That is not a rune.")?;
            for _ in 0..need {
                out.set.push(g.clone());
            }
            while need > 0 {
                let found = (out.inventory.cells().into_iter()).find_map(|(at, s)| {
                    let s = s?;
                    matches!(&s.thing, Thing::Goods(h) if h.stacks_with(&g)).then_some((at, s.count))
                });
                let Some((from, count)) = found else {
                    return Err(format!("{} is not in your bags.", g.name));
                };
                let count = count.min(need);
                (out.inventory)
                    .apply(self.rules, ItemOp::Give { from, count })
                    .map_err(|r| r.message())?;
                need -= count;
            }
        }
        for (&pick, &n) in &was {
            let gone = n.saturating_sub(will.get(pick).copied().unwrap_or(0));
            if gone == 0 {
                continue;
            }
            let g = self.rules.pick_rune(pick).ok_or("That is not a rune.")?;
            for _ in 0..gone {
                let take = ItemOp::Take {
                    thing: Thing::Goods(g.clone()),
                    count: 1,
                };
                match out.inventory.apply(self.rules, take) {
                    Ok(_) => out.back.push(g.clone()),
                    Err(_) if strict => {
                        return Err(format!(
                            "No room in your bags for {}: make room first.",
                            g.name
                        ))
                    }
                    Err(_) => out.waiting.push(g.clone()),
                }
            }
        }
        Ok(out)
    }

    /// Starts setting `who`'s augments on `ability` to `picks`, after checking
    /// that the result is a valid sheet (points, pool, fit) and that the
    /// runes it sets in are in the bags and those it takes out find room.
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
            self.check_picks(&p.inventory.owner.class, &picks)?;
            self.swap_runes(&p.inventory, &old, &picks, true)?;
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

    /// Finishes changes whose time is up (the runes move then); breaks off
    /// those of players in a fight; gives waiting runes to bags with room.
    pub(super) fn augment_tick(&mut self, now: f32) {
        self.give_owed_runes();
        let ids: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, p)| p.respec.is_some())
            .map(|(id, _)| *id)
            .collect();
        for who in ids {
            let Some(p) = self.players.get(&who) else {
                continue;
            };
            if self.fight.unit(p.unit).engaged() || p.dead_since.is_some() {
                self.players.get_mut(&who).expect("looked up above").respec = None;
                self.emit(Event::AugmentRefused {
                    who,
                    why: "Broken off: a fight started.".to_string(),
                });
                continue;
            }
            let Some(r) = p.respec.clone().filter(|r| now + 1e-4 >= r.done_at) else {
                continue;
            };
            let old = p.kit.augments.get(&r.ability).cloned().unwrap_or_default();
            // The bags may have changed while it ran (a rune sold or dropped).
            let swap = self.swap_runes(&p.inventory, &old, &r.picks, false);
            self.players.get_mut(&who).expect("looked up above").respec = None;
            let swap = match swap {
                Ok(swap) => swap,
                Err(why) => {
                    self.emit(Event::AugmentRefused {
                        who,
                        why: format!("Broken off: {why}"),
                    });
                    continue;
                }
            };
            let p = self.players.get_mut(&who).expect("looked up above");
            p.inventory = swap.inventory;
            p.kit.owed_runes.extend(swap.waiting.iter().cloned());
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
            let names = |v: &[Goods]| v.iter().map(|g| g.name.clone()).collect::<Vec<_>>();
            if !(swap.set.is_empty() && swap.back.is_empty() && swap.waiting.is_empty()) {
                self.emit(Event::RunesMoved {
                    who,
                    set: names(&swap.set),
                    back: names(&swap.back),
                    waiting: names(&swap.waiting),
                });
            }
        }
    }

    /// Runes waiting for room go into the bags once there is a free cell.
    fn give_owed_runes(&mut self) {
        let waiting: Vec<PlayerId> = (self.players.iter())
            .filter(|(_, p)| !p.kit.owed_runes.is_empty())
            .filter(|(_, p)| p.inventory.cells().iter().any(|(_, s)| s.is_none()))
            .map(|(id, _)| *id)
            .collect();
        for who in waiting {
            let p = self.players.get_mut(&who).expect("listed above");
            let mut back = vec![];
            let mut still = vec![];
            for g in std::mem::take(&mut p.kit.owed_runes) {
                let take = ItemOp::Take {
                    thing: Thing::Goods(g.clone()),
                    count: 1,
                };
                match p.inventory.apply(self.rules, take) {
                    Ok(_) => back.push(g.name),
                    Err(_) => still.push(g),
                }
            }
            p.kit.owed_runes = still;
            if !back.is_empty() {
                self.emit(Event::RunesMoved {
                    who,
                    set: vec![],
                    back,
                    waiting: vec![],
                });
            }
        }
    }
}

/// A saved character's picks as they join, and the runes owed to its bags:
/// picks a rule change made misfits come off (summons took any augment
/// before 0.338; their points go back, their runes to the bags), and an old
/// save's learned book becomes runes (`runes_from_learned`).
pub(super) fn joined_picks(
    rules: &solvane_rules::Rules,
    save: &solvane_rules::save::CharacterSave,
) -> (solvane_rules::augments::Picks, Vec<Goods>) {
    let (kept, mut owed) = fitting_picks(rules, &save.class, save.level, &save.augments);
    owed.splice(0..0, save.owed_runes.iter().cloned());
    let (picks, loose) = runes_from_learned(rules, &kept, &save.learned_augments, save.level);
    owed.extend(loose);
    (picks, owed)
}

/// A character set to `level` outright: nothing is left to train, and the augments it has no
/// ability or no points for come off (their runes are owed).
pub(super) fn fit_to_level(rules: &solvane_rules::Rules, kit: &mut super::Kit, level: u32) {
    kit.untrained.clear();
    kit.fit_mastery(rules);
    let (kept, runes) = fitting_picks(rules, &kit.class, level, &kit.augments);
    kit.augments = kept;
    kit.owed_runes.extend(runes);
}

/// What of `picks` a character may keep, and the runes of the rest.
pub(super) fn fitting_picks(
    rules: &solvane_rules::Rules,
    class: &str,
    level: u32,
    picks: &solvane_rules::augments::Picks,
) -> (solvane_rules::augments::Picks, Vec<Goods>) {
    let kept = rules.drop_misfits(class, level, picks);
    let mut owed = vec![];
    for (ability, ids) in picks {
        let mut left = kept.get(ability).cloned().unwrap_or_default();
        for pick in ids {
            match left.iter().position(|p| p == pick) {
                Some(i) => {
                    left.remove(i);
                }
                None => owed.extend(rules.pick_rune(pick)),
            }
        }
    }
    (kept, owed)
}

/// Picks of an old save (before runes were things, 0.495) made current: a
/// priced augment named plainly becomes a rune of the grade the save had
/// learned (Uncommon if none), and each learned augment no pick holds comes
/// back as a rune for the bags. Returns the picks and those runes.
pub(super) fn runes_from_learned(
    rules: &solvane_rules::Rules,
    picks: &solvane_rules::augments::Picks,
    learned: &solvane_rules::augments::RuneBook,
    level: u32,
) -> (solvane_rules::augments::Picks, Vec<Goods>) {
    use solvane_rules::data::Rarity;
    let mut held = std::collections::BTreeSet::new();
    let mut out = solvane_rules::augments::Picks::new();
    for (ability, ids) in picks {
        let ids = ids
            .iter()
            .map(|pick| {
                if is_rune_pick(pick) || !rules.needs_rune(pick).unwrap_or(false) {
                    return pick.clone();
                }
                held.insert(pick.clone());
                let grade = learned.grade(pick).unwrap_or(Rarity::Uncommon);
                (rules.graded_rune(pick, level, grade)).map_or(pick.clone(), |g| g.id)
            })
            .collect();
        out.insert(ability.clone(), ids);
    }
    for (_, ids) in picks.iter() {
        held.extend(ids.iter().map(|p| pick_augment(p).to_string()));
    }
    let loose = (learned.iter())
        .filter(|(id, _)| !held.contains(*id))
        .filter_map(|(id, grade)| rules.graded_rune(id, level, grade).ok())
        .collect();
    (out, loose)
}
