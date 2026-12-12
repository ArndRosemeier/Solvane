//! The host's item side (alpha M2): each player's [`Inventory`], loot from
//! kills, item intents, and the sheet rebuilt from what is worn.
//!
//! - A mob's death rolls its drop once (`Rules::roll_drop`, the only way a
//!   kill makes loot) for the player who killed it: coin goes straight into
//!   their purse, items and trophies stay on the corpse (it glows) until they
//!   loot it within [`LOOT_RANGE_M`] or it fades after [`CORPSE_LOOT_S`].
//! - Every change to a player's things is one `ItemOp` through
//!   `Inventory::apply`; a player may only ask for the ones that move what
//!   they already have ([`player_may`]).
//! - When something worn changes, the player's fight sheet is rebuilt from the
//!   worn items (`Rules::worn_gear`) and swapped in, keeping the health share.

use super::{Event, Host, Refused};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_rules::inventory::{Inventory, ItemOp, Loc, Owner, Thing, PAPERDOLL};
use solvane_rules::{Rules, Sheet, UnitId};

/// How close a player must stand to loot a corpse, metres.
pub const LOOT_RANGE_M: f32 = 5.0;

/// A corpse that still holds loot stays this long before it fades, seconds.
pub const CORPSE_LOOT_S: f32 = 120.0;

/// What a kill left on its corpse for one player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Corpse {
    /// Whose loot it is (personal loot, `loot.json` → `co_op`).
    pub owner: PlayerId,
    /// Things and how many of each.
    pub things: Vec<(Thing, u32)>,
}

/// Ops a player may send: moving what they have. Loot, coin, buying and
/// selling only come from the host (corpses, vendors).
pub fn player_may(op: &ItemOp) -> bool {
    matches!(
        op,
        ItemOp::Move { .. }
            | ItemOp::Split { .. }
            | ItemOp::Equip { .. }
            | ItemOp::Unequip { .. }
            | ItemOp::Destroy { .. }
    )
}

/// A player's starting things for `class` at `level`: a kit rolled for them
/// (Uncommon, the gear the simulator balances against), worn. Same seed, same kit.
pub fn starting_inventory(
    rules: &Rules,
    class: &str,
    level: u32,
    who: PlayerId,
    seed: u64,
) -> Result<Inventory, String> {
    let owner = Owner {
        class: class.into(),
        level,
    };
    // Each player's item ids live in their own range, so co-op ids never clash.
    let base = (who.0 as u64 + 1) << 48;
    Inventory::starting(
        rules,
        owner,
        base,
        solvane_rules::data::Rarity::Uncommon,
        seed,
    )
    .map_err(|e| e.to_string())
}

/// The fight sheet of a player of `kit` wearing what `inv` holds: the
/// class's abilities, and the GM's powers after them when the kit's GM
/// switch is on.
pub fn sheet_for(
    rules: &Rules,
    inv: &Inventory,
    kit: &super::Kit,
    name: &str,
    fractured: bool,
) -> Result<Sheet, String> {
    let race = kit.race.as_str();
    let gear = rules
        .worn_gear(
            &inv.owner.class,
            &inv.worn(),
            fractured || kit.gravestone.is_some(),
        )
        .map_err(|e| e.to_string())?;
    let mut s = rules
        .player_sheet_with(&inv.owner.class, race, inv.owner.level, &gear, "normal")
        .map_err(|e| e.to_string())?;
    s.name = name.to_string();
    // Abilities not yet learned from a hall master stay off the sheet.
    s.abilities.retain(|a| !kit.untrained.contains(&a.id));
    rules
        .apply_augments(&mut s, &inv.owner.class, &kit.augments)
        .map_err(|e| e.to_string())?;
    if kit.gm {
        rules.add_gm_powers(&mut s);
    }
    Ok(s)
}

/// Things in the bags that are better than what is worn in their slot (by
/// power budget), for the demo bot and the "upgrade" glint on bag cells.
pub fn upgrades(rules: &Rules, inv: &Inventory) -> Vec<Loc> {
    let mut out = vec![];
    for (at, s) in inv.cells() {
        let Some(item) = s.and_then(|s| s.thing.gear()) else {
            continue;
        };
        let Ok(base) = rules.base(&item.base) else {
            continue;
        };
        if item.required_level > inv.owner.level
            || !rules.can_use(&inv.owner.class, base).unwrap_or(false)
        {
            continue;
        }
        let i = solvane_rules::inventory::paperdoll_index(item.slot);
        let mut worn: Vec<f32> = vec![];
        for (j, slot) in PAPERDOLL.iter().enumerate() {
            let fits = *slot == PAPERDOLL[i as usize];
            if fits {
                worn.push(
                    inv.worn_at(j as u8)
                        .and_then(|w| w.thing.gear())
                        .map_or(0.0, |w| w.budget),
                );
            }
        }
        // A weapon of another hand style is not an upgrade for the bot.
        let same_hands = inv
            .worn_at(i)
            .and_then(|w| w.thing.gear())
            .is_none_or(|w| w.slot == item.slot);
        if same_hands && worn.iter().any(|b| item.budget > *b * 1.02) {
            out.push(at);
        }
    }
    out
}

impl Host {
    /// A player's things.
    pub fn inventory(&self, who: PlayerId) -> Option<&Inventory> {
        self.players.get(&who).map(|p| &p.inventory)
    }

    /// Loot still lying on corpses: (mob unit, corpse).
    pub fn corpses(&self) -> impl Iterator<Item = (UnitId, &Corpse)> {
        self.corpses.iter().map(|(u, c)| (*u, c))
    }

    /// Loot rolls from `seed` instead of the game seed (demos; the fight's
    /// own rolls do not change).
    pub fn set_loot_seed(&mut self, seed: u64) {
        self.loot_seed = seed;
    }

    /// Demos and verify runs: a `creature` with one hit point `dist` metres
    /// in front of the player, to kill for its loot (a real kill: the
    /// fight, the death and the loot roller all run as usual).
    pub fn spawn_test_prey(&mut self, who: PlayerId, creature: &str, dist: f32) -> Option<UnitId> {
        let p = self.players.get(&who)?;
        let (level, y) = (p.kit.level.saturating_sub(1).max(1), p.yaw_deg.to_radians());
        let at = [
            p.feet[0] + y.sin() * dist,
            p.feet[1],
            p.feet[2] + y.cos() * dist,
        ];
        let face = p.yaw_deg + 180.0;
        let unit = self
            .spawn_mob(creature, level, at, face, usize::MAX, 0)
            .ok()?;
        let mut sheet = self.fight.unit(unit).sheet().clone();
        sheet.max_hp = 1.0;
        self.fight.set_sheet(unit, sheet);
        Some(unit)
    }

    /// The corpse with loot for `who` within reach, nearest first.
    pub fn lootable_near(&self, who: PlayerId) -> Option<UnitId> {
        let p = self.players.get(&who)?;
        self.corpses
            .iter()
            .filter(|(_, c)| c.owner == who)
            .filter_map(|(u, _)| self.mobs.get(u).map(|m| (*u, super::flat(m.feet, p.feet))))
            .filter(|(_, d)| *d <= LOOT_RANGE_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(u, _)| u)
    }

    /// Whose loot the kill of `unit` is: the player who killed it (or a
    /// pet's owner, or whoever it hated most).
    pub(super) fn loot_owner(&self, unit: UnitId, killer: UnitId) -> Option<PlayerId> {
        let killer = self.fight.unit(killer).owner().unwrap_or(killer);
        self.player_of(killer).or_else(|| {
            self.players
                .iter()
                .map(|(w, p)| (*w, self.fight.unit(unit).threat_on(p.unit)))
                .filter(|(_, t)| *t > 0.0)
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(w, _)| w)
        })
    }

    /// A mob died: roll its drop for the player whose loot it is
    /// ([`Host::loot_owner`]). Coin goes into the purse at once.
    pub(super) fn roll_loot(&mut self, unit: UnitId, killer: UnitId) {
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let Some(who) = self.loot_owner(unit, killer) else {
            return;
        };
        let Ok(mut ctx) = self.rules.drop_context(&m.creature, Some(m.level)) else {
            return;
        };
        let class = self.players[&who].kit.class.clone();
        ctx.looter_class = Some(class);
        let (family, creature) = (ctx.family.clone(), m.creature.clone());
        // Same game seed, same kill tick, same mob: same drop (replays, co-op).
        let seed = self
            .loot_seed
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(self.tick.wrapping_mul(1_000_003))
            .wrapping_add(unit as u64);
        let Ok(drop) = self.rules.roll_drop(&ctx, seed) else {
            return;
        };
        if drop.coin > 0 {
            let p = self.players.get_mut(&who).expect("looter exists");
            let _ = p.inventory.apply(self.rules, ItemOp::Coin(drop.coin));
            self.emit(Event::Looted {
                who,
                corpse: unit,
                coin: drop.coin,
                things: vec![],
            });
        }
        let mut things: Vec<(Thing, u32)> = drop
            .items
            .into_iter()
            .map(|i| (Thing::Gear(Box::new(i)), 1))
            .collect();
        for v in drop.trophies {
            let t = Thing::Goods(self.rules.trophy(&family, v));
            match things.iter_mut().find(|(x, _)| *x == t) {
                Some((_, n)) => *n += 1,
                None => things.push((t, 1)),
            }
        }
        // What a quest of theirs wants from this creature lies on the body too.
        for g in self.quest_drops(who, unit, &creature) {
            let t = Thing::Goods(g);
            match things.iter_mut().find(|(x, _)| *x == t) {
                Some((_, n)) => *n += 1,
                None => things.push((t, 1)),
            }
        }
        if !things.is_empty() {
            let best = things
                .iter()
                .filter_map(|(t, _)| t.gear().map(|g| g.rarity))
                .max();
            self.corpses.insert(unit, Corpse { owner: who, things });
            self.emit(Event::LootReady {
                who,
                corpse: unit,
                best,
            });
        }
    }

    /// `who` takes loot from `corpse`: one thing, or everything that fits.
    pub(super) fn loot(&mut self, who: PlayerId, corpse: UnitId, index: Option<usize>) {
        let Some(c) = self.corpses.get(&corpse) else {
            return self.emit(Event::Refused {
                who,
                why: Refused::NothingToLoot,
            });
        };
        let (Some(p), Some(m)) = (self.players.get(&who), self.mobs.get(&corpse)) else {
            return;
        };
        if c.owner != who {
            return self.emit(Event::Refused {
                who,
                why: Refused::NotYours,
            });
        }
        if super::flat(p.feet, m.feet) > LOOT_RANGE_M {
            return self.emit(Event::Refused {
                who,
                why: Refused::TooFar,
            });
        }
        let picks: Vec<usize> = match index {
            Some(i) if i < c.things.len() => vec![i],
            Some(_) => vec![],
            None => (0..c.things.len()).collect(),
        };
        let mut taken: Vec<String> = vec![];
        let mut left: Vec<(Thing, u32)> = vec![];
        let mut refusal = None;
        let things = c.things.clone();
        let p = self.players.get_mut(&who).expect("checked");
        for (i, (thing, n)) in things.into_iter().enumerate() {
            if !picks.contains(&i) {
                left.push((thing, n));
                continue;
            }
            let name = thing.name().to_string();
            match p.inventory.apply(
                self.rules,
                ItemOp::Take {
                    thing: thing.clone(),
                    count: n,
                },
            ) {
                Ok(_) => taken.push(if n > 1 { format!("{name} ×{n}") } else { name }),
                Err(r) => {
                    refusal = Some(r);
                    left.push((thing, n));
                }
            }
        }
        if !taken.is_empty() {
            self.emit(Event::Looted {
                who,
                corpse,
                coin: 0,
                things: taken,
            });
        }
        if let Some(why) = refusal {
            self.emit(Event::ItemRefused { who, why });
        }
        if left.is_empty() {
            self.corpses.remove(&corpse);
            self.emit(Event::LootEmpty { corpse });
        } else if let Some(c) = self.corpses.get_mut(&corpse) {
            c.things = left;
        }
        self.quest_items(who);
    }

    /// One op on `who`'s things; refits them when something worn changed.
    pub(super) fn item_op(&mut self, who: PlayerId, op: ItemOp) {
        if let Err(why) = self.bank_allows(who, &op) {
            return self.emit(Event::ServiceRefused { who, why });
        }
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        match p.inventory.apply(self.rules, op) {
            Ok(done) => {
                if done.worn_changed {
                    self.refit(who);
                }
                self.quest_items(who);
            }
            Err(why) => self.emit(Event::ItemRefused { who, why }),
        }
    }

    /// Rebuilds `who`'s fight sheet from what they wear and tells the world.
    pub(super) fn refit(&mut self, who: PlayerId) {
        let Some(p) = self.players.get(&who) else {
            return;
        };
        match sheet_for(self.rules, &p.inventory, &p.kit, &p.name, false) {
            Ok(sheet) => {
                let unit = p.unit;
                self.fight.set_sheet(unit, sheet);
                self.settle_bars(who);
                self.emit(Event::Equipped { who });
            }
            Err(e) => crate::glog!("solvane: cannot rebuild the sheet: {e}"),
        }
    }

    /// A player died: everything worn wears (`items.json` → `durability`).
    pub(super) fn death_wear(&mut self, who: PlayerId) {
        if let Some(p) = self.players.get_mut(&who) {
            if p.inventory.apply(self.rules, ItemOp::DeathWear).is_ok() {
                self.refit(who);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Motion, OpenGround};
    use super::*;
    use crate::intent::Intent;
    use solvane_rules::inventory::paperdoll_index;
    use solvane_rules::items::Slot;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    fn stand(h: &mut Host, who: PlayerId, at: [f32; 3]) {
        h.report_motion(
            who,
            Motion {
                feet: at,
                grounded: true,
                velocity: [0.0; 3],
                ..Default::default()
            },
        );
    }

    #[test]
    fn players_start_dressed_and_fight_with_it() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let inv = h.inventory(me).unwrap();
        assert!(inv.worn_at(paperdoll_index(Slot::MainHand)).is_some());
        assert!(inv.worn_at(paperdoll_index(Slot::Chest)).is_some());
        let unit = h.player(me).unwrap().unit;
        assert!(
            h.fight().unit(unit).sheet().armor > 500.0,
            "the kit's armour is on the sheet"
        );
        assert_eq!(h.fight().unit(unit).sheet().name, "Ava");
    }

    #[test]
    fn a_kill_leaves_loot_that_goes_into_the_bags() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let my = h.player(me).unwrap().unit;
        // Several kills: some drop coin, some things.
        let mut with_loot = None;
        for i in 0..40 {
            let at = [i as f32 * 3.0, 0.0, 40.0];
            let m = h.spawn_mob("redjaw_scout", 9, at, 0.0, i, 0).unwrap();
            h.roll_loot(m, my);
            if h.corpses.contains_key(&m) && with_loot.is_none() {
                with_loot = Some((m, at));
            }
        }
        let ev: Vec<Event> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(
            ev.iter()
                .any(|e| matches!(e, Event::Looted { coin, .. } if *coin > 0)),
            "gnolls carry coin"
        );
        assert!(
            h.inventory(me).unwrap().coin() > 0,
            "coin goes straight into the purse"
        );
        let (corpse, at) = with_loot.expect("40 kills leave something on a corpse");
        assert!(ev
            .iter()
            .any(|e| matches!(e, Event::LootReady { corpse: c, .. } if *c == corpse)));

        h.apply_intent(
            me,
            Intent::Loot {
                corpse: corpse as u32,
                index: None,
            },
        );
        let ev: Vec<Event> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Refused {
                why: Refused::TooFar,
                ..
            }
        )));

        stand(&mut h, me, [at[0], 0.0, at[2] - 2.0]);
        let carried = |h: &Host| {
            h.inventory(me)
                .unwrap()
                .cells()
                .iter()
                .filter(|(_, s)| s.is_some())
                .count()
        };
        assert_eq!(carried(&h), 0);
        h.apply_intent(
            me,
            Intent::Loot {
                corpse: corpse as u32,
                index: None,
            },
        );
        assert!(carried(&h) > 0, "the things are in the bags");
        assert!(
            h.corpses().all(|(c, _)| c != corpse),
            "an emptied corpse holds nothing"
        );
        let ev: Vec<Event> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(ev
            .iter()
            .any(|e| matches!(e, Event::Looted { things, .. } if !things.is_empty())));
        assert!(ev
            .iter()
            .any(|e| matches!(e, Event::LootEmpty { corpse: c } if *c == corpse)));
    }

    #[test]
    fn equipping_rebuilds_the_fight_sheet_and_only_safe_ops_pass() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let unit = h.player(me).unwrap().unit;
        let armor = h.fight().unit(unit).sheet().armor;
        let chest = paperdoll_index(Slot::Chest);
        h.apply_intent(me, Intent::Item(ItemOp::Unequip { slot: chest }));
        let less = h.fight().unit(unit).sheet().armor;
        assert!(
            less < armor,
            "taking the chest off lowers armour: {less} vs {armor}"
        );
        let ev: Vec<Event> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(ev.iter().any(|e| matches!(e, Event::Equipped { .. })));
        h.apply_intent(me, Intent::Item(ItemOp::Equip { from: Loc::Pack(0) }));
        assert_eq!(h.fight().unit(unit).sheet().armor, armor);
        // A player cannot conjure coin or loot through an intent.
        h.apply_intent(me, Intent::Item(ItemOp::Coin(1_000_000)));
        assert_eq!(h.inventory(me).unwrap().coin(), 0);
        h.apply_intent(me, Intent::Item(ItemOp::Equip { from: Loc::Pack(3) }));
        let ev: Vec<Event> = h.take_events().into_iter().map(|e| e.event).collect();
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::Refused {
                why: Refused::CantNow,
                ..
            }
        )));
        assert!(ev.iter().any(|e| matches!(e, Event::ItemRefused { .. })));
    }

    #[test]
    fn test_prey_dies_to_a_real_kill_and_leaves_loot() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        stand(&mut h, me, [0.0, 0.0, 0.0]);
        let mut looted = 0;
        for _ in 0..12 {
            let u = h.spawn_test_prey(me, "redjaw_scout", 1.8).unwrap();
            h.apply_intent(me, Intent::Target(Some(u as u32)));
            h.apply_intent(me, Intent::AutoAttack(true));
            for _ in 0..400 {
                h.tick();
                stand(&mut h, me, [0.0, 0.0, 0.0]);
                if h.mob(u).is_some_and(|m| m.dead_since.is_some()) {
                    break;
                }
            }
            assert!(h.mob(u).unwrap().dead_since.is_some(), "the prey dies");
            if h.lootable_near(me).is_some() {
                looted += 1;
            }
        }
        assert!(looted > 0, "some of twelve kills leave loot in reach");
    }

    #[test]
    fn a_click_on_a_corpse_opens_its_loot_or_says_why_not() {
        use crate::loot_click::{Clicked, LootClick};
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        stand(&mut h, me, [0.0, 0.0, 0.0]);
        let (mut full, mut bare) = (None, None);
        for _ in 0..24 {
            let u = h.spawn_test_prey(me, "redjaw_scout", 1.8).unwrap();
            h.apply_intent(me, Intent::Target(Some(u as u32)));
            h.apply_intent(me, Intent::AutoAttack(true));
            for _ in 0..400 {
                h.tick();
                stand(&mut h, me, [0.0, 0.0, 0.0]);
                if h.mob(u).is_some_and(|m| m.dead_since.is_some()) {
                    break;
                }
            }
            match h.corpses().any(|(c, _)| c == u) {
                true => full = full.or(Some(u)),
                false => bare = bare.or(Some(u)),
            }
            if full.is_some() && bare.is_some() {
                break;
            }
        }
        let (full, bare) = (full.expect("a kill with loot"), bare.expect("one without"));
        let mut click = LootClick::default();
        // A body with nothing on it says so.
        assert!(matches!(click.corpse(&h, me, bare), Clicked::Said(l) if l.contains("nothing")));
        assert_eq!(click.open(), None);
        // From afar the loot stays shut.
        stand(&mut h, me, [40.0, 0.0, 0.0]);
        assert!(matches!(click.corpse(&h, me, full), Clicked::Said(l) if l.contains("far")));
        // In reach it opens, and shuts again when the player walks off.
        stand(&mut h, me, [0.0, 0.0, 0.0]);
        assert_eq!(click.corpse(&h, me, full), Clicked::Opened);
        click.tick(&h, me);
        assert_eq!(click.open(), Some(full));
        assert!(crate::item_view::loot(&h, me, full).is_some_and(|l| !l.things.is_empty()));
        stand(&mut h, me, [40.0, 0.0, 0.0]);
        click.tick(&h, me);
        assert_eq!(click.open(), None);
        // Taking everything shuts it too.
        stand(&mut h, me, [0.0, 0.0, 0.0]);
        assert_eq!(click.corpse(&h, me, full), Clicked::Opened);
        h.apply_intent(
            me,
            Intent::Loot {
                corpse: full as u32,
                index: None,
            },
        );
        click.tick(&h, me);
        assert_eq!(click.open(), None);
        assert!(matches!(click.corpse(&h, me, full), Clicked::Said(_)));
    }
}
